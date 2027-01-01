mod app;
mod apps;
mod config;
mod components;

fn main() -> cosmic::iced::Result {
    cosmic::applet::run::<app::AppModel>(())
}
