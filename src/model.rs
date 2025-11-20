use crate::devices::{ExpansionDevice, InputDevice};

#[derive(Debug, Clone)]
pub struct Brand {
    pub name: String,
    pub models: Vec<Model>,
}

#[derive(Debug, Clone)]
pub struct Model {
    pub name: String,
}

#[derive(Debug, Clone)]
pub struct InputPort {
    pub name: String,
    pub selected: InputDevice,
}

#[derive(Debug, Clone)]
pub struct ExpansionPort {
    pub name: String,
    pub selected: ExpansionDevice,
}

pub fn sample_catalog() -> Vec<Brand> {
    vec![
        Brand {
            name: "Nintendo".into(),
            models: vec![
                Model { name: "NES".into() },
                Model {
                    name: "SNES".into(),
                },
                Model {
                    name: "Game Boy".into(),
                },
                Model {
                    name: "Game Boy Advance".into(),
                },
                Model { name: "N64".into() },
            ],
        },
        Brand {
            name: "Sega".into(),
            models: vec![
                Model {
                    name: "Master System".into(),
                },
                Model {
                    name: "Mega Drive / Genesis".into(),
                },
                Model {
                    name: "Game Gear".into(),
                },
                Model {
                    name: "Saturn".into(),
                },
                Model {
                    name: "Dreamcast".into(),
                },
            ],
        },
        Brand {
            name: "Sony".into(),
            models: vec![
                Model {
                    name: "PlayStation".into(),
                },
                Model {
                    name: "PlayStation 2".into(),
                },
                Model { name: "PSP".into() },
            ],
        },
        Brand {
            name: "NEC".into(),
            models: vec![
                Model {
                    name: "PC Engine / TurboGrafx-16".into(),
                },
                Model {
                    name: "PC-FX".into(),
                },
            ],
        },
    ]
}
