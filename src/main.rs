mod app;
mod apps;
mod config;
mod components;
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
            "my-cosmic-panel {}\n\nHybrid panel and dock for COSMIC Desktop.\n\nUSAGE:\n    my-cosmic-panel [--standalone]\n\nOPTIONS:\n    --standalone    Run as a desktop application and restore configured panel/dock surfaces.\n    --version       Show version.\n    --help          Show this help.\n\nWithout --standalone, run as a COSMIC panel applet.",
            env!("CARGO_PKG_VERSION")
        );
        return Ok(());
    }

    if args.iter().any(|arg| arg == "--standalone") {
        return cosmic::app::run::<app::AppModel>(cosmic::app::Settings::default(), true);
    }

    cosmic::applet::run::<app::AppModel>(false)
}
