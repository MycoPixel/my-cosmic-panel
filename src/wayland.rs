//! Wayland monitoring for running windows, workspaces and outputs.
//!
//! The COSMIC applet runtime owns its own Wayland connection, so this module
//! uses a dedicated background connection to observe compositor state and to
//! send activation/close requests back through a small command channel.

use cosmic::cctk;
use cosmic::cctk::sctk::registry::{ProvidesRegistryState, RegistryState};
use cosmic::cctk::sctk::seat::{Capability, SeatHandler, SeatState};
use cosmic::cctk::toplevel_info::{ToplevelInfoHandler, ToplevelInfoState};
use cosmic::cctk::toplevel_management::{ToplevelManagerHandler, ToplevelManagerState};
use cosmic::cctk::workspace::{WorkspaceHandler, WorkspaceState};
use cosmic::cctk::wayland_client::globals::registry_queue_init;
use cosmic::cctk::wayland_client::protocol::wl_seat::WlSeat;
use cosmic::cctk::wayland_client::{Connection, Proxy, QueueHandle};
use cosmic::cctk::wayland_protocols::ext::foreign_toplevel_list::v1::client::ext_foreign_toplevel_handle_v1;
use cosmic::cctk::wayland_protocols::ext::workspace::v1::client::ext_workspace_handle_v1;
use cosmic::iced;
use cosmic::iced::futures::channel::mpsc::{UnboundedReceiver, UnboundedSender, unbounded};
use cosmic::iced::futures::{SinkExt, StreamExt};
use cosmic::iced::stream;
use std::thread::JoinHandle;

pub type WaylandSender = cctk::sctk::reexports::calloop::channel::Sender<WaylandRequest>;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WindowInfo {
    pub id: u32,
    pub title: String,
    pub app_id: String,
    pub minimized: bool,
    pub active: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WorkspaceInfo {
    pub id: u32,
    pub name: String,
    pub active: bool,
    pub can_activate: bool,
}

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct WaylandSnapshot {
    pub windows: Vec<WindowInfo>,
    pub workspaces: Vec<WorkspaceInfo>,
    pub window_tracking: bool,
    pub window_activate: bool,
    pub window_close: bool,
    pub workspace_control: bool,
}

#[derive(Debug, Clone)]
pub enum WaylandUpdate {
    Init(WaylandSender),
    Unavailable(String),
    Snapshot(WaylandSnapshot),
    Finished,
}

#[derive(Debug, Clone)]
pub enum WaylandRequest {
    ActivateWindow(u32),
    CloseWindow(u32),
    ActivateWorkspace(u32),
}

/// Subscription that keeps the applet model in sync with compositor state.
pub fn subscription() -> iced::Subscription<WaylandUpdate> {
    iced::Subscription::run(|| {
        stream::channel(50, |mut output| async move {
            let mut state = SubscriptionState::Ready;
            loop {
                state = listen(state, &mut output).await;
            }
        })
    })
}

enum SubscriptionState {
    Ready,
    Waiting(UnboundedReceiver<WaylandUpdate>, WaylandSender, JoinHandle<()>),
    Finished,
}

async fn listen(
    state: SubscriptionState,
    output: &mut cosmic::iced::futures::channel::mpsc::Sender<WaylandUpdate>,
) -> SubscriptionState {
    match state {
        SubscriptionState::Ready => {
            let (calloop_tx, calloop_rx) = cctk::sctk::reexports::calloop::channel::channel();
            let (update_tx, update_rx) = unbounded();
            let handle = std::thread::spawn(move || monitor_thread(update_tx, calloop_rx));
            if output.send(WaylandUpdate::Init(calloop_tx.clone())).await.is_err() {
                return SubscriptionState::Finished;
            }
            SubscriptionState::Waiting(update_rx, calloop_tx, handle)
        }
        SubscriptionState::Waiting(mut rx, tx, handle) => {
            match rx.next().await {
                Some(update) => {
                    if output.send(update).await.is_err() {
                        SubscriptionState::Finished
                    } else {
                        SubscriptionState::Waiting(rx, tx, handle)
                    }
                }
                None => {
                    let _ = output.send(WaylandUpdate::Finished).await;
                    SubscriptionState::Finished
                }
            }
        }
        SubscriptionState::Finished => iced::futures::future::pending().await,
    }
}

struct WaylandApp {
    conn: Connection,
    exit: bool,
    registry_state: RegistryState,
    seat_state: SeatState,
    toplevel_info_state: Option<ToplevelInfoState>,
    toplevel_manager: Option<ToplevelManagerState>,
    can_activate: bool,
    can_close: bool,
    workspace_state: WorkspaceState,
    tx: UnboundedSender<WaylandUpdate>,
}

impl WaylandApp {
    fn emit_snapshot(&self) {
        let cosmic_info = self
            .toplevel_info_state
            .as_ref()
            .is_some_and(|state| state.cosmic_toplevel_info.is_some());
        let windows = self
            .toplevel_info_state
            .as_ref()
            .map(|state| {
                state
                    .toplevels()
                    .map(|info| WindowInfo {
                        id: info.foreign_toplevel.id().protocol_id(),
                        title: info.title.clone(),
                        app_id: info.app_id.clone(),
                        minimized: info
                            .state
                            .contains(&cctk::cosmic_protocols::toplevel_info::v1::client::zcosmic_toplevel_handle_v1::State::Minimized),
                        active: info
                            .state
                            .contains(&cctk::cosmic_protocols::toplevel_info::v1::client::zcosmic_toplevel_handle_v1::State::Activated),
                    })
                    .collect::<Vec<_>>()
            })
            .unwrap_or_default();

        let mut workspaces = self
            .workspace_state
            .workspaces()
            .map(|workspace| WorkspaceInfo {
                id: workspace.handle.id().protocol_id(),
                name: if workspace.name.trim().is_empty() {
                    workspace
                        .coordinates
                        .first()
                        .map(|index| format!("Workspace {}", index + 1))
                        .unwrap_or_else(|| format!("Workspace {}", workspace.handle.id().protocol_id()))
                } else {
                    workspace.name.clone()
                },
                active: workspace
                    .state
                    .contains(ext_workspace_handle_v1::State::Active),
                can_activate: workspace
                    .capabilities
                    .contains(ext_workspace_handle_v1::WorkspaceCapabilities::Activate),
            })
            .collect::<Vec<_>>();
        workspaces.sort_by_key(|workspace| workspace.id);
        // Preserve compositor ordering where coordinates are available.
        let mut ordered = self
            .workspace_state
            .workspaces()
            .collect::<Vec<_>>();
        ordered.sort_by(|a, b| a.coordinates.cmp(&b.coordinates));
        let ordered_ids: Vec<u32> = ordered
            .iter()
            .map(|workspace| workspace.handle.id().protocol_id())
            .collect();
        workspaces.sort_by_key(|workspace| {
            ordered_ids
                .iter()
                .position(|id| *id == workspace.id)
                .unwrap_or(usize::MAX)
        });

        let _ = self
            .tx
            .unbounded_send(WaylandUpdate::Snapshot(WaylandSnapshot {
                windows,
                workspaces,
                window_tracking: self.toplevel_info_state.is_some(),
                window_activate: cosmic_info
                    && self.toplevel_manager.is_some()
                    && self.can_activate,
                window_close: cosmic_info && self.toplevel_manager.is_some() && self.can_close,
                workspace_control: self.workspace_state.workspace_manager().get().is_ok(),
            }));
    }

    fn handle_request(&mut self, request: WaylandRequest) {
        match request {
            WaylandRequest::ActivateWorkspace(id) => {
                let handle = self
                    .workspace_state
                    .workspaces()
                    .find(|workspace| workspace.handle.id().protocol_id() == id)
                    .map(|workspace| workspace.handle.clone());
                if let Some(handle) = handle {
                    handle.activate();
                }
            }
            WaylandRequest::ActivateWindow(id) => {
                if !self.can_activate {
                    return;
                }
                let seat = self.seat_state.seats().next();
                let toplevel = self.find_toplevel(id);
                if let (Some(seat), Some(toplevel)) = (seat, toplevel) {
                    if let Some(manager) = self.toplevel_manager.as_ref() {
                        if toplevel.1 {
                            manager.manager.unset_minimized(&toplevel.0);
                        }
                        manager.manager.activate(&toplevel.0, &seat);
                    }
                }
            }
            WaylandRequest::CloseWindow(id) => {
                if !self.can_close {
                    return;
                }
                if let Some((handle, _)) = self.find_toplevel(id) {
                    if let Some(manager) = self.toplevel_manager.as_ref() {
                        manager.manager.close(&handle);
                    }
                }
            }
        }
        let _ = self.conn.flush();
    }

    fn find_toplevel(
        &self,
        id: u32,
    ) -> Option<(
        cctk::cosmic_protocols::toplevel_info::v1::client::zcosmic_toplevel_handle_v1::ZcosmicToplevelHandleV1,
        bool,
    )> {
        let state = self.toplevel_info_state.as_ref()?;
        let info = state
            .toplevels()
            .find(|info| info.foreign_toplevel.id().protocol_id() == id)?;
        Some((
            info.cosmic_toplevel.clone()?,
            info.state.contains(
                &cctk::cosmic_protocols::toplevel_info::v1::client::zcosmic_toplevel_handle_v1::State::Minimized,
            ),
        ))
    }
}

fn monitor_thread(
    tx: UnboundedSender<WaylandUpdate>,
    rx: cctk::sctk::reexports::calloop::channel::Channel<WaylandRequest>,
) {
    let conn = match Connection::connect_to_env() {
        Ok(conn) => conn,
        Err(error) => {
            let _ = tx.unbounded_send(WaylandUpdate::Unavailable(format!(
                "Wayland connection unavailable: {error}"
            )));
            return;
        }
    };
    let (globals, event_queue) = match registry_queue_init(&conn) {
        Ok(result) => result,
        Err(error) => {
            let _ = tx.unbounded_send(WaylandUpdate::Unavailable(format!(
                "Wayland registry unavailable: {error}"
            )));
            return;
        }
    };

    let mut event_loop = match cctk::sctk::reexports::calloop::EventLoop::<WaylandApp>::try_new() {
        Ok(event_loop) => event_loop,
        Err(error) => {
            let _ = tx.unbounded_send(WaylandUpdate::Unavailable(format!(
                "Wayland event loop unavailable: {error}"
            )));
            return;
        }
    };
    let qh = event_queue.handle();
    let wayland_source = cctk::sctk::reexports::calloop_wayland_source::WaylandSource::new(
        conn.clone(),
        event_queue,
    );
    let handle = event_loop.handle();
    if let Err(error) = wayland_source.insert(handle.clone()) {
        let _ = tx.unbounded_send(WaylandUpdate::Unavailable(format!(
            "Could not attach Wayland event source: {error}"
        )));
        return;
    }

    let registry_state = RegistryState::new(&globals);
    let seat_state = SeatState::new(&globals, &qh);
    let toplevel_info_state = ToplevelInfoState::try_new(&registry_state, &qh);
    let toplevel_manager = ToplevelManagerState::try_new(&registry_state, &qh);
    let workspace_state = WorkspaceState::new(&registry_state, &qh);

    let mut app = WaylandApp {
        conn,
        exit: false,
        registry_state,
        seat_state,
        toplevel_info_state,
        toplevel_manager,
        can_activate: false,
        can_close: false,
        workspace_state,
        tx: tx.clone(),
    };

    if handle
        .insert_source(rx, |event, _, state: &mut WaylandApp| match event {
            cctk::sctk::reexports::calloop::channel::Event::Msg(request) => {
                state.handle_request(request);
            }
            cctk::sctk::reexports::calloop::channel::Event::Closed => {
                state.exit = true;
            }
        })
        .is_err()
    {
        let _ = tx.unbounded_send(WaylandUpdate::Unavailable(
            "Could not attach control channel".to_string(),
        ));
        return;
    }

    app.emit_snapshot();

    while !app.exit {
        if let Err(error) = event_loop.dispatch(None, &mut app) {
            eprintln!("My Cosmic Panel: Wayland monitor stopped: {error}");
            break;
        }
    }
    let _ = app.tx.unbounded_send(WaylandUpdate::Finished);
}

impl ProvidesRegistryState for WaylandApp {
    fn registry(&mut self) -> &mut RegistryState {
        &mut self.registry_state
    }

    cosmic::cctk::sctk::registry_handlers![SeatState];
}

impl SeatHandler for WaylandApp {
    fn seat_state(&mut self) -> &mut SeatState {
        &mut self.seat_state
    }

    fn new_seat(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _seat: WlSeat) {}

    fn new_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: WlSeat,
        _capability: Capability,
    ) {
    }

    fn remove_capability(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _seat: WlSeat,
        _capability: Capability,
    ) {
    }

    fn remove_seat(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>, _seat: WlSeat) {}
}

impl ToplevelInfoHandler for WaylandApp {
    fn toplevel_info_state(&mut self) -> &mut ToplevelInfoState {
        self.toplevel_info_state
            .as_mut()
            .expect("toplevel info state was initialized")
    }

    fn new_toplevel(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _toplevel: &ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
    ) {
        self.emit_snapshot();
    }

    fn update_toplevel(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _toplevel: &ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
    ) {
        self.emit_snapshot();
    }

    fn toplevel_closed(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        _toplevel: &ext_foreign_toplevel_handle_v1::ExtForeignToplevelHandleV1,
    ) {
        self.emit_snapshot();
    }

    fn info_done(&mut self, _conn: &Connection, _qh: &QueueHandle<Self>) {
        self.emit_snapshot();
    }
}

impl WorkspaceHandler for WaylandApp {
    fn workspace_state(&mut self) -> &mut WorkspaceState {
        &mut self.workspace_state
    }

    fn done(&mut self) {
        self.emit_snapshot();
    }
}

impl ToplevelManagerHandler for WaylandApp {
    fn toplevel_manager_state(&mut self) -> &mut ToplevelManagerState {
        self.toplevel_manager
            .as_mut()
            .expect("toplevel manager state was initialized")
    }

    fn capabilities(
        &mut self,
        _conn: &Connection,
        _qh: &QueueHandle<Self>,
        capabilities: Vec<
            cosmic::cctk::wayland_client::WEnum<
                cctk::cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1::ZcosmicToplelevelManagementCapabilitiesV1,
            >,
        >,
    ) {
        use cosmic::cctk::wayland_client::WEnum;
        use cctk::cosmic_protocols::toplevel_management::v1::client::zcosmic_toplevel_manager_v1::ZcosmicToplelevelManagementCapabilitiesV1;

        self.can_activate = false;
        self.can_close = false;
        for capability in capabilities {
            if let WEnum::Value(capability) = capability {
                match capability {
                    ZcosmicToplelevelManagementCapabilitiesV1::Activate => {
                        self.can_activate = true;
                    }
                    ZcosmicToplelevelManagementCapabilitiesV1::Close => {
                        self.can_close = true;
                    }
                    _ => {}
                }
            }
        }
        self.emit_snapshot();
    }
}

cctk::sctk::delegate_registry!(WaylandApp);
cctk::sctk::delegate_seat!(WaylandApp);
cctk::delegate_toplevel_info!(WaylandApp);
cctk::delegate_toplevel_manager!(WaylandApp);
cctk::delegate_workspace!(WaylandApp);
