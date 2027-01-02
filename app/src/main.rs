//! PawsomePointer: a small pet that trots after the mouse.
#![windows_subsystem = "windows"]
mod arrow;
mod demo;
mod input;
mod link;
mod monitor;
mod pace;
mod panel;
mod settings;
mod shortcut;
mod startup;
mod talk;
mod tray;
mod typing;
mod update;
mod watch;
mod window;

use demo::Demo;
use input::{Event, Mouse};
use link::{Knob, Note};
use panel::Start;
use pace::Pace;
use talk::{complain, refused};
use settings::{Language, Pointer, Settings};
use paw_core::brain::{Brain, Frame};
use paw_core::math::{v2, V2};
use paw_core::raster::{render, View};
use paw_core::pack::Character;
use paw_core::rig::{build, room};
use paw_core::shelf::{self, Item};
use std::sync::atomic::{AtomicBool, AtomicU32, Ordering::Relaxed};
use std::{env, path::{Path, PathBuf}, ptr::{null, null_mut}, time::{Instant, SystemTime, UNIX_EPOCH}};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::System::Threading::*;
use windows_sys::Win32::UI::HiDpi::*;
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

fn options(args: Vec<String>) -> Result<Options, String> {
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
    match args.iter().map(String::as_str).collect::<Vec<_>>()[..] { ["--settings"] => return panel::run(Start::Plain), ["--settings", "--first"] => return panel::run(Start::First),
        // See update.rs.
        ["--check"] => std::process::exit(!update::check() as i32),
        // See tools/setup/setup.iss.
        // 1 is what a program ends with that somebody else has ended.
        ["--quit"] => std::process::exit(if link::end_all() { 0 } else { 75 }),
        ["--install", window, pet] => return update::install(window.parse().unwrap_or(0), pet == "pet"),
        ["--settings", "--updated"] => return panel::run(Start::Updated),
        // Whoever has started this brings the old one back if it fails, and says so.
        ["--updated"] => { update::fail_if_asked(); std::process::exit(options(vec![]).and_then(run).is_err() as i32) }
        _ => {} }
    if let [step @ ("--guard" | "--guarding"), pid] = args.iter().map(String::as_str).collect::<Vec<_>>()[..] { return arrow::guard(step, pid); }
    if let Err(e) = options(args).and_then(run) {
        complain(&e);
        std::process::exit(1);
    }
}

/// Opens the window with the settings, or brings it to the front. `first`: nobody has seen it yet.
fn open_panel(first: bool) {
    // SAFETY: no pointers. The click was ours, so the window may come to the front in our place.
    unsafe { AllowSetForegroundWindow(ASFW_ANY); }
    if !link::send(link::PANEL, &Note::Show) { let _ = arrow::start(if first { "--settings --first" } else { "--settings" }); }
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    match message {
        tray::MESSAGE if l as u32 == WM_RBUTTONUP => { PostThreadMessageW(GetCurrentThreadId(), MENU, 0, 0); 0 }
        tray::MESSAGE if l as u32 == WM_LBUTTONUP => { PostThreadMessageW(GetCurrentThreadId(), PICKED, settings::WINDOW, 0); 0 }
        WM_COPYDATA => link::receive(l) as LRESULT,
        WM_HOTKEY => { if shortcut::pressed() { PostThreadMessageW(GetCurrentThreadId(), MENU, 0, 0); } 0 }
        // Only while a menu is open: otherwise `Mouse::drain` takes these.
        WM_INPUT => { input::read(l, |e| if matches!(e, input::Event::Click(_)) { shortcut::clicked(hwnd); }); DefWindowProcW(hwnd, message, w, l) }
        // Not when it is destroyed: that is the end anyway, and a message that still has to be shown would close at once.
        WM_CLOSE => { PostQuitMessage(0); 0 }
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
#[cfg(not(test))]
fn folder() -> PathBuf { shelf::folder(&env::current_exe().unwrap_or_default()) }
/// The tests must never touch the characters of the project.
#[cfg(test)]
fn folder() -> PathBuf { env::temp_dir().join(format!("paw-app-{}", std::process::id())) }

/// What the menu and the window with the settings can change.
/// `rolled`: there is a new animal under the same name. `missing`: the character that was chosen and could not be loaded, as long as another stands in for it.
/// `saved`: what the file says, or None for a demo, which keeps nothing. `trying`: the slider that is being pulled, and when that was last said.
/// `told`: what the window knows. `news`: the animal looks different now, though its name is the same.
struct Choices { settings: Settings, paused: bool, shelf: Vec<Item>, rolled: bool, missing: Option<String>, saved: Option<Settings>, trying: Option<(Knob, f64)>, told: Option<(Settings, bool)>, news: bool, quit: bool }
/// Without news for so long, whoever was pulling a slider has gone.
const SILENT: f64 = 1.5;

impl Choices {
    /// What goes into the file. Whoever only stands in is not a choice.
    fn kept(&self) -> Settings { Settings { character: self.missing.as_ref().unwrap_or(&self.settings.character).clone(), ..self.settings.clone() } }
    /// From the menu.
    fn pick(&mut self, entry: usize) {
        match entry {
            settings::QUIT => self.quit = true,
            settings::PAUSE => self.paused ^= true,
            settings::WINDOW => open_panel(false),
            settings::ROLL => match shelf::roll(&folder(), seed()) {
                Ok(()) => (self.settings.character, self.rolled, self.news, self.missing) = (shelf::RANDOM.into(), true, true, None),
                Err(e) => refused(&self.settings, &e),
            },
            settings::KEEP => match shelf::keep(&folder()) { Ok(id) => self.settings.character = id, Err(e) => refused(&self.settings, &e) },
            settings::CHARACTER.. => if let Some(id) = self.shelf.iter().filter_map(|i| match i { Item::Good { id, .. } => Some(id), _ => None }).nth(entry - settings::CHARACTER) {
                (self.settings.character, self.missing) = (id.clone(), None);
            },
            _ => {}
        }
    }
    /// From the window. `now` is in seconds.
    fn heed(&mut self, note: Note, now: f64) {
        match note {
            Note::Set { settings, fresh } => { self.trying = None; self.rolled |= fresh; self.told = Some((settings.clone(), self.paused)); self.take(settings); }
            Note::Try { settings, knob } => { self.trying = Some((knob, now)); self.take(settings); }
            Note::Pause(yes) => { self.paused = yes; self.told = Some((self.settings.clone(), yes)); }
            Note::Hello => self.told = None,
            Note::Quit => self.quit = true,
            Note::State { .. } | Note::Show | Note::Stay => {}
        }
    }
    fn take(&mut self, mut s: Settings) {
        // It has not heard yet who stands in for the one that is missing. Unless that one is back, and was chosen on purpose.
        if !self.rolled && self.missing.as_ref() == Some(&s.character) && load(&s.character).is_err() { s.character = self.settings.character.clone(); }
        if s.character != self.settings.character || self.rolled { self.missing = None; }
        self.settings = s;
    }
    /// Once in every round: writes the file if something else was chosen, and tells the window what it does not know yet.
    fn settle(&mut self, now: f64) {
        if self.trying.is_some_and(|(_, last)| now - last > SILENT) { self.trying = None; }
        if self.trying.is_some() { return; }
        self.keep();
        if let Some(note) = self.untold() { link::send(link::PANEL, &note); }
    }
    fn keep(&mut self) {
        let kept = self.kept();
        if self.trying.is_some() || self.saved.as_ref().is_none_or(|s| *s == kept) { return; }
        if let Err(e) = kept.save() { refused(&self.settings, &e); }
        self.saved = Some(kept);
    }
    /// What the window does not know yet. It counts as told from now on.
    fn untold(&mut self) -> Option<Note> {
        let state = (self.settings.clone(), self.paused);
        if self.saved.is_none() || self.told.as_ref() == Some(&state) && !self.news { return None; }
        self.told = Some(state.clone());
        Some(Note::State { settings: state.0, paused: state.1, fresh: std::mem::take(&mut self.news) })
    }
    /// Takes a break. Whoever pulls at its size or opacity wants to see it all the same.
    fn resting(&self) -> bool { self.paused && !matches!(self.trying, Some((Knob::Size | Knob::Opacity, _))) }
}
/// Another number every time.
fn seed() -> u64 { SystemTime::now().duration_since(UNIX_EPOCH).map_or(0, |t| t.as_nanos() as u64) }

/// Handles waiting messages, leaving mouse events for `Mouse::drain`. Returns false when it is time to quit.
fn messages(tray: &mut Option<tray::Tray>, arrow: &arrow::Arrow, keys: &mut shortcut::Shortcut, choices: &mut Choices, now: f64) -> bool {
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
                            PostThreadMessageW(GetCurrentThreadId(), PICKED, tray::menu(keys.window, &choices.settings, &choices.shelf, choices.paused), 0);
                        }
                        (PICKED, entry) => choices.pick(entry),
                        _ => {}
                    }
                }
                DispatchMessageW(&m);
            }
        }
        for note in link::mail() { choices.heed(note, now); }
        choices.settle(now);
        if choices.quit { return false; }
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
            (Language::Thai, Some(held)) => format!("{wanted} มีโปรแกรมอื่นใช้อยู่ ตอนนี้ใช้ {held} เรียกเมนูแทน เลือกชุดอื่นได้ในหน้าต่างตั้งค่า"),
            (Language::Thai, None) => format!("{wanted} และชุดสำรองมีโปรแกรมอื่นใช้อยู่ทั้งหมด ตอนนี้เรียกเมนูได้จากไอคอนนี้"),
            (Language::English, Some(held)) => format!("Another program uses {wanted}. For now {held} opens the menu. You can choose others in the settings."),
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
            CreateMutexW(null(), 0, link::ALIVE);
            // It is there already, perhaps from another folder. Whoever starts it again is looking for something to click on.
            if GetLastError() == ERROR_ALREADY_EXISTS { link::knock(); return Ok(()); }
        }
        TASKBAR_CREATED.store(RegisterWindowMessageW(w!("TaskbarCreated")), Relaxed);
        let precise = CreateWaitableTimerExW(null(), null(), CREATE_WAITABLE_TIMER_HIGH_RESOLUTION, TIMER_ALL_ACCESS);
        if precise.is_null() { CreateWaitableTimerExW(null(), null(), 0, TIMER_ALL_ACCESS) } else { precise }
    };
    if timer.is_null() { return Err("CreateWaitableTimer failed".into()); }

    let first_time = o.demo.is_none() && Settings::is_new();
    let mut choices = Choices { settings: o.settings, paused: false, shelf: shelf::list(Some(&folder())), rolled: false, missing: None, saved: None, trying: None, told: None, news: false, quit: false };
    let (mut character, file) = match load(&choices.settings.character) {
        Ok(found) => found,
        // Its file may be gone or broken. That is no reason to stay away altogether.
        Err(e) if o.demo.is_none() => { complain(&format!("{e}\n\n{}", choices.settings.language.say("ใช้ \"ส้ม\" แทนไปก่อน", "Using \"Som\" instead for now"))); (choices.missing, choices.settings.character) = (Some(o.chosen), "som".into()); shelf::find("som", None)? }
        Err(e) => return Err(e),
    };
    if o.demo.is_none() { choices.saved = Some(choices.kept()); }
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

    // Where nothing can be kept it would be the first time for ever.
    if first_time && choices.kept().save().is_ok() { open_panel(true); }
    let (start, mut last, mut pace) = (Instant::now(), 0.0f64, Pace::default());
    let (mut seen, mut period, mut checked): (Option<Frame>, f64, f64) = (None, monitor::refresh(first), 0.0);
    let (mut due, mut acted) = (0.0f64, 0u32);
    let (mut full, mut looked, mut home) = (false, -1.0, monitor::of(first));
    let (mut away, mut typing, mut visible, mut before, mut pressed) = (false, typing::Typing::default(), 1.0f32, first, None::<f64>);
    let mut applied = Settings { pointer: Pointer::Arrow, hide_from_screenshots: false, ..choices.settings.clone() };
    let (mut ticks, mut draws, mut late) = (0u32, 0u32, 0u32);
    loop {
        if !messages(&mut tray, &arrow, &mut keys, &mut choices, start.elapsed().as_secs_f64()) { break; }
        let now = start.elapsed().as_secs_f64();
        if now > o.seconds { break; }

        let mut other = None;
        if now - watched > 0.9 {
            watched = now;
            // Half-finished or wrong, it is left alone until the next change.
            other = watch.changed().and_then(|f| shelf::read(f).ok()).filter(|c| *c != character);
            choices.news |= other.is_some();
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
        if away != (choices.resting() || full) {
            away = !away;
            if away { window.hide(); } else {
                // Called for by a slider it has to be there at once, not on its way from where it was left.
                if choices.trying.is_some() { brain = new_brain(mouse.position() + v2(-27.0, 5.5) * scale, scale, &character, &choices.settings); }
                Mouse::listen(window.hwnd); brain.press(false); (seen, pressed) = (None, None); }
        }
        if away {
            mouse.stop();
            mouse.drain(|_| {}); // what had queued up before would wake it at once, for ever
            if choices.resting() && choices.trying.is_none() { wait(timer, 3600.0, QS_ALLINPUT) } else { wait(timer, 0.5, QS_ALLINPUT) }
            last = start.elapsed().as_secs_f64();
            continue;
        }

        let mut events = vec![];
        let mut busy = mouse.drain(|e| events.push(e)) && o.demo.is_none();
        match o.demo {
            Some(d) => acted = d.act(now, acted, &mut brain),
            // The hand is on a slider. Jumping at it now, the pet would hide how large it is.
            None if choices.trying.is_some() => { brain.press(false); pressed = None; }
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
        let next = pace.next(now, f.wait, fading || seen.is_none() || changed && f.wait.is_infinite(), period, if choices.settings.fade_when_typing { pace::LISTEN } else { pace::GLANCE });
        due = Pace::due(due, now, next.sleep, period);
        wait(timer, (due - start.elapsed().as_secs_f64()).max(0.0005), if next.wake_on_mouse { QS_ALLINPUT } else { QS_ALLINPUT & !QS_RAWINPUT });
    }
    mouse.stop();
    // Without the pet the window has nothing left to set.
    if o.demo.is_none() { link::send(link::PANEL, &Note::Quit); }
    drop((arrow, keys, tray));
    // SAFETY: the window is ours and nobody uses it any more. From now on the other window keeps what is chosen, as soon as this program has ended.
    unsafe { DestroyWindow(window.hwnd); }
    // What came after the last look is kept as well.
    for note in link::mail() { choices.heed(note, 0.0); }
    choices.keep();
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
    /// All tests here share one file, next to the test program.
    static FILE: std::sync::Mutex<()> = std::sync::Mutex::new(());
    fn some() -> Choices { Choices { settings: Settings::default(), paused: false, shelf: shelf::list(None), rolled: false, missing: None, saved: Some(Settings::default()), trying: None, told: None, news: false, quit: false } }
    fn file() -> PathBuf { env::current_exe().unwrap().with_file_name("config.toml") }
    fn sized(size: u32) -> Settings { Settings { size, ..Settings::default() } }

    #[test]
    fn one_that_only_stands_in_is_not_kept() {
        let _one = FILE.lock().unwrap();
        let mut c = Choices { missing: Some("mine-7".into()), saved: Some(Settings { character: "mine-7".into(), ..Settings::default() }), ..some() };
        c.settle(0.0);
        assert!(!file().exists(), "nothing was chosen");
        c.heed(Note::Set { settings: sized(96), fresh: false }, 0.0);
        c.settle(0.0);
        let first = Settings::load().unwrap();
        assert!(first.character == "mine-7" && first.size == 96 && c.settings.character == "som");
        c.pick(settings::CHARACTER); // now it is chosen
        c.settle(0.0);
        let then = Settings::load();
        std::fs::remove_file(file()).unwrap();
        assert_eq!(then.unwrap(), sized(96));
    }
    #[test]
    fn a_slider_is_kept_when_it_is_let_go_and_not_before() {
        let _one = FILE.lock().unwrap();
        let mut c = some();
        for (i, size) in [130, 150, 190].into_iter().enumerate() { c.heed(Note::Try { settings: sized(size), knob: Knob::Size }, i as f64); c.settle(i as f64 + 0.1); assert!(c.settings.size == size && !file().exists()); }
        c.heed(Note::Set { settings: sized(190), fresh: false }, 3.0);
        c.settle(3.0);
        let kept = Settings::load();
        std::fs::remove_file(file()).unwrap();
        assert_eq!(kept.unwrap(), sized(190));
        c.settle(4.0);
        assert!(!file().exists(), "it was written again for nothing");
    }
    #[test]
    fn the_window_hears_of_every_roll_from_the_menu() {
        let _one = FILE.lock().unwrap();
        let mut c = some();
        for n in 1..4 {
            c.pick(settings::ROLL);
            assert!(matches!(c.untold(), Some(Note::State { settings, fresh: true, .. }) if settings.character == shelf::RANDOM), "roll {n}");
            assert_eq!(c.untold(), None, "once is enough");
        }
        std::fs::remove_dir_all(folder()).unwrap();
        // What was rolled in the window is known there.
        c.heed(Note::Set { settings: c.settings.clone(), fresh: true }, 0.0);
        assert_eq!(c.untold(), None);
    }
    #[test]
    fn a_window_that_knows_only_the_missing_one_does_not_choose_it_again() {
        let gone = Settings { character: "nobody".into(), ..Settings::default() };
        let mut c = Choices { missing: Some("nobody".into()), saved: Some(gone.clone()), ..some() };
        c.heed(Note::Set { settings: Settings { size: 96, ..gone }, fresh: false }, 0.0);
        assert!(c.settings.character == "som" && c.settings.size == 96, "it would complain once more, and forget the one that was chosen");
        assert_eq!(c.kept().character, "nobody");
        assert!(matches!(c.untold(), Some(Note::State { settings, .. }) if settings.character == "som"), "the window has to hear who stands in");
    }
    #[test]
    fn a_missing_one_can_be_chosen_again_once_it_is_back() {
        let _one = FILE.lock().unwrap();
        let mut c = Choices { missing: Some("back-again".into()), ..some() };
        let text = shelf::BUILT_IN[0].1.replacen("id = \"som\"", "id = \"back-again\"", 1);
        let file = shelf::install(&text, &folder(), false).unwrap();
        c.heed(Note::Set { settings: Settings { character: "back-again".into(), ..Settings::default() }, fresh: false }, 0.0);
        std::fs::remove_file(file).unwrap();
        assert!(c.settings.character == "back-again" && c.missing.is_none());
    }
    #[test]
    fn a_slider_ends_by_itself_when_the_window_has_gone() {
        let _one = FILE.lock().unwrap();
        let mut c = some();
        c.heed(Note::Try { settings: sized(200), knob: Knob::Size }, 10.0);
        c.settle(10.0 + SILENT - 0.1);
        assert!(c.trying.is_some());
        c.settle(10.0 + SILENT + 0.1);
        let kept = Settings::load();
        std::fs::remove_file(file()).unwrap();
        assert!(c.trying.is_none() && kept.unwrap().size == 200);
    }
    #[test]
    fn on_a_break_it_comes_out_only_for_its_size_and_opacity() {
        let mut c = Choices { paused: true, saved: None, ..some() };
        assert!(c.resting());
        for (knob, out) in [(Knob::Size, true), (Knob::Opacity, true), (Knob::Speed, false)] { c.heed(Note::Try { settings: sized(140), knob }, 0.0); assert_eq!(c.resting(), !out, "{knob:?}"); }
        c.heed(Note::Set { settings: sized(140), fresh: false }, 0.0);
        assert!(c.resting() && c.paused);
        c.heed(Note::Pause(false), 0.0);
        assert!(!c.resting());
    }
    #[test]
    fn every_entry_of_the_menu_does_its_own_thing() {
        let mut c = Choices { saved: None, ..some() };
        c.pick(settings::CHARACTER + 2);
        assert_eq!(c.settings, Settings { character: "muek".into(), ..Settings::default() });
        for nothing in [0, 2, 999, settings::CHARACTER + 500] { c.pick(nothing); }
        assert!(c.settings.character == "muek" && !c.paused && !c.quit);
        c.pick(settings::PAUSE);
        c.pick(settings::QUIT);
        assert!(c.paused && c.quit);
    }
}
