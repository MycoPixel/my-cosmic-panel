use crate::components::panel_preview;
use crate::config::Config;
use cosmic::cosmic_config::{self, CosmicConfigEntry};
use cosmic::iced::{event, window, window::Id, Length, Limits};
use cosmic::prelude::*;
use cosmic::{widget, Element};
use std::time::Duration;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Style { Cosmic, Macos, Windows, Gnome }

impl Style {
    const ALL: [Self; 4] = [Self::Cosmic, Self::Macos, Self::Windows, Self::Gnome];
    fn id(self) -> &'static str {
        match self { Self::Cosmic => "cosmic", Self::Macos => "macos", Self::Windows => "windows", Self::Gnome => "gnome" }
    }
    fn label(self) -> &'static str {
        match self { Self::Cosmic => "COSMIC", Self::Macos => "macOS", Self::Windows => "Windows", Self::Gnome => "GNOME" }
    }
    fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|v| v.id() == id).unwrap_or(Self::Cosmic)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Mode { Hybrid, Dock, Panel }

impl Mode {
    const ALL: [Self; 3] = [Self::Hybrid, Self::Dock, Self::Panel];
    fn id(self) -> &'static str {
        match self { Self::Hybrid => "hybrid", Self::Dock => "dock", Self::Panel => "panel" }
    }
    fn label(self) -> &'static str {
        match self { Self::Hybrid => "Hybrid", Self::Dock => "Dock only", Self::Panel => "Panel only" }
    }
    fn from_id(id: &str) -> Self {
        Self::ALL.into_iter().find(|v| v.id() == id).unwrap_or(Self::Hybrid)
    }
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
    layer_dock: Option<Id>,
    dock_hidden: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    SelectStyle(Style),
    SelectMode(Mode),
    ToggleClock(bool),
    ToggleWorkspaces(bool),
    ToggleCompactIcons(bool),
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
    DockOpened(Id),
    DockCloseRequested(Id),
    DockClosed(Id),
    CloseDock,
    ToggleAutoHide(bool),
    DockPointerEntered(Id),
    DockPointerLeft(Id),
    Tick,
}

fn map_dock_pointer_event(
    event: cosmic::iced::Event,
    _status: cosmic::iced::event::Status,
    id: Id,
) -> Option<Message> {
    if let cosmic::iced::Event::Mouse(mouse_event) = event {
        match mouse_event {
            cosmic::iced::mouse::Event::CursorEntered => Some(Message::DockPointerEntered(id)),
            cosmic::iced::mouse::Event::CursorLeft => Some(Message::DockPointerLeft(id)),
            _ => None,
        }
    } else {
        None
    }
}

fn map_dock_window_event(
    event: cosmic::iced::Event,
    _status: cosmic::iced::event::Status,
    id: Id,
) -> Option<Message> {
    if let cosmic::iced::Event::Window(window_event) = event {
        match window_event {
            window::Event::CloseRequested => Some(Message::DockCloseRequested(id)),
            window::Event::Closed => Some(Message::DockClosed(id)),
            _ => None,
        }
    } else {
        None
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

    let application_width = config.favorites.iter().filter_map(|favorite| {
        installed_applications.iter().find(|application| {
            application.desktop_file.to_string_lossy() == favorite.as_str()
        })
    }).map(|application| {
        if config.compact_icons {
            42.0
        } else {
            (application.name.chars().count().min(18) as f32 * 6.5 + 38.0).max(64.0)
        }
    }).sum::<f32>();

    let application_count = config.favorites.iter().filter(|favorite| {
        installed_applications.iter().any(|application| {
            application.desktop_file.to_string_lossy() == favorite.as_str()
        })
    }).count();

    let separators = 1.0
        + if config.show_workspaces { 1.0 } else { 0.0 }
        + if config.show_clock { 1.0 } else { 0.0 };
    let mut width = 92.0
        + application_width
        + application_count.saturating_sub(1) as f32 * style_spacing
        + separators * 14.0;

    if config.show_workspaces {
        width += 112.0;
    }
    if config.show_clock {
        width += 64.0;
    }
    if application_count == 0 {
        width += 180.0;
    }

    cosmic::iced::Size::new(width.clamp(320.0, 1400.0), 120.0)
}

fn current_local_time() -> String {
    chrono::Local::now().format("%H:%M").to_string()
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;
    const APP_ID: &'static str = "com.mycopixel.MyCosmicPanel";

    fn core(&self) -> &cosmic::Core { &self.core }
    fn core_mut(&mut self) -> &mut cosmic::Core { &mut self.core }

    fn init(core: cosmic::Core, _flags: ()) -> (Self, Task<cosmic::Action<Message>>) {
        let (config_handler, config) = match cosmic_config::Config::new(Self::APP_ID, Config::VERSION) {
            Ok(context) => {
                let config = match Config::get_entry(&context) {
                    Ok(config) => config,
                    Err((errors, config)) => {
                        eprintln!("My Cosmic Panel: errors loading configuration: {errors:?}");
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

        let installed_applications = crate::apps::discover_installed_applications();
        eprintln!("My Cosmic Panel: discovered {} installed applications", installed_applications.len());

        (Self {
            core,
            config,
            config_handler,
            config_status: None,
            clock_text: current_local_time(),
            installed_applications,
            ..Default::default()
        }, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> { Some(Message::PopupClosed(id)) }

    fn subscription(&self) -> cosmic::iced::Subscription<Self::Message> {
        cosmic::iced::Subscription::batch([
            cosmic::iced::time::every(Duration::from_secs(1)).map(|_| Message::Tick),
            event::listen_with(map_dock_window_event),
            event::listen_with(map_dock_pointer_event),
        ])
    }

    fn view(&self) -> Element<'_, Message> {
        self.core.applet.icon_button("view-grid-symbolic")
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, id: Id) -> Element<'_, Message> {
        if self.dock_window == Some(id) {
            return crate::components::dock_window(&self.config, &self.clock_text, &self.installed_applications);
        }
        let style = Style::from_id(&self.config.style);
        let mode = Mode::from_id(&self.config.mode);
        let styles = widget::row(vec![])
            .push(if style == Style::Cosmic {
                widget::button::suggested("✓ COSMIC").on_press(Message::SelectStyle(Style::Cosmic))
            } else {
                widget::button::text("COSMIC").on_press(Message::SelectStyle(Style::Cosmic))
            })
            .push(if style == Style::Macos {
                widget::button::suggested("✓ macOS").on_press(Message::SelectStyle(Style::Macos))
            } else {
                widget::button::text("macOS").on_press(Message::SelectStyle(Style::Macos))
            })
            .push(if style == Style::Windows {
                widget::button::suggested("✓ Windows").on_press(Message::SelectStyle(Style::Windows))
            } else {
                widget::button::text("Windows").on_press(Message::SelectStyle(Style::Windows))
            })
            .push(if style == Style::Gnome {
                widget::button::suggested("✓ GNOME").on_press(Message::SelectStyle(Style::Gnome))
            } else {
                widget::button::text("GNOME").on_press(Message::SelectStyle(Style::Gnome))
            })
            .spacing(4);
        let modes = widget::row(vec![])
            .push(if mode == Mode::Hybrid {
                widget::button::suggested("✓ Hybrid").on_press(Message::SelectMode(Mode::Hybrid))
            } else {
                widget::button::text("Hybrid").on_press(Message::SelectMode(Mode::Hybrid))
            })
            .push(if mode == Mode::Dock {
                widget::button::suggested("✓ Dock").on_press(Message::SelectMode(Mode::Dock))
            } else {
                widget::button::text("Dock").on_press(Message::SelectMode(Mode::Dock))
            })
            .push(if mode == Mode::Panel {
                widget::button::suggested("✓ Panel").on_press(Message::SelectMode(Mode::Panel))
            } else {
                widget::button::text("Panel").on_press(Message::SelectMode(Mode::Panel))
            })
            .spacing(4);
        let mut content = widget::column(vec![])
            .push(widget::text("MY COSMIC PANEL").size(17))
            .push(widget::text(format!("{} layout · {} appearance", mode.label(), style.label())).size(11))
            .push(widget::divider::horizontal::default())
            .push(widget::text("VISUAL STYLE").size(12))
            .push(styles)
            .push(widget::text(format!("Selected: {}", style.label())).size(11))
            .push(widget::divider::horizontal::default())
            .push(widget::text("LAYOUT MODE").size(12))
            .push(modes)
            .push(widget::text(format!("Selected: {}", mode.label())).size(11))
            .push(widget::divider::horizontal::default())
            .push(widget::settings::item("Clock", widget::toggler(self.config.show_clock).on_toggle(Message::ToggleClock)))
            .push(widget::settings::item("Workspace switcher", widget::toggler(self.config.show_workspaces).on_toggle(Message::ToggleWorkspaces)))
            .push(widget::settings::item("Compact icons", widget::toggler(self.config.compact_icons).on_toggle(Message::ToggleCompactIcons)))
            .push(widget::settings::item("Dock auto-hide", widget::toggler(self.config.auto_hide).on_toggle(Message::ToggleAutoHide)))
            .push(if self.layer_dock.is_some() {
                widget::button::text("Close anchored dock").on_press(Message::CloseLayerDock)
            } else {
                widget::button::text("Open anchored dock (Wayland)").on_press(Message::OpenLayerDock)
            })
            .push({
                let dock_control: Element<'_, Message> = if self.dock_window.is_some() {
                    widget::button::text("Close independent dock")
                        .on_press(Message::CloseDock)
                        .into()
                } else {
                    widget::button::text("Open independent dock")
                        .on_press(Message::OpenDock)
                        .into()
                };
                dock_control
            })
            .push(widget::divider::horizontal::default())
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
                || application.desktop_file.file_name()
                    .and_then(|name| name.to_str())
                    .is_some_and(|name| name.to_lowercase().contains(&search_query))
        }) {
            let path = application.desktop_file.to_string_lossy().into_owned();
            let pinned = self.config.favorites.contains(&path);
            let launch = widget::button::text(application.name.clone())
                .on_press(Message::LaunchApplication(application.desktop_file.clone()));
            let favorite_label = if pinned { "★ Pinned" } else { "＋ Pin" };
            let favorite = widget::button::text(favorite_label)
                .on_press(Message::ToggleFavorite(path));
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
        let unavailable_favorites = self.config.favorites.iter().filter(|favorite| {
            !self.installed_applications.iter().any(|application| {
                application.desktop_file.to_string_lossy() == favorite.as_str()
            })
        }).count();
        let mut pinned_rows = widget::column(vec![]).spacing(2);
        for (index, favorite) in self.config.favorites.iter().enumerate() {
            let application = self.installed_applications.iter()
                .find(|application| application.desktop_file.to_string_lossy() == favorite.as_str());
            let name = application
                .map(|application| application.name.clone())
                .unwrap_or_else(|| std::path::Path::new(favorite).file_stem()
                    .and_then(|value| value.to_str()).unwrap_or("Unknown application").to_string());
            let up_button = if index == 0 {
                widget::button::text("↑").padding([2, 6])
            } else {
                widget::button::text("↑").on_press(Message::MoveFavoriteUp(favorite.clone())).padding([2, 6])
            };
            let down_button = if index + 1 == self.config.favorites.len() {
                widget::button::text("↓").padding([2, 6])
            } else {
                widget::button::text("↓").on_press(Message::MoveFavoriteDown(favorite.clone())).padding([2, 6])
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
                .push(widget::button::text("Top").on_press(Message::MoveFavoriteToTop(favorite.clone())).padding([2, 5]))
                .push(widget::button::text("Bottom").on_press(Message::MoveFavoriteToBottom(favorite.clone())).padding([2, 5]));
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
            .push(widget::text(format!(
                "{} applications · {} pinned",
                self.installed_applications.len(),
                self.config.favorites.len()
            )).size(10))
            .push(
                widget::row(vec![])
                    .push(widget::text_input("Search installed applications", &self.application_search)
                        .on_input(Message::SearchApplications))
                    .push(if self.application_search.is_empty() {
                        widget::button::text("Clear")
                    } else {
                        widget::button::text("Clear").on_press(Message::SearchApplications(String::new()))
                    })
                    .spacing(6),
            )
            .push(widget::text(format!(
                "Showing {} of {} installed applications",
                matching_count,
                self.installed_applications.len()
            )).size(10))
            .push(widget::scrollable(application_rows).height(Length::Fixed(180.0)))
            .push(widget::divider::horizontal::default())
            .push(panel_preview(&self.config, &self.clock_text, &self.installed_applications));

        if let Some(status) = &self.config_status {
            content = content.push(widget::text(status.clone()).size(10));
        }

        content = content
            .push(widget::text(format!(
                "Detected {} installed applications. Select an icon to launch it; running-app tracking is not connected yet.",
                self.installed_applications.len()
            )).size(10))
            .spacing(10);
        self.core.applet.popup_container(content).into()
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        let should_save = matches!(
            &message,
            Message::SelectStyle(_)
                | Message::SelectMode(_)
                | Message::ToggleClock(_)
                | Message::ToggleWorkspaces(_)
                | Message::ToggleCompactIcons(_)
                | Message::ToggleAutoHide(_)
                | Message::ToggleFavorite(_)
                | Message::MoveFavoriteUp(_)
                | Message::MoveFavoriteDown(_)
                | Message::MoveFavoriteToTop(_)
                | Message::MoveFavoriteToBottom(_)
                | Message::RemoveUnavailableFavorites
        );

        let mut follow_up_task = Task::none();

        match message {
            Message::TogglePopup => {
                return if let Some(id) = self.popup.take() {
                    cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup(id)
                } else {
                    let id = Id::unique();
                    self.popup = Some(id);
                    let mut settings = self.core.applet.get_popup_settings(self.core.main_window_id().unwrap(), id, None, None, None);
                    settings.positioner.size_limits = Limits::NONE.min_width(320.0).max_width(480.0).min_height(240.0).max_height(560.0);
                    cosmic::iced::platform_specific::shell::wayland::commands::popup::get_popup(settings)
                };
            }
            Message::PopupClosed(id) => if self.popup == Some(id) { self.popup = None; },
            Message::SelectStyle(value) => self.config.style = value.id().into(),
            Message::SelectMode(value) => self.config.mode = value.id().into(),
            Message::ToggleClock(value) => self.config.show_clock = value,
            Message::ToggleWorkspaces(value) => self.config.show_workspaces = value,
            Message::ToggleCompactIcons(value) => self.config.compact_icons = value,
            Message::ToggleAutoHide(value) => {
                self.config.auto_hide = value;
                if !value {
                    if let Some(id) = self.layer_dock {
                        self.dock_hidden = false;
                        follow_up_task = cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(id, 0, 0, 16, 0).map(cosmic::Action::App);
                    }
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
                if let Some(index) = self.config.favorites.iter().position(|favorite| favorite == &path) {
                    if index > 0 {
                        self.config.favorites.swap(index, index - 1);
                    }
                }
            }
            Message::MoveFavoriteDown(path) => {
                if let Some(index) = self.config.favorites.iter().position(|favorite| favorite == &path) {
                    if index + 1 < self.config.favorites.len() {
                        self.config.favorites.swap(index, index + 1);
                    }
                }
            }
            Message::MoveFavoriteToTop(path) => {
                if let Some(index) = self.config.favorites.iter().position(|favorite| favorite == &path) {
                    let favorite = self.config.favorites.remove(index);
                    self.config.favorites.insert(0, favorite);
                }
            }
            Message::MoveFavoriteToBottom(path) => {
                if let Some(index) = self.config.favorites.iter().position(|favorite| favorite == &path) {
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
                if self.layer_dock.is_none() {
                    self.dock_hidden = false;
                    let id = Id::unique();
                    self.layer_dock = Some(id);
                    let action = cosmic::surface::action::app_layer_shell(
                        |_| cosmic::surface::action::LiveSettings::default(),
                        move |_| {
                            use cosmic::cctk::sctk::shell::wlr_layer::{Anchor, KeyboardInteractivity, Layer};
                            use cosmic::iced::runtime::platform_specific::wayland::layer_surface::{IcedMargin, IcedOutput, SctkLayerSurfaceSettings};

                            SctkLayerSurfaceSettings {
                                id,
                                layer: Layer::Top,
                                keyboard_interactivity: KeyboardInteractivity::None,
                                anchor: Anchor::BOTTOM,
                                output: IcedOutput::Active,
                                namespace: "my-cosmic-panel-dock".to_string(),
                                // Keep the dock slightly above the bottom edge.
                                margin: IcedMargin {
                                    bottom: 16,
                                    ..Default::default()
                                },
                                size: None,
                                exclusive_zone: 0,
                                ..Default::default()
                            }
                        },
                        Some(Box::new(|app: &AppModel| {
                            crate::components::dock_layer_surface(
                                &app.config,
                                &app.clock_text,
                                &app.installed_applications,
                            ).map(cosmic::Action::App)
                        })),
                    );
                    return Task::done(cosmic::Action::Surface(action));
                }
            }
            Message::CloseLayerDock => {
                self.dock_hidden = false;
                if let Some(id) = self.layer_dock.take() {
                    let action = cosmic::surface::action::destroy_layer_shell(id);
                    return Task::done(cosmic::Action::Surface(action));
                }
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
                if self.dock_window == Some(id) {
                    return window::close(id);
                }
            }
            Message::DockClosed(id) => {
                if self.dock_window == Some(id) {
                    self.dock_window = None;
                }
            }
            Message::CloseDock => {
                if let Some(id) = self.dock_window {
                    return window::close(id);
                }
            }
            Message::DockPointerEntered(id) => {
                if self.layer_dock == Some(id) && self.config.auto_hide && self.dock_hidden {
                    self.dock_hidden = false;
                    return cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(id, 0, 0, 16, 0).map(cosmic::Action::App);
                }
            }
            Message::DockPointerLeft(id) => {
                if self.layer_dock == Some(id) && self.config.auto_hide && !self.dock_hidden {
                    self.dock_hidden = true;
                    // Leave a small visible strip to let the pointer reveal the dock.
                    return cosmic::iced::platform_specific::shell::wayland::commands::layer_surface::set_margin(id, 0, 0, -72, 0).map(cosmic::Action::App);
                }
            }
            Message::LaunchApplication(desktop_file) => {
                match std::process::Command::new("gio")
                    .arg("launch")
                    .arg(&desktop_file)
                    .spawn()
                {
                    Ok(_) => self.config_status = Some("Application launch requested".to_string()),
                    Err(error) => {
                        eprintln!("My Cosmic Panel: could not launch {:?}: {error}", desktop_file);
                        self.config_status = Some(format!("Could not launch application: {error}"));
                    }
                }
            }
            Message::Tick => {
                let now = current_local_time();
                if self.clock_text != now {
                    self.clock_text = now;
                }
            }
        }

        if should_save {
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

        follow_up_task
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> { Some(cosmic::applet::style()) }
}
