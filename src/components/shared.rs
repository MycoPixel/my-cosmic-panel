use crate::{app::Message, apps::InstalledApplication};
use cosmic::{widget, Element};

pub(crate) fn launcher(style: &str) -> Element<'static, Message> {
    let label = match style {
        "macos" => "◉",
        "windows" => "⊞ Start",
        "gnome" => "Activities",
        _ => "Launcher",
    };
    widget::button::text(label)
        .on_press(Message::TogglePopup)
        .into()
}

pub(crate) fn applications(
    installed_applications: &[InstalledApplication],
    compact_icons: bool,
    style: &str,
    favorites: &[String],
) -> Element<'static, Message> {
    // Follow the order chosen by the user in the favorites list, and do not
    // silently hide pinned applications when the dock contains more than six.
    let visible = favorites.iter().filter_map(|favorite| {
        installed_applications.iter().find(|application| {
            application.desktop_file.to_string_lossy() == favorite.as_str()
        })
    });

    let spacing = match style {
        "macos" => 10,
        "windows" => 5,
        "gnome" => 8,
        _ => 7,
    };
    let icon_size = match (style, compact_icons) {
        ("macos", true) => 34,
        ("windows", true) => 26,
        ("gnome", true) => 30,
        (_, true) => 28,
        ("macos", false) => 26,
        ("windows", false) => 20,
        ("gnome", false) => 24,
        (_, false) => 22,
    };

    let mut row = widget::row(vec![]).spacing(spacing);
    let mut count = 0;

    for application in visible {
        let icon = widget::icon::icon(application.icon.clone()).size(icon_size);

        let content: Element<'static, Message> = if compact_icons {
            icon.into()
        } else {
            widget::column(vec![])
                .push(icon)
                .push(widget::text(application.name.clone()).size(9))
                .spacing(2)
                .into()
        };
        let button = widget::button::custom(content)
            .on_press(Message::LaunchApplication(application.desktop_file.clone()));
        row = row.push(button);
        count += 1;
    }

    if count == 0 {
        widget::text(if installed_applications.is_empty() { "No applications found" } else { "Pin applications below to add them to the dock" }).size(11).into()
    } else {
        row.into()
    }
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
