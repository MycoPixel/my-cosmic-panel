use crate::{app::Message, config::Config};
use cosmic::{widget, Element};

// Shared preview components. Only the clock is connected to live system data;
// the other labels are illustrative placeholders for future integrations.
fn launcher(style: &str) -> Element<'static, Message> {
    let label = match style {
        "macos" => "◉",
        "windows" => "⊞ Start",
        "gnome" => "Activities",
        _ => "Launcher",
    };
    widget::text(label).size(11).into()
}

fn applications(compact_icons: bool, style: &str) -> Element<'static, Message> {
    let label = match (style, compact_icons) {
        ("macos", true) => "F  S  T",
        ("macos", false) => "Finder   Safari   Terminal",
        ("windows", true) => "[E] [B] [T]",
        ("windows", false) => "Explorer   Browser   Terminal",
        ("gnome", true) => "F   W   T",
        ("gnome", false) => "Files   Web   Terminal",
        (_, true) => "F · B · T",
        (_, false) => "Files · Browser · Terminal",
    };
    widget::text(label).size(11).into()
}

fn workspaces(style: &str) -> Element<'static, Message> {
    let label = match style {
        "macos" => "●  ○  ○",
        "windows" => "1  │  2  │  3",
        "gnome" => "1     2     3",
        _ => "Workspace 1 · 2 · 3",
    };
    widget::text(label).size(11).into()
}

fn clock(time: &str) -> Element<'static, Message> {
    widget::text(time.to_string()).size(11).into()
}

fn status_area(style: &str) -> Element<'static, Message> {
    let label = match style {
        "macos" => "◖ Wi-Fi   ◕ Battery",
        "windows" => "Wi-Fi  │  Battery",
        "gnome" => "Wi-Fi     Battery",
        _ => "Network · Power",
    };
    widget::text(label).size(11).into()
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

fn bar_spacing(style: &str) -> u16 {
    match style {
        "macos" => 12,
        "windows" => 6,
        "gnome" => 10,
        _ => 8,
    }
}

fn surface_padding(style: &str) -> u16 {
    match style {
        "macos" => 12,
        "windows" => 6,
        "gnome" => 10,
        _ => 8,
    }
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
        bar = bar.push(launcher(style));
        has_component = true;
    }

    if show_applications {
        if has_component {
            bar = bar.push(separator(style));
        }
        bar = bar.push(applications(compact_icons, style));
        has_component = true;
    }

    if show_workspaces {
        if has_component {
            bar = bar.push(separator(style));
        }
        bar = bar.push(workspaces(style));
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
        bar = bar.push(status_area(style));
    }

    let surface = widget::container(bar.spacing(bar_spacing(style)))
        .padding(surface_padding(style));

    widget::column(vec![])
        .push(widget::text(label).size(10))
        .push(surface)
        .into()
}

fn dock_label(style: &str) -> &'static str {
    match style {
        "macos" => "DOCK · CENTERED",
        "windows" => "TASKBAR · COMPACT",
        "gnome" => "DASH · FLOATING",
        _ => "DOCK · COSMIC",
    }
}

fn dock_preview(config: &Config, clock_text: &str, style: &str) -> Element<'static, Message> {
    let mut contents = widget::row(vec![]).push(launcher(style));
    let mut has_component = true;

    if config.compact_icons || !config.compact_icons {
        if has_component {
            contents = contents.push(separator(style));
        }
        contents = contents.push(applications(config.compact_icons, style));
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
    }

    let dock_surface = widget::container(contents.spacing(bar_spacing(style)))
        .padding(surface_padding(style));

    widget::column(vec![])
        .push(widget::text(dock_label(style)).size(10))
        .push(dock_surface)
        .into()
}

fn style_description(style: &str) -> &'static str {
    match style {
        "macos" => "macOS · spacious controls and centered dock",
        "windows" => "Windows · compact groups and strong separators",
        "gnome" => "GNOME · minimal controls and open spacing",
        _ => "COSMIC · native-inspired controls and spacing",
    }
}

/// Shows panel and dock surfaces. The clock is live; other system
/// integrations will be connected in later stages.
pub fn panel_preview(config: &Config, clock_text: &str) -> Element<'static, Message> {
    let style = config.style.as_str();
    let mut preview = widget::column(vec![])
        .push(widget::text("LAYOUT PREVIEW").size(12))
        .push(widget::text(style_description(style)).size(10));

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
