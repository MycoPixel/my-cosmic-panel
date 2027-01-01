mod app;
mod apps;
mod config;
mod components;
mod system;
mod wayland;

fn main() -> cosmic::iced::Result {
    if let Some(arg) = std::env::args().nth(1) {
        match arg.as_str() {
            "--version" | "-V" => {
                println!("my-cosmic-panel {}", env!("CARGO_PKG_VERSION"));
                return Ok(());
            }
            "--help" | "-h" => {
                println!(
                    "my-cosmic-panel {}\n\nHybrid panel and dock applet for COSMIC Desktop.\n\nUSAGE:\n    my-cosmic-panel [--version] [--help]\n\nWhen started without arguments, the applet registers with the COSMIC panel.",
                    env!("CARGO_PKG_VERSION")
                );
                return Ok(());
            }
            _ => {}
        }
    }

    cosmic::applet::run::<app::AppModel>(())
}
