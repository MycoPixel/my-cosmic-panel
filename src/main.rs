mod app;
mod apps;
mod config;
mod components;
mod system;
mod wayland;

use std::path::PathBuf;

const AUTOSTART_FILE: &str = "my-cosmic-panel.desktop";

fn config_home() -> Result<PathBuf, String> {
    if let Some(path) = std::env::var_os("XDG_CONFIG_HOME") {
        let path = PathBuf::from(path);
        if path.is_absolute() {
            return Ok(path);
        }
        return Err("XDG_CONFIG_HOME must be an absolute path".to_string());
    }
    std::env::var_os("HOME")
        .map(PathBuf::from)
        .map(|home| home.join(".config"))
        .ok_or_else(|| "HOME is not set and XDG_CONFIG_HOME is unavailable".to_string())
}

fn autostart_path() -> Result<PathBuf, String> {
    Ok(config_home()?.join("autostart").join(AUTOSTART_FILE))
}

fn enable_autostart() -> Result<(), String> {
    let path = autostart_path()?;
    let directory = path
        .parent()
        .ok_or_else(|| "Could not determine the autostart directory".to_string())?;
    std::fs::create_dir_all(directory)
        .map_err(|error| format!("Could not create {}: {error}", directory.display()))?;
    let contents = "[Desktop Entry]\nType=Application\nName=My Cosmic Panel\nComment=Start the configured My Cosmic Panel desktop surfaces\nExec=my-cosmic-panel --standalone\nTerminal=false\nX-GNOME-Autostart-enabled=true\n";
    let temporary = path.with_extension("desktop.tmp");
    std::fs::write(&temporary, contents)
        .map_err(|error| format!("Could not write {}: {error}", temporary.display()))?;
    std::fs::rename(&temporary, &path)
        .map_err(|error| format!("Could not activate {}: {error}", path.display()))?;
    println!("Autostart enabled: {}", path.display());
    Ok(())
}

fn disable_autostart() -> Result<(), String> {
    let path = autostart_path()?;
    match std::fs::remove_file(&path) {
        Ok(()) => println!("Autostart disabled: {}", path.display()),
        Err(error) if error.kind() == std::io::ErrorKind::NotFound => {
            println!("Autostart is already disabled");
        }
        Err(error) => return Err(format!("Could not remove {}: {error}", path.display())),
    }
    Ok(())
}

fn show_autostart_status() -> Result<(), String> {
    let path = autostart_path()?;
    if path.is_file() {
        println!("enabled ({})", path.display());
    } else {
        println!("disabled ({})", path.display());
    }
    Ok(())
}

fn main() -> cosmic::iced::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("my-cosmic-panel {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "my-cosmic-panel {}\n\nHybrid panel and dock for COSMIC Desktop.\n\nUSAGE:\n    my-cosmic-panel [--standalone]\n    my-cosmic-panel --enable-autostart\n    my-cosmic-panel --disable-autostart\n    my-cosmic-panel --autostart-status\n\nOPTIONS:\n    --standalone          Run as a desktop application and restore configured panel/dock surfaces.\n    --enable-autostart    Start standalone mode automatically at user login.\n    --disable-autostart   Remove this user's automatic startup entry.\n    --autostart-status    Show whether automatic startup is enabled.\n    --version             Show version.\n    --help                Show this help.\n\nWithout --standalone, run as a COSMIC panel applet.",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--enable-autostart") {
        if let Err(error) = enable_autostart() {
            eprintln!("My Cosmic Panel: {error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--disable-autostart") {
        if let Err(error) = disable_autostart() {
            eprintln!("My Cosmic Panel: {error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--autostart-status") {
        if let Err(error) = show_autostart_status() {
            eprintln!("My Cosmic Panel: {error}");
            std::process::exit(1);
        }
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--standalone") {
        return cosmic::app::run::<app::AppModel>(cosmic::app::Settings::default(), true);
    }

    cosmic::applet::run::<app::AppModel>(false)
}
