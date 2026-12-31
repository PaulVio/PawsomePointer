//! The icon next to the clock, and the menu.
use crate::settings::*;
use crate::shortcut::{while_open, Key, Shortcut, KEYS};
use crate::startup;
use crate::window::bitmap;
use paw_core::math::v2;
use paw_core::motion::{pose, Act};
use paw_core::pack::Character;
use paw_core::raster::{render, View};
use paw_core::rig::build;
use paw_core::shelf::{Item, BUILT_IN, RANDOM};
use std::ptr::{null, null_mut};
use windows_sys::Win32::Foundation::{HWND, POINT};
use windows_sys::Win32::Graphics::Gdi::{CreateBitmap, DeleteObject};
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

pub const MESSAGE: u32 = WM_APP + 1;

pub struct Tray { data: NOTIFYICONDATAW }

impl Tray {
    pub fn new(hwnd: HWND, c: &Character) -> Tray {
        // SAFETY: NOTIFYICONDATAW is plain data; all pointers are to locals.
        unsafe {
            let mut data: NOTIFYICONDATAW = std::mem::zeroed();
            data.cbSize = size_of::<NOTIFYICONDATAW>() as u32;
            (data.hWnd, data.uID, data.uFlags, data.uCallbackMessage) = (hwnd, 1, NIF_ICON | NIF_MESSAGE | NIF_TIP, MESSAGE);
            write(&mut data.szTip, "PawsomePointer");
            data.hIcon = face(c);
            Shell_NotifyIconW(NIM_ADD, &data);
            Tray { data }
        }
    }
    /// Another character, another face.
    pub fn show(&mut self, c: &Character) {
        // SAFETY: as in `new`; the old icon goes only after the new one is in place.
        unsafe { let old = std::mem::replace(&mut self.data.hIcon, face(c)); Shell_NotifyIconW(NIM_MODIFY, &self.data); DestroyIcon(old); }
    }
    /// Tells on the icon which keys open the menu. `news`: once in a balloon too, because they are others than the ones chosen.
    pub fn keys(&mut self, held: Option<Key>, news: Option<&str>) {
        write(&mut self.data.szTip, &held.map_or("PawsomePointer".into(), |k| format!("PawsomePointer  {}", k.name())));
        let mut data = self.data;
        if let Some(text) = news {
            write(&mut data.szInfoTitle, "PawsomePointer");
            write(&mut data.szInfo, text);
            (data.uFlags, data.dwInfoFlags) = (data.uFlags | NIF_INFO, NIIF_INFO | NIIF_RESPECT_QUIET_TIME);
        }
        // SAFETY: as in `new`.
        unsafe { Shell_NotifyIconW(NIM_MODIFY, &data); }
    }
    /// The taskbar has started again and forgotten all icons.
    pub fn again(&self) { unsafe { Shell_NotifyIconW(NIM_ADD, &self.data); } }
}
impl Drop for Tray { fn drop(&mut self) { unsafe { Shell_NotifyIconW(NIM_DELETE, &self.data); DestroyIcon(self.data.hIcon); } } }

/// Puts a text into a field of fixed length, with a zero at its end.
fn write(field: &mut [u16], text: &str) {
    field.fill(0);
    let room = field.len() - 1;
    for (to, from) in field[..room].iter_mut().zip(text.encode_utf16()) { *to = from; }
}

/// The character's own face as an icon.
fn face(c: &Character) -> HICON {
    // SAFETY: the bitmap has size * size pixels; the system copies both bitmaps into the icon.
    unsafe {
        let size = GetSystemMetrics(SM_CXSMICON).max(16);
        let Some((color, px)) = bitmap(size, size) else { return LoadIconW(null_mut(), IDI_APPLICATION) };
        let n = size as usize;
        let px = std::slice::from_raw_parts_mut(px, n * n);
        let mut scene = build(c, &pose(Act::Idle, 0.0, 1.0), -std::f32::consts::FRAC_PI_2);
        scene.shadows.clear();
        render(&scene, View { scale: size as f32 / 74.0, origin: v2(37.0, -15.0) }, px, n, n);
        let mask = CreateBitmap(size, size, 1, 1, null());
        let icon = CreateIconIndirect(&ICONINFO { fIcon: 1, xHotspot: 0, yHotspot: 0, hbmMask: mask, hbmColor: color });
        DeleteObject(color);
        DeleteObject(mask);
        icon
    }
}

/// Shows the menu at the pointer. Returns what the user picked, or 0.
pub fn menu(hwnd: HWND, s: &Settings, shelf: &[Item], paused: bool, keys: &Shortcut) -> usize {
    // SAFETY: plain calls with strings that end in zero; destroying the menu takes the lists in it along.
    unsafe {
        let add = |menu: HMENU, entry: usize, text: &str, checked: bool| {
            let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
            AppendMenuW(menu, MF_STRING | if checked { MF_CHECKED } else { 0 }, entry, text.as_ptr());
        };
        let t = |thai, english| s.language.say(thai, english);
        let menu = CreatePopupMenu();
        let list = |title: &str, first: usize, entries: &[(String, bool)]| {
            let list = CreatePopupMenu();
            for (i, (text, on)) in entries.iter().enumerate() {
                // Many of them stand in columns, so that the list does not outgrow the screen.
                if i > 0 && i % entries.len().div_ceil(8).max(20) == 0 {
                    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
                    AppendMenuW(list, MF_STRING | MF_MENUBARBREAK, first + i, text.as_ptr());
                } else { add(list, first + i, text, false); }
                if *on { CheckMenuRadioItem(list, first as u32, (first + entries.len() - 1) as u32, (first + i) as u32, MF_BYCOMMAND); }
            }
            let title: Vec<u16> = title.encode_utf16().chain([0]).collect();
            AppendMenuW(menu, MF_POPUP, list as usize, title.as_ptr());
            list
        };
        let line = || { AppendMenuW(menu, MF_SEPARATOR, 0, null()); };
        // An ampersand would underline the next letter instead of being shown.
        let good: Vec<_> = shelf.iter().filter_map(|i| match i { Item::Good { id, name, name_en, .. } => {
            let rolled = if id == RANDOM { t(" (สุ่ม)", " (random)") } else { "" };
            Some((t(name, name_en).replace('&', "&&") + rolled, *id == s.character))
        } _ => None }).collect();
        let animals = list(t("ตัวละคร", "Character"), CHARACTER, &good);
        for i in shelf { if let Item::Bad { file, .. } = i {
            let text: Vec<u16> = format!("{} {}", file.file_name().unwrap_or_default().to_string_lossy(), t("(ไฟล์มีจุดผิด)", "(mistake in the file)")).encode_utf16().chain([0]).collect();
            AppendMenuW(animals, MF_STRING | MF_GRAYED, 0, text.as_ptr());
        } }
        add(menu, ROLL, t("สุ่มตัวละครใหม่", "Random character"), false);
        if s.character == RANDOM { add(menu, KEEP, t("เก็บตัวที่สุ่มได้นี้ไว้", "Keep this random one"), false); }
        // Always there, so that it can be found: grey as long as nobody has been added. Those of the program come first and stay.
        let added: Vec<_> = good.iter().skip(BUILT_IN.len()).map(|(name, _)| (name.clone(), false)).collect();
        list(t("ลบตัวละคร", "Remove a character"), REMOVE + BUILT_IN.len(), &added);
        if added.is_empty() { EnableMenuItem(menu, GetMenuItemCount(menu) as u32 - 1, MF_BYPOSITION | MF_GRAYED); }
        list(t("ขนาด", "Size"), SIZE, &SIZES.map(|n| (match n { 96 => t("เล็กมาก", "Extra small"), 112 => t("เล็ก", "Small"), 128 => t("กลาง", "Medium"), 160 => t("ใหญ่", "Large"), _ => t("ใหญ่มาก", "Extra large") }.into(), s.size == n)));
        list(t("ความไวในการตาม", "Following speed"), SPEED, &SPEEDS.map(|v| (match v { Speed::Calm => t("สบายๆ", "Calm"), Speed::Normal => t("ปกติ", "Normal"), Speed::Eager => t("ไว", "Eager") }.into(), s.speed == v)));
        list(t("ความทึบ", "Opacity"), OPACITY, &OPACITIES.map(|n| (format!("{n}%"), s.opacity == n)));
        list(t("ตัวชี้เมาส์", "Pointer"), POINTER, &POINTERS.map(|v| (match v { Pointer::Arrow => t("ลูกศรปกติ", "Normal arrow"), Pointer::Dot => t("จุด", "Dot"), Pointer::Paw => t("อุ้งเท้า", "Paw") }.into(), s.pointer == v)));
        line();
        add(menu, TYPING, t("จางลงตอนพิมพ์", "Fade while typing"), s.fade_when_typing);
        add(menu, FULL_SCREEN, t("ซ่อนเมื่อมีโปรแกรมเต็มจอ (รวมเกม)", "Hide from full-screen programs (games too)"), s.hide_on_full_screen);
        add(menu, SCREENSHOTS, t("ซ่อนจากภาพจับหน้าจอ", "Hide from screenshots"), s.hide_from_screenshots);
        add(menu, STARTUP, t("เปิดพร้อม Windows", "Start with Windows"), startup::is_on());
        line();
        // Both words, for whoever cannot read the menu as it is now.
        list("Language / ภาษา", LANGUAGE, &LANGUAGES.map(|v| (v.say("ไทย", "English").into(), s.language == v)));
        list(t("ปุ่มลัดเรียกเมนู", "Shortcut for this menu"), MENU_KEY, &KEYS.map(|k| {
            let name = if k == Key::Off { t("ไม่ใช้", "None") } else { k.name() };
            let more = if keys.taken(k) { t(" (โปรแกรมอื่นใช้อยู่)", " (used by another program)") } else if keys.held == Some(k) && k != s.menu_key { t(" (ใช้แทนอยู่ตอนนี้)", " (used instead for now)") } else { "" };
            (format!("{name}{more}"), k == s.menu_key)
        }));
        add(menu, PAUSE, t("พักแมวไว้ก่อน", "Take a break"), paused);
        add(menu, QUIT, t("ออกจาก PawsomePointer", "Quit PawsomePointer"), false);
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let picked = while_open(hwnd, || {
            SetForegroundWindow(hwnd); // or the menu would not close on a click elsewhere
            TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY | TPM_RIGHTBUTTON, p.x, p.y, 0, hwnd, null())
        });
        DestroyMenu(menu);
        picked as usize
    }
}
