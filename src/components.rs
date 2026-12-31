use crate::{app::Message, config::Config};
use cosmic::{widget, Element};

// These small views are deliberately presentation-only for now. They give the
// panel and dock layouts a shared set of building blocks without pretending to
// launch apps or read live desktop state.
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

fn clock() -> Element<'static, Message> {
    widget::text("Clock").size(11).into()
}

fn status_area() -> Element<'static, Message> {
    widget::text("Network · Power").size(11).into()
}

fn separator() -> Element<'static, Message> {
    widget::text("│").size(12).into()
}

fn preview_bar(
    label: &'static str,
    compact_icons: bool,
    show_launcher: bool,
    show_applications: bool,
    show_workspaces: bool,
    show_clock: bool,
    show_status: bool,
) -> Element<'static, Message> {
    let mut bar = widget::row(vec![]);
    let mut has_component = false;

    if show_launcher {
        bar = bar.push(launcher());
        has_component = true;
    }

    if show_applications {
        if has_component {
            bar = bar.push(separator());
        }
        bar = bar.push(applications(compact_icons));
        has_component = true;
    }

    if show_workspaces {
        if has_component {
            bar = bar.push(separator());
        }
        bar = bar.push(workspaces());
        has_component = true;
    }

    if show_clock {
        if has_component {
            bar = bar.push(separator());
        }
        bar = bar.push(clock());
        has_component = true;
    }

    if show_status {
        if has_component {
            bar = bar.push(separator());
        }
        bar = bar.push(status_area());
    }

    widget::column(vec![])
        .push(widget::text(label).size(10))
        .push(bar.spacing(8))
        .into()
}

/// Displays a static structural preview based on the selected layout mode.
/// The controls are not yet connected to live applications or desktop state.
pub fn panel_preview(config: &Config) -> Element<'static, Message> {
    let mut preview = widget::column(vec![])
        .push(widget::text("LAYOUT PREVIEW").size(12))
        .push(widget::text("Shared panel and dock components").size(10));

    match config.mode.as_str() {
        "panel" => {
            preview = preview.push(preview_bar(
                "PANEL",
                config.compact_icons,
                true,
                true,
                config.show_workspaces,
                config.show_clock,
                true,
            ));
        }
        "dock" => {
            preview = preview.push(preview_bar(
                "DOCK",
                config.compact_icons,
                true,
                true,
                config.show_workspaces,
                config.show_clock,
                true,
            ));
        }
        _ => {
            preview = preview
                .push(preview_bar(
                    "PANEL",
                    config.compact_icons,
                    false,
                    false,
                    config.show_workspaces,
                    config.show_clock,
                    true,
                ))
                .push(preview_bar(
                    "DOCK",
                    config.compact_icons,
                    true,
                    true,
                    false,
                    false,
                    false,
                ));
        }
    }

    preview.spacing(8).into()
}
