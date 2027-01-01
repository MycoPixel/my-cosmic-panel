use cosmic::cosmic_config::CosmicConfigEntry;
use cosmic::cosmic_config::cosmic_config_derive::CosmicConfigEntry as CosmicConfigEntryDerive;

#[derive(Debug, Clone, CosmicConfigEntryDerive, PartialEq, Eq)]
#[version = 5]
pub struct Config {
    pub style: String,
    pub mode: String,
    pub show_clock: bool,
    pub show_workspaces: bool,
    pub compact_icons: bool,
    pub auto_hide: bool,
    pub panel_edge: String,
    pub dock_edge: String,
    pub panel_auto_hide: bool,
    pub dock_monitor: String,
    pub panel_monitor: String,
    pub show_running_indicators: bool,
    pub favorites: Vec<String>,
}

impl Default for Config {
    fn default() -> Self {
        Self {
            style: "cosmic".into(),
            mode: "hybrid".into(),
            show_clock: true,
            show_workspaces: true,
            compact_icons: false,
            auto_hide: false,
            panel_edge: "top".into(),
            dock_edge: "bottom".into(),
            panel_auto_hide: false,
            dock_monitor: "active".into(),
            panel_monitor: "active".into(),
            show_running_indicators: true,
            favorites: Vec::new(),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::Config;

    #[test]
    fn dock_edge_defaults_to_bottom() {
        assert_eq!(Config::default().dock_edge, "bottom");
    }
}
