use crate::messages::Message;
use iced::widget::{checkbox, column, container, row, rule, scrollable, space, text, text_input};
use iced::{Element, Length};

pub fn view_console<'a>(log_lines: &'a [String], command_input: &'a str) -> Element<'a, Message> {
    let console_output = {
        let mut col = column![];
        for line in log_lines {
            col = col.push(text(line).size(14));
        }
        scrollable(col).height(Length::Fill)
    };

    let console_input = text_input("Enter debug command...", command_input)
        .on_input(Message::CommandChanged)
        .on_submit(Message::CommandSubmitted)
        .padding(8);

    container(
        column![
            row![
                text("Console").size(16),
                space::horizontal(),
                checkbox("Autoscroll (TODO)", false).on_toggle(|_| Message::CommandSubmitted)
            ],
            rule::horizontal(10),
            console_output,
            console_input
        ]
        .spacing(8)
        .padding(8),
    )
    .height(Length::Fixed(200.0))
    .into()
}
