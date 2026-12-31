//! PawsomePointer: a small pet that trots after the mouse.
#![windows_subsystem = "windows"]
mod arrow;
mod demo;
mod input;
mod monitor;
mod pace;
mod settings;
mod shortcut;
mod startup;
mod tray;
mod typing;
mod watch;
mod window;

use demo::Demo;
use input::{Event, Mouse};
use pace::Pace;
use settings::{Language, Pointer, Settings};
use paw_core::brain::{Brain, Frame};
use paw_core::math::{v2, V2};
use paw_core::raster::{render, View};
use paw_core::pack::Character;
use paw_core::rig::{build, room};
use paw_core::shelf::{self, Item};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::{env, os::windows::ffi::OsStrExt, path::{Path, PathBuf}, ptr::{null, null_mut}, time::{Instant, SystemTime, UNIX_EPOCH}};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const HELP: &str = "pawsomepointer [som|mek|muek|FILE.toml] [--size 128] [--dot | --paw] [--demo NAME [--at X,Y]] [--seconds N]\n\nNAME: walk run tap both drag scroll stroke shake sit sleep";
static TASKBAR_CREATED: AtomicU32 = AtomicU32::new(0);
/// News for the main loop: the taskbar is new, Windows has loaded its pointers again. Not messages, because an open menu or
/// question would swallow those.
static TASKBAR: AtomicBool = AtomicBool::new(false);
static POINTERS: AtomicBool = AtomicBool::new(false);
/// Messages to the main loop: something was picked in the menu, the menu is wanted.
const PICKED: u32 = WM_APP + 3;
const MENU: u32 = WM_APP + 5;
/// While typing it is this much of its usual self.
const FADED: f32 = 0.35;

/// `chosen`: the character in the settings file, whatever the command line says.
struct Options { settings: Settings, chosen: String, demo: Option<Demo>, at: Option<V2>, seconds: f64 }

fn options() -> Result<Options, String> {
    let args: Vec<String> = env::args().skip(1).collect();
    // A demo leaves the user's settings alone.
    let demo = args.iter().any(|a| a == "--demo");
    let settings = if demo { Settings::default() } else { Settings::load()? };
    let mut o = Options { chosen: settings.character.clone(), settings, demo: None, at: None, seconds: f64::MAX };
    let mut args = args.into_iter();
    while let Some(a) = args.next() {
        let mut value = || args.next().ok_or(format!("{a} needs a value\n\n{HELP}"));
        match a.as_str() {
            "--size" => o.settings.size = value()?.parse().ok().filter(|s| (48..=400).contains(s)).ok_or("--size: 48 to 400")?,
            "--seconds" => o.seconds = value()?.parse().map_err(|_| "--seconds: a number")?,
            "--dot" => o.settings.pointer = Pointer::Dot,
            "--paw" => o.settings.pointer = Pointer::Paw,
            "--demo" => o.demo = Some(Demo::parse(&value()?).ok_or(HELP)?),
            "--at" => o.at = Some(value()?.split_once(',').and_then(|(x, y)| Some(v2(x.parse().ok()?, y.parse().ok()?))).ok_or("--at: X,Y")?),
            // Whole, because it may be kept, and the next start may be from another folder.
            name if name.ends_with(".toml") => o.settings.character = std::path::absolute(name).map_err(|e| format!("{name}: {e}"))?.display().to_string(),
            name => o.settings.character = name.into(),
        }
    }
    Ok(o)
}

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if let [step @ ("--guard" | "--guarding"), pid] = args.iter().map(String::as_str).collect::<Vec<_>>()[..] { return arrow::guard(step, pid); }
    if let Err(e) = options().and_then(run) {
        complain(&e);
        std::process::exit(1);
    }
}

fn complain(e: &str) {
    let text: Vec<u16> = e.encode_utf16().chain([0]).collect();
    // SAFETY: both strings end in zero.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), w!("PawsomePointer"), MB_OK | MB_ICONERROR | MB_SETFOREGROUND); }
}

/// Asks before something is lost. No is the answer that is ready.
fn sure(question: &str) -> bool {
    let text: Vec<u16> = question.encode_utf16().chain([0]).collect();
    // SAFETY: both strings end in zero.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), w!("PawsomePointer"), MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2 | MB_SETFOREGROUND) == IDYES }
}

/// Moves a file to the Recycle Bin. On a drive that has none, Windows asks first. Returns whether the file is gone.
fn recycle(file: &Path) -> Result<bool, String> {
    let from: Vec<u16> = file.as_os_str().encode_wide().chain([0, 0]).collect();
    // SAFETY: plain data; the list of files ends in two zeros and outlives the call.
    let (failed, stopped) = unsafe {
        let mut job: SHFILEOPSTRUCTW = std::mem::zeroed();
        (job.wFunc, job.pFrom, job.fFlags) = (FO_DELETE, from.as_ptr(), (FOF_ALLOWUNDO | FOF_WANTNUKEWARNING | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16);
        (SHFileOperationW(&mut job) != 0, job.fAnyOperationsAborted != 0)
    };
    if stopped { Ok(false) } else if failed || file.exists() { Err(file.display().to_string()) } else { Ok(true) }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        tray::MESSAGE if matches!(l as u32, WM_RBUTTONUP | WM_LBUTTONUP) => { PostThreadMessageW(GetCurrentThreadId(), MENU, 0, 0); 0 }
        WM_HOTKEY => { if shortcut::pressed() { PostThreadMessageW(GetCurrentThreadId(), MENU, 0, 0); } 0 }
        // Only while a menu is open: otherwise `Mouse::drain` takes these.
        WM_INPUT => { input::read(l, |e| if matches!(e, input::Event::Click(_)) { shortcut::clicked(hwnd); }); DefWindowProcW(hwnd, message, w, l) }
        WM_CLOSE | WM_DESTROY => { PostQuitMessage(0); 0 }
        // Windows shuts down, or an installer closes everything it is about to replace. Staying would look like a crash.
        WM_ENDSESSION if w != 0 => { PostQuitMessage(0); 0 }
        WM_SETTINGCHANGE if w == SPI_SETCURSORS as usize => { POINTERS.store(true, Relaxed); 0 }
        WM_DISPLAYCHANGE => { POINTERS.store(true, Relaxed); 0 }
        m if m != 0 && m == TASKBAR_CREATED.load(Relaxed) => { TASKBAR.store(true, Relaxed); 0 }
        _ => DefWindowProcW(hwnd, message, w, l),
    }
}

/// `name` is the id of a character or a file. The file comes back too, if there is one.
fn load(name: &str) -> Result<(Character, Option<PathBuf>), String> {
    let file = Path::new(name);
    if file.extension().is_some_and(|e| e == "toml") && file.is_file() { return shelf::read(file).map(|c| (c, Some(file.into()))).map_err(|e| format!("{name}:\n{e}")); }
    shelf::find(name, Some(&folder()))
}
/// Where characters are read, kept and removed. It need not exist yet.
fn folder() -> PathBuf { shelf::folder(&env::current_exe().unwrap_or_default()) }

/// What the menu can change.
/// `rolled`: there is a new animal under the same name. `missing`: the character that was chosen and could not be loaded, as long as another stands in for it.
struct Choices { settings: Settings, paused: bool, shelf: Vec<Item>, rolled: bool, missing: Option<String> }

impl Choices {
    /// What goes into the file. Whoever only stands in is not a choice.
    fn kept(&self) -> Settings { Settings { character: self.missing.as_ref().unwrap_or(&self.settings.character).clone(), ..self.settings.clone() } }
    fn pick(&mut self, entry: usize) {
        let (before, stood_in) = (self.kept(), self.settings.character.clone());
        match entry {
            settings::PAUSE => self.paused ^= true,
            settings::STARTUP => if let Err(e) = startup::set(!startup::is_on()) {
                complain(&format!("{} (error {e})", self.settings.language.say("เปลี่ยนการเปิดพร้อม Windows ไม่ได้", "Starting with Windows could not be changed")));
            },
            settings::REMOVE.. => self.remove(entry - settings::REMOVE),
            settings::ROLL => match shelf::roll(&folder(), SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_nanos() as u64)) {
                Ok(()) => (self.settings.character, self.rolled) = (shelf::RANDOM.into(), true),
                Err(e) => self.refused(&e),
            },
            settings::KEEP => match shelf::keep(&folder()) { Ok(id) => self.settings.character = id, Err(e) => self.refused(&e) },
            _ => {
                let ids: Vec<String> = self.shelf.iter().filter_map(|i| match i { Item::Good { id, .. } => Some(id.clone()), _ => None }).collect();
                self.settings.pick(entry, &ids);
            }
        }
        if self.settings.character != stood_in || (settings::CHARACTER..settings::REMOVE).contains(&entry) { self.missing = None; }
        if self.kept() != before { if let Err(e) = self.kept().save() { self.refused(&e); } }
    }
    /// Everything is kept next to the program, so it has to be allowed to write there.
    fn refused(&self, e: &str) {
        complain(&format!("{e}\n\n{}", self.settings.language.say("PawsomePointer เก็บทุกอย่างไว้ในโฟลเดอร์ของตัวเอง ถ้าเขียนไม่ได้ (เช่นอยู่ใน Program Files) ให้ปิดแล้วย้ายไปโฟลเดอร์อื่น",
            "PawsomePointer keeps everything in its own folder. If it may not write there (in Program Files, for example), quit it and move it to another folder.")));
    }
    /// Removes a character by its place in the list. If it is the one on the screen, the one before it takes over.
    fn remove(&mut self, at: usize) {
        let all: Vec<(String, &str)> = self.shelf.iter().filter_map(|i| match i { Item::Good { id, name, name_en, .. } => Some((id.clone(), self.settings.language.say(name, name_en))), _ => None }).collect();
        let Some(file) = all.get(at).and_then(|a| shelf::added(&a.0, &folder())) else { return };
        let question = match self.settings.language {
            Language::Thai => format!("ลบ \"{}\" ออกจากรายชื่อไหม?\n\nไฟล์จะย้ายไปอยู่ในถังขยะ", all[at].1),
            Language::English => format!("Remove \"{}\" from the list?\n\nIts file goes to the Recycle Bin.", all[at].1),
        };
        if !sure(&question) { return; }
        match recycle(&file) {
            Ok(false) => {}
            Ok(true) => if self.settings.character == all[at].0 { self.settings.character = all[at.saturating_sub(1)].0.clone(); },
            Err(e) => self.refused(&e),
        }
    }
}

/// Handles waiting messages, leaving mouse events for `Mouse::drain`. Returns false when it is time to quit.
fn messages(tray: &mut Option<tray::Tray>, arrow: &arrow::Arrow, keys: &mut shortcut::Shortcut, choices: &mut Choices) -> bool {
    // SAFETY: MSG is plain data.
    unsafe {
        let mut m: MSG = std::mem::zeroed();
        for (from, to) in [(0, WM_INPUT - 1), (WM_INPUT + 1, u32::MAX)] {
            while PeekMessageW(&mut m, null_mut(), from, to, PM_REMOVE) != 0 {
                if m.message == WM_QUIT { return false; }
                if m.hwnd.is_null() {
                    match (m.message, m.wParam) {
                        (MENU, _) => {
                            choices.shelf = shelf::list(Some(&folder()));
                            open_with(keys, tray, &choices.settings); // the chosen keys may be free again
                            Mouse::listen(keys.window); // a click elsewhere closes the menu, also while the cat rests
                            PostThreadMessageW(GetCurrentThreadId(), PICKED, tray::menu(keys.window, &choices.settings, &choices.shelf, choices.paused, keys), 0);
                        }
                        (PICKED, settings::QUIT) => return false,
                        (PICKED, entry) => choices.pick(entry),
                        _ => {}
                    }
                }
                DispatchMessageW(&m);
            }
        }
        if TASKBAR.swap(false, Relaxed) { if let Some(t) = tray { t.again(); } }
        if POINTERS.swap(false, Relaxed) { arrow.renew(); }
        true
    }
}

/// Takes the keys that open the menu, and tells when they are not the chosen ones.
fn open_with(keys: &mut shortcut::Shortcut, tray: &mut Option<tray::Tray>, s: &Settings) {
    let Some(tray) = tray else { return };
    if !keys.want(s.menu_key) && !(keys.held.is_none() && s.menu_key != shortcut::Key::Off) { return; }
    let news = (keys.held != Some(s.menu_key) && s.menu_key != shortcut::Key::Off).then(|| {
        let (wanted, held) = (s.menu_key.name(), keys.held.map(|k| k.name()));
        match (s.language, held) {
            (Language::Thai, Some(held)) => format!("{wanted} มีโปรแกรมอื่นใช้อยู่ ตอนนี้ใช้ {held} เรียกเมนูแทน เลือกชุดอื่นได้ที่เมนู ปุ่มลัดเรียกเมนู"),
            (Language::Thai, None) => format!("{wanted} และชุดสำรองมีโปรแกรมอื่นใช้อยู่ทั้งหมด ตอนนี้เรียกเมนูได้จากไอคอนนี้"),
            (Language::English, Some(held)) => format!("Another program uses {wanted}. For now {held} opens the menu. You can choose others under Shortcut for this menu."),
            (Language::English, None) => format!("Other programs use {wanted} and all the spare ones. For now the menu opens from this icon."),
        }
    });
    tray.keys(keys.held, news.as_deref());
}

/// Sleeps until `seconds` have passed or something arrives.
fn wait(timer: HANDLE, seconds: f64, events: QUEUE_STATUS_FLAGS) {
    // SAFETY: the timer is ours and the time is a local.
    unsafe {
        SetWaitableTimer(timer, &-((seconds * 1e7) as i64), 0, None, null(), 0);
        MsgWaitForMultipleObjectsEx(1, &timer, INFINITE, events, MWMO_INPUTAVAILABLE);
    }
}

fn run(o: Options) -> Result<(), String> {
    // SAFETY: plain calls, results checked where they matter.
    let timer = unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        if o.demo.is_none() {
            CreateMutexW(null(), 0, w!("Local\\PawsomePointer"));
            if GetLastError() == ERROR_ALREADY_EXISTS { return Err(o.settings.language.say("PawsomePointer เปิดอยู่แล้ว", "PawsomePointer is already running").into()); }
        }
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
        let precise = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
        if precise.is_null() { CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS) } else { precise }
    };
    if timer.is_null() { return Err("CreateWaitableTimer failed".into()); }

    let mut choices = Choices { settings: o.settings, paused: false, shelf: shelf::list(Some(&folder())), rolled: false, missing: None };
    let (mut character, file) = match load(&choices.settings.character) {
        Ok(found) => found,
        // Its file may be gone or broken. That is no reason to stay away altogether.
        Err(e) if o.demo.is_none() => { complain(&format!("{e}\n\n{}", choices.settings.language.say("ใช้ \"ส้ม\" แทนไปก่อน", "Using \"Som\" instead for now"))); (choices.missing, choices.settings.character) = (Some(o.chosen), "som".into()); shelf::find("som", None)? }
        Err(e) => return Err(e),
    };
    let (mut watch, mut watched) = (watch::Watch::new(file), 0.0);
    let mut room = room(&character);
    let pixels = |room: &paw_core::rig::Room, scale: f32| ((room.w * scale).ceil() as usize, (room.h * scale).ceil() as usize);

    // SAFETY: no arguments that could be wrong.
    let middle = o.at.unwrap_or(unsafe { v2(GetSystemMetrics(SM_CXSCREEN) as f32, GetSystemMetrics(SM_CYSCREEN) as f32) } * 0.5);
    let pointer = |mouse: &mut Mouse, t: f64| match o.demo { Some(d) => d.pointer(t as f32, middle), None => mouse.position() };

    // The size is meant for a screen that enlarges nothing.
    let mut zoom = monitor::zoom(middle);
    let mut scale = choices.settings.size as f32 / 150.0 * zoom;
    let (w, h) = pixels(&room, scale);
    let mut window = window::Window::new(w, h, Some(window_proc)).ok_or("CreateWindow failed")?;
    let mut tray = o.demo.is_none().then(|| tray::Tray::new(window.hwnd, &character));
    let mut keys = shortcut::Shortcut::new(window.hwnd);
    open_with(&mut keys, &mut tray, &choices.settings);
    let mut mouse = Mouse::new(window.hwnd);
    let mut arrow = arrow::Arrow::new();

    let first = pointer(&mut mouse, 0.0);
    let new_brain = |at, scale, c: &_, s: &Settings| { let mut b = Brain::new(at, scale, c); b.eager = s.speed.eager(); b };
    let mut brain = new_brain(first + v2(if first.x > middle.x { -70.0 } else { 70.0 }, 30.0) * scale, scale, &character, &choices.settings);
    brain.screen = monitor::corners(first);
    if let Some(d) = o.demo { for _ in 0..(d.head_start() * 60.0) as u32 { brain.tick(1.0 / 60.0, first); } }

    let (start, mut last, mut pace) = (Instant::now(), 0.0f64, Pace::default());
    let (mut seen, mut period, mut checked): (Option<Frame>, f64, f64) = (None, monitor::refresh(first), 0.0);
    let (mut due, mut acted) = (0.0f64, 0u32);
    let (mut full, mut looked, mut home) = (false, -1.0, monitor::of(first));
    let (mut away, mut typing, mut visible, mut before, mut pressed) = (false, typing::Typing::default(), 1.0f32, first, None::<f64>);
    let mut applied = Settings { pointer: Pointer::Arrow, hide_from_screenshots: false, ..choices.settings.clone() };
    let (mut ticks, mut draws, mut late) = (0u32, 0u32, 0u32);
    loop {
        if !messages(&mut tray, &arrow, &mut keys, &mut choices) { break; }
        let now = start.elapsed().as_secs_f64();
        if now > o.seconds { break; }

        let mut other = None;
        if now - watched > 0.9 {
            watched = now;
            // Half-finished or wrong, it is left alone until the next change.
            other = watch.changed().and_then(|f| shelf::read(f).ok()).filter(|c| *c != character);
        }
        let rolled = std::mem::take(&mut choices.rolled);
        if applied != choices.settings || rolled {
            let s = &mut choices.settings;
            if s.pointer != applied.pointer { arrow.set(s.pointer); }
            if s.menu_key != applied.menu_key || s.language != applied.language { open_with(&mut keys, &mut tray, s); }
            if s.hide_from_screenshots != applied.hide_from_screenshots && !window.keep_out_of_screenshots(s.hide_from_screenshots) {
                complain(s.language.say("Windows รุ่นนี้ซ่อนแมวจากภาพจับหน้าจอไม่ได้", "This version of Windows cannot hide the cat from screenshots"));
                s.hide_from_screenshots = false;
            }
            brain.eager = s.speed.eager();
            if s.character != applied.character || rolled { match load(&s.character) {
                Ok((c, file)) => (other, watch) = (Some(c), watch::Watch::new(file)),
                Err(e) => { complain(&e); s.character = applied.character.clone(); }
            } }
            (applied, zoom) = (s.clone(), 0.0); // whatever changed, fit the picture again
        }

        if let Some(c) = other {
            (room, character, zoom) = (paw_core::rig::room(&c), c, 0.0);
            brain = new_brain(seen.map_or(first, |f| f.at), scale, &character, &choices.settings);
            if let Some(t) = &mut tray { t.show(&character); }
        }

        // Out of the way: nothing to draw, and the mouse need not wake it.
        if now - looked > 0.45 { (looked, full) = (now, choices.settings.hide_on_full_screen && o.demo.is_none() && monitor::is_full(mouse.position())); }
        if away != (choices.paused || full) {
            away = !away;
            if away { window.hide(); } else { Mouse::listen(window.hwnd); brain.press(false); (seen, pressed) = (None, None); }
        }
        if away {
            mouse.stop();
            mouse.drain(|_| {}); // what had queued up before would wake it at once, for ever
            if choices.paused { wait(timer, 3600.0, QS_ALLINPUT) } else { wait(timer, 0.5, QS_ALLINPUT) }
            last = start.elapsed().as_secs_f64();
            continue;
        }

        let mut events = vec![];
        let mut busy = mouse.drain(|e| events.push(e)) && o.demo.is_none();
        match o.demo {
            Some(d) => acted = d.act(now, acted, &mut brain),
            None => for e in events {
                match e {
                    Event::Click(b) => { brain.click(b); if b == paw_core::brain::Button::Left { brain.press(true); pressed = Some(now); } }
                    Event::Release => { brain.press(false); pressed = None; }
                    Event::Wheel(forward) => brain.scroll(forward),
                }
            }
        }
        // Some windows swallow the news of a button let go.
        if pressed.is_some_and(|t| now - t > 0.15) && !Mouse::is_left_down() { brain.press(false); pressed = None; }
        let p = pointer(&mut mouse, now);
        busy |= p != before && o.demo.is_none();
        before = p;
        if busy { pace.mouse(now); }
        let faded = typing.now(now, Mouse::last_input(), busy) && choices.settings.fade_when_typing && o.demo.is_none();

        brain.screen = monitor::corners(p);
        let step = now - last;
        let f = brain.tick(step as f32, p);
        ticks += 1;
        if f.wait == 0.0 && step > period * 1.6 { late += 1; }
        last = now;

        if now - checked > 1.0 || zoom == 0.0 || monitor::of(f.at) != home {
            (period, checked, home) = (monitor::refresh(f.at), now, monitor::of(f.at));
            let there = monitor::zoom(f.at);
            if there != zoom {
                zoom = there;
                let new = choices.settings.size as f32 / 150.0 * zoom;
                if new != scale { scale = new; brain.set_scale(scale); }
                let (w, h) = pixels(&room, scale);
                window.resize(w, h);
                seen = None;
            }
        }
        // Fades out gently and comes back quickly.
        let want = choices.settings.opacity as f32 / 100.0 * if faded { FADED } else { 1.0 };
        let most = step.min(0.05) as f32 * if want > visible { 6.0 } else { 2.5 };
        visible = if seen.is_none() { want } else { visible + (want - visible).clamp(-most, most) };
        let alpha = (visible * 255.0).round() as u8;
        let fading = alpha != window.alpha || visible != want;
        window.alpha = alpha;

        let (w, h) = window.size();
        // The spot on the ground sits at the origin, measured from the lower left corner of the picture.
        let at = ((f.at.x - room.origin.x * scale).round() as i32, (f.at.y - (h as f32 - room.origin.y * scale)).round() as i32);
        let mut changed = seen.is_none_or(|s| s.pose != f.pose || s.heading != f.heading);
        if pace.draw(now, if seen.is_none() { 0.0 } else { f.wait }, changed) {
            render(&build(&character, &f.pose, f.heading), View { scale, origin: room.origin }, window.pixels(), w, h);
            window.present(at);
            pace.drew(now);
            draws += 1;
            (seen, changed) = (Some(f), false);
        } else if seen.is_some() { if fading { window.present(at) } else { window.move_to(at) } }

        // A quiet cat changes a little on every tick; only a sleeping one has a last picture to finish.
        let next = pace.next(now, f.wait, fading || seen.is_none() || changed && f.wait.is_infinite(), period);
        due = Pace::due(due, now, next.sleep, period);
        wait(timer, (due - start.elapsed().as_secs_f64()).max(0.0005), if next.wake_on_mouse { QS_ALLINPUT } else { QS_ALLINPUT & !QS_RAWINPUT });
    }
    mouse.stop();
    if o.demo.is_some() {
        // Only seen when the output is sent to a file, as tools/measure.ps1 does.
        let secs = start.elapsed().as_secs_f64();
        println!("{:.0} Hz, {:.1} ticks/s, {:.1} drawings/s, {late} of {ticks} ticks late", 1.0 / period, ticks as f64 / secs, draws as f64 / secs);
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn one_that_only_stands_in_is_not_kept() {
        let mut c = Choices { settings: Settings::default(), paused: false, shelf: shelf::list(None), rolled: false, missing: Some("mine-7".into()) };
        let file = env::current_exe().unwrap().with_file_name("config.toml");
        c.pick(settings::SIZE);
        let first = Settings::load().unwrap();
        assert!(first.character == "mine-7" && first.size == 96 && c.settings.character == "som");
        c.pick(settings::CHARACTER); // now it is chosen
        let then = Settings::load();
        std::fs::remove_file(file).unwrap();
        assert_eq!(then.unwrap(), Settings { size: 96, ..Settings::default() });
    }
}
