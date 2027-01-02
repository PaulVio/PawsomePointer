//! The window with the settings: a program of its own that is there only as long as it is open. It shows what there is,
//! and tells the pet what was chosen.
mod draw;
mod look;
mod page;
mod stage;

use crate::link::{self, Knob, Note, Reach};
use crate::settings::{Language, Settings};
use crate::shortcut::{Key, Shortcut, KEYS};
use crate::talk::{complain, recycle, refused, sure};
use crate::update::{self, Offer, Step, Trouble};
use crate::window::bitmap;
use crate::{arrow, folder, monitor, seed, startup, tray};
use draw::{Art, Draw};
use look::{Look, DARK, LIGHT};
use page::{Do, Id, Page, ALL, CARD, HEAD, KNOBS, LOW, SHELF, SIZE, STAGE};
use paw_core::math::v2;
use paw_core::pack::Character;
use paw_core::shelf::{self, Item};
use paw_ui::control::{rect, Rect};
use paw_ui::paint::Canvas;
use paw_ui::text::Words;
use stage::{Play, Stage};
use std::{cell::{Cell, RefCell}, hash::{DefaultHasher, Hash, Hasher}, ptr::{null, null_mut}, sync::mpsc::{channel, Receiver}, time::Instant};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::{Dwm::*, Gdi::*};
use windows_sys::Win32::System::{LibraryLoader::GetModuleHandleW, Registry::*, Threading::CreateMutexW};
use windows_sys::Win32::UI::Controls::{Dialogs::*, MARGINS, WM_MOUSELEAVE};
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::*;
use windows_sys::Win32::UI::Shell::ShellExecuteW;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

const GUIDE: [&str; 2] = ["https://github.com/PaulVio/PawsomePointer/blob/main/README.th.md", "https://github.com/PaulVio/PawsomePointer/blob/main/README.md"];
const HOW: [&str; 2] = ["https://github.com/PaulVio/PawsomePointer/blob/main/docs/CHARACTER_GUIDE.th.md", "https://github.com/PaulVio/PawsomePointer/blob/main/docs/CHARACTER_GUIDE.md"];
/// Seconds without the mouse after which the animal on the stage holds still.
const DOZE: f64 = 20.0;
/// As long as a slider is held, the pet is told so at least this often.
const REMIND: f64 = 0.5;

/// What happened to the window. Dealt with one after the other outside of `window_proc`, which may be called at any time.
enum Event { Move(i32, i32), Leave, Down(i32, i32), Up(i32, i32), Lost, Wheel(f32), Key(u16), Front(bool), Scale(RECT), Colours, Close }
thread_local! {
    static EVENTS: RefCell<Vec<Event>> = const { RefCell::new(vec![]) };
    /// What is shown, for WM_PAINT.
    static PICTURE: Cell<(HDC, i32, i32)> = const { Cell::new((null_mut(), 0, 0)) };
    /// The window, while nobody else is at work on it. As long as it is dragged Windows keeps the loop in `live` waiting.
    static IDLE: Cell<*mut Panel> = const { Cell::new(null_mut()) };
    /// What can be clicked at the top, and how far down that goes. The rest there moves the window.
    static TOP: RefCell<(Vec<RECT>, i32)> = const { RefCell::new((vec![], 0)) };
}

unsafe extern "system" fn window_proc(hwnd: HWND, message: u32, w: WPARAM, l: LPARAM) -> LRESULT {
    let push = |e| { EVENTS.with_borrow_mut(|v| v.push(e)); 0 };
    let at = || (l as i16 as i32, (l >> 16) as i16 as i32);
    match message {
        WM_COPYDATA => link::receive(l) as LRESULT,
        // All of it is ours, the title too.
        WM_NCCALCSIZE if w != 0 => 0,
        WM_NCHITTEST => {
            let mut p = POINT { x: at().0, y: at().1 };
            ScreenToClient(hwnd, &mut p);
            TOP.with_borrow(|(spots, h)| if p.y < *h && !spots.iter().any(|r| p.x >= r.left && p.x < r.right && p.y >= r.top && p.y < r.bottom) { HTCAPTION } else { HTCLIENT }) as LRESULT
        }
        WM_NCRBUTTONUP | WM_NCLBUTTONDBLCLK => 0,
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut p: PAINTSTRUCT = std::mem::zeroed();
            let dc = BeginPaint(hwnd, &mut p);
            let (from, r) = (PICTURE.get().0, p.rcPaint);
            BitBlt(dc, r.left, r.top, r.right - r.left, r.bottom - r.top, from, r.left, r.top, SRCCOPY);
            EndPaint(hwnd, &p);
            0
        }
        WM_MOUSEMOVE => {
            TrackMouseEvent(&mut TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 });
            push(Event::Move(at().0, at().1))
        }
        WM_MOUSELEAVE => push(Event::Leave),
        WM_LBUTTONDOWN => { SetCapture(hwnd); push(Event::Down(at().0, at().1)) }
        WM_LBUTTONUP => { push(Event::Up(at().0, at().1)); ReleaseCapture(); 0 }
        WM_CAPTURECHANGED => push(Event::Lost),
        WM_MOUSEWHEEL => push(Event::Wheel(-((w >> 16) as i16) as f32 / 120.0)),
        WM_MOUSEHWHEEL => push(Event::Wheel((w >> 16) as i16 as f32 / 120.0)),
        WM_KEYDOWN => push(Event::Key(w as u16)),
        WM_ACTIVATE => { push(Event::Front(w & 0xFFFF != 0)); DefWindowProcW(hwnd, message, w, l) }
        WM_DPICHANGED => {
            let (to, panel) = (*(l as *const RECT), IDLE.replace(null_mut()));
            // It has come to a screen that enlarges differently, and may still be in the hand.
            if panel.is_null() { return push(Event::Scale(to)); }
            (*panel).scale(to);
            (*panel).draw();
            IDLE.set(panel);
            0
        }
        WM_SETTINGCHANGE => push(Event::Colours),
        WM_CLOSE => push(Event::Close),
        WM_ENDSESSION if w != 0 => push(Event::Close),
        _ => DefWindowProcW(hwnd, message, w, l),
    }
}

fn is_dark() -> bool {
    let (mut light, mut bytes) = (1u32, 4u32);
    // SAFETY: writes four bytes, or nothing where there is no such setting.
    unsafe { RegGetValueW(HKEY_CURRENT_USER, w!("Software\\Microsoft\\Windows\\CurrentVersion\\Themes\\Personalize"), w!("AppsUseLightTheme"), RRF_RT_REG_DWORD, null_mut(), (&raw mut light).cast(), &mut bytes); }
    light == 0
}
/// Whether the user lets programs move things about in their windows.
fn may_move() -> bool {
    let mut yes: i32 = 1;
    // SAFETY: writes one number.
    unsafe { SystemParametersInfoW(SPI_GETCLIENTAREAANIMATION, 0, (&raw mut yes).cast(), 0); }
    yes != 0
}
fn browse(url: &str) {
    let url: Vec<u16> = url.encode_utf16().chain([0]).collect();
    // SAFETY: strings that end in zero. Windows opens it in the browser of the user.
    unsafe { ShellExecuteW(null_mut(), w!("open"), url.as_ptr(), null(), null(), SW_SHOWNORMAL); }
}
/// The character of that name; the first one if there is a mistake in it.
fn character(name: &str) -> Character { crate::load(name).map(|c| c.0).unwrap_or_else(|_| Character::parse(shelf::BUILT_IN[0].1).expect("is tested")) }

struct Panel {
    hwnd: HWND, dc: HDC, picture: HBITMAP, px: *mut u32, w: i32, h: i32, zoom: f32,
    page: Page, look: &'static Look, words: Words, art: Art, stage: Stage,
    /// The one on the stage, by name.
    shown: String,
    /// What has to be drawn again.
    dirty: Option<Rect>,
    mouse: (f32, f32), touched: f64,
    /// The thumb of the scroll bar is held here.
    held: f32,
    /// The slider that the pet has not been told about, and when it last was.
    untold: Option<Knob>, told: f64,
    /// Something was chosen and the pet could not hear it yet, and whether the animal has a new look.
    unsaid: Option<bool>,
    /// Meanwhile the pet may have said how things are, and was not heard.
    late: bool,
    icon: HICON, close: bool,
    /// What comes from whoever looks for an update meanwhile, and the one that was found.
    news: Option<Receiver<News>>, offer: Option<Offer>,
}
enum News { Found(Option<Offer>), Far(u32), Fetched, Done, Bad(Trouble) }

/// First: say how to come back here, because nobody has seen this window before. Updated: it was open when the program was replaced.
#[derive(Clone, Copy, PartialEq)]
pub enum Start { Plain, First, Updated }

fn own_folder() -> std::path::PathBuf { std::env::current_exe().unwrap_or_default().parent().map(Into::into).unwrap_or_default() }

pub fn run(how: Start) {
    // SAFETY: plain calls, results checked where they matter.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        // One for each copy of the program, because each has its own characters.
        let mut home = DefaultHasher::new();
        link::own_home().hash(&mut home);
        let name: Vec<u16> = format!("Local\\PawsomePointerSettings-{:x}\0", home.finish()).encode_utf16().collect();
        CreateMutexW(null(), 0, name.as_ptr());
        if GetLastError() == ERROR_ALREADY_EXISTS {
            // One of them is enough. It may have been started a moment ago, and not be up yet.
            AllowSetForegroundWindow(ASFW_ANY);
            for _ in 0..40 { if link::send(link::PANEL, &Note::Show) { break; } std::thread::sleep(std::time::Duration::from_millis(50)); }
            return;
        }
    }
    // Whoever has started this after an update brings the old one back and says so.
    let fails = |e: &str| if how == Start::Updated { std::process::exit(1) } else { complain(e) };
    let settings = match Settings::load() {
        Ok(s) => s,
        // Defaults must not take the place of a file with a mistake in it. A pet that is there says how things are.
        Err(e) if link::pet() == Reach::Nobody => return fails(&e),
        Err(_) => Settings::default(),
    };
    match Panel::new(settings, how) { Some(p) => p.live(), None => fails("The window could not be opened") }
}

impl Panel {
    fn new(settings: Settings, how: Start) -> Option<Panel> {
        // SAFETY: as in `Window::new`.
        unsafe {
            let module = GetModuleHandleW(null());
            let class = WNDCLASSW { lpfnWndProc: Some(window_proc), hInstance: module, lpszClassName: link::PANEL, hCursor: LoadCursorW(null_mut(), IDC_ARROW), ..std::mem::zeroed() };
            if RegisterClassW(&class) == 0 { return None; }
            let mut p = POINT { x: 0, y: 0 };
            GetCursorPos(&mut p);
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
            let screen = v2(p.x as f32, p.y as f32);
            GetMonitorInfoW(monitor::of(screen), &mut info);
            let (r, zoom) = (info.rcWork, monitor::zoom(screen));
            let zoom = Self::fits(zoom, r);
            let (w, h) = Self::pixels(zoom);
            let hwnd = CreateWindowExW(0, link::PANEL, w!("PawsomePointer"), WS_POPUP | WS_CAPTION | WS_SYSMENU | WS_MINIMIZEBOX, (r.left + r.right - w) / 2, (r.top + r.bottom - h) / 2, w, h, null_mut(), null_mut(), module, null());
            if hwnd.is_null() { return None; }
            // Without a frame of its own Windows still gives it a shadow and round corners.
            DwmExtendFrameIntoClientArea(hwnd, &MARGINS { cxLeftWidth: 0, cxRightWidth: 0, cyTopHeight: 1, cyBottomHeight: 0 });
            let round = DWMWCP_ROUND;
            DwmSetWindowAttribute(hwnd, DWMWA_WINDOW_CORNER_PREFERENCE as u32, (&raw const round).cast(), 4);
            SetWindowPos(hwnd, null_mut(), 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOZORDER | SWP_NOACTIVATE | SWP_FRAMECHANGED);
            let who = character(&settings.character);
            let mut p = Panel {
                hwnd, dc: CreateCompatibleDC(null_mut()), picture: null_mut(), px: null_mut(), w: 0, h: 0, zoom, shown: settings.character.clone(), page: Page::new(settings, how == Start::First),
                look: &LIGHT, words: Words::new(zoom), art: Art::default(), stage: Stage::new(who, zoom), dirty: Some(ALL), mouse: (-1.0, -1.0), touched: 0.0, held: 0.0, untold: None, told: 0.0, unsaid: None, late: false, icon: null_mut(), close: false, news: None, offer: None,
            };
            if how == Start::Updated { (p.page.gear, p.page.step) = (true, Step::Newest); }
            update::tidy(own_folder());
            p.page.starts = startup::is_on();
            p.page.paused = link::pet() == Reach::Nobody;
            p.size(zoom)?;
            p.colours();
            p.shelf();
            p.rest();
            p.draw();
            ShowWindow(hwnd, SW_SHOWNORMAL);
            SetForegroundWindow(hwnd);
            link::send(link::PET, &Note::Hello);
            Some(p)
        }
    }
    /// As large as Windows shows everything else, unless the screen is too small for that.
    fn fits(zoom: f32, work: RECT) -> f32 { zoom.min((work.right - work.left) as f32 / SIZE.0).min((work.bottom - work.top) as f32 / SIZE.1).max(0.5) }
    fn pixels(zoom: f32) -> (i32, i32) { ((SIZE.0 * zoom).round() as i32, (SIZE.1 * zoom).round() as i32) }

    /// Makes room for a picture at this zoom, and all the small ones anew.
    fn size(&mut self, zoom: f32) -> Option<()> {
        let (w, h) = Self::pixels(zoom);
        let (picture, px) = bitmap(w, h)?;
        // SAFETY: the new picture takes the place of the old one, which nothing refers to any more.
        unsafe { SelectObject(self.dc, picture); if !self.picture.is_null() { DeleteObject(self.picture); } }
        (self.picture, self.px, self.w, self.h) = (picture, px, w, h);
        PICTURE.set((self.dc, w, h));
        if zoom != self.zoom { (self.zoom, self.words) = (zoom, Words::new(zoom)); }
        self.face();
        let size = (32.0 * zoom).round() as usize;
        self.art.pointers = [draw::pointer(arrow::dot(size), size), draw::pointer(arrow::paw(size), size)];
        self.art.face = stage::face(&character("som"), zoom);
        self.dirty = Some(ALL);
        Some(())
    }
    /// Everything that shows the chosen animal.
    fn face(&mut self) {
        let who = character(&self.page.settings.character);
        self.page.stranger = self.page.settings.language.say(&who.name, who.name_en.as_ref().unwrap_or(&who.name)).into();
        self.art.cards = draw::cards(&who, self.zoom);
        self.art.sleeper = stage::sleeper(&who, self.zoom);
        let icon = tray::face(&who, unsafe { GetSystemMetrics(SM_CXICON) });
        // SAFETY: the old icon goes only after the new one is in place.
        unsafe { SendMessageW(self.hwnd, WM_SETICON, ICON_BIG as usize, icon as LPARAM); SendMessageW(self.hwnd, WM_SETICON, ICON_SMALL as usize, icon as LPARAM); if !self.icon.is_null() { DestroyIcon(self.icon); } }
        self.icon = icon;
        self.stage = Stage::new(who, self.zoom);
        self.shown = self.page.settings.character.clone();
        self.rest();
        self.dirty = Some(ALL);
    }
    fn rest(&mut self) { self.stage.play(if self.page.paused { Play::Nap } else { Play::Rest }); }
    fn colours(&mut self) {
        let dark = is_dark();
        self.look = if dark { &DARK } else { &LIGHT };
        let dark = dark as i32;
        // SAFETY: reads one number.
        unsafe { DwmSetWindowAttribute(self.hwnd, DWMWA_USE_IMMERSIVE_DARK_MODE as u32, (&raw const dark).cast(), 4); }
        self.dirty = Some(ALL);
    }

    /// Looks at what characters there are.
    fn shelf(&mut self) {
        self.page.items = shelf::list(Some(&folder()));
        let zoom = self.zoom;
        // Each on its own, because together they take a while.
        self.art.small = std::thread::scope(|s| {
            let all: Vec<_> = self.page.items.chunks(4).map(|some| s.spawn(move || some.iter().map(|i| shelf::take(i).ok().map(|c| stage::small(&c, zoom))).collect::<Vec<_>>())).collect();
            all.into_iter().flat_map(|t| t.join().expect("draws")).collect()
        });
        self.arrange();
        self.page.show_chosen();
    }
    fn arrange(&mut self) {
        let small = &self.art.small;
        self.page.arrange(|i| small[i].as_ref().map_or(52.0, |s| s.wide));
        self.dirty = Some(ALL);
    }
    fn also(&mut self, r: Rect) { self.dirty = Some(self.dirty.map_or(r, |d| d.with(r))); }

    fn draw(&mut self) {
        let Some(r) = self.dirty.take() else { return };
        // SAFETY: the bitmap holds exactly w * h pixels and nothing else refers to them meanwhile.
        let px = unsafe { GdiFlush(); std::slice::from_raw_parts_mut(self.px, (self.w * self.h) as usize) };
        let mut c = Canvas::new(px, self.w as usize, self.h as usize, self.zoom, r);
        let p = c.pixels(r);
        Draw { page: &self.page, look: self.look, words: &mut self.words, art: &self.art, stage: &self.stage }.all(&mut c);
        let zoom = self.zoom;
        let to = |v: f32| (v * zoom).round() as i32;
        let spots = self.spots().iter().filter(|s| s.at.y < HEAD.h).map(|s| RECT { left: to(s.at.x), top: to(s.at.y), right: to(s.at.right()), bottom: to(s.at.bottom()) }).collect();
        TOP.set((spots, to(HEAD.h)));
        let r = RECT { left: p[0], top: p[1], right: p[2], bottom: p[3] };
        // SAFETY: the window is ours.
        unsafe { InvalidateRect(self.hwnd, &r, 0); UpdateWindow(self.hwnd); }
    }
    fn spots(&mut self) -> Vec<page::Spot> { let words = &mut self.words; self.page.spots(&mut |t, s, w| words.wide(t, s, w)) }
    fn at(&mut self, x: f32, y: f32) -> Option<Id> { self.spots().into_iter().rev().find(|s| s.at.has(x, y)).map(|s| s.id) }

    /// Until it is closed.
    fn live(mut self) {
        let start = Instant::now();
        let (mut last, moves, mut hidden) = (0.0, may_move(), false);
        loop {
            // SAFETY: MSG is plain data.
            unsafe {
                let mut m: MSG = std::mem::zeroed();
                IDLE.set(&raw mut self);
                while PeekMessageW(&mut m, null_mut(), 0, 0, PM_REMOVE) != 0 { TranslateMessage(&m); DispatchMessageW(&m); }
                IDLE.set(null_mut());
            }
            let now = start.elapsed().as_secs_f64();
            for e in EVENTS.take() { self.happened(e, now); }
            for n in link::mail() { self.heard(n); }
            while let Some(n) = self.news.as_ref().and_then(|n| n.try_recv().ok()) { self.updated(n); }
            if self.page.down.is_some_and(|d| matches!(d, Id::Slide(_))) && now - self.told > REMIND { if let Some(Id::Slide(k)) = self.page.down { self.untold = Some(KNOBS[k]); } }
            if let Some(knob) = self.untold.take() { link::send(link::PET, &Note::Try { settings: self.page.settings.clone(), knob }); self.told = now; }
            // A slider that is still held ends here.
            if self.close && matches!(self.page.down, Some(Id::Slide(_))) { self.page.down = None; self.tell(false); }
            self.say();
            // Nothing that was chosen gets lost. A question may be open at the pet, so it waits out of sight, and comes back if somebody opens it again.
            if self.close && self.unsaid.is_none() { break; }
            // SAFETY: the window is ours.
            if self.close != hidden { hidden = self.close; unsafe { ShowWindow(self.hwnd, if hidden { SW_HIDE } else { SW_SHOW }); } }

            let awake = now - self.touched < DOZE && moves || !matches!(self.stage.play, Play::Rest | Play::Nap);
            // SAFETY: two questions about a window of ours. Small or behind another one, nobody would see it move.
            let front = unsafe { GetForegroundWindow() == self.hwnd && IsIconic(self.hwnd) == 0 };
            let plays = front && awake && !self.page.gear && self.stage.moves();
            let next = last + self.stage.rhythm();
            if plays && now >= next - 0.002 {
                let before = (self.stage.area(), self.stage.pointer(), self.stage.play);
                let over = self.stage.tick((now - last).min(0.1) as f32, self.page.settings.speed.eager());
                last = now;
                if over { self.rest(); self.also(STAGE); }
                for (area, hand) in [(before.0, before.1), (self.stage.area(), self.stage.pointer())] { self.also(area); if let Some((x, y)) = hand { self.also(rect(x - 4.0, y - 4.0, 28.0, 36.0)); } }
            }
            self.draw();
            let now = start.elapsed().as_secs_f64();
            let mut sleep = f64::MAX;
            if plays { sleep = last + self.stage.rhythm() - now; }
            if matches!(self.page.down, Some(Id::Slide(_))) { sleep = sleep.min(self.told + REMIND - now); }
            if self.unsaid.is_some() { sleep = sleep.min(0.3); }
            let ms = if sleep == f64::MAX { u32::MAX } else { (sleep.max(0.0) * 1000.0).ceil() as u32 };
            // SAFETY: waits for no handle, only for messages.
            unsafe { MsgWaitForMultipleObjectsEx(0, null(), ms, QS_ALLINPUT, MWMO_INPUTAVAILABLE); }
        }
        // SAFETY: the window is ours and nobody draws any more.
        unsafe { DestroyWindow(self.hwnd); }
    }

    fn happened(&mut self, e: Event, now: f64) {
        let zoom = self.zoom;
        let to = |x: i32, y: i32| (x as f32 / zoom, y as f32 / zoom);
        if !matches!(e, Event::Front(false) | Event::Leave) { self.touched = now; }
        match e {
            Event::Move(x, y) => {
                self.mouse = to(x, y);
                match self.page.down {
                    Some(Id::Slide(k)) => self.slide(k),
                    Some(Id::Bar) => { self.page.scroll.pull(self.mouse.0 - SHELF.x - self.held); self.also(LOW); }
                    _ => self.point(),
                }
            }
            Event::Leave => if self.page.down.is_none() { self.mouse = (-1.0, -1.0); self.point(); },
            Event::Down(x, y) => {
                self.mouse = to(x, y);
                self.page.focus = None;
                self.point();
                self.page.down = self.page.over;
                match self.page.down {
                    Some(Id::Slide(k)) => { self.slide(k); self.untold = Some(KNOBS[k]); if KNOBS[k] == Knob::Speed && !self.page.paused { self.stage.play(Play::Stroll); } }
                    Some(Id::Bar) => if let Some((from, long)) = self.page.scroll.thumb() {
                        let x = self.mouse.0 - SHELF.x;
                        self.held = if x >= from && x < from + long { x - from } else { long / 2.0 };
                        self.page.scroll.pull(x - self.held);
                    },
                    _ => {}
                }
                self.dirty = Some(ALL);
            }
            Event::Up(x, y) => {
                self.mouse = to(x, y);
                let Some(id) = self.page.down.take() else { return };
                self.point();
                match id { Id::Slide(k) => { self.slide(k); self.let_go(); }, Id::Bar => {} id if self.page.over == Some(id) => self.press(id), _ => {} }
                self.dirty = Some(ALL);
            }
            Event::Lost => if let Some(id) = self.page.down.take() { if matches!(id, Id::Slide(_)) { self.let_go(); } self.dirty = Some(ALL); },
            Event::Wheel(by) => if !self.page.gear && self.page.down.is_none() {
                let at = self.page.scroll.at;
                self.page.scroll.to(at + by * 90.0);
                if self.page.scroll.at != at { self.point(); self.also(LOW); }
            },
            Event::Key(k) => self.key(k),
            Event::Front(yes) => {
                // While something else was in front, files may have come or gone.
                if yes && self.news() { self.shelf(); self.face(); }
                let starts = startup::is_on();
                if yes && starts != self.page.starts { self.page.starts = starts; self.dirty = Some(ALL); }
            }
            Event::Scale(r) => self.scale(r),
            Event::Colours => self.colours(),
            Event::Close => self.leave(),
        }
    }
    /// The screen it is on now enlarges differently. `r`: where Windows wants it.
    fn scale(&mut self, r: RECT) {
        // SAFETY: plain calls for a window of ours.
        unsafe {
            let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..std::mem::zeroed() };
            GetMonitorInfoW(MonitorFromRect(&r, MONITOR_DEFAULTTONEAREST), &mut info);
            let zoom = Self::fits(GetDpiForWindow(self.hwnd) as f32 / 96.0, info.rcWork);
            let (w, h) = Self::pixels(zoom);
            if self.size(zoom).is_some() { SetWindowPos(self.hwnd, null_mut(), r.left, r.top, w, h, SWP_NOZORDER | SWP_NOACTIVATE); self.shelf(); }
        }
    }
    /// Whether the list of characters is another one now.
    fn news(&self) -> bool {
        let names = |all: &[Item]| all.iter().map(|i| match i { Item::Good { id, name, name_en, file } => format!("{id} {name} {name_en} {file:?}"), Item::Bad { file, .. } => format!("{file:?}") }).collect::<Vec<_>>();
        names(&shelf::list(Some(&folder()))) != names(&self.page.items)
    }
    /// What the hand is on.
    fn point(&mut self) {
        let over = self.at(self.mouse.0, self.mouse.1);
        if over != self.page.over {
            self.page.over = over;
            self.dirty = Some(ALL);
        }
    }
    fn slide(&mut self, k: usize) {
        if self.page.set(k, Page::track(k).value(self.mouse.0)) { self.untold = Some(KNOBS[k]); self.also(CARD.grow(40.0)); }
    }
    fn let_go(&mut self) { self.untold = None; self.tell(false); self.rest(); }

    /// Something was chosen. Without the pet there is nobody else who would keep it.
    fn tell(&mut self, fresh: bool) {
        self.unsaid = Some(fresh || self.unsaid == Some(true));
        self.say();
        if fresh || self.shown != self.page.settings.character { self.face(); }
        self.dirty = Some(ALL);
    }
    /// What was chosen and not said yet. As long as there is a pet, only it may write the file.
    fn say(&mut self) {
        let Some(fresh) = self.unsaid else { return };
        let settings = self.page.settings.clone();
        match link::tell(&Note::Set { settings: settings.clone(), fresh }) {
            Reach::Busy => { self.late = true; return; }
            Reach::Took => if std::mem::take(&mut self.late) { link::send(link::PET, &Note::Hello); },
            Reach::Nobody => { self.late = false; self.gone(); if let Err(e) = settings.save() { self.unsaid = None; refused(&settings, &e); } }
        }
        self.unsaid = None;
    }
    /// The pet does not answer: it was quit, and somebody left this window open.
    fn gone(&mut self) { if !self.page.paused { self.page.paused = true; self.rest(); } }

    fn heard(&mut self, n: Note) {
        match n {
            Note::State { mut settings, paused, fresh } => {
                // It has not heard the latest yet.
                if self.unsaid.is_some() { self.late = true; return; }
                // The hand on a slider knows better, but only about that.
                if let Some(Id::Slide(k)) = self.page.down { let now = &self.page.settings; match KNOBS[k] { Knob::Size => settings.size = now.size, Knob::Opacity => settings.opacity = now.opacity, Knob::Speed => settings.speed = now.speed } }
                let was = std::mem::replace(&mut self.page.settings, settings);
                if self.page.rolled() && was.character != shelf::RANDOM { self.page.before = Some(was.character.clone()); }
                let other = self.page.settings.character != was.character;
                if paused != self.page.paused { self.page.paused = paused; self.rest(); }
                if other || fresh || self.news() { self.page.added = false; self.shelf(); self.face(); }
                self.arrange();
            }
            // SAFETY: the window is ours.
            Note::Show => unsafe { self.close = false; if IsIconic(self.hwnd) != 0 { ShowWindow(self.hwnd, SW_RESTORE); } SetForegroundWindow(self.hwnd); },
            Note::Quit => self.leave(),
            _ => {}
        }
    }

    fn key(&mut self, k: u16) {
        // SAFETY: only asks for the state of one key.
        let shift = unsafe { GetKeyState(VK_SHIFT.into()) } < 0;
        if self.page.down.is_some() { return; }
        match k {
            VK_TAB => { let spots = self.spots(); self.page.focus = self.page.next(&spots, shift); }
            VK_LEFT | VK_RIGHT | VK_UP | VK_DOWN => {
                let (x, y) = match k { VK_LEFT => (-1, 0), VK_RIGHT => (1, 0), VK_UP => (0, -1), _ => (0, 1) };
                if self.page.arrow(x, y).is_some() { self.tell(false); }
            }
            VK_RETURN | VK_SPACE => if let Some(id) = self.page.focus {
                self.press(id);
                // What was pressed may have gone.
                if !self.spots().iter().any(|s| Some(s.id) == self.page.focus) { self.page.focus = None; }
            },
            VK_ESCAPE => { self.page.gear = false; self.page.focus = None; }
            _ => return,
        }
        self.dirty = Some(ALL);
    }

    fn press(&mut self, id: Id) {
        let did = self.page.press(id);
        let t = self.page.settings.language;
        match did {
            Do::Nothing => {}
            Do::Set => {
                self.tell(false);
                // Only the one that was just rolled, and no copy that somebody made of an earlier one.
                if id == Id::No { let file = folder().join("random.toml"); if shelf::read(&file).is_ok_and(|c| c.id == shelf::RANDOM) { let _ = std::fs::remove_file(file); } }
                if id == Id::No { self.shelf(); }
                if id == Id::Language { let who = character(&self.page.settings.character); self.page.stranger = self.page.settings.language.say(&who.name, who.name_en.as_ref().unwrap_or(&who.name)).into(); }
            }
            Do::Pause => {
                match link::tell(&Note::Pause(self.page.paused)) {
                    Reach::Took => {}
                    Reach::Busy => self.page.paused ^= true,
                    Reach::Nobody => if !self.page.paused { if let Err(e) = arrow::start("") { complain(&e.to_string()); self.page.paused = true; } },
                }
                self.rest();
            }
            // SAFETY: the window is ours.
            Do::Small => unsafe { ShowWindow(self.hwnd, SW_MINIMIZE); },
            Do::Close => self.leave(),
            Do::Play(k) => self.stage.play(Play::Move(k)),
            Do::Roll => match shelf::roll(&folder(), seed()) { Ok(()) => { self.page.fell(); self.tell(true); self.shelf(); } Err(e) => refused(&self.page.settings, &e) },
            Do::Keep => match shelf::keep(&folder()) { Ok(id) => self.have(id), Err(e) => refused(&self.page.settings, &e) },
            Do::Remove(id) => self.remove(&id),
            Do::Broken(i) => if let Item::Bad { why, .. } = &self.page.items[i] { complain(why); },
            Do::Add => self.add(),
            Do::How => browse(HOW[(t == Language::English) as usize]),
            Do::Update => self.update(),
            Do::Guide => browse(GUIDE[(t == Language::English) as usize]),
            Do::PickKey => self.pick_key(),
            Do::Start => { let want = !self.page.starts; match startup::set(want) { Ok(()) => self.page.starts = startup::is_on(), Err(e) => complain(&format!("Windows: {e}")) } }
            Do::Reset => if sure(t.say("คืนค่าเริ่มต้นทั้งหมดไหม?\n\nตัวละครและภาษาคงเดิม", "Reset all settings?\n\nThe character and the language stay.")) {
                if self.page.starts { let _ = startup::set(false); self.page.starts = startup::is_on(); }
                self.page.reset();
                self.tell(false);
            },
            Do::Quit => {
                // SAFETY: the window is there or the call does nothing. A question that is open at the pet ends with it.
                if !link::send(link::PET, &Note::Quit) { if let Some(pet) = link::find(link::PET) { unsafe { PostMessageW(pet, WM_CLOSE, 0, 0); } } }
                self.close = true;
            }
        }
        // What is under the hand may be something else now.
        if !self.page.gear { self.arrange(); }
        if matches!(id, Id::Tab(_)) { self.page.scroll.at = 0.0; self.page.show_chosen(); }
        self.point();
        self.dirty = Some(ALL);
    }
    /// In the moment in which the program is replaced this window has the work in hand, and closes by itself.
    fn leave(&mut self) { self.close = self.page.step != Step::Installing; }

    /// Looks for a newer version, or fetches the one that was found. That takes a while, so somebody else does it.
    fn update(&mut self) {
        let (to, news) = channel();
        let hwnd = self.hwnd as usize;
        let tell = move |n| {
            let _ = to.send(n);
            // SAFETY: wakes this window up, or does nothing once it has gone.
            unsafe { PostMessageW(hwnd as HWND, WM_NULL, 0, 0); }
        };
        match self.page.step {
            Step::Ask => { self.page.step = Step::Looking; std::thread::spawn(move || tell(update::look().map_or_else(News::Bad, News::Found))); }
            Step::Found(_) => {
                let Some(offer) = self.offer.take() else { return };
                self.page.step = Step::Loading(0);
                std::thread::spawn(move || {
                    let home = own_folder();
                    let did = update::fetch(&offer, &home, |n| tell(News::Far(n))).and_then(|()| { tell(News::Fetched); update::hand_over(&home) });
                    tell(did.map_or_else(News::Bad, |()| News::Done));
                });
            }
            _ => return,
        }
        self.news = Some(news);
    }
    fn updated(&mut self, n: News) {
        self.dirty = Some(ALL);
        match n {
            News::Found(offer) => { self.page.step = offer.as_ref().map_or(Step::Newest, |o| Step::Found(o.version.clone())); self.offer = offer; }
            News::Far(n) => self.page.step = Step::Loading(n),
            // It may have been closed meanwhile and wait for the pet. Now it has to stay until the new program has taken over.
            News::Fetched => (self.page.step, self.close) = (Step::Installing, false),
            News::Done => self.close = true,
            News::Bad(t) => { self.page.step = Step::Ask; self.draw(); complain(&t.say(self.page.settings.language)); }
        }
        self.point();
    }
    /// One more of one's own.
    fn have(&mut self, id: String) { self.page.got(id); self.tell(true); self.shelf(); }

    fn remove(&mut self, id: &str) {
        let Some(file) = shelf::added(id, &folder()) else { return };
        let (name, settings) = (self.page.name(), self.page.settings.clone());
        if !sure(&match settings.language {
            Language::Thai => format!("ลบ \"{name}\" ไหม?\n\nไฟล์จะย้ายไปอยู่ในถังขยะ"),
            Language::English => format!("Remove \"{name}\"?\n\nIts file goes to the Recycle Bin."),
        }) { return; }
        match recycle(&file) {
            Ok(false) => {}
            Ok(true) => {
                // The neighbour takes its place.
                let at = self.page.row.iter().position(|p| matches!(&self.page.items[p.item], Item::Good { id: i, .. } if i == id)).unwrap_or(0);
                self.page.items = shelf::list(Some(&folder()));
                self.shelf();
                let next = self.page.row.get(at.saturating_sub(1)).and_then(|p| match &self.page.items[p.item] { Item::Good { id, .. } => Some(id.clone()), _ => None });
                self.page.settings.character = next.unwrap_or_else(|| "som".into());
                self.tell(false);
                self.page.show_chosen();
            }
            Err(e) => refused(&settings, &e),
        }
    }

    fn add(&mut self) {
        let t = self.page.settings.language;
        let mut file = [0u16; 2048];
        let kinds: Vec<u16> = format!("{} (*.toml)\0*.toml\0\0", t.say("ตัวละคร", "Character")).encode_utf16().collect();
        // SAFETY: the buffer is passed with its size, and the strings end in zero and outlive the call.
        let chosen = unsafe {
            let mut ask = OPENFILENAMEW { lStructSize: size_of::<OPENFILENAMEW>() as u32, hwndOwner: self.hwnd, lpstrFilter: kinds.as_ptr(), lpstrFile: file.as_mut_ptr(), nMaxFile: file.len() as u32, Flags: OFN_FILEMUSTEXIST | OFN_HIDEREADONLY | OFN_NOCHANGEDIR | OFN_EXPLORER, ..std::mem::zeroed() };
            GetOpenFileNameW(&mut ask) != 0
        };
        if !chosen { return; }
        let path = String::from_utf16_lossy(&file[..file.iter().position(|c| *c == 0).unwrap_or(0)]);
        let got = std::fs::read_to_string(&path).map_err(|e| format!("{path}: {e}")).and_then(|text| {
            let c = Character::parse(&text).map_err(|e| format!("{path}:\n{e}"))?;
            if shelf::kind(&c.id).is_some() { return Err(match t { Language::Thai => format!("id \"{}\" เป็นของตัวที่มากับโปรแกรม เปลี่ยน id ในไฟล์ก่อน", c.id), Language::English => format!("The id \"{}\" belongs to an animal of the program. Change it in the file first.", c.id) }); }
            if let Some(id) = shelf::adopt(&text, &folder(), false)? { return Ok(Some(id)); }
            if !sure(&match t { Language::Thai => format!("มีตัวที่ใช้ id \"{}\" อยู่แล้ว ใช้ไฟล์ใหม่แทนไหม?", c.id), Language::English => format!("There is one with the id \"{}\" already. Replace it?", c.id) }) { return Ok(None); }
            shelf::adopt(&text, &folder(), true)
        });
        match got { Ok(Some(id)) => self.have(id), Ok(None) => {} Err(e) => complain(&e) }
    }

    /// A small list of the keys there are to choose from, under the one that is chosen.
    fn pick_key(&mut self) {
        let Some(at) = self.spots().into_iter().find(|s| s.id == Id::KeyPick).map(|s| s.at) else { return };
        let (now, keys) = (self.page.settings.menu_key, Shortcut::new(self.hwnd));
        let used = self.page.settings.language.say(" (โปรแกรมอื่นใช้อยู่)", " (used by another program)");
        // SAFETY: plain calls with strings that end in zero.
        let picked = unsafe {
            let menu = CreatePopupMenu();
            for (i, k) in KEYS.into_iter().enumerate().filter(|(_, k)| *k != Key::Off) {
                let text: Vec<u16> = format!("{}{}\0", k.name(), if k != now && keys.taken(k) { used } else { "" }).encode_utf16().collect();
                AppendMenuW(menu, MF_STRING | if k == now { MF_CHECKED } else { 0 }, i + 1, text.as_ptr());
            }
            let mut p = POINT { x: (at.x * self.zoom) as i32, y: (at.bottom() * self.zoom) as i32 + 4 };
            ClientToScreen(self.hwnd, &mut p);
            let picked = TrackPopupMenu(menu, TPM_RETURNCMD | TPM_NONOTIFY, p.x, p.y, 0, self.hwnd, null());
            DestroyMenu(menu);
            picked as usize
        };
        if let Some(&k) = picked.checked_sub(1).and_then(|i| KEYS.get(i)) { self.page.settings.menu_key = k; self.tell(false); }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::settings::Pointer;
    /// The window without Windows around it.
    pub struct Paper { pub page: Page, art: Art, stage: Stage, words: Words, zoom: f32, pub look: &'static Look }
    impl Paper {
        pub fn new(who: &str, own: u64, language: Language, zoom: f32) -> Paper {
            let mut page = Page::new(Settings { character: who.into(), language, ..Settings::default() }, false);
            page.items = shelf::list(None);
            let mut all: Vec<Character> = page.items.iter().map(|i| shelf::take(i).unwrap()).collect();
            for n in 1..=own {
                let mut c = Character::parse(&paw_core::random::character(n)).unwrap();
                c.id = if n == 1 { shelf::RANDOM.into() } else { format!("mine-{n}") };
                page.items.push(Item::Good { id: c.id.clone(), name: c.name.clone(), name_en: c.name_en.clone().unwrap_or(c.name.clone()), file: Some("x.toml".into()) });
                all.push(c);
            }
            let at = page.items.iter().position(|i| matches!(i, Item::Good { id, .. } if id == who)).unwrap();
            let size = (32.0 * zoom).round() as usize;
            let art = Art { small: all.iter().map(|c| Some(stage::small(c, zoom))).collect(), cards: draw::cards(&all[at], zoom), face: stage::face(&all[0], zoom), sleeper: stage::sleeper(&all[at], zoom), pointers: [draw::pointer(arrow::dot(size), size), draw::pointer(arrow::paw(size), size)] };
            let mut p = Paper { page, stage: Stage::new(all.swap_remove(at), zoom), art, words: Words::new(zoom), zoom, look: &LIGHT };
            p.arrange();
            p
        }
        fn arrange(&mut self) { let small = &self.art.small; self.page.arrange(|i| small[i].as_ref().map_or(52.0, |s| s.wide)); self.page.show_chosen(); }
        fn play(&mut self, play: Play, secs: f32) { self.stage.play(play); for _ in 0..(secs * 30.0) as u32 { self.stage.tick(1.0 / 30.0, 1.0); } }
        fn draw(&mut self, px: &mut [u32], only: Rect) { let (w, h) = Panel::pixels(self.zoom); Draw { page: &self.page, look: self.look, words: &mut self.words, art: &self.art, stage: &self.stage }.all(&mut Canvas::new(px, w as usize, h as usize, self.zoom, only)); }
        fn whole(&mut self) -> Vec<u32> { let (w, h) = Panel::pixels(self.zoom); let mut px = vec![0xFFFF_00FF; (w * h) as usize]; self.draw(&mut px, ALL); px }
    }
    #[test]
    fn nothing_is_left_unpainted_and_a_part_looks_as_it_does_in_the_whole() {
        for zoom in [1.0, 1.25] { for gear in [false, true] {
            let mut p = Paper::new("som", 0, Language::Thai, zoom);
            p.page.gear = gear;
            let all = p.whole();
            assert!(all.iter().all(|&x| x != 0xFFFF_00FF && x >> 24 == 255));
            for r in [rect(300.0, 60.3, 333.3, 300.7), CARD.grow(40.0), LOW, rect(20.0, 90.0, 77.7, 400.0)] {
                let mut part = all.clone();
                let c = Canvas::new(&mut part, Panel::pixels(zoom).0 as usize, Panel::pixels(zoom).1 as usize, zoom, ALL);
                let [x0, y0, x1, y1] = c.pixels(r);
                for y in y0..y1 { for x in x0..x1 { part[(y * Panel::pixels(zoom).0 + x) as usize] = 0; } }
                p.draw(&mut part, r);
                assert!(part == all, "{zoom} {r:?}");
            }
        } }
    }
    /// For the eye: cargo test -p pawsomepointer pictures -- --ignored, then look into out/window/real.
    #[test]
    #[ignore]
    fn pictures() {
        let zoom = 1.5;
        let new = |who, own, language| Paper::new(who, own, language, zoom);
        let th = Language::Thai;
        let mut all: Vec<(&str, Paper)> = vec![];
        all.push(("main", new("som", 0, th)));
        let mut p = new("pui", 0, th); p.page.settings.size = 256; p.page.down = Some(Id::Slide(0)); all.push(("size", p));
        let mut p = new("carrot", 0, th); p.page.settings.opacity = 45; p.page.down = Some(Id::Slide(1)); all.push(("fade", p));
        let mut p = new("random", 4, th); p.page.tab = 5; p.arrange(); all.push(("roll", p));
        let mut p = new("mine-2", 4, th); p.page.tab = 5; p.page.added = true; p.page.items.retain(|i| !matches!(i, Item::Good { id, .. } if id == "random")); p.art.small.remove(12); p.arrange(); p.page.over = Some(Id::Bin); all.push(("added", p));
        let mut p = new("koko", 0, th); p.page.gear = true; p.page.settings.pointer = Pointer::Paw; p.page.over = Some(Id::Point(1)); all.push(("gear", p));
        let mut p = new("som", 0, th); p.page.hint = true; all.push(("first", p));
        let mut p = new("mine-4", 4, th); p.page.scroll.to(90.0); all.push(("many", p));
        let mut p = new("som", 0, th); p.page.tab = 5; p.arrange(); p.page.over = Some(Id::How); all.push(("empty", p));
        let mut p = new("som", 0, th); p.page.paused = true; p.play(Play::Nap, 1.0); all.push(("off", p));
        let mut p = new("mek", 0, th); p.look = &DARK; p.play(Play::Move(7), 1.0); all.push(("dark", p));
        let mut p = new("koko", 0, Language::English); p.play(Play::Move(0), 1.0); p.page.over = Some(Id::Act(0)); all.push(("en", p));
        let mut p = new("plathu", 0, Language::English); p.look = &DARK; p.page.gear = true; p.page.focus = Some(Id::KeyPick); all.push(("darkgear", p));
        for k in 1..7 { let mut p = new(["som", "mek", "khaofang", "plathu", "pui", "salapao"][k - 1], 0, th); p.play(Play::Move(k), [1.0, 0.45, 1.6, 0.9, 1.0, 1.0][k - 1]); p.page.focus = Some(Id::Animal(3)); all.push((["run", "click", "drag", "tumble", "stroke", "dizzy"][k - 1], p)); }
        for (name, step) in [("ask", Step::Ask), ("looking", Step::Looking), ("newest", Step::Newest), ("found", Step::Found("0.3.0".into())), ("loading", Step::Loading(45)), ("installing", Step::Installing)] { for (t, language, look) in [("th", th, &LIGHT), ("en", Language::English, &LIGHT), ("dark", th, &DARK)] {
            let mut p = Paper::new("som", 0, language, 1.0);
            (p.page.gear, p.page.step, p.look) = (true, step.clone(), look);
            all.push((format!("update-{name}-{t}").leak(), p));
        } }
        let to = std::path::Path::new("../out/window/real");
        std::fs::create_dir_all(to).unwrap();
        for (name, mut p) in all {
            let zoom = p.zoom;
            let (w, h) = Panel::pixels(zoom);
            let head = [0x4D42u16, 0, 0, 0, 0, 54, 0, 40, 0, w as u16, 0, (-h) as u16, 0xFFFF, 1, 32]; // a BMP with the top row first
            let bytes = head.iter().flat_map(|x| x.to_le_bytes()).chain([0; 24]).chain(p.whole().iter().flat_map(|x| x.to_le_bytes())).collect::<Vec<u8>>();
            std::fs::write(to.join(format!("{name}.bmp")), bytes).unwrap();
        }
    }
}
