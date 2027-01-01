use super::shared::{
    applications, bar_spacing, clock, launcher, separator, status_area, surface_padding,
    workspaces,
};
use super::ViewData;
use crate::app::Message;
use cosmic::{widget, Element};

fn edge_label(edge: &str) -> &'static str {
    match edge {
        "bottom" => "BOTTOM",
        "left" => "LEFT",
        "right" => "RIGHT",
        _ => "TOP",
    }
}

fn build_contents(
    data: &ViewData<'_>,
    show_launcher: bool,
    show_applications: bool,
    style: &str,
) -> Element<'static, Message> {
    let config = data.config;
    let vertical = matches!(config.panel_edge.as_str(), "left" | "right");
    let mut parts: Vec<Element<'static, Message>> = Vec::new();

    if show_launcher {
        parts.push(launcher(style));
    }
    if show_applications {
        if !parts.is_empty() {
            parts.push(separator(style, vertical));
        }
        parts.push(applications(
            data.installed_applications,
            config.compact_icons,
            style,
            &config.favorites,
            data.windows,
            config.show_running_indicators,
            vertical,
        ));
    }
    if config.show_workspaces {
        if !parts.is_empty() {
            parts.push(separator(style, vertical));
        }
        parts.push(workspaces(style, data.workspaces, vertical));
    }
    if config.show_clock {
        if !parts.is_empty() {
            parts.push(separator(style, vertical));
        }
        parts.push(clock(data.clock_text));
    }
    if !parts.is_empty() {
        parts.push(separator(style, vertical));
    }
    parts.push(status_area(style, data.system_status));

    if vertical {
        let mut column = widget::column(vec![]).spacing(bar_spacing(style));
        for part in parts {
            column = column.push(part);
        }
        column.into()
    } else {
        let mut row = widget::row(vec![]).spacing(bar_spacing(style));
        for part in parts {
            row = row.push(part);
        }
        row.into()
    }
}

fn bar(
    label: &'static str,
    data: &ViewData<'_>,
    show_launcher: bool,
    show_applications: bool,
    style: &str,
) -> Element<'static, Message> {
    let surface = widget::container(build_contents(data, show_launcher, show_applications, style))
        .padding(surface_padding(style));

    widget::column(vec![])
        .push(widget::text(label).size(10))
        .push(surface)
        .into()
}

pub(crate) fn surface(data: &ViewData<'_>, style: &str) -> Element<'static, Message> {
    widget::container(build_contents(data, true, true, style))
        .padding(surface_padding(style))
        .into()
}

pub(crate) fn preview(data: &ViewData<'_>, style: &str) -> Element<'static, Message> {
    let label = match data.config.panel_edge.as_str() {
        "bottom" => "PANEL · FULL WIDTH · BOTTOM",
        "left" => "PANEL · VERTICAL · LEFT",
        "right" => "PANEL · VERTICAL · RIGHT",
        _ => "PANEL · FULL WIDTH · TOP",
    };
    bar(label, data, true, true, style)
}

pub(crate) fn preview_hybrid(data: &ViewData<'_>, style: &str) -> Element<'static, Message> {
    let label = match data.config.panel_edge.as_str() {
        "bottom" => "PANEL · FULL WIDTH · BOTTOM",
        "left" => "PANEL · VERTICAL · LEFT",
        "right" => "PANEL · VERTICAL · RIGHT",
        _ => "PANEL · FULL WIDTH · TOP",
    };
    bar(label, data, false, false, style)
}

#[allow(dead_code)]
fn _keep_edge_label_used(edge: &str) -> &'static str {
    edge_label(edge)
}
