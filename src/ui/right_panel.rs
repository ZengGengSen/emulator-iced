use crate::devices::{ALL_EXPANSION_DEVICES, ALL_INPUT_DEVICES};
use crate::messages::Message;
use crate::model::{ExpansionPort, InputPort};
use iced::widget::{column, container, pick_list, row, rule, scrollable, text};
use iced::{Element, Length};
use std::path::PathBuf;

pub fn view_right_panel<'a>(
    cartridge_path: Option<&'a PathBuf>,
    input_ports: &'a [InputPort],
    expansion_ports: &'a [ExpansionPort],
) -> Element<'a, Message> {
    let cartridge_row = {
        let load_btn =
            iced::widget::button(text("Load ROM...")).on_press(Message::LoadCartridgeClicked);
        let eject_btn = iced::widget::button(text("Eject")).on_press(Message::EjectCartridge);
        let path_text = text(
            cartridge_path
                .map(|p| p.display().to_string())
                .unwrap_or_else(|| "No cartridge loaded".into()),
        )
        .size(14);

        column![
            text("Cartridge").size(16),
            row![path_text].wrap(),
            row![load_btn, eject_btn].spacing(8),
            rule::horizontal(10)
        ]
        .spacing(8)
    };

    let input_ports_view = {
        let mut col = column![text("Input Devices").size(16)].spacing(8);
        for (i, port) in input_ports.iter().enumerate() {
            col = col.push(
                row![
                    text(&port.name).width(Length::Fixed(160.0)),
                    pick_list(&ALL_INPUT_DEVICES[..], Some(port.selected), move |d| {
                        Message::InputPortChanged(i, d)
                    })
                    .width(Length::Fill)
                ]
                .spacing(8),
            );
        }
        col.push(rule::horizontal(10))
    };

    let expansion_ports_view = {
        let mut col = column![text("Expansion").size(16)].spacing(8);
        for (i, port) in expansion_ports.iter().enumerate() {
            col = col.push(
                row![
                    text(&port.name).width(Length::Fixed(160.0)),
                    pick_list(&ALL_EXPANSION_DEVICES[..], Some(port.selected), move |d| {
                        Message::ExpansionPortChanged(i, d)
                    })
                    .width(Length::Fill)
                ]
                .spacing(8),
            );
        }
        col
    };

    container(scrollable(
        column![cartridge_row, input_ports_view, expansion_ports_view].spacing(12),
    ))
    .width(Length::Fixed(340.0))
    .into()
}
