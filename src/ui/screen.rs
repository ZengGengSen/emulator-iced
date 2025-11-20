use iced::widget::image;
use iced::widget::{canvas, canvas::Program};
use iced::{Radians, Size, border, mouse};
use iced::{Rectangle, Renderer, Theme};
use std::sync::{Arc, Mutex};

pub struct Screen {
    pub width: u32,
    pub height: u32,
    pub pixels: Arc<Mutex<Vec<u8>>>, // RGBA8 (width * height * 4)
    pub integer_scale: Option<u32>,  // Some(n) 用固定整数倍；None 自动适配容器内最大整数倍
    pub nearest: bool,               // 最近邻采样
}

impl<Message> Program<Message> for Screen {
    type State = ();

    fn draw(
        &self,
        _state: &Self::State,
        renderer: &Renderer,
        _theme: &Theme,
        bounds: Rectangle,
        _cursor: mouse::Cursor,
    ) -> Vec<canvas::Geometry> {
        let mut frame = canvas::Frame::new(renderer, bounds.size());

        let (dw, dh, dx, dy) = {
            let w = self.width as f32;
            let h = self.height as f32;
            let max_scale_w = (bounds.width / w).floor().max(1.0);
            let max_scale_h = (bounds.height / h).floor().max(1.0);
            let scale = if let Some(s) = self.integer_scale {
                s.max(1) as f32
            } else {
                max_scale_w.min(max_scale_h).max(1.0)
            };
            let dw = (w * scale).min(bounds.width).max(1.0);
            let dh = (h * scale).min(bounds.height).max(1.0);
            let dx = (bounds.width - dw) * 0.5;
            let dy = (bounds.height - dh) * 0.5;
            (dw, dh, dx, dy)
        };

        let handle = {
            let pixels = self.pixels.lock().unwrap();
            image::Handle::from_rgba(self.width, self.height, pixels.clone())
        };

        let image = canvas::Image {
            handle,
            filter_method: if self.nearest {
                image::FilterMethod::Nearest
            } else {
                image::FilterMethod::Linear
            },
            rotation: Radians(0.0),
            opacity: 1.0,
            snap: false,
            border_radius: border::Radius::default(),
        };

        frame.fill_rectangle(
            iced::Point::ORIGIN,
            Size::new(bounds.width, bounds.height),
            iced::Color::BLACK,
        );
        frame.draw_image(
            Rectangle {
                x: dx,
                y: dy,
                width: dw,
                height: dh,
            },
            image,
        );
        vec![frame.into_geometry()]
    }
}

pub fn view_screen<'a, Message: 'a>(
    width: u32,
    height: u32,
    pixels: Arc<Mutex<Vec<u8>>>,
    integer_scale: Option<u32>,
    nearest: bool,
) -> iced::Element<'a, Message> {
    let program = Screen {
        width,
        height,
        pixels,
        integer_scale,
        nearest,
    };
    canvas(program)
        .width(iced::Length::Fixed(
            (width * integer_scale.unwrap_or(0)) as f32,
        ))
        .height(iced::Length::Fixed(
            (height * integer_scale.unwrap_or(0)) as f32,
        ))
        .into()
}
