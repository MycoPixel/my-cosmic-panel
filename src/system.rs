//! Live system status indicators backed by Linux sysfs.

use std::fs;
use std::path::Path;

#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct SystemStatus {
    pub battery_percent: Option<u8>,
    pub charging: bool,
    pub network_interface: Option<String>,
    pub network_is_wireless: bool,
}

impl SystemStatus {
    /// Read the current battery and network state from `/sys`.
    pub fn read() -> Self {
        let (network_interface, network_is_wireless) = read_active_network();
        Self {
            battery_percent: read_battery_capacity(),
            charging: read_battery_charging(),
            network_interface,
            network_is_wireless,
        }
    }

    pub fn network_label(&self) -> String {
        match &self.network_interface {
            Some(interface) if self.network_is_wireless => "Wi-Fi".to_string(),
            Some(interface) => format!("Ethernet ({interface})"),
            None => "Offline".to_string(),
        }
    }

    pub fn power_label(&self) -> String {
        match self.battery_percent {
            Some(percent) if self.charging => format!("{percent}% charging"),
            Some(percent) => format!("{percent}%"),
            None if self.charging => "AC".to_string(),
            None => "AC".to_string(),
        }
    }
}

fn read_trimmed(path: &Path) -> Option<String> {
    fs::read_to_string(path)
        .ok()
        .map(|value| value.trim().to_string())
}

fn power_supply_entries() -> Vec<std::path::PathBuf> {
    let Ok(entries) = fs::read_dir("/sys/class/power_supply") else {
        return Vec::new();
    };

    let mut supplies: Vec<_> = entries.filter_map(Result::ok).map(|entry| entry.path()).collect();
    supplies.sort();
    supplies
}

fn is_battery(path: &Path) -> bool {
    match read_trimmed(&path.join("type")) {
        Some(kind) => kind.eq_ignore_ascii_case("battery"),
        None => path
            .file_name()
            .and_then(|name| name.to_str())
            .is_some_and(|name| name.starts_with("BAT")),
    }
}

fn read_battery_capacity() -> Option<u8> {
    for supply in power_supply_entries() {
        if !is_battery(&supply) {
            continue;
        }
        if let Some(capacity) = read_trimmed(&supply.join("capacity"))
            .and_then(|value| value.parse::<u8>().ok())
        {
            return Some(capacity.min(100));
        }
    }
    None
}

fn read_battery_charging() -> bool {
    for supply in power_supply_entries() {
        if !is_battery(&supply) {
            continue;
        }
        if let Some(status) = read_trimmed(&supply.join("status")) {
            if status.eq_ignore_ascii_case("charging") || status.eq_ignore_ascii_case("full") {
                return true;
            }
            if status.eq_ignore_ascii_case("discharging") {
                return false;
            }
        }
    }
    false
}

fn network_entries() -> Vec<(String, std::path::PathBuf)> {
    let Ok(entries) = fs::read_dir("/sys/class/net") else {
        return Vec::new();
    };

    let mut interfaces: Vec<_> = entries
        .filter_map(Result::ok)
        .filter_map(|entry| {
            let name = entry.file_name().to_string_lossy().into_owned();
            if name == "lo" {
                None
            } else {
                Some((name, entry.path()))
            }
        })
        .collect();
    interfaces.sort_by(|a, b| a.0.cmp(&b.0));
    interfaces
}

fn interface_is_up(path: &Path) -> bool {
    if let Some(state) = read_trimmed(&path.join("operstate")) {
        if state == "up" {
            return true;
        }
    }
    read_trimmed(&path.join("carrier")).is_some_and(|carrier| carrier == "1")
}

fn interface_is_wireless(path: &Path) -> bool {
    path.join("wireless").exists() || path.join("phy80211").exists()
}

fn read_active_network() -> (Option<String>, bool) {
    match network_entries()
        .into_iter()
        .find(|(_, path)| interface_is_up(path))
    {
        Some((name, path)) => {
            let wireless = interface_is_wireless(&path);
            (Some(name), wireless)
        }
        None => (None, false),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formats_primary_network_and_battery() {
        let status = SystemStatus {
            battery_percent: Some(83),
            charging: true,
            network_interface: Some("wlan0".into()),
            network_is_wireless: true,
        };
        assert_eq!(status.network_label(), "Wi-Fi");
        assert_eq!(status.power_label(), "83% charging");
    }

    #[test]
    fn formats_wired_and_offline_network() {
        let wired = SystemStatus {
            battery_percent: None,
            charging: false,
            network_interface: Some("eth0".into()),
            network_is_wireless: false,
        };
        assert_eq!(wired.network_label(), "Ethernet (eth0)");
        assert_eq!(wired.power_label(), "AC");

        let offline = SystemStatus::default();
        assert_eq!(offline.network_label(), "Offline");
        assert_eq!(offline.power_label(), "AC");
    }
}
