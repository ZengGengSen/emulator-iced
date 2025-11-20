use crate::devices::{ExpansionDevice, InputDevice};
use std::path::PathBuf;

#[derive(Debug, Clone)]
pub enum Message {
    ToggleBrand(usize),
    SelectModel(usize, usize),

    PowerOn,
    PowerOff,
    TogglePause,
    Reset,

    LoadCartridgeClicked,
    CartridgePicked(Option<PathBuf>),
    EjectCartridge,

    InputPortChanged(usize, InputDevice),
    ExpansionPortChanged(usize, ExpansionDevice),

    CommandChanged(String),
    CommandSubmitted,
}
