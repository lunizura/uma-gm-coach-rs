use super::{HotkeyEvents, WindowInfo};
use crate::vision::RgbaFrame;

pub fn init_dpi_awareness() {}
pub fn init_worker_com() {}

pub fn list_windows() -> Vec<WindowInfo> {
    Vec::new()
}

pub fn capture_window(_hwnd: isize) -> Result<RgbaFrame, String> {
    Err("Live window capture is Windows-only. Drag & drop a PNG/JPG screenshot to test!".to_string())
}

pub fn poll_hotkeys() -> HotkeyEvents {
    HotkeyEvents::default()
}

pub struct PlatformOcr;

impl PlatformOcr {
    pub fn new() -> Self {
        Self
    }
    pub fn status(&self) -> &str {
        "Non-Windows build (drop screenshot for HSV shard/energy testing)"
    }
    pub fn recognize_bgra(&self, _w: u32, _h: u32, _bgra: &[u8]) -> Result<String, String> {
        Ok(String::new())
    }
}

impl Default for PlatformOcr {
    fn default() -> Self {
        Self::new()
    }
}
