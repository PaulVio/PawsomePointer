//! Screens: where they are, how often they refresh, how they are scaled, and whether a program fills one.
use paw_core::math::{v2, V2};
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::UI::HiDpi::{GetDpiForMonitor, MDT_EFFECTIVE_DPI};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The screen that shows `at`, or the nearest one.
pub fn of(at: V2) -> HMONITOR { unsafe { MonitorFromPoint(POINT { x: at.x as i32, y: at.y as i32 }, MONITOR_DEFAULTTONEAREST) } }

fn info(monitor: HMONITOR) -> Option<MONITORINFOEXW> {
    // SAFETY: the structure carries its size.
    unsafe {
        let mut info: MONITORINFOEXW = std::mem::zeroed();
        info.monitorInfo.cbSize = size_of::<MONITORINFOEXW>() as u32;
        (GetMonitorInfoW(monitor, (&raw mut info).cast()) != 0).then_some(info)
    }
}

/// The corners of the screen that shows `at`.
pub fn corners(at: V2) -> Option<(V2, V2)> {
    info(of(at)).map(|i| { let r = i.monitorInfo.rcMonitor; (v2(r.left as f32, r.top as f32), v2(r.right as f32, r.bottom as f32)) })
}

/// Seconds between two pictures there.
pub fn refresh(at: V2) -> f64 {
    let hz = info(of(at)).and_then(|i| {
        // SAFETY: the structure carries its size, the name ends in zero.
        let mut mode: DEVMODEW = unsafe { std::mem::zeroed() };
        mode.dmSize = size_of::<DEVMODEW>() as u16;
        (unsafe { EnumDisplaySettingsW(i.szDevice.as_ptr(), ENUM_CURRENT_SETTINGS, &mut mode) } != 0).then_some(mode.dmDisplayFrequency)
    });
    1.0 / hz.filter(|&h| h > 1).map_or(60.0, |h| h.clamp(30, 240) as f64)
}

/// How much Windows enlarges everything there, 1 being not at all.
pub fn zoom(at: V2) -> f32 {
    let (mut x, mut y) = (96, 96);
    // SAFETY: writes two numbers, which stay as they are if it fails.
    unsafe { GetDpiForMonitor(of(at), MDT_EFFECTIVE_DPI, &mut x, &mut y); }
    x as f32 / 96.0
}

/// Whether the program in front fills the whole screen that shows `at`: a game, a video, a slide show.
pub fn is_full(at: V2) -> bool {
    // SAFETY: plain calls; buffers are passed with their size.
    unsafe {
        let front = GetForegroundWindow();
        let mut class = [0u16; 32];
        let n = GetClassNameW(front, class.as_mut_ptr(), 32).max(0) as usize;
        // The desktop is as large as the screen too.
        if front.is_null() || ["Progman", "WorkerW"].contains(&String::from_utf16_lossy(&class[..n]).as_str()) { return false; }
        let mut w: RECT = std::mem::zeroed();
        let Some(m) = info(of(at)).map(|i| i.monitorInfo.rcMonitor) else { return false };
        // A maximized window with a title bar may cover the screen where the taskbar hides itself. That is ordinary work.
        let ordinary = IsZoomed(front) != 0 && GetWindowLongPtrW(front, GWL_STYLE) as u32 & WS_CAPTION == WS_CAPTION;
        GetWindowRect(front, &mut w) != 0 && !ordinary && w.left <= m.left && w.top <= m.top && w.right >= m.right && w.bottom >= m.bottom
    }
}
