//! The mouse: reads movement and buttons only, and does not register the keyboard.
use paw_core::brain::Button;
use paw_core::math::{v2, V2};
use std::ptr::null_mut;
use windows_sys::Win32::Foundation::{HWND, LPARAM, POINT};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Input::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Event { Click(Button), Release, Wheel(bool) }

pub struct Mouse { last: V2 }

impl Mouse {
    pub fn new(hwnd: HWND) -> Mouse { let m = Mouse { last: v2(0.0, 0.0) }; Mouse::listen(hwnd); m }

    /// Asks Windows for mouse events even while other programs are in front.
    pub fn listen(hwnd: HWND) {
        let device = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_INPUTSINK, hwndTarget: hwnd };
        // SAFETY: one structure of the size given. If it fails, the cat still follows by asking for the position.
        unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32); }
    }

    /// Whether the left button is down at this moment. Letting go over the window of an administrator's program is not reported.
    pub fn is_left_down() -> bool {
        // SAFETY: no pointers. This asks about the button on the device itself, so a swapped mouse has it on the right.
        unsafe { GetAsyncKeyState(if GetSystemMetrics(SM_SWAPBUTTON) == 0 { VK_LBUTTON } else { VK_RBUTTON } as i32) < 0 }
    }

    /// When there was any input at all, by Windows' own clock. It does not tell what it was.
    pub fn last_input() -> u32 {
        let mut info = LASTINPUTINFO { cbSize: size_of::<LASTINPUTINFO>() as u32, dwTime: 0 };
        // SAFETY: the structure carries its size.
        unsafe { GetLastInputInfo(&mut info); }
        info.dwTime
    }

    pub fn position(&mut self) -> V2 {
        let mut p = POINT { x: 0, y: 0 };
        // SAFETY: writes one POINT. It fails on the lock screen, and then the last place stands.
        if unsafe { GetCursorPos(&mut p) } != 0 { self.last = v2(p.x as f32, p.y as f32); }
        self.last
    }

    /// Takes everything that has queued up. Returns whether anything had, and reports buttons and wheel.
    ///
    /// GetRawInputBuffer would fetch them in one call, but it leaves the queue marked as having input,
    /// and then the wait in the main loop returns at once, for ever.
    pub fn drain(&self, mut tell: impl FnMut(Event)) -> bool {
        let mut any = false;
        // SAFETY: MSG is plain data.
        unsafe {
            let mut m: MSG = std::mem::zeroed();
            while PeekMessageW(&mut m, null_mut(), WM_INPUT, WM_INPUT, PM_REMOVE) != 0 {
                if m.message != WM_INPUT { PostQuitMessage(m.wParam as i32); return any; } // WM_QUIT passes every filter
                any = true;
                read(m.lParam, &mut tell);
                DefWindowProcW(m.hwnd, m.message, m.wParam, m.lParam); // lets Windows free the event
            }
        }
        any
    }

    pub fn stop(&self) {
        let device = RAWINPUTDEVICE { usUsagePage: 1, usUsage: 2, dwFlags: RIDEV_REMOVE, hwndTarget: null_mut() };
        // SAFETY: as in `new`.
        unsafe { RegisterRawInputDevices(&device, 1, size_of::<RAWINPUTDEVICE>() as u32); }
    }
}

/// Tells what one WM_INPUT message says about buttons and wheel.
pub fn read(event: LPARAM, mut tell: impl FnMut(Event)) {
    // SAFETY: RAWINPUT is plain data, and the size of the buffer is passed along. A handle that has gone is refused.
    unsafe {
        let mut r: RAWINPUT = std::mem::zeroed();
        let mut size = size_of::<RAWINPUT>() as u32;
        let got = GetRawInputData(event as HRAWINPUT, RID_INPUT, (&raw mut r).cast(), &mut size, size_of::<RAWINPUTHEADER>() as u32);
        if got != u32::MAX && r.header.dwType == RIM_TYPEMOUSE {
            let buttons = r.data.mouse.Anonymous.Anonymous;
            let flags = buttons.usButtonFlags as u32;
            let swapped = GetSystemMetrics(SM_SWAPBUTTON) != 0;
            for (down, up, left) in [(RI_MOUSE_LEFT_BUTTON_DOWN, RI_MOUSE_LEFT_BUTTON_UP, true), (RI_MOUSE_RIGHT_BUTTON_DOWN, RI_MOUSE_RIGHT_BUTTON_UP, false)] {
                let left = left != swapped;
                if flags & down != 0 { tell(Event::Click(if left { Button::Left } else { Button::Right })); }
                if flags & up != 0 && left { tell(Event::Release); }
            }
            if flags & RI_MOUSE_MIDDLE_BUTTON_DOWN != 0 { tell(Event::Click(Button::Middle)); }
            if flags & RI_MOUSE_WHEEL != 0 { tell(Event::Wheel(buttons.usButtonData as i16 > 0)); }
        }
    }
}
