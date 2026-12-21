use std::ffi::OsString;
use std::os::windows::ffi::OsStringExt;
use std::sync::atomic::{AtomicBool, Ordering};

use windows::core::h;
use windows::Globalization::Language;
use windows::Graphics::Imaging::{BitmapPixelFormat, SoftwareBitmap};
use windows::Media::Ocr::OcrEngine;
use windows::Storage::Streams::DataWriter;
use windows::Win32::Foundation::{BOOL, HWND, LPARAM, POINT, RECT};
use windows::Win32::Graphics::Gdi::{
    BitBlt, ClientToScreen, CreateCompatibleBitmap, CreateCompatibleDC, DeleteDC, DeleteObject,
    GetDC, GetDIBits, ReleaseDC, SelectObject, BITMAPINFO, BITMAPINFOHEADER, BI_RGB,
    DIB_RGB_COLORS, SRCCOPY,
};
use windows::Win32::Storage::Xps::{PrintWindow, PRINT_WINDOW_FLAGS};
use windows::Win32::System::Com::{CoInitializeEx, COINIT_MULTITHREADED};
use windows::Win32::UI::HiDpi::{
    SetProcessDpiAwarenessContext, DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2,
};
use windows::Win32::UI::Input::KeyboardAndMouse::{GetAsyncKeyState, VK_F10, VK_F11, VK_F8, VK_F9};
use windows::Win32::UI::WindowsAndMessaging::{
    EnumWindows, GetClientRect, GetWindowTextLengthW, GetWindowTextW, IsWindowVisible,
};

use super::{HotkeyEvents, WindowInfo};
use crate::vision::RgbaFrame;

static PREV_F8: AtomicBool = AtomicBool::new(false);
static PREV_F9: AtomicBool = AtomicBool::new(false);
static PREV_F10: AtomicBool = AtomicBool::new(false);
static PREV_F11: AtomicBool = AtomicBool::new(false);

pub fn init_dpi_awareness() {
    unsafe {
        let _ = SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
    }
}

pub fn init_worker_com() {
    unsafe {
        let _ = CoInitializeEx(None, COINIT_MULTITHREADED);
    }
}

unsafe extern "system" fn enum_cb(hwnd: HWND, lparam: LPARAM) -> BOOL {
    if !IsWindowVisible(hwnd).as_bool() {
        return BOOL(1);
    }
    let len = GetWindowTextLengthW(hwnd);
    if len <= 0 {
        return BOOL(1);
    }
    let mut buf = vec![0u16; (len + 1) as usize];
    let copied = GetWindowTextW(hwnd, &mut buf);
    if copied <= 0 {
        return BOOL(1);
    }
    let title = OsString::from_wide(&buf[..copied as usize]).to_string_lossy().into_owned();
    let low = title.to_lowercase();
    let is_uma_hint = low.contains("umamusume") || low.contains("pretty derby") || title.contains("ウマ娘");
    let vec = &mut *(lparam.0 as *mut Vec<WindowInfo>);
    vec.push(WindowInfo {
        hwnd: hwnd.0 as isize,
        title,
        is_uma_hint,
    });
    BOOL(1)
}

pub fn list_windows() -> Vec<WindowInfo> {
    let mut out: Vec<WindowInfo> = Vec::new();
    unsafe {
        let ptr = &mut out as *mut Vec<WindowInfo>;
        let _ = EnumWindows(Some(enum_cb), LPARAM(ptr as isize));
    }
    out.sort_by(|a, b| b.is_uma_hint.cmp(&a.is_uma_hint).then_with(|| a.title.cmp(&b.title)));
    out
}

pub fn capture_window(hwnd_val: isize) -> Result<RgbaFrame, String> {
    let hwnd = HWND(hwnd_val as *mut core::ffi::c_void);
    unsafe {
        let mut rc = RECT::default();
        GetClientRect(hwnd, &mut rc).map_err(|e| format!("GetClientRect failed: {e}"))?;
        let w = (rc.right - rc.left).max(0) as u32;
        let h = (rc.bottom - rc.top).max(0) as u32;
        if w < 16 || h < 16 {
            return Err("Target window is minimized or too small.".to_string());
        }

        let hdc_screen = GetDC(hwnd);
        if hdc_screen.is_invalid() {
            return Err("GetDC failed.".to_string());
        }
        let hdc_mem = CreateCompatibleDC(hdc_screen);
        let hbm = CreateCompatibleBitmap(hdc_screen, w as i32, h as i32);
        let old = SelectObject(hdc_mem, hbm);

        // PW_CLIENTONLY (1) | PW_RENDERFULLCONTENT (2) = 3
        let pw_ok = PrintWindow(hwnd, hdc_mem, PRINT_WINDOW_FLAGS(3)).as_bool();
        let mut frame = read_bgra_to_rgba(hdc_mem, hbm, w, h);

        if !pw_ok || frame.as_ref().map(|f| f.is_all_black()).unwrap_or(true) {
            // Fallback: desktop BitBlt over window client rect
            let mut pt = POINT { x: 0, y: 0 };
            let _ = ClientToScreen(hwnd, &mut pt);
            let hdc_desk = GetDC(HWND(std::ptr::null_mut()));
            let _ = BitBlt(hdc_mem, 0, 0, w as i32, h as i32, hdc_desk, pt.x, pt.y, SRCCOPY);
            ReleaseDC(HWND(std::ptr::null_mut()), hdc_desk);
            frame = read_bgra_to_rgba(hdc_mem, hbm, w, h);
        }

        SelectObject(hdc_mem, old);
        let _ = DeleteObject(hbm);
        let _ = DeleteDC(hdc_mem);
        ReleaseDC(hwnd, hdc_screen);

        frame
    }
}

unsafe fn read_bgra_to_rgba(hdc_mem: windows::Win32::Graphics::Gdi::HDC, hbm: windows::Win32::Graphics::Gdi::HBITMAP, w: u32, h: u32) -> Result<RgbaFrame, String> {
    let mut bi = BITMAPINFO::default();
    bi.bmiHeader = BITMAPINFOHEADER {
        biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
        biWidth: w as i32,
        biHeight: -(h as i32), // top-down
        biPlanes: 1,
        biBitCount: 32,
        biCompression: BI_RGB.0,
        ..Default::default()
    };
    let mut buf = vec![0u8; (w * h * 4) as usize];
    let lines = GetDIBits(hdc_mem, hbm, 0, h, Some(buf.as_mut_ptr() as *mut _), &mut bi, DIB_RGB_COLORS);
    if lines == 0 {
        return Err("GetDIBits failed.".to_string());
    }
    // Convert BGRA -> RGBA in place
    for chunk in buf.chunks_exact_mut(4) {
        chunk.swap(0, 2);
        chunk[3] = 255;
    }
    Ok(RgbaFrame { width: w, height: h, data: buf })
}

fn edge_press(vk: u16, prev: &AtomicBool) -> bool {
    let down = unsafe { (GetAsyncKeyState(vk as i32) as u16 & 0x8000) != 0 };
    let was = prev.swap(down, Ordering::Relaxed);
    down && !was
}

pub fn poll_hotkeys() -> HotkeyEvents {
    HotkeyEvents {
        scan_turn: edge_press(VK_F8.0, &PREV_F8),
        scan_card: edge_press(VK_F9.0, &PREV_F9),
        scan_uma: edge_press(VK_F10.0, &PREV_F10),
        toggle_hud: edge_press(VK_F11.0, &PREV_F11),
    }
}

pub struct PlatformOcr {
    engine: Option<OcrEngine>,
    status: String,
}

impl PlatformOcr {
    pub fn new() -> Self {
        let eng = Language::CreateLanguage(h!("en-US"))
            .ok()
            .and_then(|lang| OcrEngine::TryCreateFromLanguage(&lang).ok())
            .or_else(|| OcrEngine::TryCreateFromUserProfileLanguages().ok());
        let status = if eng.is_some() {
            "Windows WinRT OCR ready".to_string()
        } else {
            "Windows OCR unavailable — install English language pack".to_string()
        };
        Self { engine: eng, status }
    }

    pub fn status(&self) -> &str {
        &self.status
    }

    pub fn recognize_bgra(&self, w: u32, h: u32, bgra: &[u8]) -> Result<String, String> {
        let Some(ref engine) = self.engine else {
            return Err("OCR engine not initialized.".to_string());
        };
        let writer = DataWriter::new().map_err(|e| e.to_string())?;
        writer.WriteBytes(bgra).map_err(|e| e.to_string())?;
        let ibuf = writer.DetachBuffer().map_err(|e| e.to_string())?;
        let bmp = SoftwareBitmap::CreateCopyFromBuffer(&ibuf, BitmapPixelFormat::Bgra8, w as i32, h as i32)
            .map_err(|e| format!("SoftwareBitmap failed: {e}"))?;
        let op = engine.RecognizeAsync(&bmp).map_err(|e| format!("RecognizeAsync failed: {e}"))?;
        let res = op.get().map_err(|e| format!("OCR failed: {e}"))?;
        let text = res.Text().map_err(|e| e.to_string())?.to_string();
        Ok(text)
    }
}
