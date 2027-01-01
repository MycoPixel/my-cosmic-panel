use super::shared::{
    applications, bar_spacing, clock, launcher, separator, status_area, surface_padding,
    workspaces,
};
use super::ViewData;
use crate::app::Message;
use cosmic::{widget, Element};

fn label(style: &str) -> &'static str {
    match style {
        "macos" => "DOCK",
        "windows" => "TASKBAR",
        "gnome" => "DASH",
        _ => "DOCK",
    }
}

pub(crate) fn surface(data: &ViewData<'_>, style: &str) -> Element<'static, Message> {
    let config = data.config;
    let vertical = matches!(config.dock_edge.as_str(), "left" | "right");
    let mut parts: Vec<Element<'static, Message>> = vec![
        launcher(style),
        separator(style, vertical),
        applications(
            data.installed_applications,
            config.compact_icons,
            style,
            &config.favorites,
            data.windows,
            config.show_running_indicators,
            vertical,
        ),
    ];

    if config.show_workspaces {
        parts.push(separator(style, vertical));
        parts.push(workspaces(
            style,
            data.workspaces,
            matches!(config.dock_edge.as_str(), "left" | "right"),
        ));
    }

    if config.show_clock {
        parts.push(separator(style, vertical));
        parts.push(clock(data.clock_text));
    }

    parts.push(separator(style, vertical));
    parts.push(status_area(style, data.system_status));

    let spacing = bar_spacing(style);
    let contents: Element<'static, Message> =
        if vertical {
            let mut column = widget::column(vec![]).spacing(spacing);
            for part in parts {
                column = column.push(part);
            }
            column.into()
        } else {
            let mut row = widget::row(vec![]).spacing(spacing);
            for part in parts {
                row = row.push(part);
            }
            row.into()
        };

    widget::container(contents)
        .padding(surface_padding(style))
        .into()
}

pub(crate) fn preview(data: &ViewData<'_>, style: &str) -> Element<'static, Message> {
    let edge = match data.config.dock_edge.as_str() {
        "top" => "TOP",
        "left" => "LEFT · VERTICAL",
        "right" => "RIGHT · VERTICAL",
        _ => "BOTTOM",
    };
    widget::column(vec![])
        .push(widget::text(format!("{} · {edge}", label(style))).size(10))
        .push(surface(data, style))
        .into()
}
