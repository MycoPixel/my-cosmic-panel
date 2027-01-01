use crate::components::{self, panel_preview, ViewData};
use crate::config::Config;
use crate::system::SystemStatus;
use crate::wayland::{
    self, WaylandRequest, WaylandSender, WaylandUpdate, WindowInfo, WorkspaceInfo,
};
use cosmic::cctk::sctk::output::OutputInfo;
use cosmic::cctk::wayland_client::Proxy;
use cosmic::cctk::wayland_client::protocol::wl_output::WlOutput;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::event::{self, PlatformSpecific, wayland as iced_wayland};
use cosmic::iced::{keyboard, touch, window, window::Id, Length, Limits};
use cosmic::prelude::*;
use cosmic::{widget, Element};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style {
    Cosmic,
    Macos,
    Windows,
    Gnome,
}

impl Style {
    const ALL: [Self; 4] = [Self::Cosmic, Self::Macos, Self::Windows, Self::Gnome];
    fn id(self) -> &'static str {
        match self {
            Self::Cosmic => "cosmic",
            Self::Macos => "macos",
            Self::Windows => "windows",
            Self::Gnome => "gnome",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Cosmic => "COSMIC",
            Self::Macos => "macOS",
            Self::Windows => "Windows",
            Self::Gnome => "GNOME",
        }
    }
    fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|v| v.id() == id).unwrap_or(Self::Cosmic)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode {
    Hybrid,
    Dock,
    Panel,
}

impl Mode {
    const ALL: [Self; 3] = [Self::Hybrid, Self::Dock, Self::Panel];
    fn id(self) -> &'static str {
        match self {
            Self::Hybrid => "hybrid",
            Self::Dock => "dock",
            Self::Panel => "panel",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Hybrid => "Hybrid",
            Self::Dock => "Dock only",
            Self::Panel => "Panel only",
        }
    }
    fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|v| v.id() == id).unwrap_or(Self::Hybrid)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Edge {
    Top,
    Bottom,
    Left,
    Right,
}

impl Edge {
    const ALL: [Self; 4] = [Self::Top, Self::Bottom, Self::Left, Self::Right];
    fn id(self) -> &'static str {
        match self {
            Self::Top => "top",
            Self::Bottom => "bottom",
            Self::Left => "left",
            Self::Right => "right",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::Top => "Top",
            Self::Bottom => "Bottom",
            Self::Left => "Left",
            Self::Right => "Right",
        }
    }
    fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|v| v.id() == id).unwrap_or(Self::Top)
    }
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum MonitorScope {
    Active,
    All,
    Output(String),
}

impl MonitorScope {
    fn id(&self) -> String {
        match self {
            Self::Active => "active".to_string(),
            Self::All => "all".to_string(),
            Self::Output(key) => key.clone(),
        }
    }

    fn from_id(id: &str) -> Self {
        match id.trim() {
            "" | "active" => Self::Active,
            "all" => Self::All,
            other => Self::Output(other.to_string()),
        }
    }

    fn label(&self) -> String {
        match self {
            Self::Active => "Active output".to_string(),
            Self::All => "All outputs".to_string(),
            Self::Output(key) => key.clone(),
        }
    }
}

#[derive(Debug, Clone)]
struct ManagedSurface {
    id: Id,
    hidden: bool,
    size: Option<cosmic::iced::Size>,
}

#[derive(Debug, Clone)]
struct MonitorEntry {
    key: String,
    label: String,
    output: WlOutput,
}

fn monitor_key(output: &WlOutput, info: Option<&OutputInfo>) -> String {
    info.and_then(|info| info.name.clone())
        .filter(|name| !name.trim().is_empty())
        .unwrap_or_else(|| format!("output-{}", output.id().protocol_id()))
}

fn monitor_label(key: &str, info: Option<&OutputInfo>) -> String {
    let Some(info) = info else {
        return key.to_string();
    };
    let dimensions = info
        .modes
        .iter()
        .find(|mode| mode.current)
        .filter(|mode| mode.dimensions.0 > 0 && mode.dimensions.1 > 0)
        .map(|mode| format!(" ({}×{})", mode.dimensions.0, mode.dimensions.1))
        .unwrap_or_default();
    format!("{key}{dimensions}")
}

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    config: Config,
    config_handler: Option<cosmic_config::Config>,
    config_status: Option<String>,
    clock_text: String,
    installed_applications: Vec<crate::apps::InstalledApplication>,
    application_search: String,
    dock_window: Option<Id>,
    settings_window: Option<Id>,
    autostart_enabled: bool,
    layer_docks: Vec<ManagedSurface>,
    panels: Vec<ManagedSurface>,
    monitors: Vec<MonitorEntry>,
    windows: Vec<WindowInfo>,
    workspaces: Vec<WorkspaceInfo>,
    window_tracking: bool,
    window_activate: bool,
    window_close: bool,
    workspace_control: bool,
    wayland_tx: Option<WaylandSender>,
    wayland_connected: bool,
    wayland_note: Option<String>,
    system_status: SystemStatus,
    tick_count: u64,
    standalone: bool,
    exiting: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    LaunchStandalone,
    OpenSettings,
    SettingsOpened(Id),
    CloseSettings,
    ExitStandalone,
    ToggleAutostart(bool),
    PopupClosed(Id),
    DismissPopup,
    SelectStyle(Style),
    SelectMode(Mode),
    SelectPanelEdge(Edge),
    SelectDockEdge(Edge),
    SelectDockMonitor(MonitorScope),
    SelectPanelMonitor(MonitorScope),
    ToggleClock(bool),
    ToggleWorkspaces(bool),
    ToggleCompactIcons(bool),
    ToggleAutoHide(bool),
    TogglePanelAutoHide(bool),
    ToggleRunningIndicators(bool),
    LaunchApplication(std::path::PathBuf),
    ToggleFavorite(String),
    MoveFavoriteUp(String),
    MoveFavoriteDown(String),
    MoveFavoriteToTop(String),
    MoveFavoriteToBottom(String),
    SearchApplications(String),
    RefreshApplications,
    RemoveUnavailableFavorites,
    OpenDock,
    OpenLayerDock,
    CloseLayerDock,
    OpenPanel,
    ClosePanel,
    DockOpened(Id),
    DockCloseRequested(Id),
    DockClosed(Id),
    CloseDock,
    SurfacePointerEntered(Id),
    SurfacePointerLeft(Id),
    SurfaceTouched(Id),
    SurfaceResized(Id, cosmic::iced::Size),
    OutputCreated(WlOutput, Option<OutputInfo>),
    OutputUpdated(WlOutput, OutputInfo),
    OutputRemoved(WlOutput),
    ActivateWindow(u32),
    CloseWindow(u32),
    ActivateWorkspace(u32),
    ActivateWorkspaceByIndex(usize),
    WaylandUpdate(WaylandUpdate),
    Tick,
}

fn map_window_event(
    event: cosmic::iced::Event,
    _status: cosmic::iced::event::Status,
    id: Id,
) -> Option<Message> {
    if let cosmic::iced::Event::Window(window_event) = event {
        match window_event {
            // Close requests are handled once by Application::on_close_requested.
            window::Event::CloseRequested => None,
            window::Event::Closed => Some(Message::DockClosed(id)),
            window::Event::Opened { size, .. } | window::Event::Resized(size) => {
                Some(Message::SurfaceResized(id, size))
            }
            _ => None,
        }
    } else {
        None
    }
}

fn map_surface_pointer_event(
    event: cosmic::iced::Event,
    _status: cosmic::iced::event::Status,
    id: Id,
) -> Option<Message> {
    match event {
        cosmic::iced::Event::Mouse(mouse_event) => match mouse_event {
            cosmic::iced::mouse::Event::CursorEntered => Some(Message::SurfacePointerEntered(id)),
            cosmic::iced::mouse::Event::CursorLeft => Some(Message::SurfacePointerLeft(id)),
            _ => None,
        },
        cosmic::iced::Event::Touch(touch::Event::FingerPressed { .. }) => {
            Some(Message::SurfaceTouched(id))
        }
        _ => None,
    }
}

fn map_wayland_output_event(
    event: cosmic::iced::Event,
    _status: cosmic::iced::event::Status,
    _id: Id,
) -> Option<Message> {
    let cosmic::iced::Event::PlatformSpecific(PlatformSpecific::Wayland(
        iced_wayland::Event::Output(output_event, output),
    )) = event
    else {
        return None;
    };

    match output_event {
        iced_wayland::OutputEvent::Created(info) => Some(Message::OutputCreated(output, info)),
        iced_wayland::OutputEvent::InfoUpdate(info) => Some(Message::OutputUpdated(output, info)),
        iced_wayland::OutputEvent::Removed => Some(Message::OutputRemoved(output)),
    }
}

fn map_keyboard_event(
    event: cosmic::iced::Event,
    _status: cosmic::iced::event::Status,
    _id: Id,
) -> Option<Message> {
    let cosmic::iced::Event::Keyboard(keyboard::Event::KeyPressed { key, modifiers, .. }) = event
    else {
        return None;
    };

    match key.as_ref() {
        keyboard::Key::Named(keyboard::key::Named::Escape) => Some(Message::DismissPopup),
        keyboard::Key::Named(keyboard::key::Named::F1) => Some(Message::TogglePopup),
        keyboard::Key::Character(character) if modifiers.control() => match character {
            "r" => Some(Message::RefreshApplications),
            "l" => Some(Message::TogglePopup),
            other => other
                .parse::<usize>()
                .ok()
                .filter(|index| (1..=9).contains(index))
                .map(Message::ActivateWorkspaceByIndex),
        },
        _ => None,
    }
}

fn dock_window_size(
    config: &Config,
    installed_applications: &[crate::apps::InstalledApplication],
) -> cosmic::iced::Size {
    let style_spacing = match config.style.as_str() {
        "macos" => 12.0,
        "windows" => 5.0,
        "gnome" => 8.0,
        _ => 7.0,
    };

    let application_width = config
        .favorites
        .iter()
        .filter_map(|favorite| {
            installed_applications.iter().find(|application| {
                application.desktop_file.to_string_lossy() == favorite.as_str()
            })
        })
        .map(|application| {
            if config.compact_icons {
                42.0
            } else {
                (application.name.chars().count().min(18) as f32 * 6.5 + 38.0).max(64.0)
            }
        })
        .sum::<f32>();

    let application_count = config
        .favorites
        .iter()
        .filter(|favorite| {
            installed_applications.iter().any(|application| {
                application.desktop_file.to_string_lossy() == favorite.as_str()
            })
        })
        .count();

    let separators =
        1.0 + if config.show_workspaces { 1.0 } else { 0.0 } + if config.show_clock { 1.0 } else { 0.0 };
    let mut width = 120.0
        + application_width
        + application_count.saturating_sub(1) as f32 * style_spacing
        + separators * 14.0;

    if config.show_workspaces {
        width += 132.0;
    }
    if config.show_clock {
        width += 64.0;
    }
    if application_count == 0 {
        width += 180.0;
    }

    if matches!(config.dock_edge.as_str(), "left" | "right") {
        let application_height =
            application_count as f32 * if config.compact_icons { 48.0 } else { 66.0 };
        let mut height = 120.0 + application_height + separators * 14.0;
        if config.show_workspaces {
            height += 132.0;
        }
        if config.show_clock {
            height += 64.0;
        }
        if application_count == 0 {
            height += 180.0;
        }
        cosmic::iced::Size::new(168.0, height.clamp(320.0, 1400.0))
    } else {
        cosmic::iced::Size::new(width.clamp(320.0, 1400.0), 120.0)
    }
}

fn panel_margin(
    edge: &str,
    hidden: bool,
    size: Option<cosmic::iced::Size>,
) -> (i32, i32, i32, i32) {
    if !hidden {
        return (0, 0, 0, 0);
    }

    // Keep a four-pixel trigger strip visible on the configured edge so the
    // surface can be revealed again by entering it with a pointer or touch.
    let extent = match edge {
        "left" | "right" => size.map(|size| size.width).unwrap_or(120.0),
        _ => size.map(|size| size.height).unwrap_or(52.0),
    };
    let offset = -((extent.round() as i32) - 4).max(1);
    match edge {
        "bottom" => (0, 0, offset, 0),
        "left" => (0, 0, 0, offset),
        "right" => (0, offset, 0, 0),
        _ => (offset, 0, 0, 0),
    }
}

fn dock_margin(
    edge: &str,
    hidden: bool,
    size: Option<cosmic::iced::Size>,
) -> (i32, i32, i32, i32) {
    if !hidden {
        return match edge {
            "top" => (16, 0, 0, 0),
            "left" => (0, 0, 0, 16),
            "right" => (0, 16, 0, 0),
            _ => (0, 0, 16, 0),
        };
    }

    let extent = match edge {
        "left" | "right" => size.map(|size| size.width).unwrap_or(120.0),
        _ => size.map(|size| size.height).unwrap_or(80.0),
    };
    let offset = -((extent.round() as i32) - 4).max(1);
    match edge {
        "top" => (offset, 0, 0, 0),
        "left" => (0, 0, 0, offset),
        "right" => (0, offset, 0, 0),
        _ => (0, 0, offset, 0),
    }
}

const PANEL_THICKNESS: u32 = 56;

fn panel_surface_size(edge: &str) -> (Option<u32>, Option<u32>) {
    if matches!(edge, "left" | "right") {
        (Some(PANEL_THICKNESS), None)
    } else {
        (None, Some(PANEL_THICKNESS))
    }
}

fn panel_exclusive_zone(reserve_space: bool) -> i32 {
    if reserve_space { PANEL_THICKNESS as i32 } else { 0 }
}

fn current_local_time() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

impl AppModel {
    fn view_data(&self) -> ViewData<'_> {
        ViewData {
            config: &self.config,
            clock_text: &self.clock_text,
            installed_applications: &self.installed_applications,
            windows: &self.windows,
            workspaces: &self.workspaces,
            system_status: &self.system_status,
        }
    }

    fn send_wayland_request(&mut self, request: WaylandRequest) {
        match self.wayland_tx.as_ref() {
            Some(sender) => {
                if sender.send(request).is_err() {
                    self.wayland_note = Some("Wayland control channel is closed".to_string());
                    self.config_status =
                        Some("Could not send request to the compositor".to_string());
                }
            }
            None => {
                self.config_status =
                    Some("Window tracking is not connected to a Wayland compositor".to_string());
            }
        }
    }

    fn upsert_monitor(
        &mut self,
        output: WlOutput,
        info: Option<OutputInfo>,
    ) -> (String, bool) {
        let key = monitor_key(&output, info.as_ref());
        let label = monitor_label(&key, info.as_ref());
        let mut topology_changed = false;
        if let Some(monitor) = self
            .monitors
            .iter_mut()
            .find(|monitor| monitor.output == output)
        {
            let previous_key = std::mem::replace(&mut monitor.key, key.clone());
            monitor.label = label;
            if previous_key != key {
                topology_changed = true;
                let mut config_changed = false;
                for configured in [&mut self.config.dock_monitor, &mut self.config.panel_monitor] {
                    if configured == &previous_key {
                        *configured = key.clone();
                        config_changed = true;
                    }
                }
                if config_changed {
                    self.persist_config();
                }
            }
        } else {
            topology_changed = true;
            self.monitors.push(MonitorEntry {
                key: key.clone(),
                label,
                output,
            });
        }
        self.monitors.sort_by(|a, b| a.key.cmp(&b.key));
        (key, topology_changed)
    }

    fn remove_monitor(&mut self, output: &WlOutput) -> Option<String> {
        let index = self
            .monitors
            .iter()
            .position(|monitor| &monitor.output == output)?;
        Some(self.monitors.remove(index).key)
    }

    fn persist_config(&mut self) {
        self.config_status = Some(match self.config_handler.as_ref() {
            Some(handler) => match self.config.write_entry(handler) {
                Ok(()) => "Settings saved".to_string(),
                Err(error) => {
                    eprintln!("My Cosmic Panel: could not save configuration: {error}");
                    format!("Could not save settings: {error}")
                }
            },
            None => "Settings changed, but COSMIC configuration is unavailable".to_string(),
        });
    }

    fn scope_uses_output(scope: &MonitorScope, key: &str) -> bool {
        matches!(scope, MonitorScope::All)
            || matches!(scope, MonitorScope::Output(configured) if configured == key)
    }

    fn resolve_monitor_outputs(&self, configured: &str) -> (Vec<Option<WlOutput>>, Option<String>) {
        match MonitorScope::from_id(configured) {
            MonitorScope::Active => (vec![None], None),
            MonitorScope::All => {
                if self.monitors.is_empty() {
                    (
                        vec![None],
                        Some("No output list reported yet; using the active output".to_string()),
                    )
                } else {
                    (
                        self.monitors
                            .iter()
                            .map(|monitor| Some(monitor.output.clone()))
                            .collect(),
                        None,
                    )
                }
            }
            MonitorScope::Output(key) => match self
                .monitors
                .iter()
                .find(|monitor| monitor.key == key)
            {
                Some(monitor) => (vec![Some(monitor.output.clone())], None),
                None => (
                    vec![None],
                    Some(format!(
                        "Configured output {key} is not connected; using the active output"
                    )),
                ),
            },
        }
    }

    fn recreate_anchored(&mut self, docks: bool, panels: bool) -> Task<cosmic::Action<Message>> {
        let mut close_tasks: Vec<Task<cosmic::Action<Message>>> = Vec::new();
        let mut open_tasks: Vec<Task<cosmic::Action<Message>>> = Vec::new();

        if docks && !self.layer_docks.is_empty() {
            for surface in std::mem::take(&mut self.layer_docks) {
                close_tasks.push(Task::done(cosmic::Action::Surface(
                    cosmic::surface::action::destroy_layer_shell(surface.id),
                )));
            }
            open_tasks.push(self.open_dock_surfaces());
        }
        if panels && !self.panels.is_empty() {
            for surface in std::mem::take(&mut self.panels) {
                close_tasks.push(Task::done(cosmic::Action::Surface(
                    cosmic::surface::action::destroy_layer_shell(surface.id),
                )));
            }
            open_tasks.push(self.open_panel_surfaces());
        }

        if close_tasks.is_empty() {
            Task::none()
        } else {
            Task::batch(close_tasks).chain(Task::batch(open_tasks))
        }
    }

    fn open_dock_surfaces(&mut self) -> Task<cosmic::Action<Message>> {
        if !self.layer_docks.is_empty() {
            return Task::none();
        }
        let (outputs, note) = self.resolve_monitor_outputs(&self.config.dock_monitor);
        if let Some(note) = note {
            self.config_status = Some(note);
        }

        let edge = self.config.dock_edge.clone();
        let mut tasks = Vec::new();
        for output in outputs {
            let id = Id::unique();
            self.layer_docks.push(ManagedSurface {
                id,
                hidden: false,
                size: None,
            });
            let edge = edge.clone();
            let action = cosmic::surface::action::app_layer_shell(
                |_| cosmic::surface::action::LiveSettings::default(),
                move |_| {
                    use cosmic::cctk::sctk::shell::wlr_layer::{
                        Anchor, KeyboardInteractivity, Layer,
                    };
                    use cosmic::iced::runtime::platform_specific::wayland::layer_surface::{
                        IcedMargin, IcedOutput, SctkLayerSurfaceSettings,
                    };

                    let (anchor, margin) = match edge.as_str() {
                        "top" => (
                            Anchor::TOP,
                            IcedMargin { top: 16, ..Default::default() },
                        ),
                        "left" => (
                            Anchor::LEFT,
                            IcedMargin { left: 16, ..Default::default() },
                        ),
                        "right" => (
                            Anchor::RIGHT,
                            IcedMargin { right: 16, ..Default::default() },
                        ),
                        _ => (
                            Anchor::BOTTOM,
                            IcedMargin { bottom: 16, ..Default::default() },
                        ),
                    };

                    SctkLayerSurfaceSettings {
                        id,
                        layer: Layer::Top,
                        keyboard_interactivity: KeyboardInteractivity::OnDemand,
                        anchor,
                        output: output
                            .as_ref()
                            .map(|output| IcedOutput::Output(output.clone()))
                            .unwrap_or(IcedOutput::Active),
                        namespace: "my-cosmic-panel-dock".to_string(),
                        margin,
                        size: None,
                        exclusive_zone: 0,
                        ..Default::default()
                    }
                },
                Some(Box::new(|app: &AppModel| {
                    components::dock_layer_surface(&app.view_data()).map(cosmic::Action::App)
                })),
            );
            tasks.push(Task::done(cosmic::Action::Surface(action)));
        }
        Task::batch(tasks)
    }

    fn open_panel_surfaces(&mut self) -> Task<cosmic::Action<Message>> {
        if !self.panels.is_empty() {
            return Task::none();
        }
        let (outputs, note) = self.resolve_monitor_outputs(&self.config.panel_monitor);
        if let Some(note) = note {
            self.config_status = Some(note);
        }

        let edge = self.config.panel_edge.clone();
        let reserve_space = !self.config.panel_auto_hide;
        let mut tasks = Vec::new();
        for output in outputs {
            let id = Id::unique();
            self.panels.push(ManagedSurface {
                id,
                hidden: false,
                size: None,
            });
            let edge = edge.clone();
            let action = cosmic::surface::action::app_layer_shell(
                |_| cosmic::surface::action::LiveSettings::default(),
                move |_| {
                    use cosmic::cctk::sctk::shell::wlr_layer::{
                        Anchor, KeyboardInteractivity, Layer,
                    };
                    use cosmic::iced::runtime::platform_specific::wayland::layer_surface::{
                        IcedMargin, IcedOutput, SctkLayerSurfaceSettings,
                    };

                    let anchor = match edge.as_str() {
                        "bottom" => Anchor::BOTTOM | Anchor::LEFT | Anchor::RIGHT,
                        "left" => Anchor::LEFT | Anchor::TOP | Anchor::BOTTOM,
                        "right" => Anchor::RIGHT | Anchor::TOP | Anchor::BOTTOM,
                        _ => Anchor::TOP | Anchor::LEFT | Anchor::RIGHT,
                    };

                    SctkLayerSurfaceSettings {
                        id,
                        layer: Layer::Top,
                        keyboard_interactivity: KeyboardInteractivity::OnDemand,
                        anchor,
                        output: output
                            .as_ref()
                            .map(|output| IcedOutput::Output(output.clone()))
                            .unwrap_or(IcedOutput::Active),
                        namespace: "my-cosmic-panel-panel".to_string(),
                        margin: IcedMargin::default(),
                        size: Some(panel_surface_size(&edge)),
                        exclusive_zone: panel_exclusive_zone(reserve_space),
                        ..Default::default()
                    }
                },
                Some(Box::new(|app: &AppModel| {
                    components::panel_layer_surface(&app.view_data()).map(cosmic::Action::App)
                })),
            );
            tasks.push(Task::done(cosmic::Action::Surface(action)));
        }
        Task::batch(tasks)
    }

    fn close_docks(&mut self) -> Task<cosmic::Action<Message>> {
        let tasks = std::mem::take(&mut self.layer_docks)
            .into_iter()
            .map(|surface| {
                Task::done(cosmic::Action::Surface(
                    cosmic::surface::action::destroy_layer_shell(surface.id),
                ))
            })
            .collect::<Vec<_>>();
        Task::batch(tasks)
    }

    fn recreate_floating_dock(&mut self) -> Task<cosmic::Action<Message>> {
        let Some(existing_id) = self.dock_window else {
            return Task::none();
        };

        let close_task = window::close(existing_id);
        let (id, open_task) = window::open(window::Settings {
            size: dock_window_size(&self.config, &self.installed_applications),
            resizable: false,
            decorations: false,
            ..Default::default()
        });
        self.dock_window = Some(id);

        close_task.chain(open_task.map(|id| cosmic::Action::App(Message::DockOpened(id))))
    }

    fn close_panels(&mut self) -> Task<cosmic::Action<Message>> {
        let tasks = std::mem::take(&mut self.panels)
            .into_iter()
            .map(|surface| {
                Task::done(cosmic::Action::Surface(
                    cosmic::surface::action::destroy_layer_shell(surface.id),
                ))
            })
            .collect::<Vec<_>>();
        Task::batch(tasks)
    }

    fn reveal_surface(&mut self, id: Id) -> Option<Task<cosmic::Action<Message>>> {
        if let Some(surface) = self
            .layer_docks
            .iter_mut()
            .find(|surface| surface.id == id)
        {
            if self.config.auto_hide && surface.hidden {
                surface.hidden = false;
                let (top, right, bottom, left) =
                    dock_margin(&self.config.dock_edge, false, surface.size);
                return Some(
                    cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(
                        id, top, right, bottom, left,
                    )
                    .map(cosmic::Action::App),
                );
            }
        }
        if let Some(surface) = self.panels.iter_mut().find(|surface| surface.id == id) {
            if self.config.panel_auto_hide && surface.hidden {
                surface.hidden = false;
                let (top, right, bottom, left) =
                    panel_margin(&self.config.panel_edge, false, surface.size);
                return Some(
                    cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(
                        id, top, right, bottom, left,
                    )
                    .map(cosmic::Action::App),
                );
            }
        }
        None
    }
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = bool;
    type Message = Message;
    const APP_ID: &'static str = "com.mycopixel.MyCosmicPanel";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }
    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, standalone: bool) -> (Self, Task<cosmic::Action<Message>>) {
        let (config_handler, config) =
            match cosmic_config::Config::new(Self::APP_ID, Config::VERSION) {
                Ok(context) => {
                    let config = match Config::get_entry(&context) {
                        Ok(config) => config,
                        Err((errors, config)) => {
                            eprintln!(
                                "My Cosmic Panel: errors loading configuration: {errors:?}"
                            );
                            config
                        }
                    };
                    (Some(context), config)
                }
                Err(error) => {
                    eprintln!("My Cosmic Panel: could not initialize configuration: {error}");
                    (None, Config::default())
                }
            };

        let (autostart_enabled, autostart_note) = match crate::autostart::is_enabled() {
            Ok(enabled) => (enabled, None),
            Err(error) => (false, Some(format!("Autostart status unavailable: {error}"))),
        };

        let installed_applications = crate::apps::discover_installed_applications();
        eprintln!(
            "My Cosmic Panel: discovered {} installed applications",
            installed_applications.len()
        );

        let mut model = Self {
            core,
            config,
            config_handler,
            config_status: autostart_note,
            clock_text: current_local_time(),
            installed_applications,
            system_status: SystemStatus::read(),
            standalone,
            autostart_enabled,
            ..Default::default()
        };

        // A standalone process owns the lifetime of its desktop surfaces.
        // Restore the user's selected layout as soon as its Wayland runtime starts.
        let mut startup_tasks = Vec::new();
        if standalone {
            match Mode::from_id(&model.config.mode) {
                Mode::Hybrid => {
                    startup_tasks.push(model.open_panel_surfaces());
                    startup_tasks.push(model.open_dock_surfaces());
                }
                Mode::Panel => startup_tasks.push(model.open_panel_surfaces()),
                Mode::Dock => startup_tasks.push(model.open_dock_surfaces()),
            }
        }

        (model, Task::batch(startup_tasks))
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        if self.standalone && self.exiting {
            return None;
        }
        if self.standalone && self.core.main_window_id() == Some(id) {
            // Route the main-window close through coordinated cleanup. If a
            // settings or floating-dock window is still open, simply closing
            // the main window would otherwise keep the owning process alive.
            Some(Message::ExitStandalone)
        } else if self.settings_window == Some(id) || self.dock_window == Some(id) {
            // Let update close each secondary window exactly once. Its Closed
            // event clears the matching ID from the model.
            Some(Message::DockCloseRequested(id))
        } else {
            Some(Message::PopupClosed(id))
        }
    }

    fn subscription(&self) -> cosmic::iced::Subscription<Self::Message> {
        cosmic::iced::Subscription::batch([
            cosmic::iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick),
            event::listen_with(map_window_event),
            event::listen_with(map_surface_pointer_event),
            event::listen_with(map_keyboard_event),
            event::listen_with(map_wayland_output_event),
            wayland::subscription().map(Message::WaylandUpdate),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        if self.standalone {
            let status = format!(
                "Standalone runtime · {} · {}",
                Mode::from_id(&self.config.mode).label(),
                Style::from_id(&self.config.style).label()
            );
            return widget::column(vec![])
                .push(widget::text("MY COSMIC PANEL").size(20))
                .push(widget::text(status).size(12))
                .push(widget::text("Your configured panel and dock surfaces are managed by this process.").size(11))
                .push(
                    widget::button::suggested("Open settings")
                        .on_press(Message::OpenSettings),
                )
                .push(widget::divider::horizontal::default())
                .push(panel_preview(&self.view_data()))
                .spacing(12)
                .padding(20)
                .into();
        }

        self.core
            .applet
            .icon_button("view-grid-symbolic")
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, id: Id) -> Element<'_, Message> {
        if !self.standalone {
            let content = widget::container(
                widget::column(vec![])
                    .push(widget::text("OPTIONAL COSMIC APPLET").size(12))
                    .push(widget::text(
                        "The full panel and dock run as a separate desktop application.",
                    ))
                    .push(
                        widget::button::suggested("Launch My Cosmic Panel")
                            .on_press(Message::LaunchStandalone),
                    )
                    .spacing(10),
            )
            .padding(14);
            return self.core.applet.popup_container(content).into();
        }
        if self.dock_window == Some(id) {
            return components::dock_window(&self.view_data());
        }
        let style = Style::from_id(&self.config.style);
        let mode = Mode::from_id(&self.config.mode);
        let edge = Edge::from_id(&self.config.panel_edge);
        let dock_edge = Edge::from_id(&self.config.dock_edge);
        let dock_monitor = MonitorScope::from_id(&self.config.dock_monitor);
        let panel_monitor = MonitorScope::from_id(&self.config.panel_monitor);
        let monitor_choices = || {
            let mut choices = vec![MonitorScope::Active, MonitorScope::All];
            for monitor in &self.monitors {
                choices.push(MonitorScope::Output(monitor.key.clone()));
            }
            choices
        };

        let mut styles = widget::row(vec![]).spacing(4);
        for value in Style::ALL {
            styles = styles.push(if style == value {
                widget::button::suggested(format!("✓ {}", value.label()))
                    .on_press(Message::SelectStyle(value))
            } else {
                widget::button::text(value.label()).on_press(Message::SelectStyle(value))
            });
        }

        let mut modes = widget::row(vec![]).spacing(4);
        for value in Mode::ALL {
            modes = modes.push(if mode == value {
                widget::button::suggested(format!("✓ {}", value.label()))
                    .on_press(Message::SelectMode(value))
            } else {
                widget::button::text(value.label()).on_press(Message::SelectMode(value))
            });
        }

        let mut edges = widget::row(vec![]).spacing(4);
        for value in Edge::ALL {
            edges = edges.push(if edge == value {
                widget::button::suggested(format!("✓ {}", value.label()))
                    .on_press(Message::SelectPanelEdge(value))
            } else {
                widget::button::text(value.label()).on_press(Message::SelectPanelEdge(value))
            });
        }

        let mut dock_edges = widget::row(vec![]).spacing(4);
        for value in Edge::ALL {
            dock_edges = dock_edges.push(if dock_edge == value {
                widget::button::suggested(format!("✓ {}", value.label()))
                    .on_press(Message::SelectDockEdge(value))
            } else {
                widget::button::text(value.label()).on_press(Message::SelectDockEdge(value))
            });
        }

        let monitor_label = |scope: &MonitorScope| match scope {
            MonitorScope::Output(key) => self
                .monitors
                .iter()
                .find(|monitor| &monitor.key == key)
                .map(|monitor| monitor.label.clone())
                .unwrap_or_else(|| key.clone()),
            _ => scope.label(),
        };

        let mut dock_monitors = widget::row(vec![]).spacing(4);
        for value in monitor_choices() {
            let selected = dock_monitor == value;
            let label = monitor_label(&value);
            let label = if selected { format!("✓ {label}") } else { label };
            let button = if selected {
                widget::button::suggested(label)
            } else {
                widget::button::text(label)
            };
            dock_monitors = dock_monitors.push(
                button.on_press(Message::SelectDockMonitor(value.clone())),
            );
        }

        let mut panel_monitors = widget::row(vec![]).spacing(4);
        for value in monitor_choices() {
            let selected = panel_monitor == value;
            let label = monitor_label(&value);
            let label = if selected { format!("✓ {label}") } else { label };
            let button = if selected {
                widget::button::suggested(label)
            } else {
                widget::button::text(label)
            };
            panel_monitors = panel_monitors.push(
                button.on_press(Message::SelectPanelMonitor(value.clone())),
            );
        }

        let panel_surface_button: Element<'_, Message> = if self.panels.is_empty() {
            widget::button::suggested("Open anchored panel (Wayland)")
                .on_press(Message::OpenPanel)
                .into()
        } else {
            widget::button::text(format!(
                "Close anchored panel ({} surface(s))",
                self.panels.len()
            ))
            .on_press(Message::ClosePanel)
            .into()
        };
        let dock_surface_button: Element<'_, Message> = if self.layer_docks.is_empty() {
            widget::button::suggested("Open anchored dock (Wayland)")
                .on_press(Message::OpenLayerDock)
                .into()
        } else {
            widget::button::text(format!(
                "Close anchored dock ({} surface(s))",
                self.layer_docks.len()
            ))
            .on_press(Message::CloseLayerDock)
            .into()
        };
        let floating_dock_button: Element<'_, Message> = if self.dock_window.is_some() {
            widget::button::text("Close independent floating dock")
                .on_press(Message::CloseDock)
                .into()
        } else {
            widget::button::text("Open independent floating dock")
                .on_press(Message::OpenDock)
                .into()
        };
        let surface_status = format!(
            "Real surfaces: panel {} · dock {} · floating {}",
            if self.panels.is_empty() { "off" } else { "on" },
            if self.layer_docks.is_empty() { "off" } else { "on" },
            if self.dock_window.is_some() { "on" } else { "off" },
        );

        let mut content = widget::column(vec![])
            .push(widget::text("MY COSMIC PANEL").size(17))
            .push_maybe(
                self.standalone.then_some(
                    widget::button::text("Close settings").on_press(Message::CloseSettings),
                ),
            )
            .push(
                widget::text(format!("{} layout · {} appearance", mode.label(), style.label()))
                    .size(11),
            )
            .push(widget::divider::horizontal::default())
            .push(widget::text("REAL SURFACES (WAYLAND)").size(12))
            .push(panel_surface_button)
            .push(dock_surface_button)
            .push(floating_dock_button)
            .push(widget::text(surface_status).size(10))
            .push(widget::text("Tip: choosing a layout mode also opens its real surface(s).").size(10))
            .push_maybe(self.config_status.as_ref().map(|status| widget::text(status).size(10)))
            .push(widget::divider::horizontal::default())
            .push(widget::text("VISUAL STYLE").size(12))
            .push(styles)
            .push(widget::text(format!("Selected: {}", style.label())).size(11))
            .push(widget::divider::horizontal::default())
            .push(widget::text("LAYOUT MODE").size(12))
            .push(modes)
            .push(widget::text(format!("Selected: {}", mode.label())).size(11))
            .push(widget::divider::horizontal::default())
            .push(widget::text("PANEL EDGE / POSITION").size(12))
            .push(edges)
            .push(widget::text(format!("Selected edge: {}", edge.label())).size(11))
            .push(widget::text("DOCK POSITION").size(12))
            .push(dock_edges)
            .push(widget::text("DOCK MONITOR").size(12))
            .push(dock_monitors)
            .push(widget::text("PANEL MONITOR").size(12))
            .push(panel_monitors)
            .push(widget::divider::horizontal::default())
            .push(widget::text("STARTUP").size(12))
            .push(widget::settings::item(
                "Start My Cosmic Panel when I log in",
                widget::toggler(self.autostart_enabled).on_toggle(Message::ToggleAutostart),
            ))
            .push(widget::divider::horizontal::default())
            .push(widget::text("PANEL AND DOCK").size(12))
            .push(widget::settings::item(
                "Clock",
                widget::toggler(self.config.show_clock).on_toggle(Message::ToggleClock),
            ))
            .push(widget::settings::item(
                "Workspace switcher",
                widget::toggler(self.config.show_workspaces)
                    .on_toggle(Message::ToggleWorkspaces),
            ))
            .push(widget::settings::item(
                "Compact icons",
                widget::toggler(self.config.compact_icons)
                    .on_toggle(Message::ToggleCompactIcons),
            ))
            .push(widget::settings::item(
                "Dock auto-hide",
                widget::toggler(self.config.auto_hide).on_toggle(Message::ToggleAutoHide),
            ))
            .push(widget::settings::item(
                "Panel auto-hide",
                widget::toggler(self.config.panel_auto_hide)
                    .on_toggle(Message::TogglePanelAutoHide),
            ))
            .push(widget::settings::item(
                "Running-app indicators",
                widget::toggler(self.config.show_running_indicators)
                    .on_toggle(Message::ToggleRunningIndicators),
            ))
            .push(widget::divider::horizontal::default())
            .push(
                widget::row(vec![])
                    .push(widget::text("PIN APPLICATIONS").size(12))
                    .push(widget::button::text("Refresh").on_press(Message::RefreshApplications))
                    .spacing(8),
            );

        let search_query = self.application_search.to_lowercase();
        let mut application_rows = widget::column(vec![]).spacing(2);
        let mut matching_count = 0;
        for application in self.installed_applications.iter().filter(|application| {
            search_query.is_empty()
                || application.name.to_lowercase().contains(&search_query)
                || application
                    .desktop_file
                    .file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.to_lowercase().contains(&search_query))
        }) {
            let path = application.desktop_file.to_string_lossy().into_owned();
            let pinned = self.config.favorites.contains(&path);
            let running = self
                .windows
                .iter()
                .any(|window| application.matches_app_id(&window.app_id));
            let launch_label = if running {
                format!("{} · running", application.name)
            } else {
                application.name.clone()
            };
            let launch = widget::button::text(launch_label)
                .on_press(Message::LaunchApplication(application.desktop_file.clone()));
            let favorite_label = if pinned { "★ Pinned" } else { "＋ Pin" };
            let favorite =
                widget::button::text(favorite_label).on_press(Message::ToggleFavorite(path));
            application_rows = application_rows.push(
                widget::row(vec![])
                    .push(widget::icon::icon(application.icon.clone()).size(20))
                    .push(launch)
                    .push(favorite)
                    .spacing(6),
            );
            matching_count += 1;
        }
        if matching_count == 0 {
            application_rows = application_rows.push(widget::text("No matching applications").size(11));
        }
        let unavailable_favorites = self
            .config
            .favorites
            .iter()
            .filter(|favorite| {
                !self.installed_applications.iter().any(|application| {
                    application.desktop_file.to_string_lossy() == favorite.as_str()
                })
            })
            .count();
        let mut pinned_rows = widget::column(vec![]).spacing(2);
        for (index, favorite) in self.config.favorites.iter().enumerate() {
            let application = self.installed_applications.iter().find(|application| {
                application.desktop_file.to_string_lossy() == favorite.as_str()
            });
            let name = application
                .map(|application| application.name.clone())
                .unwrap_or_else(|| {
                    std::path::Path::new(favorite)
                        .file_stem()
                        .and_then(|value| value.to_str())
                        .unwrap_or("Unknown application")
                        .to_string()
                });
            let up_button = if index == 0 {
                widget::button::text("↑").padding([2, 6])
            } else {
                widget::button::text("↑")
                    .on_press(Message::MoveFavoriteUp(favorite.clone()))
                    .padding([2, 6])
            };
            let down_button = if index + 1 == self.config.favorites.len() {
                widget::button::text("↓").padding([2, 6])
            } else {
                widget::button::text("↓")
                    .on_press(Message::MoveFavoriteDown(favorite.clone()))
                    .padding([2, 6])
            };
            let mut row = widget::row(vec![]);
            if let Some(application) = application {
                row = row.push(widget::icon::icon(application.icon.clone()).size(20));
            }
            let favorite_label = format!("{}. {}", index + 1, name);
            row = row
                .push(if let Some(application) = application {
                    widget::button::text(favorite_label)
                        .on_press(Message::LaunchApplication(application.desktop_file.clone()))
                } else {
                    widget::button::text(favorite_label)
                })
                .push(
                    widget::button::text("Unpin")
                        .on_press(Message::ToggleFavorite(favorite.clone())),
                )
                .push(up_button)
                .push(down_button)
                .push(
                    widget::button::text("Top")
                        .on_press(Message::MoveFavoriteToTop(favorite.clone()))
                        .padding([2, 5]),
                )
                .push(
                    widget::button::text("Bottom")
                        .on_press(Message::MoveFavoriteToBottom(favorite.clone()))
                        .padding([2, 5]),
                );
            if index == 0 {
                row = row.push(widget::text("First").size(9));
            }
            pinned_rows = pinned_rows.push(row.spacing(4));
        }
        if self.config.favorites.is_empty() {
            pinned_rows = pinned_rows.push(widget::text("No pinned applications yet").size(10));
        }

        content = content
            .push(widget::text("PINNED ORDER").size(11))
            .push(pinned_rows)
            .push(if unavailable_favorites > 0 {
                widget::button::text(format!("Remove {unavailable_favorites} unavailable favorite(s)"))
                    .on_press(Message::RemoveUnavailableFavorites)
            } else {
                widget::button::text("All pinned applications are available")
            })
            .push(
                widget::text(format!(
                    "{} applications · {} pinned",
                    self.installed_applications.len(),
                    self.config.favorites.len()
                ))
                .size(10),
            )
            .push(
                widget::row(vec![])
                    .push(
                        widget::text_input("Search installed applications", &self.application_search)
                            .on_input(Message::SearchApplications),
                    )
                    .push(if self.application_search.is_empty() {
                        widget::button::text("Clear")
                    } else {
                        widget::button::text("Clear")
                            .on_press(Message::SearchApplications(String::new()))
                    })
                    .spacing(6),
            )
            .push(
                widget::text(format!(
                    "Showing {} of {} installed applications",
                    matching_count,
                    self.installed_applications.len()
                ))
                .size(10),
            )
            .push(widget::scrollable(application_rows).height(Length::Fixed(160.0)))
            .push(widget::divider::horizontal::default())
            .push(widget::text(format!("RUNNING WINDOWS ({})", self.windows.len())).size(12));

        if self.windows.is_empty() {
            content = content.push(
                widget::text(if !self.wayland_connected {
                    "Window tracking is not connected".to_string()
                } else if !self.window_tracking {
                    "This compositor does not expose the required window-tracking protocol"
                        .to_string()
                } else {
                    "No running windows reported by the compositor".to_string()
                })
                .size(10),
            );
        } else {
            let mut window_rows = widget::column(vec![]).spacing(2);
            for window_info in &self.windows {
                let title = if window_info.title.trim().is_empty() {
                    if window_info.app_id.trim().is_empty() {
                        "Untitled window".to_string()
                    } else {
                        window_info.app_id.clone()
                    }
                } else {
                    window_info.title.clone()
                };
                let marker = match (window_info.active, window_info.minimized) {
                    (true, _) => "●",
                    (false, true) => "▁",
                    (false, false) => "○",
                };
                let mut row = widget::row(vec![])
                    .push(widget::text(marker).size(11));
                row = if self.window_activate {
                    row.push(
                        widget::button::text(title)
                            .on_press(Message::ActivateWindow(window_info.id)),
                    )
                } else {
                    row.push(widget::text(title).size(11))
                };
                if self.window_close {
                    row = row.push(
                        widget::button::text("Close")
                            .on_press(Message::CloseWindow(window_info.id)),
                    );
                }
                window_rows = window_rows.push(row.spacing(4));
            }
            content = content.push(widget::scrollable(window_rows).height(Length::Fixed(110.0)));
        }
        if self.wayland_connected && (!self.window_activate || !self.window_close) {
            content = content.push(
                widget::text("Some window controls are unavailable because the compositor does not advertise them.")
                    .size(10),
            );
        }

        let tracking_line = if self.wayland_connected {
            let output_labels = self
                .monitors
                .iter()
                .map(|monitor| monitor.label.clone())
                .collect::<Vec<_>>();
            format!(
                "Compositor integration: connected · windows {} · workspace control {} · {} output(s){}",
                if self.window_tracking {
                    format!("tracked ({})", self.windows.len())
                } else {
                    "unavailable".to_string()
                },
                if self.workspace_control {
                    format!("available ({})", self.workspaces.len())
                } else {
                    "unavailable".to_string()
                },
                self.monitors.len(),
                if output_labels.is_empty() {
                    String::new()
                } else {
                    format!(" ({})", output_labels.join(", "))
                }
            )
        } else {
            self.wayland_note
                .clone()
                .unwrap_or_else(|| "Window tracking: starting…".to_string())
        };
        content = content
            .push(widget::text(tracking_line).size(10))
            .push(widget::divider::horizontal::default())
            .push(panel_preview(&self.view_data()));

        content = content
            .push(
                widget::text(format!(
                    "Detected {} installed applications. Shortcuts: Esc closes this popup, F1 toggles it, Ctrl+R refreshes apps, Ctrl+1-9 switches workspaces.",
                    self.installed_applications.len()
                ))
                .size(10),
            )
            .spacing(10);
        let content = widget::scrollable(content).height(Length::Fixed(720.0));
        if self.standalone {
            content.into()
        } else {
            self.core.applet.popup_container(content).into()
        }
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        let should_save = matches!(
            &message,
            Message::SelectDockEdge(_)
                | Message::SelectStyle(_)
                | Message::SelectMode(_)
                | Message::SelectPanelEdge(_)
                | Message::SelectDockMonitor(_)
                | Message::SelectPanelMonitor(_)
                | Message::ToggleClock(_)
                | Message::ToggleWorkspaces(_)
                | Message::ToggleCompactIcons(_)
                | Message::ToggleAutoHide(_)
                | Message::TogglePanelAutoHide(_)
                | Message::ToggleRunningIndicators(_)
                | Message::ToggleFavorite(_)
                | Message::MoveFavoriteUp(_)
                | Message::MoveFavoriteDown(_)
                | Message::MoveFavoriteToTop(_)
                | Message::MoveFavoriteToBottom(_)
                | Message::RemoveUnavailableFavorites
        );

        let resize_floating_dock = matches!(
            &message,
            Message::SelectDockEdge(_)
                | Message::SelectStyle(_)
                | Message::ToggleClock(_)
                | Message::ToggleWorkspaces(_)
                | Message::ToggleCompactIcons(_)
                | Message::ToggleRunningIndicators(_)
                | Message::ToggleFavorite(_)
                | Message::MoveFavoriteUp(_)
                | Message::MoveFavoriteDown(_)
                | Message::MoveFavoriteToTop(_)
                | Message::MoveFavoriteToBottom(_)
                | Message::RemoveUnavailableFavorites
        );

        let mut follow_up_task = Task::none();

        match message {
            Message::LaunchStandalone => {
                let launch = std::env::current_exe().and_then(|executable| {
                    std::process::Command::new(executable)
                        .arg("--standalone")
                        .spawn()
                        .map(|_| ())
                });
                match launch {
                    Ok(()) => {
                        if let Some(id) = self.popup.take() {
                            return cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup(id);
                        }
                    }
                    Err(error) => {
                        self.config_status = Some(format!("Could not launch the desktop runtime: {error}"));
                    }
                }
            }
            Message::OpenSettings => {
                if self.settings_window.is_none() {
                    let (id, open_task) = window::open(window::Settings {
                        size: cosmic::iced::Size::new(840.0, 760.0),
                        resizable: true,
                        ..Default::default()
                    });
                    self.settings_window = Some(id);
                    return open_task.map(|id| cosmic::Action::App(Message::SettingsOpened(id)));
                }
            }
            Message::SettingsOpened(id) => {
                self.settings_window = Some(id);
            }
            Message::CloseSettings => {
                if let Some(id) = self.settings_window {
                    return window::close(id);
                }
            }
            Message::ExitStandalone => {
                if !self.standalone || self.exiting {
                    return Task::none();
                }
                self.exiting = true;

                let mut surface_tasks = Vec::new();
                if let Some(popup) = self.popup.take() {
                    surface_tasks.push(
                        cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup(popup),
                    );
                }
                for surface in std::mem::take(&mut self.layer_docks) {
                    surface_tasks.push(Task::done(cosmic::Action::Surface(
                        cosmic::surface::action::destroy_layer_shell(surface.id),
                    )));
                }
                for surface in std::mem::take(&mut self.panels) {
                    surface_tasks.push(Task::done(cosmic::Action::Surface(
                        cosmic::surface::action::destroy_layer_shell(surface.id),
                    )));
                }

                let mut window_tasks = Vec::new();
                if let Some(id) = self.settings_window.take() {
                    window_tasks.push(window::close(id));
                }
                if let Some(id) = self.dock_window.take() {
                    window_tasks.push(window::close(id));
                }
                let main_task = self
                    .core
                    .main_window_id()
                    .map(window::close)
                    .unwrap_or_else(Task::none);

                return Task::batch(surface_tasks)
                    .chain(Task::batch(window_tasks))
                    .chain(main_task);
            }
            Message::ToggleAutostart(enabled) => {
                let result = if enabled {
                    crate::autostart::enable().map(|_| ())
                } else {
                    crate::autostart::disable()
                };
                match result {
                    Ok(()) => {
                        self.autostart_enabled = enabled;
                        self.config_status = Some(if enabled {
                            "Autostart enabled for this user".to_string()
                        } else {
                            "Autostart disabled for this user".to_string()
                        });
                    }
                    Err(error) => {
                        self.config_status = Some(format!("Could not update autostart: {error}"));
                    }
                }
            }
            Message::TogglePopup => {
                if self.standalone {
                    // Dock launchers in desktop mode open the real settings
                    // window. Applet popup APIs are only valid for applet mode.
                    if let Some(id) = self.settings_window {
                        return window::close(id);
                    }
                    let (id, open_task) = window::open(window::Settings {
                        size: cosmic::iced::Size::new(840.0, 760.0),
                        resizable: true,
                        ..Default::default()
                    });
                    self.settings_window = Some(id);
                    return open_task.map(|id| cosmic::Action::App(Message::SettingsOpened(id)));
                }

                return if let Some(id) = self.popup.take() {
                    cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup(id)
                } else {
                    let id = Id::unique();
                    self.popup = Some(id);
                    let mut settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(),
                        id,
                        None,
                        None,
                        None,
                    );
                    settings.positioner.size_limits = Limits::NONE
                        .min_width(360.0)
                        .max_width(520.0)
                        .min_height(240.0)
                        .max_height(720.0);
                    cosmic::iced::platform_specific::shell::wayland::commands::popup::get_popup(
                        settings,
                    )
                };
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) {
                    self.popup = None;
                }
            }
            Message::DismissPopup => {
                if let Some(id) = self.popup.take() {
                    return cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup(id);
                }
            }
            Message::SelectStyle(value) => self.config.style = value.id().into(),
            Message::SelectMode(value) => {
                self.config.mode = value.id().into();
                self.config_status = None;
                let want_dock = !matches!(value, Mode::Panel);
                let want_panel = !matches!(value, Mode::Dock);
                let mut tasks = Vec::new();
                if want_dock {
                    if self.layer_docks.is_empty() {
                        tasks.push(self.open_dock_surfaces());
                    }
                } else if !self.layer_docks.is_empty() {
                    tasks.push(self.close_docks());
                }
                if want_panel {
                    if self.panels.is_empty() {
                        tasks.push(self.open_panel_surfaces());
                    }
                } else if !self.panels.is_empty() {
                    tasks.push(self.close_panels());
                }
                if !tasks.is_empty() {
                    follow_up_task = Task::batch(tasks);
                }
                if self.config_status.is_none() {
                    self.config_status = Some(format!(
                        "Mode set to {}; real surface visibility updated",
                        value.label()
                    ));
                }
            }
            Message::SelectDockEdge(value) => {
                self.config.dock_edge = value.id().into();
                follow_up_task = self.recreate_anchored(true, false);
                self.config_status = Some(if self.layer_docks.is_empty() {
                    "Dock position saved; open the anchored dock to use it".to_string()
                } else {
                    format!("Dock moved to the {} edge", value.label().to_lowercase())
                });
            }
            Message::SelectPanelEdge(value) => {
                self.config.panel_edge = value.id().into();
                follow_up_task = self.recreate_anchored(false, true);
                if self.panels.is_empty() {
                    self.config_status =
                        Some("Panel edge saved; open the anchored panel to use it".to_string());
                } else {
                    self.config_status = Some("Panel edge applied to anchored panels".to_string());
                }
            }
            Message::SelectDockMonitor(value) => {
                self.config.dock_monitor = value.id().into();
                follow_up_task = self.recreate_anchored(true, false);
                if self.layer_docks.is_empty() {
                    self.config_status =
                        Some("Dock monitor saved; open the anchored dock to use it".to_string());
                } else {
                    self.config_status = Some("Dock monitor applied to anchored docks".to_string());
                }
            }
            Message::SelectPanelMonitor(value) => {
                self.config.panel_monitor = value.id().into();
                follow_up_task = self.recreate_anchored(false, true);
                if self.panels.is_empty() {
                    self.config_status =
                        Some("Panel monitor saved; open the anchored panel to use it".to_string());
                } else {
                    self.config_status =
                        Some("Panel monitor applied to anchored panels".to_string());
                }
            }
            Message::ToggleClock(value) => self.config.show_clock = value,
            Message::ToggleWorkspaces(value) => self.config.show_workspaces = value,
            Message::ToggleCompactIcons(value) => self.config.compact_icons = value,
            Message::ToggleRunningIndicators(value) => self.config.show_running_indicators = value,
            Message::ToggleAutoHide(value) => {
                self.config.auto_hide = value;
                let mut tasks = Vec::new();
                for surface in &mut self.layer_docks {
                    surface.hidden = false;
                    let (top, right, bottom, left) =
                        dock_margin(&self.config.dock_edge, false, surface.size);
                    tasks.push(
                        cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(
                            surface.id, top, right, bottom, left,
                        )
                        .map(cosmic::Action::App),
                    );
                }
                if !tasks.is_empty() {
                    follow_up_task = Task::batch(tasks);
                }
            }
            Message::TogglePanelAutoHide(value) => {
                self.config.panel_auto_hide = value;
                let edge = self.config.panel_edge.clone();
                let mut tasks = Vec::new();
                for surface in &mut self.panels {
                    surface.hidden = false;
                    let (top, right, bottom, left) = panel_margin(&edge, false, surface.size);
                    tasks.push(
                        cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(
                            surface.id, top, right, bottom, left,
                        )
                        .map(cosmic::Action::App),
                    );
                    tasks.push(
                        cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_exclusive_zone(
                            surface.id,
                            if value { 0 } else { -1 },
                        )
                        .map(cosmic::Action::App),
                    );
                }
                if !tasks.is_empty() {
                    follow_up_task = Task::batch(tasks);
                }
            }
            Message::ToggleFavorite(path) => {
                if self.config.favorites.iter().any(|favorite| favorite == &path) {
                    self.config.favorites.retain(|favorite| favorite != &path);
                } else {
                    self.config.favorites.push(path);
                }
            }
            Message::MoveFavoriteUp(path) => {
                if let Some(index) =
                    self.config.favorites.iter().position(|favorite| favorite == &path)
                    && index > 0
                {
                    self.config.favorites.swap(index, index - 1);
                }
            }
            Message::MoveFavoriteDown(path) => {
                if let Some(index) =
                    self.config.favorites.iter().position(|favorite| favorite == &path)
                    && index + 1 < self.config.favorites.len()
                {
                    self.config.favorites.swap(index, index + 1);
                }
            }
            Message::MoveFavoriteToTop(path) => {
                if let Some(index) =
                    self.config.favorites.iter().position(|favorite| favorite == &path)
                {
                    let favorite = self.config.favorites.remove(index);
                    self.config.favorites.insert(0, favorite);
                }
            }
            Message::MoveFavoriteToBottom(path) => {
                if let Some(index) =
                    self.config.favorites.iter().position(|favorite| favorite == &path)
                {
                    let favorite = self.config.favorites.remove(index);
                    self.config.favorites.push(favorite);
                }
            }
            Message::SearchApplications(query) => self.application_search = query,
            Message::RefreshApplications => {
                self.installed_applications = crate::apps::discover_installed_applications();
                self.config_status = Some(format!(
                    "Application catalog refreshed: {} applications found",
                    self.installed_applications.len()
                ));
            }
            Message::RemoveUnavailableFavorites => {
                let before = self.config.favorites.len();
                self.config.favorites.retain(|favorite| {
                    self.installed_applications.iter().any(|application| {
                        application.desktop_file.to_string_lossy() == favorite.as_str()
                    })
                });
                let removed = before - self.config.favorites.len();
                self.config_status = Some(format!("Removed {removed} unavailable favorite(s)"));
            }
            Message::OpenLayerDock => {
                return self.open_dock_surfaces();
            }
            Message::CloseLayerDock => {
                return self.close_docks();
            }
            Message::OpenPanel => {
                return self.open_panel_surfaces();
            }
            Message::ClosePanel => {
                return self.close_panels();
            }
            Message::OpenDock => {
                if self.dock_window.is_none() {
                    let (id, open_task) = window::open(window::Settings {
                        size: dock_window_size(&self.config, &self.installed_applications),
                        resizable: false,
                        decorations: false,
                        ..Default::default()
                    });
                    self.dock_window = Some(id);
                    return open_task.map(|id| cosmic::Action::App(Message::DockOpened(id)));
                }
            }
            Message::DockOpened(_id) => {}
            Message::DockCloseRequested(id) => {
                if self.dock_window == Some(id) || self.settings_window == Some(id) {
                    return window::close(id);
                }
            }
            Message::DockClosed(id) => {
                if self.dock_window == Some(id) {
                    self.dock_window = None;
                }
                if self.settings_window == Some(id) {
                    self.settings_window = None;
                }
                self.layer_docks.retain(|surface| surface.id != id);
                self.panels.retain(|surface| surface.id != id);
            }
            Message::CloseDock => {
                if let Some(id) = self.dock_window {
                    return window::close(id);
                }
            }
            Message::SurfacePointerEntered(id) | Message::SurfaceTouched(id) => {
                if let Some(task) = self.reveal_surface(id) {
                    return task;
                }
            }
            Message::SurfaceResized(id, size) => {
                if let Some(surface) = self
                    .layer_docks
                    .iter_mut()
                    .chain(self.panels.iter_mut())
                    .find(|surface| surface.id == id)
                {
                    surface.size = Some(size);
                }
            }
            Message::SurfacePointerLeft(id) => {
                if let Some(surface) = self
                    .layer_docks
                    .iter_mut()
                    .find(|surface| surface.id == id)
                {
                    if self.config.auto_hide && !surface.hidden {
                        surface.hidden = true;
                        let (top, right, bottom, left) =
                            dock_margin(&self.config.dock_edge, true, surface.size);
                        return cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(
                            id, top, right, bottom, left,
                        )
                        .map(cosmic::Action::App);
                    }
                } else if let Some(surface) =
                    self.panels.iter_mut().find(|surface| surface.id == id)
                {
                    if self.config.panel_auto_hide && !surface.hidden {
                        surface.hidden = true;
                        let (top, right, bottom, left) =
                            panel_margin(&self.config.panel_edge, true, surface.size);
                        return cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(
                            id, top, right, bottom, left,
                        )
                        .map(cosmic::Action::App);
                    }
                }
            }
            Message::OutputCreated(output, info) => {
                let (key, changed) = self.upsert_monitor(output, info);
                if changed {
                    let dock_affected = Self::scope_uses_output(
                        &MonitorScope::from_id(&self.config.dock_monitor),
                        &key,
                    );
                    let panel_affected = Self::scope_uses_output(
                        &MonitorScope::from_id(&self.config.panel_monitor),
                        &key,
                    );
                    follow_up_task = self.recreate_anchored(
                        dock_affected && !self.layer_docks.is_empty(),
                        panel_affected && !self.panels.is_empty(),
                    );
                }
            }
            Message::OutputUpdated(output, info) => {
                let (key, changed) = self.upsert_monitor(output, Some(info));
                if changed {
                    let dock_affected = Self::scope_uses_output(
                        &MonitorScope::from_id(&self.config.dock_monitor),
                        &key,
                    );
                    let panel_affected = Self::scope_uses_output(
                        &MonitorScope::from_id(&self.config.panel_monitor),
                        &key,
                    );
                    follow_up_task = self.recreate_anchored(
                        dock_affected && !self.layer_docks.is_empty(),
                        panel_affected && !self.panels.is_empty(),
                    );
                }
            }
            Message::OutputRemoved(output) => {
                if let Some(key) = self.remove_monitor(&output) {
                    let dock_affected = Self::scope_uses_output(
                        &MonitorScope::from_id(&self.config.dock_monitor),
                        &key,
                    );
                    let panel_affected = Self::scope_uses_output(
                        &MonitorScope::from_id(&self.config.panel_monitor),
                        &key,
                    );
                    follow_up_task = self.recreate_anchored(
                        dock_affected && !self.layer_docks.is_empty(),
                        panel_affected && !self.panels.is_empty(),
                    );
                }
            }
            Message::ActivateWindow(id) => {
                self.send_wayland_request(WaylandRequest::ActivateWindow(id));
                self.config_status = Some("Window activation requested".to_string());
            }
            Message::CloseWindow(id) => {
                self.send_wayland_request(WaylandRequest::CloseWindow(id));
                self.config_status = Some("Window close requested".to_string());
            }
            Message::ActivateWorkspace(id) => {
                self.send_wayland_request(WaylandRequest::ActivateWorkspace(id));
                self.config_status = Some("Workspace activation requested".to_string());
            }
            Message::ActivateWorkspaceByIndex(index) => {
                let target = self
                    .workspaces
                    .get(index.saturating_sub(1))
                    .map(|workspace| (workspace.id, workspace.name.clone(), workspace.can_activate));
                match target {
                    Some((id, name, true)) => {
                        self.send_wayland_request(WaylandRequest::ActivateWorkspace(id));
                        self.config_status =
                            Some(format!("Workspace activation requested: {name}"));
                    }
                    Some((_, name, false)) => {
                        self.config_status =
                            Some(format!("Workspace {name} does not support activation"));
                    }
                    None => {
                        self.config_status =
                            Some("Requested workspace is not available".to_string());
                    }
                }
            }
            Message::WaylandUpdate(update) => match update {
                WaylandUpdate::Init(sender) => {
                    self.wayland_tx = Some(sender);
                    self.wayland_connected = true;
                    self.wayland_note = None;
                }
                WaylandUpdate::Unavailable(note) => {
                    self.wayland_connected = false;
                    self.wayland_tx = None;
                    self.wayland_note = Some(note);
                }
                WaylandUpdate::Snapshot(snapshot) => {
                    self.wayland_connected = true;
                    self.wayland_note = None;
                    self.windows = snapshot.windows;
                    self.workspaces = snapshot.workspaces;
                    self.window_tracking = snapshot.window_tracking;
                    self.window_activate = snapshot.window_activate;
                    self.window_close = snapshot.window_close;
                    self.workspace_control = snapshot.workspace_control;
                }
                WaylandUpdate::Finished => {
                    self.wayland_connected = false;
                    self.wayland_tx = None;
                    if self.wayland_note.is_none() {
                        self.wayland_note =
                            Some("Window tracking connection stopped".to_string());
                    }
                }
            },
            Message::LaunchApplication(desktop_file) => {
                if let Some((application_name, window_id)) = self
                    .installed_applications
                    .iter()
                    .find(|application| application.desktop_file == desktop_file)
                    .and_then(|application| {
                        self.windows
                            .iter()
                            .find(|window| application.matches_app_id(&window.app_id))
                            .map(|window| (application.name.clone(), window.id))
                    })
                {
                    self.send_wayland_request(WaylandRequest::ActivateWindow(window_id));
                    self.config_status =
                        Some(format!("Focused running application: {application_name}"));
                    return follow_up_task;
                }
                match std::process::Command::new("gio")
                    .arg("launch")
                    .arg(&desktop_file)
                    .spawn()
                {
                    Ok(_) => self.config_status = Some("Application launch requested".to_string()),
                    Err(error) => {
                        eprintln!("My Cosmic Panel: could not launch {:?}: {error}", desktop_file);
                        self.config_status =
                            Some(format!("Could not launch application: {error}"));
                    }
                }
            }
            Message::Tick => {
                let now = current_local_time();
                if self.clock_text != now {
                    self.clock_text = now;
                }
                self.tick_count = self.tick_count.wrapping_add(1);
                if self.tick_count % 5 == 0 {
                    self.system_status = SystemStatus::read();
                }
            }
        }

        if should_save {
            self.persist_config();
        }
        if resize_floating_dock {
            follow_up_task = follow_up_task.chain(self.recreate_floating_dock());
        }

        follow_up_task
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        if self.standalone {
            None
        } else {
            Some(cosmic::applet::style())
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn panel_margins_follow_configured_edge() {
        let size = Some(cosmic::iced::Size::new(120.0, 48.0));
        assert_eq!(panel_margin("top", false, size), (0, 0, 0, 0));
        assert_eq!(panel_margin("top", true, size), (-44, 0, 0, 0));
        assert_eq!(panel_margin("bottom", true, size), (0, 0, -44, 0));
        assert_eq!(panel_margin("left", true, size), (0, 0, 0, -116));
        assert_eq!(panel_margin("right", true, size), (0, -116, 0, 0));
        assert_eq!(
            panel_margin("top", false, None),
            (0, 0, 0, 0),
            "visible panels have no margin even before their size is known"
        );
    }

    #[test]
    fn hidden_dock_and_panel_leave_a_trigger_strip() {
        let dock_size = Some(cosmic::iced::Size::new(400.0, 80.0));
        assert_eq!(dock_margin("bottom", false, dock_size), (0, 0, 16, 0));
        assert_eq!(dock_margin("bottom", true, dock_size), (0, 0, -76, 0));
        assert_eq!(dock_margin("top", true, dock_size), (-76, 0, 0, 0));
        assert_eq!(dock_margin("left", true, dock_size), (0, 0, 0, -396));
        assert_eq!(dock_margin("right", true, dock_size), (0, -396, 0, 0));
        assert_eq!(dock_margin("top", false, dock_size), (16, 0, 0, 0));
        assert_eq!(dock_margin("left", false, dock_size), (0, 0, 0, 16));
        assert_eq!(dock_margin("right", false, dock_size), (0, 16, 0, 0));
        let panel_size = Some(cosmic::iced::Size::new(500.0, 52.0));
        let (top, right, bottom, left) = panel_margin("bottom", true, panel_size);
        assert_eq!(bottom, -48);
        assert_eq!(top + left + right, 0);
    }

    #[test]
    fn enum_ids_round_trip() {
        for style in Style::ALL {
            assert_eq!(Style::from_id(style.id()), style);
        }
        for mode in Mode::ALL {
            assert_eq!(Mode::from_id(mode.id()), mode);
        }
        for edge in Edge::ALL {
            assert_eq!(Edge::from_id(edge.id()), edge);
        }
        for scope in [
            MonitorScope::Active,
            MonitorScope::All,
            MonitorScope::Output("eDP-1".into()),
        ] {
            assert_eq!(MonitorScope::from_id(&scope.id()), scope);
        }
    }
}


#[cfg(test)]
mod panel_surface_tests {
    use super::{panel_exclusive_zone, panel_surface_size};

    #[test]
    fn horizontal_panel_has_a_fixed_cross_axis_thickness() {
        assert_eq!(panel_surface_size("top"), (None, Some(56)));
        assert_eq!(panel_surface_size("bottom"), (None, Some(56)));
    }

    #[test]
    fn vertical_panel_has_a_fixed_cross_axis_thickness() {
        assert_eq!(panel_surface_size("left"), (Some(56), None));
        assert_eq!(panel_surface_size("right"), (Some(56), None));
    }

    #[test]
    fn panel_reserves_space_only_when_auto_hide_is_disabled() {
        assert_eq!(panel_exclusive_zone(true), 56);
        assert_eq!(panel_exclusive_zone(false), 0);
    }
}
