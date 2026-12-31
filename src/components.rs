use crate::{app::Message, config::Config};
use cosmic::{widget, Element};

// Shared building blocks for panel and dock layouts. The clock receives live
// local time; launcher, applications, workspaces and status remain placeholders.
fn launcher() -> Element<'static, Message> {
    widget::text("Launcher").size(11).into()
}

fn applications(compact_icons: bool) -> Element<'static, Message> {
    let label = if compact_icons {
        "F · B · T"
    } else {
        "Files · Browser · Terminal"
    };
    widget::text(label).size(11).into()
}

fn workspaces() -> Element<'static, Message> {
    widget::text("Workspace 1 · 2 · 3").size(11).into()
}

fn clock(time: &str) -> Element<'static, Message> {
    widget::text(time.to_string()).size(11).into()
}

fn status_area() -> Element<'static, Message> {
    widget::text("Network · Power").size(11).into()
}

fn separator(style: &str) -> Element<'static, Message> {
    let symbol = match style {
        "macos" => "•",
        "gnome" => "·",
        "windows" => "│",
        _ => "│",
    };
    widget::text(symbol).size(12).into()
}

fn preview_bar(
    label: &'static str,
    compact_icons: bool,
    show_launcher: bool,
    show_applications: bool,
    show_workspaces: bool,
    show_clock: bool,
    show_status: bool,
    clock_text: &str,
    style: &str,
) -> Element<'static, Message> {
    let mut bar = widget::row(vec![]);
    let mut has_component = false;

    if show_launcher {
        bar = bar.push(launcher());
        has_component = true;
    }

    if show_applications {
        if has_component {
            bar = bar.push(separator(style));
        }
        bar = bar.push(applications(compact_icons));
        has_component = true;
    }

    if show_workspaces {
        if has_component {
            bar = bar.push(separator(style));
        }
        bar = bar.push(workspaces());
        has_component = true;
    }

    if show_clock {
        if has_component {
            bar = bar.push(separator(style));
        }
        bar = bar.push(clock(clock_text));
        has_component = true;
    }

    if show_status {
        if has_component {
            bar = bar.push(separator(style));
        }
        bar = bar.push(status_area());
    }

    widget::column(vec![])
        .push(widget::text(label).size(10))
        .push(bar.spacing(8))
        .into()
}

fn dock_preview(config: &Config, clock_text: &str, style: &str) -> Element<'static, Message> {
    // A framed, compact representation distinguishes the dock from the
    // continuous system panel. This is a visual preview, not a live dock.
    widget::column(vec![])
        .push(widget::text("DOCK · FLOATING").size(10))
        .push(widget::text("╭────────────────────────────╮").size(11))
        .push(preview_bar(
            " ",
            config.compact_icons,
            true,
            true,
            false,
            false,
            false,
            clock_text,
            style,
        ))
        .push(widget::text("╰────────────────────────────╯").size(11))
        .spacing(2)
        .into()
}

/// Displays distinct panel and dock compositions. The clock is live; other
/// system integrations will be connected in later stages.
pub fn panel_preview(config: &Config, clock_text: &str) -> Element<'static, Message> {
    let style = config.style.as_str();
    let mut preview = widget::column(vec![])
        .push(widget::text("LAYOUT PREVIEW").size(12))
        .push(widget::text(match style { "macos" => "macOS · rounded visual language", "windows" => "Windows · segmented visual language", "gnome" => "GNOME · minimal visual language", _ => "COSMIC · native visual language" }).size(10));

    match config.mode.as_str() {
        "panel" => {
            preview = preview.push(preview_bar(
                "PANEL · FULL WIDTH",
                config.compact_icons,
                true,
                true,
                config.show_workspaces,
                config.show_clock,
                true,
                clock_text,
                style,
            ));
        }
        "dock" => {
            preview = preview.push(dock_preview(config, clock_text, style));
        }
        _ => {
            preview = preview
                .push(preview_bar(
                    "PANEL · FULL WIDTH",
                    config.compact_icons,
                    false,
                    false,
                    config.show_workspaces,
                    config.show_clock,
                    true,
                    clock_text,
                    style,
                ))
                .push(dock_preview(config, clock_text, style));
        }
    }

    preview.spacing(8).into()
}
