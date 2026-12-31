use cosmic::iced::{window::Id, Limits};
use cosmic::prelude::*;
use cosmic::{widget, Element};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default)]
pub enum Layout {
    #[default]
    Dock,
    Taskbar,
    Compact,
}

impl Layout {
    fn label(self) -> &'static str {
        match self {
            Self::Dock => "Dock",
            Self::Taskbar => "Taskbar",
            Self::Compact => "Compact",
        }
    }
}

#[derive(Default)]
pub struct AppModel {
    core: cosmic::Core,
    popup: Option<Id>,
    layout: Layout,
    show_clock: bool,
    show_workspaces: bool,
}

#[derive(Debug, Clone)]
pub enum Message {
    TogglePopup,
    PopupClosed(Id),
    SetLayout(Layout),
    ToggleClock(bool),
    ToggleWorkspaces(bool),
}

impl cosmic::Application for AppModel {
    type Executor = cosmic::executor::Default;
    type Flags = ();
    type Message = Message;

    const APP_ID: &'static str = "com.mycopixel.MyCosmicPanel";

    fn core(&self) -> &cosmic::Core {
        &self.core
    }

    fn core_mut(&mut self) -> &mut cosmic::Core {
        &mut self.core
    }

    fn init(core: cosmic::Core, _flags: ()) -> (Self, Task<cosmic::Action<Message>>) {
        (Self { core, show_clock: true, show_workspaces: true, ..Default::default() }, Task::none())
    }

    fn on_close_requested(&self, id: Id) -> Option<Message> {
        Some(Message::PopupClosed(id))
    }

    fn view(&self) -> Element<'_, Message> {
        self.core.applet.icon_button("preferences-desktop-display-symbolic")
            .on_press(Message::TogglePopup)
            .into()
    }

    fn view_window(&self, _id: Id) -> Element<'_, Message> {
        let layout = widget::column()
            .push(widget::text("MY COSMIC PANEL").size(16))
            .push(widget::text("Choose your panel layout").size(12))
            .push(widget::row()
                .push(widget::button::text(self.layout.label_for(Layout::Dock)).on_press(Message::SetLayout(Layout::Dock)))
                .push(widget::button::text(self.layout.label_for(Layout::Taskbar)).on_press(Message::SetLayout(Layout::Taskbar)))
                .push(widget::button::text(self.layout.label_for(Layout::Compact)).on_press(Message::SetLayout(Layout::Compact)))
                .spacing(6))
            .push(widget::divider::horizontal::default())
            .push(widget::settings::item("Show clock", widget::toggler(self.show_clock).on_toggle(Message::ToggleClock)))
            .push(widget::settings::item("Workspace switcher", widget::toggler(self.show_workspaces).on_toggle(Message::ToggleWorkspaces)))
            .push(widget::text("More dock and taskbar features are coming.").size(11))
            .spacing(12);

        self.core.applet.popup_container(layout).into()
    }

    fn update(&mut self, message: Message) -> Task<cosmic::Action<Message>> {
        match message {
            Message::TogglePopup => {
                return if let Some(id) = self.popup.take() {
                    cosmic::iced::platform_specific::shell::wayland::commands::popup::destroy_popup(id)
                } else {
                    let id = Id::unique();
                    self.popup = Some(id);
                    let mut settings = self.core.applet.get_popup_settings(
                        self.core.main_window_id().unwrap(), id, None, None, None
                    );
                    settings.positioner.size_limits = Limits::NONE
                        .min_width(300.0).max_width(420.0)
                        .min_height(180.0).max_height(480.0);
                    cosmic::iced::platform_specific::shell::wayland::commands::popup::get_popup(settings)
                };
            }
            Message::PopupClosed(id) => {
                if self.popup == Some(id) { self.popup = None; }
            }
            Message::SetLayout(layout) => self.layout = layout,
            Message::ToggleClock(value) => self.show_clock = value,
            Message::ToggleWorkspaces(value) => self.show_workspaces = value,
        }
        Task::none()
    }

    fn style(&self) -> Option<cosmic::iced::theme::Style> {
        Some(cosmic::applet::style())
    }
}

impl Layout {
    fn label_for(self, option: Self) -> String {
        if self == option { format!("✓ {}", option.label()) } else { option.label().to_string() }
    }
}
