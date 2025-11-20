use crate::messages::Message;
use iced::widget::{button, row, rule, space, text};
use iced::{Element, Length};

pub fn view_top_bar<'a>(title: String, paused: bool) -> Element<'a, Message> {
    let power_on_btn = button(text("Power ON")).on_press(Message::PowerOn);
    let power_off_btn = button(text("Power OFF")).on_press(Message::PowerOff);
    let reset_btn = button(text("Reset")).on_press(Message::Reset);
    let pause_btn =
        button(text(if paused { "Resume" } else { "Pause" })).on_press(Message::TogglePause);

    row![
        text("Emulator Control").size(20),
        rule::vertical(10),
        text(title),
        space::horizontal(),
        row![power_on_btn, power_off_btn, reset_btn, pause_btn,].spacing(10)
    ]
    .width(Length::Fill)
    .height(Length::Fixed(40.0))
    .into()
}
