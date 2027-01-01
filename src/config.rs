use cosmic::cosmic_config::CosmicConfigEntry;
use cosmic::cosmic_config::cosmic_config_derive::CosmicConfigEntry as CosmicConfigEntryDerive;

#[derive(Debug, Clone, CosmicConfigEntryDerive, PartialEq, Eq)]
#[version = 3]
pub struct Config {
    pub style: String,
    pub mode: String,
    pub show_clock: bool,
    pub show_workspaces: bool,
    pub compact_icons: bool,
    #[serde(default)]
    pub auto_hide: bool,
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
            favorites: Vec::new(),
        }
    }
}
