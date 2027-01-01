mod dock;
mod panel;
mod shared;

use crate::app::Message;
use crate::apps::InstalledApplication;
use crate::config::Config;
use crate::system::SystemStatus;
use crate::wayland::{WindowInfo, WorkspaceInfo};
use cosmic::{widget, Element};

/// Borrowed state needed to render any panel or dock surface.
pub struct ViewData<'a> {
    pub config: &'a Config,
    pub clock_text: &'a str,
    pub installed_applications: &'a [InstalledApplication],
    pub windows: &'a [WindowInfo],
    pub workspaces: &'a [WorkspaceInfo],
    pub system_status: &'a SystemStatus,
}

/// Builds the layout preview by composing the independent panel and dock views.
pub fn panel_preview(data: &ViewData<'_>) -> Element<'static, Message> {
    let style = data.config.style.as_str();
    let mut preview = cosmic::widget::column(vec![])
        .push(cosmic::widget::text("LAYOUT PREVIEW").size(12))
        .push(cosmic::widget::text(shared::style_description(style)).size(10));

    match data.config.mode.as_str() {
        "panel" => preview = preview.push(panel::preview(data, style)),
        "dock" => preview = preview.push(dock::preview(data, style)),
        _ => {
            preview = preview
                .push(panel::preview_hybrid(data, style))
                .push(dock::preview(data, style));
        }
    }

    preview.spacing(8).into()
}

/// Builds the content of the Wayland layer-shell dock.
pub fn dock_layer_surface(data: &ViewData<'_>) -> Element<'static, Message> {
    dock::surface(data, data.config.style.as_str())
}

/// Builds the standalone floating dock window.
pub fn dock_window(data: &ViewData<'_>) -> Element<'static, Message> {
    widget::column(vec![])
        .push(dock::surface(data, data.config.style.as_str()))
        .push(widget::button::text("Close dock").on_press(Message::CloseDock))
        .spacing(8)
        .into()
}

/// Builds the content of the Wayland layer-shell panel surface.
pub fn panel_layer_surface(data: &ViewData<'_>) -> Element<'static, Message> {
    panel::surface(data, data.config.style.as_str())
}
