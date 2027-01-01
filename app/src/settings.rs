//! What the user has chosen, kept in config.toml next to the exe.
use crate::shortcut::Key;
use serde::Deserialize;
use crate::update;
use std::{env, fs, io::ErrorKind, path::{Path, PathBuf}};
use windows_sys::Win32::Globalization::GetUserDefaultUILanguage;

/// What the sliders offer, in pixels and in %. The file may ask for more.
pub const SIZES: (u32, u32) = (64, 256);
pub const USUAL_SIZE: u32 = 128;
pub const OPACITIES: (u32, u32) = (20, 100);

/// How eagerly it follows, 0 to 100. In the file the ends and the middle have names.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Speed(pub u32);
const SPEEDS: [(&str, u32); 3] = [("calm", 0), ("normal", 50), ("eager", 100)];
impl Speed {
    pub const NORMAL: Speed = Speed(50);
    /// How many times as eager as usual.
    pub fn eager(self) -> f32 { let t = (self.0 as f32 - 50.0) / 50.0; if t < 0.0 { 0.55f32.powf(-t) } else { 1.8f32.powf(t) } }
}
impl<'de> Deserialize<'de> for Speed {
    fn deserialize<D: serde::Deserializer<'de>>(d: D) -> Result<Speed, D::Error> {
        struct Look;
        impl serde::de::Visitor<'_> for Look {
            type Value = Speed;
            fn expecting(&self, f: &mut std::fmt::Formatter) -> std::fmt::Result { f.write_str("calm, normal, eager or a number from 0 to 100") }
            fn visit_str<E: serde::de::Error>(self, v: &str) -> Result<Speed, E> { SPEEDS.iter().find(|s| s.0 == v).map(|s| Speed(s.1)).ok_or_else(|| E::invalid_value(serde::de::Unexpected::Str(v), &self)) }
            fn visit_i64<E: serde::de::Error>(self, v: i64) -> Result<Speed, E> { u32::try_from(v).ok().filter(|v| *v <= 100).map(Speed).ok_or_else(|| E::invalid_value(serde::de::Unexpected::Signed(v), &self)) }
        }
        d.deserialize_any(Look)
    }
}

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
        Settings { character: "som".into(), size: 128, speed: Speed::NORMAL, opacity: 100, pointer: Pointer::Arrow, language: Language::English, menu_key: Key::P, dot: None, fade_when_typing: true, hide_on_full_screen: false, hide_from_screenshots: false }
    }
}

/// Numbers of the entries in the menu. The characters have their place in the list added.
pub const QUIT: usize = 1;
pub const PAUSE: usize = 4;
pub const ROLL: usize = 9;
pub const KEEP: usize = 10;
pub const WINDOW: usize = 11;
/// The last one, because nobody knows how many there will be.
pub const CHARACTER: usize = 1000;

/// The first line of the file, followed by a version.
const MADE_BY: &str = "# PawsomePointer ";

impl Settings {
    pub fn parse(text: &str) -> Result<Settings, String> {
        let newer = text.lines().next().and_then(|l| l.strip_prefix(MADE_BY)).is_some_and(update::is_newer);
        let mut s: Settings = if newer { Self::from_the_future(text) } else { toml::from_str(text) }.map_err(|e| e.to_string())?;
        if s.dot.take() == Some(true) && s.pointer == Pointer::Arrow { s.pointer = Pointer::Dot; }
        if !(48..=400).contains(&s.size) { return Err("size: 48 to 400".into()); }
        if !(20..=100).contains(&s.opacity) { return Err("opacity: 20 to 100".into()); }
        Ok(s)
    }
    /// What a newer version has written, without the lines that this one does not know. Otherwise a word it does not know is a mistake.
    fn from_the_future(text: &str) -> Result<Settings, toml::de::Error> {
        let (key, own) = (|l: &str| l.split_once(" = ").map(|(k, _)| k.to_string()), Settings::default().text());
        let known: Vec<String> = own.lines().filter_map(key).collect();
        toml::from_str(&text.lines().filter(|l| key(l).is_some_and(|k| known.contains(&k))).collect::<Vec<_>>().join("\n"))
    }
    pub fn text(&self) -> String {
        let name = self.character.replace('\\', "\\\\").replace('"', "\\\"");
        let speed = SPEEDS.iter().find(|s| s.1 == self.speed.0).map_or(self.speed.0.to_string(), |s| format!("\"{}\"", s.0));
        let pointer = match self.pointer { Pointer::Arrow => "arrow", Pointer::Dot => "dot", Pointer::Paw => "paw" };
        let language = self.language.say("thai", "english");
        let menu_key = self.menu_key.name().to_lowercase();
        let t = |thai, english| self.language.say(thai, english);
        // Each note stands above its line.
        format!("{MADE_BY}{}\n", update::OWN) + &[
            (t("แก้เองได้ตอนปิด PawsomePointer แล้ว เพราะหน้าต่างตั้งค่าจะเขียนไฟล์นี้ใหม่ทั้งไฟล์\n# id ของตัวละคร เช่น som, mek, muek หรือที่อยู่ของไฟล์",
                "Quit PawsomePointer before you change this file: the settings window writes all of it anew\n# id of the character, such as som, mek, muek, or the place of a file"), format!("character = \"{name}\"")),
            (t("ขนาดเป็นพิกเซลบนจอที่ไม่ขยาย (48 ถึง 400) ปกติ 128",
                "size in pixels on a screen that is not scaled (48 to 400), usually 128"), format!("size = {}", self.size)),
            (t("calm, normal, eager หรือตัวเลข 0 ถึง 100", "calm, normal, eager or a number from 0 to 100"), format!("speed = {speed}")),
            (t("ความทึบเป็น % (20 ถึง 100)", "opacity in % (20 to 100)"), format!("opacity = {}", self.opacity)),
            (t("arrow, dot หรือ paw", "arrow, dot or paw"), format!("pointer = \"{pointer}\"")),
            (t("thai หรือ english", "english or thai"), format!("language = \"{language}\"")),
            (t("ปุ่มลัดเรียกเมนู: ctrl+alt+shift+p (หรือ m, k, j) หรือ off", "shortcut for the menu: ctrl+alt+shift+p (or m, k, j), or off"), format!("menu_key = \"{menu_key}\"")),
            (t("จางลงตอนพิมพ์ / ซ่อนเมื่อมีโปรแกรมเต็มจอ / ซ่อนจากภาพจับหน้าจอ", "fade while typing / hide from full-screen programs / hide from screenshots"),
                format!("fade_when_typing = {}\nhide_on_full_screen = {}\nhide_from_screenshots = {}", self.fade_when_typing, self.hide_on_full_screen, self.hide_from_screenshots)),
        ].map(|(note, line)| format!("# {note}\n{line}\n")).concat()
    }

    /// Whether nothing has ever been kept here.
    pub fn is_new() -> bool { Self::file().is_ok_and(|f| !f.exists()) }
    fn file() -> Result<PathBuf, String> { env::current_exe().map(|e| e.with_file_name("config.toml")).map_err(|e| e.to_string()) }
    pub fn load() -> Result<Settings, String> { Self::file().and_then(|f| Self::read(f.parent().unwrap_or(&f))) }
    /// What the program in that folder has kept.
    pub fn read(home: &Path) -> Result<Settings, String> {
        let file = home.join("config.toml");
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
        assert_eq!(Settings::default().language, Language::English);
    }

    #[test]
    fn the_notes_in_the_file_are_in_its_language() {
        let thai = |language| Settings { language, ..Settings::default() }.text().chars().any(|c| ('\u{e00}'..='\u{e7f}').contains(&c));
        assert!(thai(Language::Thai) && !thai(Language::English));
    }

    #[test]
    fn choices_survive_a_restart() {
        let other = Settings { character: r"D:\cats\new one's.toml".into(), size: 200, speed: Speed(0), opacity: 60, pointer: Pointer::Paw, language: Language::Thai, menu_key: Key::K, dot: None, fade_when_typing: false, hide_on_full_screen: true, hide_from_screenshots: true };
        let off = Settings { menu_key: Key::Off, ..Settings::default() };
        let between = Settings { speed: Speed(73), size: 171, opacity: 43, ..Settings::default() };
        for s in [Settings::default(), off, between, other] { assert_eq!(Settings::parse(&s.text()), Ok(s)); }
    }
    /// Everything in compat/ was written by a version that somebody may be updating from.
    #[test]
    fn what_earlier_versions_wrote_can_be_read() {
        let (mut versions, mut files) = (0, 0);
        for v in fs::read_dir("../compat").unwrap().flatten().map(|e| e.path()).filter(|p| p.is_dir()) {
            versions += 1;
            for f in fs::read_dir(&v).unwrap().chain(fs::read_dir(v.join("characters")).unwrap()).flatten().map(|e| e.path()).filter(|p| p.is_file()) {
                files += 1;
                let text = fs::read_to_string(&f).unwrap();
                if f.parent() == Some(&v) { let s = Settings::parse(&text).unwrap_or_else(|e| panic!("{f:?}: {e}")); assert_ne!(s, Settings::default(), "{f:?}"); assert_eq!(Settings::parse(&s.text()), Ok(s)); }
                else { paw_core::pack::Character::parse(&text).unwrap_or_else(|e| panic!("{f:?}: {e}")); }
            }
        }
        assert!(versions >= 1 && files >= 20);
        let old = Settings::parse(&fs::read_to_string("../compat/0.1.0/config.toml").unwrap()).unwrap();
        assert_eq!(old, Settings { character: "mine-2".into(), size: 160, speed: Speed(100), opacity: 80, pointer: Pointer::Paw, menu_key: Key::K, fade_when_typing: false, hide_on_full_screen: true, hide_from_screenshots: true, ..Settings::default() });
    }
    /// See compat/README.md.
    #[test]
    #[ignore]
    fn keep_what_this_version_writes() {
        let to = PathBuf::from("../compat").join(update::OWN);
        fs::create_dir_all(to.join("characters")).unwrap();
        for (name, language) in [("config.toml", Language::English), ("config-thai.toml", Language::Thai)] { fs::write(to.join(name), Settings { character: "mine-2".into(), size: 171, speed: Speed(73), opacity: 45, pointer: Pointer::Paw, menu_key: Key::K, language, ..Settings::default() }.text()).unwrap(); }
        for (id, text) in paw_core::shelf::BUILT_IN { fs::write(to.join(format!("characters/{id}.toml")), text).unwrap(); }
        for n in 1..=6 { fs::write(to.join(format!("characters/rolled-{n}.toml")), paw_core::random::character(n)).unwrap(); }
    }
    #[test]
    fn a_file_from_a_later_version_is_read_as_far_as_it_is_known() {
        let text = Settings { size: 171, ..Settings::default() }.text().replacen(update::OWN, "99.0.0", 1) + "wings = true\n";
        assert_eq!(Settings::parse(&text), Ok(Settings { size: 171, ..Settings::default() }));
        assert!(Settings::parse(&text.replacen("99.0.0", update::OWN, 1)).unwrap_err().contains("wings"));
        assert!(Settings::parse(&text.replace("size = 171", "size = 9999")).is_err());
    }
    #[test]
    fn a_file_from_an_earlier_version_still_works() {
        assert_eq!(Settings::parse("dot = true"), Ok(Settings { pointer: Pointer::Dot, ..Settings::default() }));
        assert_eq!(Settings::parse("dot = false"), Ok(Settings::default()));
        assert_eq!(Settings::parse("dot = true\npointer = \"paw\"").unwrap().pointer, Pointer::Paw);
    }
    #[test]
    fn the_speeds_of_earlier_versions_are_as_they_were() {
        for (name, eager) in [("calm", 0.55), ("normal", 1.0), ("eager", 1.8)] { assert!((Settings::parse(&format!("speed = \"{name}\"")).unwrap().speed.eager() - eager).abs() < 1e-6, "{name}"); }
        let all: Vec<f32> = (0..=100).map(|n| Speed(n).eager()).collect();
        assert!(all.windows(2).all(|w| w[0] < w[1]), "further to the right is always faster");
    }
    #[test]
    fn nothing_surprising_happens_unless_chosen() {
        let s = Settings::parse("").unwrap();
        assert!(s.pointer == Pointer::Arrow && !s.hide_on_full_screen && !s.hide_from_screenshots && s.opacity == 100);
    }
    #[test]
    fn a_mistake_is_named() {
        for (bad, name) in [("dott = true", "dott"), ("dot = 5", "dot"), ("size = 5000", "size"), ("opacity = 0", "opacity"), ("speed = \"warp\"", "warp"), ("speed = 101", "101"), ("speed = -1", "-1"), ("pointer = \"fish\"", "fish"), ("language = \"meow\"", "meow"), ("menu_key = \"win+l\"", "win+l")] {
            let e = Settings::parse(bad).expect_err(bad);
            assert!(e.contains(name), "{e}");
        }
    }
}
