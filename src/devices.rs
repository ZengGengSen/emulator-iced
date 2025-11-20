use std::fmt::Display;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum PowerState {
    Off,
    On,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum InputDevice {
    None,
    Gamepad,
    Keyboard,
    Mouse,
    Joystick,
    LightGun,
}

impl Display for InputDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use InputDevice::*;
        let s = match self {
            None => "None",
            Gamepad => "Gamepad",
            Keyboard => "Keyboard",
            Mouse => "Mouse",
            Joystick => "Joystick",
            LightGun => "LightGun",
        };
        write!(f, "{}", s)
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ExpansionDevice {
    None,
    RAMAdapter,
    DiskDrive,
    LinkCable,
    NetworkAdapter,
}

impl Display for ExpansionDevice {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        use ExpansionDevice::*;
        let s = match self {
            None => "None",
            RAMAdapter => "RAM Adapter",
            DiskDrive => "Disk Drive",
            LinkCable => "Link Cable",
            NetworkAdapter => "Network Adapter",
        };
        write!(f, "{}", s)
    }
}

pub const ALL_INPUT_DEVICES: [InputDevice; 6] = [
    InputDevice::None,
    InputDevice::Gamepad,
    InputDevice::Keyboard,
    InputDevice::Mouse,
    InputDevice::Joystick,
    InputDevice::LightGun,
];

pub const ALL_EXPANSION_DEVICES: [ExpansionDevice; 5] = [
    ExpansionDevice::None,
    ExpansionDevice::RAMAdapter,
    ExpansionDevice::DiskDrive,
    ExpansionDevice::LinkCable,
    ExpansionDevice::NetworkAdapter,
];
