#[derive(Debug, Clone)]
pub struct WindowInfo {
    pub hwnd: isize,
    pub title: String,
    pub is_uma_hint: bool,
}

#[derive(Debug, Clone, Copy, Default)]
pub struct HotkeyEvents {
    pub scan_turn: bool,   // F8
    pub scan_card: bool,   // F9
    pub scan_uma: bool,    // F10
    pub toggle_hud: bool,  // F11
}

#[cfg(target_os = "windows")]
mod windows;
#[cfg(target_os = "windows")]
pub use windows::*;

#[cfg(not(target_os = "windows"))]
mod stub;
#[cfg(not(target_os = "windows"))]
pub use stub::*;
