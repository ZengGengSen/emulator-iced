use crate::devices::PowerState;
use iced::widget::{container, text};
use iced::{Element, Length};

pub fn view_center_screen(
    power: PowerState,
    paused: bool,
) -> Element<'static, crate::messages::Message> {
    container(
        container(text(screen_status_text(power, paused)))
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(12),
    )
    .width(Length::Fill)
    .height(Length::Fill)
    .padding(8)
    .into()
}

fn screen_status_text(power: PowerState, paused: bool) -> String {
    match (power, paused) {
        (PowerState::Off, _) => "POWER OFF\nLoad a ROM and press Power ON".into(),
        (PowerState::On, false) => "RUNNING\n(Connect to emulator core to render frames)".into(),
        (PowerState::On, true) => "PAUSED\nPress Resume to continue".into(),
    }
}
