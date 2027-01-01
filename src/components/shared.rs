use crate::app::Message;
use cosmic::{widget, Element};

pub(crate) fn launcher(style: &str) -> Element<'static, Message> {
    let label = match style {
        "macos" => "◉",
        "windows" => "⊞ Start",
        "gnome" => "Activities",
        _ => "Launcher",
    };
    widget::text(label).size(11).into()
}

pub(crate) fn applications(compact_icons: bool, style: &str) -> Element<'static, Message> {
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

pub(crate) fn workspaces(style: &str) -> Element<'static, Message> {
    let label = match style {
        "macos" => "●  ○  ○",
        "windows" => "1  │  2  │  3",
        "gnome" => "1     2     3",
        _ => "Workspace 1 · 2 · 3",
    };
    widget::text(label).size(11).into()
}

pub(crate) fn clock(time: &str) -> Element<'static, Message> {
    widget::text(time.to_string()).size(11).into()
}

pub(crate) fn status_area(style: &str) -> Element<'static, Message> {
    let label = match style {
        "macos" => "◖ Wi-Fi   ◕ Battery",
        "windows" => "Wi-Fi  │  Battery",
        "gnome" => "Wi-Fi     Battery",
        _ => "Network · Power",
    };
    widget::text(label).size(11).into()
}

pub(crate) fn separator(style: &str) -> Element<'static, Message> {
    let symbol = match style {
        "macos" => "•",
        "gnome" => "·",
        "windows" => "│",
        _ => "│",
    };
    widget::text(symbol).size(12).into()
}

pub(crate) fn bar_spacing(style: &str) -> u16 {
    match style {
        "macos" => 12,
        "windows" => 6,
        "gnome" => 10,
        _ => 8,
    }
}

pub(crate) fn surface_padding(style: &str) -> u16 {
    match style {
        "macos" => 12,
        "windows" => 6,
        "gnome" => 10,
        _ => 8,
    }
}

pub(crate) fn style_description(style: &str) -> &'static str {
    match style {
        "macos" => "macOS · spacious controls and centered dock",
        "windows" => "Windows · compact groups and strong separators",
        "gnome" => "GNOME · minimal controls and open spacing",
        _ => "COSMIC · native-inspired controls and spacing",
    }
}
