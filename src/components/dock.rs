use super::shared::{
    applications, bar_spacing, clock, launcher, separator, surface_padding, workspaces,
};
use crate::{app::Message, apps::InstalledApplication, config::Config};
use cosmic::{widget, Element};

fn label(style: &str) -> &'static str {
    match style {
        "macos" => "DOCK · CENTERED",
        "windows" => "TASKBAR · COMPACT",
        "gnome" => "DASH · FLOATING",
        _ => "DOCK · COSMIC",
    }
}

pub(crate) fn surface(
    config: &Config,
    clock_text: &str,
    style: &str,
    installed_applications: &[InstalledApplication],
) -> Element<'static, Message> {
    let mut contents = widget::row(vec![])
        .push(launcher(style))
        .push(separator(style))
        .push(applications(installed_applications, config.compact_icons, style, &config.favorites));

    if config.show_workspaces {
        contents = contents
            .push(separator(style))
            .push(workspaces(style));
    }

    if config.show_clock {
        contents = contents
            .push(separator(style))
            .push(clock(clock_text));
    }

    let surface = widget::container(contents.spacing(bar_spacing(style)))
        .padding(surface_padding(style));

    surface.into()
}

pub(crate) fn preview(
    config: &Config,
    clock_text: &str,
    style: &str,
    installed_applications: &[InstalledApplication],
) -> Element<'static, Message> {
    widget::column(vec![])
        .push(widget::text(label(style)).size(10))
        .push(surface(config, clock_text, style, installed_applications))
        .into()
}
