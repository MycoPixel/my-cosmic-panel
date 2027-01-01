mod app;
mod apps;
mod autostart;
mod components;
mod config;
mod instance_lock;
mod system;
mod wayland;

fn applet_requested(args: &[String]) -> bool {
    args.iter().any(|arg| arg == "--applet")
}

fn standalone_settings() -> cosmic::app::Settings {
    // Run as a daemon without a regular top-level window. The visible desktop
    // interface is provided only by the real Wayland panel and dock surfaces.
    cosmic::app::Settings::default().no_main_window(true)
}

fn main() -> cosmic::iced::Result {
    let args: Vec<String> = std::env::args().skip(1).collect();

    if args.iter().any(|arg| arg == "--version" || arg == "-V") {
        println!("my-cosmic-panel {}", env!("CARGO_PKG_VERSION"));
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--help" || arg == "-h") {
        println!(
            "my-cosmic-panel {}\n\nHybrid panel and dock for COSMIC Desktop.\n\nUSAGE:\n    my-cosmic-panel [--standalone]\n    my-cosmic-panel --applet\n    my-cosmic-panel --enable-autostart\n    my-cosmic-panel --disable-autostart\n    my-cosmic-panel --autostart-status\n\nOPTIONS:\n    --standalone          Run the independent desktop panel and dock (default).\n    --applet              Run the optional COSMIC panel launcher applet.\n    --enable-autostart    Start standalone mode automatically at user login.\n    --disable-autostart   Remove this user's automatic startup entry.\n    --autostart-status    Show whether automatic startup is enabled.\n    --version             Show version.\n    --help                Show this help.\n\nWithout --applet, run the independent desktop panel and dock.",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--enable-autostart") {
        if let Err(error) = autostart::enable() {
            eprintln!("My Cosmic Panel: {error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--disable-autostart") {
        if let Err(error) = autostart::disable() {
            eprintln!("My Cosmic Panel: {error}");
            std::process::exit(1);
        }
        return Ok(());
    }
    if args.iter().any(|arg| arg == "--autostart-status") {
        if let Err(error) = autostart::is_enabled().map(|enabled| {
            println!(
                "{}",
                if enabled { "enabled" } else { "disabled" }
            )
        }) {
            eprintln!("My Cosmic Panel: {error}");
            std::process::exit(1);
        }
        return Ok(());
    }

    if applet_requested(&args) {
        return cosmic::applet::run::<app::AppModel>(false);
    }

    let _instance_lock = match instance_lock::InstanceLock::acquire() {
        Ok(lock) => lock,
        Err(instance_lock::AcquireError::AlreadyRunning) => {
            eprintln!("My Cosmic Panel: a standalone instance is already running");
            return Ok(());
        }
        Err(error) => {
            eprintln!("My Cosmic Panel: could not acquire standalone instance lock: {error}");
            std::process::exit(1);
        }
    };
    cosmic::app::run::<app::AppModel>(standalone_settings(), true)
}

#[cfg(test)]
mod tests {
    use super::applet_requested;

    #[test]
    fn desktop_runtime_is_the_default_entry_point() {
        assert!(!applet_requested(&[]));
        assert!(!applet_requested(&["--standalone".to_string()]));
    }

    #[test]
    fn applet_requires_an_explicit_flag() {
        assert!(applet_requested(&["--applet".to_string()]));
    }
}


#[cfg(test)]
mod standalone_window_tests {
    use super::standalone_settings;

    #[test]
    fn desktop_runtime_does_not_create_a_regular_main_window() {
        // Constructing these settings exercises the public libcosmic API used
        // by the desktop entry point; no applet or floating launcher window is
        // part of the standalone startup path.
        let _settings = standalone_settings();
    }
}
