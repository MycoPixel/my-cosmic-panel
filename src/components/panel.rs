use super::shared::{
    applications, bar_spacing, clock, launcher, separator, status_area, surface_padding,
    workspaces,
};
use crate::{app::Message, apps::InstalledApplication, config::Config};
use cosmic::{widget, Element};

fn bar(
    label: &'static str,
    config: &Config,
    show_launcher: bool,
    show_applications: bool,
    clock_text: &str,
    style: &str,
    installed_applications: &[InstalledApplication],
) -> Element<'static, Message> {
    let mut contents = widget::row(vec![]);
    let mut has_component = false;

    if show_launcher {
        contents = contents.push(launcher(style));
        has_component = true;
    }

    if show_applications {
        if has_component {
            contents = contents.push(separator(style));
        }
        contents = contents.push(applications(installed_applications, config.compact_icons, style, &config.favorites));
        has_component = true;
    }

    if config.show_workspaces {
        if has_component {
            contents = contents.push(separator(style));
        }
        contents = contents.push(workspaces(style));
        has_component = true;
    }

    if config.show_clock {
        if has_component {
            contents = contents.push(separator(style));
        }
        contents = contents.push(clock(clock_text));
        has_component = true;
    }

    if has_component {
        contents = contents.push(separator(style));
    }
    contents = contents.push(status_area(style));

    let surface = widget::container(contents.spacing(bar_spacing(style)))
        .padding(surface_padding(style));

    widget::column(vec![])
        .push(widget::text(label).size(10))
        .push(surface)
        .into()
}

pub(crate) fn preview(
    config: &Config,
    clock_text: &str,
    style: &str,
    installed_applications: &[InstalledApplication],
) -> Element<'static, Message> {
    bar("PANEL · FULL WIDTH", config, true, true, clock_text, style, installed_applications)
}

pub(crate) fn preview_hybrid(
    config: &Config,
    clock_text: &str,
    style: &str,
) -> Element<'static, Message> {
    bar("PANEL · FULL WIDTH", config, false, false, clock_text, style, &[])
}
