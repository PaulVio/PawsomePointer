//! What the user has chosen, kept in config.toml next to the exe.
use crate::shortcut::{Key, KEYS};
use serde::Deserialize;
use std::{env, fs, io::ErrorKind, path::PathBuf};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

/// What the menu offers.
pub const SIZES: [u32; 5] = [96, 112, 128, 160, 200];
pub const OPACITIES: [u32; 4] = [100, 80, 60, 40];
pub const POINTERS: [Pointer; 3] = [Pointer::Arrow, Pointer::Dot, Pointer::Paw];
pub const LANGUAGES: [Language; 2] = [Language::English, Language::Thai];
pub const SPEEDS: [Speed; 3] = [Speed::Calm, Speed::Normal, Speed::Eager];

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Speed { Calm, Normal, Eager }
impl Speed { pub fn eager(self) -> f32 { match self { Speed::Calm => 0.55, Speed::Normal => 1.0, Speed::Eager => 1.8 } } }

/// What the arrow looks like.
#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pointer { Arrow, Dot, Paw }

#[derive(Clone, Copy, Debug, PartialEq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Language { Thai, English }
impl Language {
    /// The language for a language number of Windows. Its lowest ten bits say which language, the others which country.
    fn of(id: u16) -> Language { if id & 0x3FF == 0x1E { Language::Thai } else { Language::English } }
    pub fn say<'a>(self, thai: &'a str, english: &'a str) -> &'a str { match self { Language::Thai => thai, Language::English => english } }
}

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(default, deny_unknown_fields)]
pub struct Settings {
    pub character: String, pub size: u32, pub speed: Speed, pub opacity: u32,
    pub pointer: Pointer, pub language: Language, pub menu_key: Key, pub fade_when_typing: bool, pub hide_on_full_screen: bool, pub hide_from_screenshots: bool,
    /// Earlier versions knew only the dot. Read, and never kept.
    pub dot: Option<bool>,
}
impl Default for Settings {
    fn default() -> Settings {
        Settings { character: "som".into(), size: 128, speed: Speed::Normal, opacity: 100, pointer: Pointer::Arrow, language: Language::English, menu_key: Key::P, dot: None, fade_when_typing: true, hide_on_full_screen: false, hide_from_screenshots: false }
    }
}

/// Numbers of the entries in the menu. Those of a list have the place in the list added.
pub const QUIT: usize = 1;
pub const PAUSE: usize = 4;
pub const TYPING: usize = 5;
pub const FULL_SCREEN: usize = 6;
pub const SCREENSHOTS: usize = 7;
pub const STARTUP: usize = 8;
pub const ROLL: usize = 9;
pub const KEEP: usize = 10;
pub const SIZE: usize = 200;
pub const SPEED: usize = 300;
pub const OPACITY: usize = 400;
pub const POINTER: usize = 500;
pub const LANGUAGE: usize = 600;
pub const MENU_KEY: usize = 700;
/// The last two lists, because nobody knows how long they get. Both count the characters in the same way.
pub const CHARACTER: usize = 1000;
pub const REMOVE: usize = 20000;

impl Settings {
    /// Takes over what was picked in the menu. `shelf` has the ids of the characters in the order of the menu.
    pub fn pick(&mut self, entry: usize, shelf: &[String]) {
        match entry {
            TYPING => self.fade_when_typing ^= true,
            FULL_SCREEN => self.hide_on_full_screen ^= true,
            SCREENSHOTS => self.hide_from_screenshots ^= true,
            _ => {
                if let Some(c) = entry.checked_sub(CHARACTER).filter(|i| i + CHARACTER < REMOVE).and_then(|i| shelf.get(i)) { self.character = c.clone(); }
                if let Some(&s) = entry.checked_sub(SIZE).and_then(|i| SIZES.get(i)) { self.size = s; }
                if let Some(&s) = entry.checked_sub(SPEED).and_then(|i| SPEEDS.get(i)) { self.speed = s; }
                if let Some(&p) = entry.checked_sub(POINTER).and_then(|i| POINTERS.get(i)) { self.pointer = p; }
                if let Some(&l) = entry.checked_sub(LANGUAGE).and_then(|i| LANGUAGES.get(i)) { self.language = l; }
                if let Some(&k) = entry.checked_sub(MENU_KEY).and_then(|i| KEYS.get(i)) { self.menu_key = k; }
                if let Some(&o) = entry.checked_sub(OPACITY).and_then(|i| OPACITIES.get(i)) { self.opacity = o; }
            }
        }
    }

    fn parse(text: &str) -> Result<Settings, String> {
        let mut s: Settings = toml::from_str(text).map_err(|e| e.to_string())?;
        if s.dot.take() == Some(true) && s.pointer == Pointer::Arrow { s.pointer = Pointer::Dot; }
        if !(48..=400).contains(&s.size) { return Err("size: 48 to 400".into()); }
        if !(20..=100).contains(&s.opacity) { return Err("opacity: 20 to 100".into()); }
        Ok(s)
    }
    fn text(&self) -> String {
        let name = self.character.replace('\\', "\\\\").replace('"', "\\\"");
        let speed = match self.speed { Speed::Calm => "calm", Speed::Normal => "normal", Speed::Eager => "eager" };
        let pointer = match self.pointer { Pointer::Arrow => "arrow", Pointer::Dot => "dot", Pointer::Paw => "paw" };
        let language = self.language.say("thai", "english");
        let menu_key = self.menu_key.name().to_lowercase();
        let t = |thai, english| self.language.say(thai, english);
        // Each note stands above its line.
        [
            (t("แก้เองได้ตอนปิด PawsomePointer แล้ว เพราะเมนูจะเขียนไฟล์นี้ใหม่ทั้งไฟล์\n# id ของตัวละคร เช่น som, mek, muek หรือที่อยู่ของไฟล์",
                "Quit PawsomePointer before you change this file: the menu writes all of it anew\n# id of the character, such as som, mek, muek, or the place of a file"), format!("character = \"{name}\"")),
            (t("ขนาดเป็นพิกเซลบนจอที่ไม่ขยาย (48 ถึง 400) ในเมนู: 96 เล็กมาก, 112 เล็ก, 128 กลาง, 160 ใหญ่, 200 ใหญ่มาก",
                "size in pixels on a screen that is not scaled (48 to 400); in the menu: 96 extra small, 112 small, 128 medium, 160 large, 200 extra large"), format!("size = {}", self.size)),
            (t("calm, normal หรือ eager", "calm, normal or eager"), format!("speed = \"{speed}\"")),
            (t("ความทึบเป็น % (20 ถึง 100)", "opacity in % (20 to 100)"), format!("opacity = {}", self.opacity)),
            (t("arrow, dot หรือ paw", "arrow, dot or paw"), format!("pointer = \"{pointer}\"")),
            (t("thai หรือ english", "english or thai"), format!("language = \"{language}\"")),
            (t("ปุ่มลัดเรียกเมนู: ctrl+alt+shift+p (หรือ m, k, j) หรือ off", "shortcut for the menu: ctrl+alt+shift+p (or m, k, j), or off"), format!("menu_key = \"{menu_key}\"")),
            (t("จางลงตอนพิมพ์ / ซ่อนเมื่อมีโปรแกรมเต็มจอ / ซ่อนจากภาพจับหน้าจอ", "fade while typing / hide from full-screen programs / hide from screenshots"),
                format!("fade_when_typing = {}\nhide_on_full_screen = {}\nhide_from_screenshots = {}", self.fade_when_typing, self.hide_on_full_screen, self.hide_from_screenshots)),
        ].map(|(note, line)| format!("# {note}\n{line}\n")).concat()
    }

    fn file() -> Result<PathBuf, String> { env::current_exe().map(|e| e.with_file_name("config.toml")).map_err(|e| e.to_string()) }
    pub fn load() -> Result<Settings, String> {
        let file = Self::file()?;
        match fs::read_to_string(&file) {
            Ok(text) => Self::parse(&text).map_err(|e| format!("{}:\n{e}", file.display())),
            Err(e) if e.kind() == ErrorKind::NotFound => Ok(Settings { language: Language::of(unsafe { GetUserDefaultUILanguage() }), ..Settings::default() }), // the first start
            Err(e) => Err(format!("{}: {e}", file.display())),
        }
    }
    pub fn save(&self) -> Result<(), String> {
        let file = Self::file()?;
        paw_core::shelf::write(&file, &self.text()).map_err(|e| format!("{}: {e}", file.display()))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn it_starts_in_thai_only_where_windows_is_thai() {
        for (id, language) in [(0x041E, Language::Thai), (0x0409, Language::English), (0x0809, Language::English), (0x0411, Language::English), (0, Language::English)] { assert_eq!(Language::of(id), language, "{id:#06x}"); }
        assert_eq!((Settings::default().language, LANGUAGES[0]), (Language::English, Language::English));
    }

    #[test]
    fn the_notes_in_the_file_are_in_its_language() {
        let thai = |language| Settings { language, ..Settings::default() }.text().chars().any(|c| ('\u{e00}'..='\u{e7f}').contains(&c));
        assert!(thai(Language::Thai) && !thai(Language::English));
    }

    #[test]
    fn choices_survive_a_restart() {
        let other = Settings { character: r"D:\cats\new one's.toml".into(), size: 200, speed: Speed::Calm, opacity: 60, pointer: Pointer::Paw, language: Language::Thai, menu_key: Key::K, dot: None, fade_when_typing: false, hide_on_full_screen: true, hide_from_screenshots: true };
        let off = Settings { menu_key: Key::Off, ..Settings::default() };
        for s in [Settings::default(), off, other] { assert_eq!(Settings::parse(&s.text()), Ok(s)); }
    }
    #[test]
    fn a_file_from_an_earlier_version_still_works() {
        assert_eq!(Settings::parse("dot = true"), Ok(Settings { pointer: Pointer::Dot, ..Settings::default() }));
        assert_eq!(Settings::parse("dot = false"), Ok(Settings::default()));
        assert_eq!(Settings::parse("dot = true\npointer = \"paw\"").unwrap().pointer, Pointer::Paw);
    }
    #[test]
    fn nothing_surprising_happens_unless_chosen() {
        let s = Settings::parse("").unwrap();
        assert!(s.pointer == Pointer::Arrow && !s.hide_on_full_screen && !s.hide_from_screenshots && s.opacity == 100);
    }
    #[test]
    fn a_mistake_is_named() {
        for (bad, name) in [("dott = true", "dott"), ("dot = 5", "dot"), ("size = 5000", "size"), ("opacity = 0", "opacity"), ("speed = \"warp\"", "warp"), ("pointer = \"fish\"", "fish"), ("language = \"meow\"", "meow"), ("menu_key = \"win+l\"", "win+l")] {
            let e = Settings::parse(bad).expect_err(bad);
            assert!(e.contains(name), "{e}");
        }
    }
    #[test]
    fn every_entry_of_the_menu_changes_its_own_setting() {
        let shelf: Vec<String> = ["som", "mek", "muek"].map(String::from).into_iter().chain((0..500).map(|n| format!("mine-{n}"))).collect();
        let mut s = Settings::default();
        for e in [POINTER + 2, LANGUAGE + 1, MENU_KEY + 3, TYPING, FULL_SCREEN, SCREENSHOTS, CHARACTER + 2, SIZE + 3, SPEED + 2, OPACITY + 1] { s.pick(e, &shelf); }
        assert_eq!(s, Settings { character: "muek".into(), size: 160, speed: Speed::Eager, opacity: 80, pointer: Pointer::Paw, language: Language::Thai, menu_key: Key::J, dot: None, fade_when_typing: false, hide_on_full_screen: true, hide_from_screenshots: true });
        for e in [POINTER, LANGUAGE, MENU_KEY, TYPING, FULL_SCREEN, SCREENSHOTS, CHARACTER, SIZE + 2, SPEED + 1, OPACITY] { s.pick(e, &shelf); }
        assert_eq!(s, Settings::default());
        for e in [0, QUIT, PAUSE, STARTUP, ROLL, KEEP, REMOVE, REMOVE + 5, POINTER + 3, LANGUAGE + 2, MENU_KEY + 5, CHARACTER + 503, SIZE + 5, SPEED + 3, OPACITY + 4, 999] { s.pick(e, &shelf); }
        assert_eq!(s, Settings::default());
        s.pick(CHARACTER + 502, &shelf);
        assert_eq!(s, Settings { character: "mine-499".into(), ..Settings::default() }, "however many there are");
    }
}
