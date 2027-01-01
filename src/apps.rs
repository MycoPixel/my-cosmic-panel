//! Discovery of installed applications and their desktop-themed icons.

use cosmic::desktop::IconSourceExt;

/// An installed application with its localized name and resolved icon.
pub struct InstalledApplication {
    pub name: String,
    pub desktop_file: std::path::PathBuf,
    pub icon: cosmic::widget::icon::Handle,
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
    applications.dedup_by(|a, b| a.name.eq_ignore_ascii_case(&b.name));
    applications
}
