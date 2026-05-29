use shared::events::TelemetryEvent;
use std::io;
use windows::Win32::Foundation::HANDLE;
use windows::Win32::Storage::FileSystem::{
    CreateFileW, FILE_SHARE_READ, FILE_SHARE_WRITE, OPEN_EXISTING,
    FILE_ATTRIBUTE_NORMAL,
};
use windows::Win32::Foundation::GENERIC_READ;
use windows::core::PCWSTR;

const DEVICE_PATH: &str = r"\\.\Mlejhas";

pub struct EventCollector {
    _device_handle: HANDLE,
}

impl EventCollector {
    pub fn new() -> io::Result<Self> {
        let path: Vec<u16> = DEVICE_PATH.encode_utf16().chain(std::iter::once(0)).collect();

        let handle = unsafe {
            CreateFileW(
                PCWSTR(path.as_ptr()),
                GENERIC_READ.0,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                None,
                OPEN_EXISTING,
                FILE_ATTRIBUTE_NORMAL,
                None,
            )
        }.map_err(|e| io::Error::new(io::ErrorKind::Other, format!("Failed to open device: {}", e)))?;

        Ok(Self {
            _device_handle: handle,
        })
    }

    pub async fn read_events(&self) -> io::Result<Vec<TelemetryEvent>> {
        // TODO: Issue IOCTL to driver to read from ring buffer
        // For now return empty — will be connected when IOCTL dispatch is implemented
        Ok(Vec::new())
    }
}
