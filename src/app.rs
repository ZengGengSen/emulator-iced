use crate::devices::{ExpansionDevice, InputDevice, PowerState};
use crate::messages::Message;
use crate::model::{Brand, ExpansionPort, InputPort, sample_catalog};
use crate::ui::{console, left_panel, right_panel, screen, top_bar};
use iced::widget::{column, container, row};
use iced::{Element, Length, Task};
use log::info;
use std::collections::BTreeSet;
use std::path::PathBuf;
use std::sync::{Arc, Mutex};

#[derive(Debug, Clone)]
pub struct REmu {
    // Catalog
    brands: Vec<Brand>,
    expanded_brands: BTreeSet<usize>,
    selected_brand: Option<usize>,
    selected_model: Option<usize>,

    // Screen
    video_w: u32,
    video_h: u32,
    video_pixels: Arc<Mutex<Vec<u8>>>,
    video_nearest: bool,
    video_integer_scale: Option<u32>,

    // Machine state
    power: PowerState,
    paused: bool,

    // Parameters
    cartridge_path: Option<PathBuf>,
    input_ports: Vec<InputPort>,
    expansion_ports: Vec<ExpansionPort>,

    // Console
    log_lines: Vec<String>,
    command_input: String,
}

impl Default for REmu {
    fn default() -> Self {
        let brands = sample_catalog();

        let input_ports = vec![
            InputPort {
                name: "Controller Port 1".into(),
                selected: InputDevice::Gamepad,
            },
            InputPort {
                name: "Controller Port 2".into(),
                selected: InputDevice::None,
            },
        ];

        let expansion_ports = vec![
            ExpansionPort {
                name: "Expansion Port A".into(),
                selected: ExpansionDevice::None,
            },
            ExpansionPort {
                name: "Expansion Port B".into(),
                selected: ExpansionDevice::None,
            },
        ];

        Self {
            brands,
            expanded_brands: BTreeSet::new(),
            selected_brand: None,
            selected_model: None,

            video_w: 256,
            video_h: 240,
            video_pixels: Arc::new(Mutex::new(vec![0; 256 * 240 * 4])),
            video_nearest: false,
            video_integer_scale: Some(2),

            power: PowerState::Off,
            paused: false,
            cartridge_path: None,
            input_ports,
            expansion_ports,
            log_lines: vec!["Console ready.".into()],
            command_input: String::new(),
        }
    }
}

impl REmu {
    pub fn update(&mut self, msg: Message) -> Task<Message> {
        match msg {
            Message::ToggleBrand(idx) => {
                if self.expanded_brands.contains(&idx) {
                    self.expanded_brands.remove(&idx);
                } else {
                    self.expanded_brands.insert(idx);
                }
            }
            Message::SelectModel(brand_idx, model_idx) => {
                self.selected_brand = Some(brand_idx);
                self.selected_model = Some(model_idx);
                let brand = &self.brands[brand_idx].name;
                let model = &self.brands[brand_idx].models[model_idx].name;
                info!("Selected machine: {} / {}", brand, model);
            }

            Message::PowerOn => {
                if self.power == PowerState::Off {
                    self.power = PowerState::On;
                    self.paused = false;
                    info!("Power ON");
                }
            }
            Message::PowerOff => {
                if self.power == PowerState::On {
                    self.power = PowerState::Off;
                    self.paused = false;
                    info!("Power OFF");
                }
            }
            Message::TogglePause => {
                if self.power == PowerState::On {
                    self.paused = !self.paused;
                    info!("{}", if self.paused { "Paused" } else { "Resumed" });
                }
            }
            Message::Reset => {
                if self.power == PowerState::On {
                    info!("Reset");
                } else {
                    info!("Reset ignored (power is off)");
                }
            }

            Message::LoadCartridgeClicked => {
                return Task::perform(
                    async {
                        rfd::FileDialog::new()
                            .add_filter("ROM", &["nes", "sfc", "smc", "gb", "gbc", "gba", "bin"])
                            .pick_file()
                    },
                    Message::CartridgePicked,
                );
            }
            Message::CartridgePicked(p) => {
                if let Some(path) = p {
                    self.cartridge_path = Some(path.clone());
                    info!("Cartridge loaded: {}", path.display());
                } else {
                    info!("Cartridge selection canceled");
                }
            }
            Message::EjectCartridge => {
                if self.cartridge_path.is_some() {
                    info!("Cartridge ejected");
                }
                self.cartridge_path = None;
            }

            Message::InputPortChanged(idx, device) => {
                if let Some(port) = self.input_ports.get_mut(idx) {
                    port.selected = device;
                    info!("{} -> {}", port.name, port.selected);
                }
            }
            Message::ExpansionPortChanged(idx, device) => {
                if let Some(port) = self.expansion_ports.get_mut(idx) {
                    port.selected = device;
                    info!("{} -> {}", port.name, port.selected);
                }
            }

            Message::CommandChanged(s) => {
                self.command_input = s;
            }
            Message::CommandSubmitted => {
                if !self.command_input.trim().is_empty() {
                    let cmd = self.command_input.trim().to_string();
                    info!("> {}", cmd);
                    self.command_input.clear();
                }
            }
        }
        Task::none()
    }

    pub fn view(&self) -> Element<'_, Message> {
        // Top toolbar
        let title = match (self.selected_brand, self.selected_model) {
            (Some(b), Some(m)) => format!(
                "{} / {}",
                self.brands[b].name, self.brands[b].models[m].name
            ),
            _ => "No machine selected".into(),
        };

        let top = top_bar::view_top_bar(title.clone(), self.paused);
        let left = left_panel::view_left_panel(
            &self.brands,
            &self.expanded_brands,
            self.selected_brand,
            self.selected_model,
        );

        let screen = screen::view_screen(
            self.video_w,
            self.video_h,
            self.video_pixels.clone(),
            self.video_integer_scale,
            self.video_nearest,
        );
        let center = container(screen)
            .width(Length::Fill)
            .height(Length::Fill)
            .center_x(Length::Fill)
            .center_y(Length::Fill)
            .padding(8);

        let right = right_panel::view_right_panel(
            self.cartridge_path.as_ref(),
            &self.input_ports,
            &self.expansion_ports,
        );
        let console = console::view_console(&self.log_lines, &self.command_input);

        // Main 3-column area
        let main_row = row![left, center, right].spacing(8).height(Length::Fill);

        let content = column![top, main_row, console]
            .spacing(8)
            .padding(8)
            .height(Length::Fill);

        container(content)
            .width(Length::Fill)
            .height(Length::Fill)
            .into()
    }
}
