mod dock;
mod panel;
mod shared;

use crate::{app::Message, apps::InstalledApplication, config::Config};
use cosmic::{widget, Element};

/// Builds the layout preview by composing the independent panel and dock views.
pub fn panel_preview(
    config: &Config,
    clock_text: &str,
    installed_applications: &[InstalledApplication],
) -> Element<'static, Message> {
    let style = config.style.as_str();
    let mut preview = cosmic::widget::column(vec![])
        .push(cosmic::widget::text("LAYOUT PREVIEW").size(12))
        .push(cosmic::widget::text(shared::style_description(style)).size(10));

    match config.mode.as_str() {
        "panel" => preview = preview.push(panel::preview(config, clock_text, style, installed_applications)),
        "dock" => preview = preview.push(dock::preview(config, clock_text, style, installed_applications)),
        _ => {
            preview = preview
                .push(panel::preview_hybrid(config, clock_text, style))
                .push(dock::preview(config, clock_text, style, installed_applications));
        }
    }

    preview.spacing(8).into()
}

/// Builds the content of the Wayland layer-shell dock.
pub fn dock_layer_surface(
    config: &Config,
    clock_text: &str,
    installed_applications: &[InstalledApplication],
) -> Element<'static, Message> {
    widget::column(vec![])
        .push(dock::surface(config, clock_text, config.style.as_str(), installed_applications))
        .push(widget::button::text("Close anchored dock").on_press(Message::CloseLayerDock))
        .spacing(4)
        .into()
}

/// Builds the standalone floating dock window.
pub fn dock_window(
    config: &Config,
    clock_text: &str,
    installed_applications: &[InstalledApplication],
) -> Element<'static, Message> {
    widget::column(vec![])
        .push(dock::surface(config, clock_text, config.style.as_str(), installed_applications))
        .push(widget::button::text("Close dock").on_press(Message::CloseDock))
        .spacing(8)
        .into()
}
