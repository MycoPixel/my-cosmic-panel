//! Discovery of installed applications through FreeDesktop desktop entries.

/// Return the names of launchable applications registered on this system.
///
/// libcosmic uses the standard FreeDesktop application directories and
/// filters entries marked as hidden or otherwise unavailable.
pub fn discover_installed_applications() -> Vec<String> {
    let locales = cosmic::desktop::fde::get_languages_from_env();

    let mut applications: Vec<String> = cosmic::desktop::load_applications(&locales, false, None)
        .map(|entry| entry.name)
        .filter(|name| !name.trim().is_empty())
        .collect();

    applications.sort_by_key(|name| name.to_lowercase());
    applications.dedup();
    applications
}
