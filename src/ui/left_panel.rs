use crate::messages::Message;
use crate::model::Brand;
use iced::widget::{button, column, container, row, scrollable, text};
use iced::{Element, Length};

pub fn view_left_panel<'a>(
    brands: &'a [Brand],
    expanded_brands: &std::collections::BTreeSet<usize>,
    selected_brand: Option<usize>,
    selected_model: Option<usize>,
) -> Element<'a, Message> {
    let mut brand_list = column!().spacing(4);

    for (b_idx, brand) in brands.iter().enumerate() {
        let expand = expanded_brands.contains(&b_idx);
        let brand_row = row![
            text(if expand { "▾" } else { "▸" }).width(Length::Fixed(16.0)),
            text(&brand.name).size(16)
        ]
        .spacing(6);

        let brand_button = button(brand_row)
            .width(Length::Fill)
            .on_press(Message::ToggleBrand(b_idx));
        brand_list = brand_list.push(brand_button);

        if expand {
            let mut models_col = column!().spacing(2);
            for (m_idx, model) in brand.models.iter().enumerate() {
                let is_selected = selected_brand == Some(b_idx) && selected_model == Some(m_idx);
                let model_label = if is_selected {
                    format!("• {}", model.name)
                } else {
                    model.name.clone()
                };

                let model_button = button(text(model_label))
                    .on_press(Message::SelectModel(b_idx, m_idx))
                    .width(Length::Fill);
                models_col = models_col.push(model_button);
            }
            brand_list = brand_list.push(models_col);
        }
    }

    container(scrollable(brand_list))
        .width(Length::Fixed(260.0))
        .padding(8)
        .into()
}
