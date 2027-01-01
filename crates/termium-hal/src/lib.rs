#![cfg_attr(not(feature = "linux"), no_std)]

#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub enum HalError { Unsupported, Busy, InvalidArgument, Io }

pub trait Beeper {
    fn tone(&mut self, frequency_hz: u32, duration_ms: u32) -> Result<(), HalError>;
}

pub trait NetworkControl {
    fn scan(&mut self) -> Result<(), HalError>;
    fn connect(&mut self, ssid: &[u8], passphrase: &[u8]) -> Result<(), HalError>;
}

pub trait AudioIo {
    fn start_capture(&mut self, sample_rate: u32, channels: u8) -> Result<(), HalError>;
    fn stop_capture(&mut self) -> Result<(), HalError>;
}

pub trait UsbHost {
    fn enumerate(&mut self) -> Result<(), HalError>;
}

pub trait BleRadio {
    fn scan(&mut self, duration_ms: u32) -> Result<(), HalError>;
}
