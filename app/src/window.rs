//! A transparent window that clicks go through, and that can move without being drawn again.
use std::ptr::{null, null_mut};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{HWND, POINT, SIZE};
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub struct Window { pub hwnd: HWND, dc: HDC, px: *mut u32, w: i32, h: i32, at: (i32, i32), shown: bool, picture: HBITMAP,
    /// 255 is solid. Takes effect with the next `present`.
    pub alpha: u8,
}

impl Window {
    pub fn new(w: usize, h: usize, proc: WNDPROC) -> Option<Window> {
        let (w, h) = (w as i32, h as i32);
        // SAFETY: plain Win32 calls with structures that live through each call; the bitmap stays selected, and so alive, until exit.
        unsafe {
            let module = GetModuleHandleW(null());
            let class = WNDCLASSW { lpfnWndProc: proc, hInstance: module, lpszClassName: w!("PawsomePointer"), ..std::mem::zeroed() };
            if RegisterClassW(&class) == 0 { return None; }
            let style = WS_EX_LAYERED | WS_EX_TRANSPARENT | WS_EX_TOPMOST | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE;
            let hwnd = CreateWindowExW(style, class.lpszClassName, w!("PawsomePointer"), WS_POPUP, 0, 0, w, h, null_mut(), null_mut(), module, null());
            if hwnd.is_null() { return None; }
            let dc = CreateCompatibleDC(null_mut());
            let (bitmap, px) = bitmap(w, h)?;
            SelectObject(dc, bitmap);
            Some(Window { hwnd, dc, px, w, h, at: (i32::MIN, 0), shown: false, picture: bitmap, alpha: 255 })
        }
    }

    /// Another size. What was drawn is gone; the old picture stays on the screen until the next `present`.
    pub fn resize(&mut self, w: usize, h: usize) {
        let (w, h) = (w as i32, h as i32);
        if (w, h) == (self.w, self.h) { return; }
        let Some((picture, px)) = bitmap(w, h) else { return };
        // SAFETY: the new bitmap takes the place of the old one, which nothing refers to any more.
        unsafe { SelectObject(self.dc, picture); DeleteObject(self.picture); }
        (self.picture, self.px, self.w, self.h) = (picture, px, w, h);
    }
    pub fn size(&self) -> (usize, usize) { (self.w as usize, self.h as usize) }

    /// Takes it off the screen until the next `present`.
    pub fn hide(&mut self) {
        // SAFETY: the window is ours.
        if self.shown { unsafe { ShowWindow(self.hwnd, SW_HIDE); } self.shown = false; }
    }

    /// Whether screenshots, recordings and shared screens leave it out. Returns whether Windows agreed.
    pub fn keep_out_of_screenshots(&self, yes: bool) -> bool {
        // SAFETY: the window is ours.
        unsafe { SetWindowDisplayAffinity(self.hwnd, if yes { WDA_EXCLUDEFROMCAPTURE } else { WDA_NONE }) != 0 }
    }

    pub fn pixels(&mut self) -> &mut [u32] {
        // SAFETY: the bitmap holds exactly w * h pixels of 4 bytes and nothing else refers to them.
        unsafe { std::slice::from_raw_parts_mut(self.px, (self.w * self.h) as usize) }
    }

    /// Shows the pixels at `at`, picture and place in one step. The first call also makes the window appear, already painted.
    pub fn present(&mut self, at: (i32, i32)) {
        let (to, size, from) = (POINT { x: at.0, y: at.1 }, SIZE { cx: self.w, cy: self.h }, POINT { x: 0, y: 0 });
        let blend = BLENDFUNCTION { BlendOp: AC_SRC_OVER as u8, BlendFlags: 0, SourceConstantAlpha: self.alpha, AlphaFormat: AC_SRC_ALPHA as u8 };
        // SAFETY: all pointers are to locals.
        unsafe {
            UpdateLayeredWindow(self.hwnd, null_mut(), &to, &size, self.dc, &from, 0, &blend, ULW_ALPHA);
            if !self.shown { ShowWindow(self.hwnd, SW_SHOWNOACTIVATE); self.shown = true; }
        }
        self.at = at;
    }

    /// Moves the picture that is already there.
    pub fn move_to(&mut self, at: (i32, i32)) {
        if at == self.at { return; }
        let to = POINT { x: at.0, y: at.1 };
        // SAFETY: as above; without a source only the place changes.
        unsafe { UpdateLayeredWindow(self.hwnd, null_mut(), &to, null(), null_mut(), null(), 0, null(), 0); }
        self.at = at;
    }
}

/// A bitmap with the top row first, four bytes a pixel.
pub fn bitmap(w: i32, h: i32) -> Option<(HBITMAP, *mut u32)> {
    // SAFETY: BITMAPINFO is plain data; the result is checked.
    unsafe {
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER { biSize: size_of::<BITMAPINFOHEADER>() as u32, biWidth: w, biHeight: -h, biPlanes: 1, biBitCount: 32, biCompression: BI_RGB, ..std::mem::zeroed() };
        let mut bits = null_mut();
        let b = CreateDIBSection(null_mut(), &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        if b.is_null() || bits.is_null() { None } else { Some((b, bits.cast())) }
    }
}
