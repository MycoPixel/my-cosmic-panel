//! Discovery of installed applications and their desktop-themed icons.

use cosmic::desktop::IconSourceExt;

/// An installed application with its localized name and resolved icon.
pub struct InstalledApplication {
    pub name: String,
    pub desktop_file: std::path::PathBuf,
    pub icon: cosmic::widget::icon::Handle,
}

impl InstalledApplication {
    pub fn matches_app_id(&self, app_id: &str) -> bool {
        desktop_id_matches(&self.desktop_file, app_id)
    }
}

pub fn desktop_id_from_path(path: &std::path::Path) -> String {
    path.file_stem()
        .and_then(|name| name.to_str())
        .unwrap_or_default()
        .to_lowercase()
}

pub fn desktop_id_matches(path: &std::path::Path, app_id: &str) -> bool {
    let desktop_id = desktop_id_from_path(path);
    let app_id = app_id.trim().trim_end_matches(".desktop").to_lowercase();
    if desktop_id.is_empty() || app_id.is_empty() {
        return false;
    }
    desktop_id == app_id
        || app_id.ends_with(&format!(".{desktop_id}"))
        || desktop_id.ends_with(&format!(".{app_id}"))
}

/// Return launchable applications registered on this system.
pub fn discover_installed_applications() -> Vec<InstalledApplication> {
    let locales = cosmic::desktop::fde::get_languages_from_env();

    let mut applications: Vec<InstalledApplication> =
        cosmic::desktop::load_applications(&locales, false, None)
            .filter_map(|entry| {
                let desktop_file = entry.path?;
                Some(InstalledApplication {
                    name: entry.name,
                    desktop_file,
                    icon: entry.icon.as_cosmic_icon(),
                })
            })
            .filter(|application| !application.name.trim().is_empty())
            .collect();

    applications.sort_by_key(|application| application.name.to_lowercase());
    applications.dedup_by(|a, b| a.desktop_file == b.desktop_file);
    applications
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::Path;

    #[test]
    fn matches_desktop_ids_case_insensitively() {
        let path = Path::new("/usr/share/applications/org.gnome.Nautilus.desktop");
        assert_eq!(desktop_id_from_path(path), "org.gnome.nautilus");
        assert!(desktop_id_matches(path, "org.gnome.Nautilus"));
        assert!(desktop_id_matches(path, "nautilus"));
        assert!(desktop_id_matches(path, "org.gnome.nautilus.desktop"));
        assert!(!desktop_id_matches(path, "org.gnome.Calculator"));
    }
}
