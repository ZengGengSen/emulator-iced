pub mod app;
pub mod devices;
pub mod messages;
pub mod model;
pub mod ui;

use iced::Size;

fn main() -> iced::Result {
    iced::application(app::REmu::default, app::REmu::update, app::REmu::view)
        .window_size(Size::new(1200.0, 800.0))
        .run()
}
