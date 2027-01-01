use super::shared::{
    applications, bar_spacing, clock, launcher, separator, status_area, surface_padding,
    workspaces,
};
use super::ViewData;
use crate::app::Message;
use cosmic::{widget, Element};

fn label(style: &str) -> &'static str {
    match style {
        "macos" => "DOCK · CENTERED",
        "windows" => "TASKBAR · COMPACT",
        "gnome" => "DASH · FLOATING",
        _ => "DOCK · COSMIC",
    }
}

pub(crate) fn surface(data: &ViewData<'_>, style: &str) -> Element<'static, Message> {
    let config = data.config;
    let mut contents = widget::row(vec![])
        .push(launcher(style))
        .push(separator(style))
        .push(applications(
            data.installed_applications,
            config.compact_icons,
            style,
            &config.favorites,
            data.windows,
            config.show_running_indicators,
        ));

    if config.show_workspaces {
        contents = contents
            .push(separator(style))
            .push(workspaces(style, data.workspaces));
    }

    if config.show_clock {
        contents = contents
            .push(separator(style))
            .push(clock(data.clock_text));
    }

    contents = contents
        .push(separator(style))
        .push(status_area(style, data.system_status));

    let surface = widget::container(contents.spacing(bar_spacing(style)))
        .padding(surface_padding(style));

    surface.into()
}

pub(crate) fn preview(data: &ViewData<'_>, style: &str) -> Element<'static, Message> {
    widget::column(vec![])
        .push(widget::text(label(style)).size(10))
        .push(surface(data, style))
        .into()
}
