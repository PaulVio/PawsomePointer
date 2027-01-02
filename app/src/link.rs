//! What the pet and the window with the settings tell each other. They are two programs made from one file, so that the
//! window costs nothing while it is closed. As long as there is a pet, only it writes config.toml.
use crate::settings::Settings;
use std::{env, path::PathBuf, ptr::{null, null_mut}, sync::Mutex};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, WAIT_OBJECT_0};
use windows_sys::Win32::System::DataExchange::COPYDATASTRUCT;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// The names of the two windows, for Windows.
#[cfg(not(test))]
pub const PET: *const u16 = w!("PawsomePointer");
#[cfg(not(test))]
pub const PANEL: *const u16 = w!("PawsomePointerSettings");
/// Held by the pet from its first moment to its last. There is one for all copies of the program.
#[cfg(not(test))]
pub const ALIVE: *const u16 = w!("Local\\PawsomePointer");
// The tests must never reach a program that somebody is using meanwhile.
#[cfg(test)]
pub const PET: *const u16 = w!("PawsomePointerTest");
#[cfg(test)]
pub const PANEL: *const u16 = w!("PawsomePointerTestSettings");
#[cfg(test)]
pub const ALIVE: *const u16 = w!("Local\\PawsomePointerTest");

/// What a slider changes.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Knob { Size, Opacity, Speed }

#[derive(Clone, Debug, PartialEq)]
pub enum Note {
    // To the pet.
    /// The window is open and wants to know how things are.
    Hello,
    /// Chosen. `fresh`: the animal has a new look under its old name.
    Set { settings: Settings, fresh: bool },
    /// A slider is being pulled: show it, and keep nothing yet. Comes again and again until the button is let go.
    Try { settings: Settings, knob: Knob },
    Pause(bool),
    Quit,
    /// Do not quit after all.
    Stay,
    // To the window.
    State { settings: Settings, paused: bool, fresh: bool },
    Show,
}

/// Says that a message is one of ours, and of this version.
const MARK: usize = 0x5057_0200;
/// The settings are two thousand letters with all their notes. Whatever is much longer is not from us.
const MOST: usize = 16 * 1024;

impl Note {
    fn write(&self) -> (usize, String) {
        let (kind, text) = match self {
            Note::Hello => (0, String::new()),
            Note::Set { settings, fresh: false } => (1, settings.text()),
            Note::Set { settings, fresh: true } => (2, settings.text()),
            Note::Try { settings, knob } => (match knob { Knob::Size => 3, Knob::Opacity => 4, Knob::Speed => 5 }, settings.text()),
            Note::Pause(false) => (6, String::new()),
            Note::Pause(true) => (7, String::new()),
            Note::Quit => (8, String::new()),
            Note::State { settings, paused, fresh } => (if *fresh { 12 } else { 9 } + *paused as usize, settings.text()),
            Note::Show => (11, String::new()),
            Note::Stay => (14, String::new()),
        };
        (MARK | kind, text)
    }
    fn read(kind: usize, text: &[u8]) -> Option<Note> {
        if kind & !0xFF != MARK || text.len() > MOST { return None; }
        let settings = || Settings::parse(std::str::from_utf8(text).ok()?).ok();
        Some(match kind & 0xFF {
            0 => Note::Hello,
            k @ (1 | 2) => Note::Set { settings: settings()?, fresh: k == 2 },
            k @ 3..=5 => Note::Try { settings: settings()?, knob: [Knob::Size, Knob::Opacity, Knob::Speed][k - 3] },
            k @ (6 | 7) => Note::Pause(k == 7),
            8 => Note::Quit,
            k @ (9 | 10 | 12 | 13) => Note::State { settings: settings()?, paused: k == 10 || k == 13, fresh: k > 11 },
            11 => Note::Show,
            14 => Note::Stay,
            _ => return None,
        })
    }
}

/// The folder of a program that runs. Whatever way it was started, through a link to the folder or a letter that stands for it, this is where it really is.
fn folder(process: HANDLE) -> Option<PathBuf> {
    let (mut path, mut len) = ([0u16; 1024], 1024);
    // SAFETY: the buffer is passed with its size, and the handle is open.
    if unsafe { QueryFullProcessImageNameW(process, 0, path.as_mut_ptr(), &mut len) } == 0 { return None; }
    PathBuf::from(String::from_utf16_lossy(&path[..len as usize]).to_lowercase()).parent().map(Into::into)
}
/// The folder of the program that a window belongs to.
fn home(hwnd: HWND) -> Option<PathBuf> {
    let mut pid = 0;
    // SAFETY: the handle is checked and closed.
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        let of = OpenProcess(PROCESS_QUERY_LIMITED_INFORMATION, 0, pid);
        if of.is_null() { return None; }
        let found = folder(of);
        CloseHandle(of);
        found
    }
}
/// The folder of this program, to be compared with others.
pub fn own_home() -> PathBuf {
    // SAFETY: stands for this process and need not be closed.
    folder(unsafe { GetCurrentProcess() }).or_else(|| env::current_exe().ok()?.parent().map(Into::into)).unwrap_or_default()
}

/// The window of that name, if it belongs to this copy of the program. Another copy has other characters and settings.
pub fn find(name: *const u16) -> Option<HWND> { windows(name).into_iter().find(|h| home(*h).is_none_or(|h| h == own_home())) }
/// Those of all copies.
fn windows(name: *const u16) -> Vec<HWND> {
    let mut all: Vec<HWND> = vec![];
    // SAFETY: the name ends in zero.
    while let Some(next) = Some(unsafe { FindWindowExW(null_mut(), all.last().copied().unwrap_or(null_mut()), name, null()) }).filter(|h| !h.is_null() && !all.contains(h)) { all.push(next); }
    all
}

/// What has become of a note to the pet.
#[derive(Clone, Copy, Debug, PartialEq)]
pub enum Reach {
    Took,
    /// It is there and does not listen: it has only just started, or Windows keeps it waiting. It will, later.
    Busy,
    /// There is none, so nobody else keeps the settings of this copy.
    Nobody,
}
/// Whether the pet can be reached at all.
pub fn pet() -> Reach {
    if find(PET).is_some() { return Reach::Took; }
    // SAFETY: the name ends in zero, the handle is checked and closed.
    let alive = unsafe { let m = OpenMutexW(SYNCHRONIZATION_SYNCHRONIZE, 0, ALIVE); if !m.is_null() { CloseHandle(m); } !m.is_null() };
    if alive && windows(PET).is_empty() { Reach::Busy } else { Reach::Nobody }
}
pub fn tell(note: &Note) -> Reach {
    if send(PET, note) { return Reach::Took; }
    match pet() { Reach::Nobody => Reach::Nobody, _ => Reach::Busy }
}
/// Ends the pet and waits until it is gone. Returns whether it is; one that is asking something may take longer.
pub fn end_pet() -> bool { end(PET) }
/// `--quit`, for the installer: the same with the window. A pet that asks something before it has a window of its own cannot be told.
/// The window first: it may be asking something and stay, and then the pet should not have gone for nothing.
/// An update that is under way starts both itself, so they are looked for once more when it is over.
pub fn end_all() -> bool {
    for _ in 0..3 {
        if pet() == Reach::Busy || !end(PANEL) || !end(PET) || !crate::update::is_over() { return false; }
        if find(PANEL).is_none() && find(PET).is_none() { return true; }
    }
    false
}
fn end(to: *const u16) -> bool {
    let Some(hwnd) = find(to) else { return true };
    let mut pid = 0;
    // SAFETY: the handle is checked and closed.
    unsafe {
        GetWindowThreadProcessId(hwnd, &mut pid);
        let it = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if it.is_null() { return find(to).is_none(); }
        let ends = |ms| WaitForSingleObject(it, ms) == WAIT_OBJECT_0;
        // It must not end long after that, when nobody reckons with it any more. If it has already begun to, there is nothing to take back.
        let gone = send(to, &Note::Quit) && ends(10_000) || !send(to, &Note::Stay) && ends(5_000);
        CloseHandle(it);
        gone
    }
}
/// Asks the pet, of whatever copy, to open its own window. It may have been started a moment ago, and have none to be asked through.
pub fn knock() {
    for _ in 0..40 {
        // SAFETY: to it this is a click on its icon. Whoever was just started may pass on the right to come to the front.
        if let Some(&h) = windows(PET).first() { unsafe { AllowSetForegroundWindow(ASFW_ANY); PostMessageW(h, crate::tray::MESSAGE, 0, WM_LBUTTONUP as LPARAM); } return; }
        std::thread::sleep(std::time::Duration::from_millis(50));
    }
}

/// Returns whether it has arrived.
pub fn send(to: *const u16, note: &Note) -> bool {
    let Some(hwnd) = find(to) else { return false };
    let (kind, text) = note.write();
    let data = COPYDATASTRUCT { dwData: kind, cbData: text.len() as u32, lpData: text.as_ptr() as *mut _ };
    let mut answer = 0;
    // SAFETY: the text outlives the call. One that hangs is not waited for.
    unsafe { SendMessageTimeoutW(hwnd, WM_COPYDATA, 0, &raw const data as LPARAM, SMTO_ABORTIFHUNG, 500, &mut answer) != 0 && answer != 0 }
}

/// Notes that have come and not been read. A menu or a question may be open when they arrive.
static MAIL: Mutex<Vec<Note>> = Mutex::new(vec![]);

/// For WM_COPYDATA. Returns whether it was one of ours.
///
/// # Safety
/// `data` has to be what came with that message.
pub unsafe fn receive(data: LPARAM) -> bool {
    let d = &*(data as *const COPYDATASTRUCT);
    let text = if d.lpData.is_null() || d.cbData == 0 { &[][..] } else { std::slice::from_raw_parts(d.lpData.cast::<u8>(), d.cbData as usize) };
    let Some(note) = Note::read(d.dwData, text) else { return false };
    let mut mail = MAIL.lock().unwrap();
    if note == Note::Stay { let n = mail.len(); mail.retain(|m| *m != Note::Quit); return mail.len() < n; }
    // Of a slider only the last place counts.
    if let (Some(Note::Try { .. }), Note::Try { .. }) = (mail.last(), &note) { mail.pop(); }
    mail.push(note);
    // It may arrive while its reader is asking another program something, after having looked here. So it does not fall asleep over it.
    PostThreadMessageW(GetCurrentThreadId(), WM_NULL, 0, 0);
    true
}
pub fn mail() -> Vec<Note> { std::mem::take(&mut MAIL.lock().unwrap()) }

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::{Language, Speed};
    fn some() -> Settings { Settings { character: r"D:\แมว\it's.toml".into(), size: 171, speed: Speed(73), opacity: 45, language: Language::Thai, ..Settings::default() } }
    #[test]
    fn every_note_arrives_as_it_was_sent() {
        let s = some();
        let all = [Note::Hello, Note::Set { settings: s.clone(), fresh: false }, Note::Set { settings: s.clone(), fresh: true }, Note::Try { settings: s.clone(), knob: Knob::Size }, Note::Try { settings: s.clone(), knob: Knob::Opacity },
            Note::Try { settings: s.clone(), knob: Knob::Speed }, Note::Pause(true), Note::Pause(false), Note::Quit, Note::State { settings: s.clone(), paused: true, fresh: false }, Note::State { settings: s.clone(), paused: false, fresh: false }, Note::State { settings: s.clone(), paused: true, fresh: true }, Note::State { settings: s, paused: false, fresh: true }, Note::Show, Note::Stay];
        for n in all { let (kind, text) = n.write(); assert_eq!(Note::read(kind, text.as_bytes()), Some(n)); }
    }
    #[test]
    fn whatever_else_arrives_is_left_alone() {
        let (kind, text) = Note::Set { settings: some(), fresh: false }.write();
        assert_eq!(Note::read(kind & 0xFF, text.as_bytes()), None, "from another program");
        assert_eq!(Note::read(kind + 0x100, text.as_bytes()), None, "from another version");
        assert_eq!(Note::read(MARK | 99, b""), None);
        assert_eq!(Note::read(kind, b"size = 9999"), None, "a size there is not");
        assert_eq!(Note::read(kind, b"size = \xff"), None, "no text at all");
        assert_eq!(Note::read(kind, &vec![b' '; MOST + 1]), None, "far too long");
    }
    #[test]
    fn of_a_slider_only_the_last_place_is_read() {
        let give = |n: Note| { let (kind, text) = n.write(); let d = COPYDATASTRUCT { dwData: kind, cbData: text.len() as u32, lpData: text.as_ptr() as *mut _ }; unsafe { receive(&raw const d as LPARAM) } };
        let at = |size| Note::Try { settings: Settings { size, ..some() }, knob: Knob::Size };
        for n in [Note::Hello, at(100), at(101), at(102), Note::Pause(true), at(103)] { assert!(give(n)); }
        assert_eq!(mail(), [Note::Hello, at(102), Note::Pause(true), at(103)]);
        assert!(mail().is_empty());
        // Whoever does not get an answer in time takes the question back.
        for n in [Note::Pause(true), Note::Quit] { assert!(give(n)); }
        assert!(give(Note::Stay) && !give(Note::Stay), "only once is there something to take back");
        assert_eq!(mail(), [Note::Pause(true)]);
    }
}
