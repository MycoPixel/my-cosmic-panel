use std::path::PathBuf;
use std::time::{SystemTime, UNIX_EPOCH};

const AUTOSTART_FILE: &str = "my-cosmic-panel.desktop";

fn config_home() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
        let path = PathBuf::from(path);
        if path.is_absolute() {
            return Ok(path);
        }
        return Err("XDG_CONFIG_HOME must be an absolute path".to_string());
    }

    let home = std::env::var_os("HOME")
        .map(PathBuf::from)
        .ok_or_else(|| "HOME is not set and XDG_CONFIG_HOME is unavailable".to_string())?;
    if !home.is_absolute() {
        return Err("HOME must be an absolute path".to_string());
    }
    Ok(home.join(".config"))
}

pub fn path() -> Result<PathBuf, String> {
    Ok(config_home()?.join("autostart").join(AUTOSTART_FILE))
}

pub fn is_enabled() -> Result<bool, String> {
    Ok(path()?.is_file())
}

pub fn enable() -> Result<PathBuf, String> {
    let path = path()?;
    let directory = path
        .parent()
        .ok_or_else(|| "Could not determine the autostart directory".to_string())?;
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("Could not create {}: {error}", directory.display()))?;

    let nonce = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|error| format!("System clock error: {error}"))?
        .as_nanos();
    let temporary = directory.join(format!(
        ".{AUTOSTART_FILE}.{}-{nonce}.tmp",
        std::process::id()
    ));
    let contents = "[Desktop Entry]\nType=Application\nName=My Cosmic Panel\nComment=Start the configured My Cosmic Panel desktop surfaces\nExec=my-cosmic-panel --standalone\nTerminal=false\nX-GNOME-Autostart-enabled=true\n";

    std::fs::write(&temporary, contents)
        .map_err(|error| {
            format!("Could not write {}: {error}", temporary.display())
        })?;
    if let Err(error) = std::fs::rename(&temporary, &path) {
        let _ = std::fs::remove_file(&temporary);
        return Err(format!("Could not activate {}: {error}", path.display()));
    }
    println!("Autostart enabled: {}", path.display());
    Ok(path)
}

pub fn disable() -> Result<(), String> {
    let path = path()?;
    match std::fs::remove_file(&path) {
        Ok(()) => println!("Autostart disabled: {}", path.display()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("Autostart is already disabled");
        }
        Err(error) => return Err(format!("Could not remove {}: {error}", path.display())),
    }
    Ok(())
}
