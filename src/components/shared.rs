use crate::app::Message;
use crate::apps::InstalledApplication;
use crate::system::SystemStatus;
use crate::wayland::{WindowInfo, WorkspaceInfo};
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
    windows: &[WindowInfo],
    show_running_indicators: bool,
    vertical: bool,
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

    let mut items: Vec<Element<'static, Message>> = Vec::new();
    let mut count = 0;

    for application in visible {
        let icon = widget::icon::icon(application.icon.clone()).size(icon_size);
        let running = windows
            .iter()
            .filter(|window| application.matches_app_id(&window.app_id))
            .collect::<Vec<_>>();

        let mut button_content = widget::column(vec![]).spacing(1);
        if compact_icons {
            button_content = button_content.push(icon);
        } else {
            button_content = button_content
                .push(icon)
                .push(widget::text(application.name.clone()).size(9));
        }
        if show_running_indicators && !running.is_empty() {
            let active = running.iter().any(|window| window.active);
            let indicator = if running.len() > 1 {
                format!("{} {}", if active { "●" } else { "○" }, running.len())
            } else if active {
                "●".to_string()
            } else {
                "○".to_string()
            };
            button_content = button_content.push(widget::text(indicator).size(8));
        }

        let button = widget::button::custom(button_content)
            .on_press(Message::LaunchApplication(application.desktop_file.clone()));
        items.push(button.into());
        count += 1;
    }

    if count == 0 {
        widget::text(if installed_applications.is_empty() {
            "No applications found"
        } else {
            "Pin applications below to add them to the dock"
        })
        .size(11)
        .into()
    } else if vertical {
        let mut column = widget::column(vec![]).spacing(spacing);
        for item in items {
            column = column.push(item);
        }
        column.into()
    } else {
        let mut row = widget::row(vec![]).spacing(spacing);
        for item in items {
            row = row.push(item);
        }
        row.into()
    }
}

pub(crate) fn workspaces(
    style: &str,
    workspaces: &[WorkspaceInfo],
    vertical: bool,
) -> Element<'static, Message> {
    if workspaces.is_empty() {
        return widget::text("Workspaces unavailable").size(11).into();
    }

    let mut items: Vec<Element<'static, Message>> = Vec::new();
    for (index, workspace) in workspaces.iter().enumerate() {
        let name = if workspace.name.trim().is_empty() {
            format!("{}", index + 1)
        } else {
            workspace.name.clone()
        };
        let label = match style {
            "macos" => {
                if workspace.active {
                    format!("● {name}")
                } else {
                    format!("○ {name}")
                }
            }
            "windows" => format!("{name}"),
            "gnome" => name,
            _ => {
                if workspace.active {
                    format!("● {name}")
                } else {
                    format!("○ {name}")
                }
            }
        };

        let button: Element<'static, Message> = if workspace.can_activate && !workspace.active {
            widget::button::text(label)
                .on_press(Message::ActivateWorkspace(workspace.id))
                .padding([2, 6])
                .into()
        } else if workspace.active {
            widget::button::suggested(label).padding([2, 6]).into()
        } else {
            widget::button::text(label).padding([2, 6]).into()
        };
        items.push(button);
    }

    if vertical {
        let mut column = widget::column(vec![]).spacing(4);
        for item in items {
            column = column.push(item);
        }
        column.into()
    } else {
        let mut row = widget::row(vec![]).spacing(4);
        for item in items {
            row = row.push(item);
        }
        row.into()
    }
}

pub(crate) fn clock(time: &str) -> Element<'static, Message> {
    widget::text(time.to_string()).size(11).into()
}

pub(crate) fn status_area(style: &str, status: &SystemStatus) -> Element<'static, Message> {
    let network = status.network_label();
    let power = status.power_label();
    let label = match style {
        "macos" => format!("◖ {network}   ◕ {power}"),
        "windows" => format!("{network}  │  {power}"),
        "gnome" => format!("{network}     {power}"),
        _ => format!("{network} · {power}"),
    };
    widget::text(label).size(11).into()
}

pub(crate) fn separator(style: &str, vertical: bool) -> Element<'static, Message> {
    let symbol = if vertical {
        "─"
    } else {
        match style {
            "macos" => "•",
            "gnome" => "·",
            "windows" => "│",
            _ => "│",
        }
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
