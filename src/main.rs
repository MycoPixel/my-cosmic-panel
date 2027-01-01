mod app;
mod apps;
mod autostart;
mod components;
mod config;
mod instance_lock;
mod system;
mod wayland;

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

    if args.iter().any(|arg| arg == "--standalone") {
        let _instance_lock = match instance_lock::InstanceLock::acquire() {
            Ok(lock) => lock,
            Err(instance_lock::AcquireError::AlreadyRunning) => {
                eprintln!("My Cosmic Panel: a standalone instance is already running");
                return Ok(());
            }
            Err(error) => {
                eprintln!(
                    "My Cosmic Panel: could not acquire standalone instance lock: {error}"
                );
                std::process::exit(1);
            }
        };
        return cosmic::app::run::<app::AppModel>(cosmic::app::Settings::default(), true);
    }

    cosmic::applet::run::<app::AppModel>(false)
}
