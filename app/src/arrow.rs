//! Turns the arrow of the mouse into a dot or a paw, and always gives the arrow back, even if the app is killed.
use crate::settings::Pointer;
use crate::window::bitmap;
use std::os::windows::ffi::OsStrExt;
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The system's arrow. Only the plain arrow changes: the text bar, the hand and the resize arrows say something and stay.
/// The change is for the whole desktop and outlives the program, so it has to be undone in every case.
pub struct Arrow { guarded: bool, now: Pointer }

impl Arrow {
    pub fn new() -> Arrow { Arrow { guarded: false, now: Pointer::Arrow } }
    pub fn set(&mut self, to: Pointer) {
        if to != Pointer::Arrow && !self.guarded {
            // The guard comes first, so that there is no moment without one.
            self.guarded = start(&format!("--guard {}", std::process::id())).is_ok();
            if !self.guarded { return; }
        }
        if to == Pointer::Arrow && self.now != to { restore(); }
        self.now = to;
        self.renew();
    }
    /// Windows has loaded its own arrows again, because of a new theme or a new screen.
    pub fn renew(&self) { match self.now { Pointer::Arrow => {} Pointer::Dot => show(dot), Pointer::Paw => show(paw) } }
}
impl Drop for Arrow { fn drop(&mut self) { self.set(Pointer::Arrow); } }

/// Starts a second copy of this program. Without `STARTF_FORCEOFFFEEDBACK` Windows would show the turning circle in place of
/// the new arrow for five seconds, waiting for a window that never comes. `std::process::Command` cannot ask for that.
pub fn start(what: &str) -> std::io::Result<()> {
    let it = launch(&std::env::current_exe()?, what)?;
    // SAFETY: the handle is ours, and nobody waits for that program.
    unsafe { CloseHandle(it); }
    Ok(())
}
/// The same for any program. Whoever calls this has to close the handle of its process.
pub fn launch(exe: &std::path::Path, what: &str) -> std::io::Result<HANDLE> {
    let path: Vec<u16> = exe.as_os_str().encode_wide().chain([0]).collect();
    let mut line: Vec<u16> = [34].into_iter().chain(exe.as_os_str().encode_wide()).chain(format!("\" {what}\0").encode_utf16()).collect();
    // SAFETY: both strings end in zero and outlive the call, the structures are plain data, and the handles are closed.
    unsafe {
        let mut how: STARTUPINFOW = std::mem::zeroed();
        (how.cb, how.dwFlags) = (size_of::<STARTUPINFOW>() as u32, STARTF_FORCEOFFFEEDBACK);
        let mut it: PROCESS_INFORMATION = std::mem::zeroed();
        if CreateProcessW(path.as_ptr(), line.as_mut_ptr(), null(), null(), 0, 0, null(), null(), &how, &mut it) == 0 { return Err(std::io::Error::last_os_error()); }
        CloseHandle(it.hThread);
        Ok(it.hProcess)
    }
}

/// The guard is a second copy of this program that does nothing but wait for the first to end, in whatever way, and then
/// brings the arrow back. It starts through a go-between, so that ending the cat with all its children does not end the guard.
pub fn guard(step: &str, pid: &str) {
    let Ok(pid) = pid.parse::<u32>() else { return };
    if step == "--guard" { let _ = start(&format!("--guarding {pid}")); return; }
    // SAFETY: the handle is checked and closed. If there is no such process any more, it is time to restore.
    unsafe {
        let cat = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if !cat.is_null() { WaitForSingleObject(cat, INFINITE); CloseHandle(cat); }
    }
    restore();
}

/// Loads the user's own set of pointers again.
fn restore() { unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0); } }

/// Premultiplied pixels and the hot spot.
type Picture = (Vec<u32>, (u32, u32));

/// Makes the arrow look like the picture that `draw` gives, together with its hot spot.
fn show(draw: fn(usize) -> Picture) {
    // SAFETY: the bitmap has size * size pixels; the cursor gets copies, and SetSystemCursor takes the cursor over.
    unsafe {
        let size = GetSystemMetrics(SM_CXCURSOR).max(32);
        let Some((color, px)) = bitmap(size, size) else { return };
        let n = size as usize;
        let (picture, (x, y)) = draw(n);
        std::slice::from_raw_parts_mut(px, n * n).copy_from_slice(&picture);
        let mask = CreateBitmap(size, size, 1, 1, null());
        let cursor = CreateIconIndirect(&ICONINFO { fIcon: 0, xHotspot: x, yHotspot: y, hbmMask: mask, hbmColor: color });
        DeleteObject(color);
        DeleteObject(mask);
        if !cursor.is_null() { SetSystemCursor(cursor, OCR_NORMAL); }
    }
}

/// A dot with a light ring, readable on light and dark, in the middle of `size` x `size` premultiplied pixels.
pub fn dot(size: usize) -> Picture {
    let (r, ring, middle) = (size as f32 * 0.125, size as f32 * 0.06, (size / 2) as f32);
    let picture = (0..size * size).map(|i| {
        let d = ((i % size) as f32 - middle).hypot((i / size) as f32 - middle);
        let (all, ink) = ((r + ring + 0.5 - d).clamp(0.0, 1.0), (r + 0.5 - d).clamp(0.0, 1.0));
        let byte = |v: f32| (v * 255.0).round() as u32;
        let mix = |ink_part: f32| byte(all * (1.0 - ink) + ink_part * ink);
        byte(all) << 24 | mix(0.17) << 16 | mix(0.16) << 8 | mix(0.2)
    }).collect();
    (picture, (size as u32 / 2, size as u32 / 2))
}

/// A white paw with pink pads and a thin dark edge, reaching up and to the left. Its front edge is the hot spot.
pub fn paw(size: usize) -> Picture {
    // Measured in 32nds of the picture, with the middle of the palm at 0, 0 and the toes pointing up: where, and how large.
    type Ball = (f32, f32, f32);
    const FUR: [Ball; 5] = [(0.0, 0.0, 7.0), (-5.9, 5.2, 2.9), (-2.2, 8.0, 3.1), (2.2, 8.0, 3.1), (5.9, 5.2, 2.9)];
    const PADS: [Ball; 7] = [(0.0, 1.0, 2.3), (-2.2, -1.2, 2.0), (2.2, -1.2, 2.0), (-5.9, 5.4, 1.5), (-2.2, 8.3, 1.6), (2.2, 8.3, 1.6), (5.9, 5.4, 1.5)];
    const EDGE: f32 = 1.2;
    let (unit, (sin, cos)) = (size as f32 / 32.0, (-0.6f32).sin_cos());
    // Seen in the picture, where y points down.
    let place = |x: f32, y: f32| (17.6 + x * cos + y * sin, 18.6 + x * sin - y * cos);
    let off = |balls: &[Ball], x: f32, y: f32| balls.iter().map(|&(bx, by, r)| { let (bx, by) = place(bx, by); (x - bx).hypot(y - by) - r }).fold(f32::MAX, f32::min);
    let picture = (0..size * size).map(|i| {
        let (x, y) = (((i % size) as f32 + 0.5) / unit, ((i / size) as f32 + 0.5) / unit);
        let cover = |d: f32| (0.5 - d * unit).clamp(0.0, 1.0);
        let fur = off(&FUR, x, y);
        let (all, white, pink) = (cover(fur - EDGE), cover(fur), cover(off(&PADS, x, y)));
        let byte = |v: f32| (v * 255.0).round() as u32;
        let mix = |edge: f32, fur: f32, pad: f32| { let c = edge + (fur - edge) * white; byte(all * (c + (pad - c) * pink)) };
        byte(all) << 24 | mix(0.18, 1.0, 0.94) << 16 | mix(0.14, 0.99, 0.56) << 8 | mix(0.19, 0.97, 0.62)
    }).collect();
    let tip = place(0.0, 8.0 + 3.1);
    (picture, ((tip.0 * unit) as u32, (tip.1 * unit) as u32))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn the_dot_is_small_round_and_readable_everywhere() {
        for size in [32usize, 48, 64] {
            let (px, hot) = dot(size);
            assert_eq!(hot, (size as u32 / 2, size as u32 / 2));
            assert_eq!(px.len(), size * size);
            let at = |x: usize, y: usize| px[y * size + x];
            let m = size / 2;
            assert!(at(m, m) >> 24 == 255 && at(m, m) & 0xFF < 100, "dark in the middle");
            let row: Vec<u32> = (0..size).map(|x| at(x, m)).collect();
            assert!(row.iter().any(|p| p >> 24 == 255 && p & 0xFF > 230), "a light ring");
            let wide = row.iter().filter(|p| *p >> 24 > 127).count() as f32 / size as f32;
            assert!((0.28..0.48).contains(&wide), "{wide} of the width");
            for k in 0..size { assert!(at(k, 0) == 0 && at(0, k) == 0); assert_eq!(at(k, m), at(m, k)); }
            assert!(px.iter().all(|p| (p & 0xFF) <= p >> 24), "premultiplied");
        }
    }
    #[test]
    fn the_paw_points_up_left_and_is_readable_everywhere() {
        for size in [32usize, 48, 64] {
            let (px, (hx, hy)) = paw(size);
            assert_eq!(px.len(), size * size);
            let share = |f: &dyn Fn(u32) -> bool| px.iter().filter(|&&p| p >> 24 > 200 && f(p)).count() as f32 / (size * size) as f32;
            let (r, b) = (|p: u32| p >> 16 & 255, |p: u32| p & 255);
            let (light, dark, pink) = (share(&|p| b(p) > 225), share(&|p| r(p) < 90), share(&|p| r(p) > 200 && b(p) < 200));
            assert!(light > 0.1 && dark > 0.025 && pink > 0.05, "{size}: light {light} dark {dark} pink {pink}");
            assert!(light + dark + pink < 0.5, "covers too much");
            // The hot spot is on the front edge, with all of the paw to the right of it or below.
            let near = (0..size * size).filter(|i| px[*i] >> 24 > 200).map(|i| (((i % size) as f32 - hx as f32).hypot((i / size) as f32 - hy as f32) * 100.0) as i32).min().unwrap();
            assert!(near <= size as i32 * 5, "the paw is {near} hundredths away from the hot spot");
            let sum = (0..size * size).filter(|i| px[*i] >> 24 > 200).fold((0, 0, 0), |a, i| (a.0 + i % size, a.1 + i / size, a.2 + 1));
            let (mx, my) = (sum.0 as f32 / sum.2 as f32, sum.1 as f32 / sum.2 as f32);
            assert!(mx - hx as f32 > size as f32 * 0.08 && my - hy as f32 > size as f32 * 0.2, "middle {mx} {my}, hot spot {hx} {hy}");
            for k in 0..size { for at in [k, (size - 1) * size + k, k * size, k * size + size - 1] { assert_eq!(px[at], 0, "cut off"); } }
            assert!(px.iter().all(|p| (p & 0xFF).max(p >> 16 & 255) <= p >> 24), "premultiplied");
        }
    }
}
