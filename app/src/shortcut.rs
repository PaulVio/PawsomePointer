//! The shortcut for the menu: a set of keys registered with Windows. It does not read the keyboard.
use serde::Deserialize;
use std::sync::atomic::{AtomicBool, AtomicU64, Ordering::Relaxed};
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::System::SystemInformation::GetTickCount64;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::WindowsAndMessaging::EndMenu;

/// The last key; Ctrl, Alt and Shift go with every one of them.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
pub enum Key {
    #[serde(rename = "ctrl+alt+shift+p")] P,
    #[serde(rename = "ctrl+alt+shift+m")] M,
    #[serde(rename = "ctrl+alt+shift+k")] K,
    #[serde(rename = "ctrl+alt+shift+j")] J,
    #[serde(rename = "off")] Off,
}
pub const KEYS: [Key; 5] = [Key::P, Key::M, Key::K, Key::J, Key::Off];

impl Key {
    pub fn name(self) -> &'static str { match self { Key::P => "Ctrl+Alt+Shift+P", Key::M => "Ctrl+Alt+Shift+M", Key::K => "Ctrl+Alt+Shift+K", Key::J => "Ctrl+Alt+Shift+J", Key::Off => "Off" } }
    fn code(self) -> u32 { match self { Key::P => VK_P, Key::M => VK_M, Key::K => VK_K, Key::J => VK_J, Key::Off => 0 }.into() }
}

/// The one that was chosen, or else the first that nobody else has.
fn first_free(wanted: Key, mut free: impl FnMut(Key) -> bool) -> Option<Key> {
    if wanted == Key::Off { return None; }
    std::iter::once(wanted).chain(KEYS.into_iter().filter(|&k| k != wanted && k != Key::Off)).find(|&k| free(k))
}

const ID: i32 = 1;
static OPEN: AtomicBool = AtomicBool::new(false);
/// When Alt closed the menu, in ms, or 0 when something else did.
static BY_ALT: AtomicU64 = AtomicU64::new(0);
/// How long the last key may come after it, in ms.
const ONE_PRESS: u64 = 800;
/// Windows itself closes a menu as soon as Alt goes down, before the rest of the combination is there. That was meant to close it, not to open it anew.
fn same_press(by_alt: u64, now: u64) -> bool { by_alt != 0 && now - by_alt < ONE_PRESS }

/// Holds one combination of keys as long as it lives. Windows tells `window` when it is pressed, whatever program is in front.
pub struct Shortcut { pub window: HWND, pub held: Option<Key> }

impl Shortcut {
    pub fn new(window: HWND) -> Shortcut { Shortcut { window, held: None } }

    /// Windows gives a combination to one program only, and says so.
    fn take(&self, key: Key, id: i32) -> bool {
        // SAFETY: the window is ours and this is its thread.
        unsafe { RegisterHotKey(self.window, id, MOD_CONTROL | MOD_ALT | MOD_SHIFT | MOD_NOREPEAT, key.code()) != 0 }
    }
    fn leave(&self, id: i32) { unsafe { UnregisterHotKey(self.window, id); } }

    /// Holds the wanted one, or a spare one while another program has that. Returns whether another one is held than before.
    pub fn want(&mut self, wanted: Key) -> bool {
        if self.held == Some(wanted) || self.held.is_none() && wanted == Key::Off { return false; }
        let before = self.held.take();
        if before.is_some() { self.leave(ID); }
        self.held = first_free(wanted, |k| self.take(k, ID));
        self.held != before
    }
    /// Whether another program has it at this moment.
    pub fn taken(&self, key: Key) -> bool {
        if key == Key::Off || self.held == Some(key) { return false; }
        let free = self.take(key, ID + 1);
        if free { self.leave(ID + 1); }
        !free
    }
}
impl Drop for Shortcut { fn drop(&mut self) { if self.held.is_some() { self.leave(ID); } } }

/// Pressed. Returns whether the menu has to be opened: if it is open, this closes it.
pub fn pressed() -> bool {
    if OPEN.load(Relaxed) { unsafe { EndMenu(); } return false; }
    let by_alt = BY_ALT.swap(0, Relaxed);
    !same_press(by_alt, unsafe { GetTickCount64() })
}
/// The mouse was clicked somewhere. Windows closes a menu then, but only if it let the cat come to the front, and now and then it does not.
pub fn clicked(cat: HWND) {
    use windows_sys::Win32::{Foundation::POINT, System::Threading::GetCurrentProcessId, UI::WindowsAndMessaging::{GetCursorPos, GetForegroundWindow, GetWindowThreadProcessId, WindowFromPoint}};
    // SAFETY: writes one POINT and one number.
    unsafe {
        if !OPEN.load(Relaxed) || GetForegroundWindow() == cat { return; }
        let (mut p, mut owner) = (POINT { x: 0, y: 0 }, 0);
        GetCursorPos(&mut p);
        GetWindowThreadProcessId(WindowFromPoint(p), &mut owner);
        if owner != GetCurrentProcessId() { EndMenu(); } // the menu itself is ours
    }
}
/// Runs what shows the menu, and gives the keyboard back to the program that had it, unless a click has given it to another one. The cat stays in front of it, even if that is a window that is always on top.
pub fn while_open<T>(cat: HWND, show: impl FnOnce() -> T) -> T {
    use windows_sys::Win32::UI::WindowsAndMessaging::{GetForegroundWindow, SetForegroundWindow, SetWindowPos, HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE};
    // SAFETY: a window that has gone in the meantime is refused, no more.
    let before = unsafe { GetForegroundWindow() };
    OPEN.store(true, Relaxed);
    let got = show();
    OPEN.store(false, Relaxed);
    // SAFETY: only asks whether that one key is down now.
    BY_ALT.store(unsafe { if GetAsyncKeyState(VK_MENU.into()) < 0 { GetTickCount64() } else { 0 } }, Relaxed);
    if !before.is_null() { unsafe { if GetForegroundWindow() == cat { SetForegroundWindow(before); } SetWindowPos(cat, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOACTIVATE | SWP_NOMOVE | SWP_NOSIZE); } }
    got
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::ptr::null_mut;
    #[test]
    fn the_chosen_one_comes_first_and_a_spare_one_when_it_is_taken() {
        assert_eq!(first_free(Key::P, |_| true), Some(Key::P));
        assert_eq!(first_free(Key::K, |_| true), Some(Key::K));
        assert_eq!(first_free(Key::P, |k| k != Key::P), Some(Key::M));
        assert_eq!(first_free(Key::M, |k| !matches!(k, Key::P | Key::M)), Some(Key::K));
        assert_eq!(first_free(Key::P, |_| false), None);
    }
    #[test]
    fn the_press_that_closes_the_menu_does_not_open_it_again() {
        assert!(same_press(5000, 5040));
        assert!(!same_press(5000, 9000), "a later press");
        assert!(!same_press(0, 100), "closed by a click");
    }
    #[test]
    fn off_takes_nothing() { assert_eq!(first_free(Key::Off, |_| panic!("asked for one")), None); }
    #[test]
    fn a_combination_another_program_has_is_given_up_and_taken_back() {
        // Without a window the keys belong to the thread, so another thread is another program.
        let (tell, told) = std::sync::mpsc::channel::<()>();
        let (ready, go) = std::sync::mpsc::channel::<bool>();
        let other = std::thread::spawn(move || {
            let mut s = Shortcut::new(null_mut());
            s.want(Key::J);
            ready.send(s.held == Some(Key::J)).unwrap();
            told.recv().unwrap();
        });
        if !go.recv().unwrap() { tell.send(()).unwrap(); return; } // some program on this computer really has it
        let mut s = Shortcut::new(null_mut());
        assert!(s.taken(Key::J));
        assert!(s.want(Key::J) && s.held.is_some() && s.held != Some(Key::J), "{:?}", s.held);
        tell.send(()).unwrap();
        other.join().unwrap();
        assert!(!s.taken(Key::J));
        assert!(s.want(Key::J) && s.held == Some(Key::J), "{:?}", s.held);
        assert!(!s.want(Key::J), "nothing has changed");
        assert!(s.want(Key::Off) && s.held.is_none());
    }
}
