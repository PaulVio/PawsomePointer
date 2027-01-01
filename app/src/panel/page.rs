//! What the window shows, and what a click on it means. Knows nothing of Windows: places go in and out in points.
use super::look::{say, Say};
use crate::link::Knob;
use crate::settings::{Language, Pointer, Settings, Speed, OPACITIES, SIZES, USUAL_SIZE};
use crate::shortcut::Key;
use crate::update::{Step, OWN};
use paw_core::shelf::{kind, Item, Kind, RANDOM};
use paw_ui::control::{rect, Rect, Scroll, Track};
use paw_ui::text::{BOLD, PLAIN, STRONG};

pub const SIZE: (f32, f32) = (1000.0, 672.0);
pub const ALL: Rect = rect(0.0, 0.0, SIZE.0, SIZE.1);
pub const HEAD: Rect = rect(0.0, 0.0, 1000.0, 52.0);
pub const STAGE: Rect = rect(0.0, 52.0, 1000.0, 412.0);
pub const LOW: Rect = rect(0.0, 464.0, 1000.0, 208.0);
pub const CARD: Rect = rect(744.0, 152.0, 224.0, 244.0);
/// The row of animals, and the line they stand on.
pub const SHELF: Rect = rect(32.0, 526.0, 936.0, 100.0);
/// From the outline of one animal to that of the next, and from one to its arch. The row starts with the arch.
pub const GAP: f32 = 33.0;
pub const PAD: f32 = 9.0;

/// Everything that can be clicked.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Id {
    Follow, Language, Gear, Small, Close,
    Act(usize), Slide(usize), Keep, Again, No, Bin, Call, GotIt,
    Tab(usize), Roll, Add, Animal(usize), Bar, How,
    Back, Point(usize), Start, KeyPick, KeyOn, Hide(usize), Guide, Update, Reset, Quit,
}
pub const KNOBS: [Knob; 3] = [Knob::Size, Knob::Opacity, Knob::Speed];
/// What has to be done outside of the window.
#[derive(Clone, Debug, PartialEq)]
pub enum Do { Nothing, Set, Pause, Small, Close, Play(usize), Roll, Keep, Remove(String), Broken(usize), Add, How, Guide, Update, PickKey, Start, Reset, Quit }

pub struct Spot { pub id: Id, pub at: Rect }
/// One thing in the row under the large animal, from left to right.
#[derive(Clone, Debug, PartialEq)]
pub enum Piece { Name(String), Note(&'static str), Done(&'static str), Button(Id, &'static str), Bin }
/// An animal on the shelf: its place in `items`, and from where to where it goes in the row.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Place { pub item: usize, pub x: f32, pub wide: f32 }

pub struct Page {
    pub settings: Settings, pub paused: bool, pub starts: bool, pub items: Vec<Item>,
    pub gear: bool, pub tab: usize, pub row: Vec<Place>, pub scroll: Scroll,
    /// Nobody has seen this window before. Just added, just kept. Who was there before the dice fell.
    pub hint: bool, pub added: bool, pub before: Option<String>,
    pub over: Option<Id>, pub down: Option<Id>,
    /// What the keyboard is on, shown only once it has been used.
    pub focus: Option<Id>,
    /// The name of one that is nowhere on the shelf, because it was named on the command line.
    pub stranger: String,
    pub step: Step,
}

pub fn size_at(px: u32) -> f32 { ((px as f32 / SIZES.0 as f32).log2() / (SIZES.1 as f32 / SIZES.0 as f32).log2()).clamp(0.0, 1.0) }
fn size_of(k: f32) -> u32 { (SIZES.0 as f32 * (SIZES.1 as f32 / SIZES.0 as f32).powf(k)).round() as u32 }

impl Page {
    pub fn new(settings: Settings, hint: bool) -> Page {
        Page { settings, paused: false, starts: false, items: vec![], gear: false, tab: 0, row: vec![], scroll: Scroll { seen: SHELF.w, ..Scroll::default() }, hint, added: false, before: None, over: None, down: None, focus: None, stranger: String::new(), step: Step::Ask }
    }
    pub fn say(&self) -> &'static Say { say(self.settings.language) }

    fn id_of(&self, item: usize) -> Option<&str> { match &self.items[item] { Item::Good { id, .. } => Some(id), Item::Bad { .. } => None } }
    pub fn name_of(&self, item: usize) -> String {
        match &self.items[item] { Item::Good { name, name_en, .. } => self.settings.language.say(name, name_en).into(), Item::Bad { file, .. } => format!("{}: {}", file.file_name().unwrap_or_default().to_string_lossy(), self.say().broken) }
    }
    pub fn name(&self) -> String { (0..self.items.len()).find(|&i| self.id_of(i) == Some(&self.settings.character)).map_or_else(|| self.stranger.clone(), |i| self.name_of(i)) }
    /// Rolled, and not kept yet.
    pub fn rolled(&self) -> bool { self.settings.character == RANDOM }
    fn own(&self) -> bool { !self.rolled() && kind(&self.settings.character).is_none() && self.items.iter().any(|i| matches!(i, Item::Good { id, file: Some(_), .. } if *id == self.settings.character)) }

    /// Who stands on the shelf under the chosen tab: first those that somebody added, then those of the program by kind.
    fn members(&self) -> Vec<usize> {
        let ours = |i: &usize| self.id_of(*i).and_then(kind);
        // An animal that was rolled and not kept is nobody's yet, and only to be seen as long as it is the one that is there.
        let mine = (0..self.items.len()).filter(|i| ours(i).is_none() && (self.id_of(*i) != Some(RANDOM) || self.rolled()));
        let mut theirs: Vec<(usize, Kind, usize)> = (0..self.items.len()).filter_map(|i| ours(&i).map(|(k, n)| (n, k, i))).collect();
        theirs.sort_by_key(|t| t.0);
        let of = |k: Kind| theirs.iter().filter(|t| t.1 == k).map(|t| t.2).collect();
        match self.tab {
            0 => mine.filter(|i| self.id_of(*i).is_some()).chain(theirs.iter().map(|t| t.2)).collect(),
            1 => of(Kind::Cat), 2 => of(Kind::Dog), 3 => of(Kind::Rabbit), 4 => of(Kind::Wild),
            _ => mine.collect(),
        }
    }
    /// Puts them in a row with the same room between all of them. `wide` tells how wide an animal is that stands in `items`.
    pub fn arrange(&mut self, mut wide: impl FnMut(usize) -> f32) {
        let mut x = PAD;
        self.row = self.members().into_iter().map(|item| { let p = Place { item, x, wide: wide(item) }; x += p.wide + GAP; p }).collect();
        self.scroll.all = if self.row.is_empty() { 0.0 } else { x - GAP + PAD };
        self.scroll.to(self.scroll.at);
    }
    /// Has the one that is chosen in sight.
    pub fn show_chosen(&mut self) {
        if let Some(p) = self.row.iter().find(|p| self.id_of(p.item) == Some(&self.settings.character)).copied() { self.show(p); }
    }
    fn show(&mut self, p: Place) { self.scroll.show(p.x, p.x + p.wide, PAD + GAP + 20.0); }

    /// The line of a slider, and what it stands at.
    pub fn track(k: usize) -> Track { Track { x: 774.0, w: 164.0, usual: [0.5, 1.0, 0.5][k] } }
    pub fn line(k: usize) -> Rect { rect(764.0, 204.0 + 76.0 * k as f32, 184.0, 8.0) }
    pub fn value(&self, k: usize) -> f32 {
        match KNOBS[k] { Knob::Size => size_at(self.settings.size), Knob::Opacity => (self.settings.opacity as f32 - OPACITIES.0 as f32) / (OPACITIES.1 - OPACITIES.0) as f32, Knob::Speed => self.settings.speed.0 as f32 / 100.0 }
    }
    /// Returns whether that changed anything.
    pub fn set(&mut self, k: usize, value: f32) -> bool {
        let before = self.settings.clone();
        match KNOBS[k] {
            Knob::Size => self.settings.size = size_of(value),
            Knob::Opacity => self.settings.opacity = OPACITIES.0 + ((OPACITIES.1 - OPACITIES.0) as f32 * value).round() as u32,
            Knob::Speed => self.settings.speed = Speed((value * 100.0).round() as u32),
        }
        self.settings != before
    }
    /// The slider whose value is to be read at the moment, and the words for it.
    pub fn reading(&self) -> Option<(usize, String)> {
        let on = |i: Option<Id>| match i { Some(Id::Slide(k)) => Some(k), _ => None };
        let k = if self.down.is_some() { on(self.down) } else { on(self.over).or(on(self.focus)) }?;
        let s = self.say();
        let (name, n) = match KNOBS[k] { Knob::Size => (s.size, self.settings.size as f32 / USUAL_SIZE as f32 * 100.0), Knob::Opacity => (s.opacity, self.settings.opacity as f32), Knob::Speed => (s.speed, self.settings.speed.eager() * 100.0) };
        Some((k, format!("{name} {n:.0}%")))
    }

    /// What is said under the large animal.
    pub fn pieces(&self) -> Vec<Piece> {
        let s = self.say();
        let name = Piece::Name(self.name());
        if self.paused { return vec![name, Piece::Note(s.rests), Piece::Button(Id::Call, s.call)]; }
        if self.rolled() { return vec![name, Piece::Button(Id::No, s.no), Piece::Button(Id::Again, s.again), Piece::Button(Id::Keep, s.keep)]; }
        if self.hint { return vec![Piece::Note(s.hint), Piece::Button(Id::GotIt, s.ok)]; }
        let mut all = vec![name];
        if self.added { all.push(Piece::Done(s.added)); }
        if self.own() { all.push(Piece::Bin); }
        all
    }
    /// The same with their places. `wide` measures words.
    pub fn bar(&self, wide: &mut dyn FnMut(&str, f32, i32) -> f32) -> Vec<(Piece, Rect)> {
        let all = self.pieces();
        let last = all.len() - 1;
        let wides: Vec<f32> = all.iter().map(|p| match p {
            Piece::Name(n) => wide(n, 21.0, BOLD).min(300.0),
            Piece::Note(t) => wide(t, 15.0, STRONG),
            Piece::Done(t) => 20.0 + wide(t, 14.5, STRONG),
            Piece::Button(id, t) => wide(t, 15.0, if strong(*id) { BOLD } else { STRONG }) + if strong(*id) { 40.0 } else { 32.0 } + if *id == Id::Again { 27.0 } else { 0.0 },
            Piece::Bin => 36.0,
        }).collect();
        // Words keep away from what follows, buttons stand close together.
        let after = |k: usize| if k == last { 0.0 } else if matches!(all[k], Piece::Name(_)) { 20.0 } else if matches!(all[k], Piece::Button(..)) { 8.0 } else { 16.0 };
        let mut x = 500.0 - (wides.iter().sum::<f32>() + (0..all.len()).map(after).sum::<f32>()) / 2.0;
        let places: Vec<Rect> = (0..all.len()).map(|k| { let r = rect(x, 415.0, wides[k], 36.0); x += wides[k] + after(k); r }).collect();
        all.into_iter().zip(places).collect()
    }

    pub fn tabs(&self, wide: &mut dyn FnMut(&str, f32, i32) -> f32) -> Vec<Rect> {
        let mut x = 32.0;
        self.say().kinds.iter().map(|k| { let r = rect(x, 477.0, wide(k, 15.0, STRONG) + 28.0, 34.0); x += r.w; r }).collect()
    }
    /// Nobody of one's own: what to do about it takes the place of the animals.
    pub fn nobody(&self) -> bool { !self.gear && self.row.is_empty() }

    /// Everything that can be clicked now. Of two at one place the later one counts.
    pub fn spots(&self, wide: &mut dyn FnMut(&str, f32, i32) -> f32) -> Vec<Spot> {
        let s = self.say();
        let mut all = vec![];
        let mut add = |id, at| all.push(Spot { id, at });
        add(Id::Follow, rect(66.0 + wide("PawsomePointer", 15.0, STRONG) + 14.0, 14.0, 42.0, 24.0));
        let w = wide(s.other, 14.5, STRONG) + 48.0;
        add(Id::Language, rect(852.0 - w, 8.0, w, 36.0));
        add(Id::Gear, rect(856.0, 6.0, 40.0, 40.0));
        add(Id::Small, rect(908.0, 0.0, 46.0, 52.0));
        add(Id::Close, rect(954.0, 0.0, 46.0, 52.0));
        if self.gear {
            add(Id::Back, rect(32.0, 68.0, 40.0, 40.0));
            for k in 0..3 { add(Id::Point(k), rect(256.0 + 72.0 * k as f32, 156.0, 64.0, 56.0)); }
            add(Id::Start, rect(422.0, 268.0, 42.0, 24.0));
            if self.settings.menu_key != Key::Off { add(Id::KeyPick, rect(366.0, 362.0, 42.0, 28.0)); }
            add(Id::KeyOn, rect(422.0, 364.0, 42.0, 24.0));
            for k in 0..3 { add(Id::Hide(k), rect(902.0, 172.0 + 96.0 * k as f32, 42.0, 24.0)); }
            add(Id::Guide, rect(32.0, 618.0, wide(s.guide, 14.5, STRONG), 36.0));
            if matches!(self.step, Step::Ask | Step::Found(_)) { add(Id::Update, self.update_at(wide).1); }
            let quit = wide(s.quit, 15.0, STRONG) + 40.0;
            add(Id::Quit, rect(968.0 - quit, 618.0, quit, 36.0));
            let reset = wide(s.reset, 14.5, STRONG);
            add(Id::Reset, rect(968.0 - quit - 28.0 - reset, 618.0, reset, 36.0));
            return all;
        }
        for k in 0..8 { add(Id::Act(k), rect(32.0 + 116.0 * (k % 2) as f32, 76.0 + 92.0 * (k / 2) as f32, 108.0, 84.0)); }
        for k in 0..3 { let l = Page::line(k); add(Id::Slide(k), rect(l.x - 6.0, l.y - 14.0, l.w + 12.0, 36.0)); }
        for (p, at) in self.bar(wide) { match p { Piece::Button(id, _) => add(id, at), Piece::Bin => add(Id::Bin, at), _ => {} } }
        for (k, at) in self.tabs(wide).into_iter().enumerate() { add(Id::Tab(k), at); }
        let (roll, plus) = (wide(s.roll, 15.0, BOLD) + 60.0, wide(s.add, 15.0, STRONG) + 44.0);
        if self.nobody() {
            let (said, how) = (wide(s.nobody, 15.0, STRONG), wide(s.how, 14.5, STRONG));
            let x = 500.0 - (said + 22.0 + roll + 12.0 + plus + 14.0 + 20.0 + how) / 2.0 + said + 22.0;
            add(Id::Roll, rect(x, 556.0, roll, 36.0));
            add(Id::Add, rect(x + roll + 12.0, 556.0, plus + 14.0, 36.0));
            add(Id::How, rect(x + roll + plus + 46.0, 556.0, how, 36.0));
            return all;
        }
        add(Id::Add, rect(968.0 - plus, 476.0, plus, 36.0));
        if !self.rolled() { add(Id::Roll, rect(968.0 - plus - 6.0 - roll, 476.0, roll, 36.0)); }
        for (k, p) in self.row.iter().enumerate() {
            let r = rect(SHELF.x + p.x - PAD - self.scroll.at, SHELF.y + 14.0, p.wide + 2.0 * PAD, 86.0).cut(SHELF);
            if r.w > 0.0 { add(Id::Animal(k), r); }
        }
        if self.scroll.thumb().is_some() { add(Id::Bar, rect(32.0, 644.0, 936.0, 24.0)); }
        all
    }

    /// What is said about updates.
    pub fn update(&self) -> String {
        let s = self.say().update;
        match &self.step { Step::Ask => s[0].into(), Step::Looking => s[1].into(), Step::Newest => s[2].into(), Step::Found(v) => format!("{} {v}", s[3]), Step::Loading(n) => format!("{} {n}%", s[4]), Step::Installing => s[5].into() }
    }
    /// Where the version stands, and after it what is said about updates.
    pub fn update_at(&self, wide: &mut dyn FnMut(&str, f32, i32) -> f32) -> (f32, Rect) {
        let version = 32.0 + wide(self.say().guide, 14.5, STRONG) + 28.0;
        let (x, text) = (version + wide(OWN, 14.5, PLAIN) + 16.0, self.update());
        (version, rect(x, 618.0, if matches!(self.step, Step::Found(_)) { wide(&text, 15.0, BOLD) + 40.0 } else { wide(&text, 14.5, STRONG) }, 36.0))
    }

    /// What the hand or the keyboard is on is named, if it has no words of its own.
    pub fn tip(&self) -> Option<(Id, String)> {
        if self.down.is_some() { return None; }
        let (id, s) = (self.over.or(self.focus)?, self.say());
        Some((id, match id {
            Id::Act(k) => s.moves[k].into(),
            Id::Animal(k) => self.name_of(self.row.get(k)?.item),
            Id::Gear if !self.gear => s.gear.into(),
            Id::Follow => if self.paused { s.call } else { s.pause }.into(),
            Id::Bin => s.bin.into(),
            Id::Back => s.back.into(),
            Id::Point(k) => s.pointers[k].into(),
            _ => return None,
        }))
    }

    /// Something was clicked.
    pub fn press(&mut self, id: Id) -> Do {
        if !matches!(id, Id::Act(_)) { self.added = false; }
        // Said once. Tomorrow there may be one.
        if matches!(id, Id::Gear | Id::Back) && self.step == Step::Newest { self.step = Step::Ask; }
        match id {
            Id::Follow | Id::Call => { self.paused ^= true; Do::Pause }
            Id::Language => { self.settings.language = match self.settings.language { Language::Thai => Language::English, Language::English => Language::Thai }; Do::Set }
            Id::Gear => { self.gear ^= true; Do::Nothing }
            Id::Back => { self.gear = false; Do::Nothing }
            Id::Small => Do::Small,
            Id::Close => Do::Close,
            Id::Act(k) => Do::Play(k),
            Id::Slide(_) | Id::Bar => Do::Nothing,
            Id::Keep => Do::Keep,
            Id::Again | Id::Roll => Do::Roll,
            Id::No => { self.settings.character = self.before.take().unwrap_or_else(|| "som".into()); self.tab = 0; Do::Set }
            Id::Bin => Do::Remove(self.settings.character.clone()),
            Id::GotIt => { self.hint = false; Do::Nothing }
            Id::Tab(k) => { self.tab = k; self.scroll.at = 0.0; Do::Nothing }
            Id::Add => Do::Add,
            Id::How => Do::How,
            Id::Animal(k) => match self.row.get(k).map(|p| p.item) {
                Some(item) => match self.id_of(item).map(String::from) { Some(id) if id != self.settings.character => { self.settings.character = id; Do::Set } Some(_) => Do::Nothing, None => Do::Broken(item) },
                None => Do::Nothing,
            },
            Id::Point(k) => { self.settings.pointer = [Pointer::Arrow, Pointer::Dot, Pointer::Paw][k]; Do::Set }
            Id::Start => Do::Start,
            Id::KeyPick => Do::PickKey,
            Id::KeyOn => { self.settings.menu_key = if self.settings.menu_key == Key::Off { Key::P } else { Key::Off }; Do::Set }
            Id::Hide(k) => { let s = &mut self.settings; *[&mut s.fade_when_typing, &mut s.hide_on_full_screen, &mut s.hide_from_screenshots][k] ^= true; Do::Set }
            Id::Guide => Do::Guide,
            Id::Update => Do::Update,
            Id::Reset => Do::Reset,
            Id::Quit => Do::Quit,
        }
    }
    /// The dice have fallen: the new animal stands among one's own.
    pub fn fell(&mut self) {
        if !self.rolled() { self.before = Some(std::mem::replace(&mut self.settings.character, RANDOM.into())); }
        self.tab = 5;
    }
    /// This one is now one of one's own.
    pub fn got(&mut self, id: String) { (self.settings.character, self.tab, self.added, self.before) = (id, 5, true, None); }
    /// Everything as it came, except for the animal and the language, which nobody would call a setting.
    pub fn reset(&mut self) { let s = &mut self.settings; *s = Settings { character: std::mem::take(&mut s.character), language: s.language, ..Settings::default() }; }

    /// Where the key Tab goes: to what comes next, and of several of one kind only to the one that is chosen.
    pub fn next(&self, spots: &[Spot], back: bool) -> Option<Id> {
        let chosen = |id: Id| match id {
            Id::Act(k) => k == 0 || self.focus == Some(id),
            Id::Tab(k) => k == self.tab,
            Id::Point(k) => k == self.settings.pointer as usize,
            Id::Animal(k) => match self.row.iter().position(|p| self.id_of(p.item) == Some(&self.settings.character)) { Some(c) => spots.iter().any(|s| s.id == Id::Animal(c)).then_some(c), None => None }.map_or_else(|| spots.iter().find_map(|s| match s.id { Id::Animal(f) => Some(f), _ => None }) == Some(k), |c| c == k),
            Id::Bar | Id::Small | Id::Close => false,
            _ => true,
        };
        let group = |id: Id| std::mem::discriminant(&id);
        let many = |id: Id| matches!(id, Id::Act(_) | Id::Tab(_) | Id::Point(_) | Id::Animal(_));
        let same = |a: Id, b: Id| a == b || many(a) && group(a) == group(b);
        let stops: Vec<Id> = spots.iter().map(|s| s.id).filter(|&i| chosen(i)).fold(vec![], |mut v, i| { if !v.iter().any(|&o| same(o, i)) { v.push(i); } v });
        if stops.is_empty() { return None; }
        let n = stops.len();
        Some(match self.focus.and_then(|f| stops.iter().position(|&s| same(s, f))) { Some(at) => stops[(at + if back { n - 1 } else { 1 }) % n], None => stops[if back { n - 1 } else { 0 }] })
    }
    /// An arrow key. `x` and `y` are -1, 0 or 1. Returns the slider that it has moved.
    pub fn arrow(&mut self, x: i32, y: i32) -> Option<usize> {
        let step = |k: usize, by: i32, n: usize| (k as i32 + by).clamp(0, n as i32 - 1) as usize;
        match self.focus? {
            Id::Slide(k) => { let v = (self.value(k) + (x - y) as f32 * 0.05).clamp(0.0, 1.0); return self.set(k, v).then_some(k); }
            Id::Act(k) => { let to = k as i32 + x + 2 * y; if (0..8).contains(&to) { self.focus = Some(Id::Act(to as usize)); } }
            Id::Tab(k) => self.focus = Some(Id::Tab(step(k, x, 6))),
            Id::Point(k) => self.focus = Some(Id::Point(step(k, x, 3))),
            Id::Animal(k) if !self.row.is_empty() => { let to = step(k, x, self.row.len()); self.focus = Some(Id::Animal(to)); self.show(self.row[to]); }
            _ => {}
        }
        None
    }
}
/// The one button that is filled.
pub fn strong(id: Id) -> bool { matches!(id, Id::Keep | Id::Call | Id::GotIt) }

#[cfg(test)]
mod tests {
    use super::*;
    use std::path::PathBuf;
    fn wide(t: &str, size: f32, _: i32) -> f32 { t.chars().filter(|c| !('\u{e31}'..='\u{e4e}').contains(c)).count() as f32 * size * 0.56 }
    fn good(id: &str, file: bool) -> Item { Item::Good { id: id.into(), name: format!("ชื่อ{id}"), name_en: format!("Name {id}"), file: file.then(|| PathBuf::from(format!("{id}.toml"))) } }
    fn page(own: &[&str]) -> Page {
        let mut p = Page::new(Settings::default(), false);
        p.items = paw_core::shelf::list(None);
        p.items.extend(own.iter().map(|id| good(id, true)));
        p.arrange(|i| 50.0 + (i % 4) as f32 * 6.0);
        p
    }
    fn at(p: &Page, id: Id) -> Rect { p.spots(&mut wide).into_iter().find(|s| s.id == id).unwrap_or_else(|| panic!("{id:?} is not there")).at }
    fn ids(p: &Page) -> Vec<String> { p.row.iter().map(|r| p.id_of(r.item).unwrap_or("?").into()).collect() }

    #[test]
    fn the_room_between_all_animals_is_the_same() {
        let p = page(&["mine-1", "mine-2"]);
        assert_eq!(p.row.len(), 14);
        for w in p.row.windows(2) { assert!((w[1].x - w[0].x - w[0].wide - GAP).abs() < 1e-3); }
        assert!((p.scroll.all - (p.row[13].x + p.row[13].wide + PAD)).abs() < 1e-3);
    }
    #[test]
    fn tabs_sort_the_animals() {
        let mut p = page(&["mine-1", RANDOM]);
        p.items.push(Item::Bad { file: "broken.toml".into(), why: "x".into() });
        let mut see = |tab| { p.tab = tab; p.arrange(|_| 50.0); ids(&p) };
        assert_eq!(see(0), ["mine-1", "som", "mek", "muek", "pearl", "kuki", "khaofang", "pui", "carrot", "koko", "salapao", "obchoei", "plathu"]);
        assert_eq!(see(1), ["som", "mek", "muek", "pearl"]);
        assert_eq!((see(2), see(3)), (vec!["kuki".to_string(), "khaofang".into()], vec!["pui".to_string()]));
        assert_eq!(see(4), ["carrot", "koko", "salapao", "obchoei", "plathu"]);
        assert_eq!(see(5), ["mine-1", "?"], "a broken file is shown, one that was not kept is not");
    }
    #[test]
    fn an_update_is_asked_for_and_then_chosen_and_has_room_in_every_state() {
        for language in [Language::Thai, Language::English] {
            let mut p = page(&[]);
            (p.gear, p.settings.language) = (true, language);
            assert_eq!(p.press(Id::Update), Do::Update);
            let (guide, reset) = (at(&p, Id::Guide), at(&p, Id::Reset));
            for step in [Step::Ask, Step::Looking, Step::Newest, Step::Found("10.20.30".into()), Step::Loading(100), Step::Installing] {
                let can = matches!(step, Step::Ask | Step::Found(_));
                p.step = step;
                let (version, r) = p.update_at(&mut wide);
                assert!(version > guide.right() && r.x > version && r.right() + 20.0 < reset.x, "{:?}", p.step);
                assert_eq!(p.spots(&mut wide).iter().any(|s| s.id == Id::Update), can);
            }
            p.step = Step::Newest;
            p.press(Id::Back);
            assert_eq!(p.step, Step::Ask, "tomorrow there may be one");
        }
    }
    #[test]
    fn everything_is_inside_the_window_and_nothing_covers_anything_else() {
        for language in [Language::Thai, Language::English] { for own in [&[][..], &["mine-1", "mine-2"]] { for state in 0..8 {
            let mut p = page(own);
            p.settings.language = language;
            match state { 1 => p.paused = true, 2 => p.hint = true, 3 => p.fell(), 4 => p.got("mine-1".into()), 5 => p.gear = true, 6 => p.scroll.to(150.0), 7 => p.tab = 5, _ => {} }
            if state == 3 { p.items.push(good(RANDOM, true)); }
            p.arrange(|_| 55.0);
            let all = p.spots(&mut wide);
            for (i, a) in all.iter().enumerate() {
                assert!(a.at.x >= 0.0 && a.at.y >= 0.0 && a.at.right() <= SIZE.0 && a.at.bottom() <= SIZE.1, "{state} {:?} {:?}", a.id, a.at);
                for b in &all[i + 1..] {
                    // The arches of neighbours may touch, no more.
                    let both = a.at.cut(b.at);
                    assert!(both.w * both.h < 1.0, "{state}: {:?} {:?} and {:?} {:?}", a.id, a.at, b.id, b.at);
                }
                if !matches!(a.id, Id::Animal(_)) { assert!(a.at.h >= 24.0 && a.at.w >= 24.0, "{:?} is hard to hit", a.id); }
            }
        } } }
    }
    #[test]
    fn a_slider_says_what_it_sets() {
        let mut p = page(&[]);
        assert_eq!([0, 1, 2].map(|k| p.value(k)), [0.5, 1.0, 0.5]);
        for (k, v, said) in [(0, 0.0, "Size 50%"), (0, 1.0, "Size 200%"), (0, 0.5, "Size 100%"), (1, 0.0, "Opacity 20%"), (1, 1.0, "Opacity 100%"), (2, 0.5, "Speed 100%"), (2, 1.0, "Speed 180%")] {
            p.set(k, v);
            p.down = Some(Id::Slide(k));
            assert_eq!(p.reading(), Some((k, said.into())));
            assert!((p.value(k) - v).abs() < 0.01);
        }
        assert_eq!((p.settings.size, p.settings.opacity), (128, 100));
        assert!(!p.set(1, 1.0), "nothing has changed");
        p.settings.size = 400; // from the file
        assert_eq!(p.value(0), 1.0);
    }
    #[test]
    fn a_rolled_one_can_be_kept_or_sent_away() {
        let mut p = page(&[]);
        p.settings.character = "pui".into();
        assert_eq!(p.press(Id::Roll), Do::Roll);
        p.fell();
        p.fell(); // and again
        assert!(p.rolled() && p.tab == 5);
        assert!(matches!(p.pieces()[..], [Piece::Name(_), Piece::Button(Id::No, _), Piece::Button(Id::Again, _), Piece::Button(Id::Keep, _)]));
        assert_eq!((p.press(Id::No), p.settings.character.as_str()), (Do::Set, "pui"));
        p.fell();
        assert_eq!(p.press(Id::Keep), Do::Keep);
        p.items.push(good("mine-1", true));
        p.got("mine-1".into());
        assert!(matches!(p.pieces()[..], [Piece::Name(_), Piece::Done(_), Piece::Bin]));
        assert_eq!(p.press(Id::Bin), Do::Remove("mine-1".into()));
    }
    #[test]
    fn only_ones_own_can_be_removed() {
        let mut p = page(&["mine-1"]);
        assert_eq!(p.pieces().len(), 1);
        p.settings.character = "mine-1".into();
        assert!(p.pieces().contains(&Piece::Bin));
        p.items[0] = good("som", true); // changed by the user, and still one of the program
        p.settings.character = "som".into();
        assert!(!p.pieces().contains(&Piece::Bin));
    }
    #[test]
    fn every_switch_changes_its_own_setting() {
        let mut p = page(&[]);
        for id in [Id::Point(2), Id::KeyOn, Id::Hide(0), Id::Hide(1), Id::Hide(2), Id::Language, Id::Animal(1)] { assert_eq!(p.press(id), Do::Set, "{id:?}"); }
        assert_eq!(p.settings, Settings { pointer: Pointer::Paw, menu_key: Key::Off, fade_when_typing: false, hide_on_full_screen: true, hide_from_screenshots: true, language: Language::Thai, character: "mek".into(), ..Settings::default() });
        p.reset();
        assert_eq!(p.settings, Settings { language: Language::Thai, character: "mek".into(), ..Settings::default() });
        assert_eq!((p.press(Id::Call), p.paused), (Do::Pause, true));
    }
    #[test]
    fn the_keyboard_gets_everywhere_and_back() {
        for gear in [false, true] {
            let mut p = page(&["mine-1"]);
            p.gear = gear;
            let spots = p.spots(&mut wide);
            let mut seen = vec![];
            for _ in 0..40 { p.focus = p.next(&spots, false); if seen.contains(&p.focus) { break; } seen.push(p.focus); }
            assert_eq!(p.focus, seen[0], "it goes round");
            for id in if gear { vec![Id::Back, Id::Point(0), Id::Start, Id::KeyPick, Id::Hide(2), Id::Reset, Id::Quit] } else { vec![Id::Follow, Id::Gear, Id::Act(0), Id::Slide(2), Id::Tab(0), Id::Roll, Id::Animal(1)] } { assert!(seen.contains(&Some(id)), "{id:?} in {seen:?}"); }
            for want in seen.iter().rev() { p.focus = p.next(&spots, true); assert_eq!(p.focus, *want); }
        }
    }
    #[test]
    fn arrows_move_sliders_and_go_along_the_shelf() {
        let mut p = page(&[]);
        p.focus = Some(Id::Slide(0));
        assert_eq!((p.arrow(1, 0), p.value(0) > 0.5), (Some(0), true));
        p.focus = Some(Id::Animal(0));
        for _ in 0..30 { p.arrow(1, 0); }
        assert!(p.focus == Some(Id::Animal(11)) && p.scroll.at == p.scroll.most());
        p.focus = Some(Id::Act(6));
        p.arrow(0, 1);
        assert_eq!(p.focus, Some(Id::Act(6)));
        p.arrow(0, -1);
        assert_eq!(p.focus, Some(Id::Act(4)));
    }
    #[test]
    fn with_nobody_of_ones_own_it_says_what_to_do() {
        let mut p = page(&[]);
        p.press(Id::Tab(5));
        p.arrange(|_| 50.0);
        assert!(p.nobody());
        for id in [Id::Roll, Id::Add, Id::How] { at(&p, id); }
    }
}
