//! The colours, words and little pictures of the window.
use crate::settings::Language;
use paw_ui::paint::Ink;

pub struct Look {
    pub ink: Ink, pub soft: Ink, pub page: Ink, pub edge: Ink, pub line: Ink, pub board: Ink, pub board2: Ink, pub pick: Ink, pub on: Ink, pub ont: Ink, pub good: Ink, pub mark: Ink,
    pub knob: Ink, pub track: Ink, pub tile: Ink, pub veil: Ink, pub lit: Ink, pub wall: Ink, pub floor: Ink, pub floor2: Ink, pub rug: Ink, pub glass: Ink, pub sun: Ink, pub frame: Ink,
    pub low: Ink, pub quiet: Ink, pub groove: Ink, pub thumb: Ink, pub dark: bool,
}
const fn c(rgb: u32) -> Ink { Ink(0xFF00_0000 | rgb) }
/// `veil` is so clear because the owner found a stronger one too heavy around the animals. Pointed at, a card becomes `lit`.
pub static LIGHT: Look = Look {
    ink: c(0x1F3350), soft: c(0x566A88), page: c(0xFFFFFF), edge: c(0x6F819C), line: c(0xD3DDEA), board: c(0xE5BE8A), board2: c(0xCFA36B), pick: c(0xCDE9D3), on: c(0x27804F), ont: c(0xFFFFFF), good: c(0x1E6B40), mark: c(0xD9552B),
    knob: c(0xFFFFFF), track: c(0x8798B2), tile: c(0xFFFFFF), veil: Ink(0x47FF_FFFF), lit: Ink(0x99FF_FFFF), wall: c(0xCFE5F5), floor: c(0xF4E1C4), floor2: c(0xEAD2AC), rug: c(0xF3C3BC), glass: c(0xFFF7DF), sun: c(0xFFDD8C), frame: c(0xFFFFFF),
    low: c(0xEAF1F9), quiet: c(0xEEF3F9), groove: c(0xD8E2EE), thumb: c(0x8496B0), dark: false,
};
pub static DARK: Look = Look {
    ink: c(0xEDF2FA), soft: c(0xB4C2D8), page: c(0x1C2536), edge: c(0x8C9DBB), line: c(0x3B4964), board: c(0x7F6042), board2: c(0x614930), pick: c(0x3F7A5C), on: c(0x58C088), ont: c(0x10241A), good: c(0x8FE3B3), mark: c(0xFF9A73),
    knob: c(0x1C2536), track: c(0x56678A), tile: c(0x1C2536), veil: Ink(0x400F_182A), lit: Ink(0x800F_182A), wall: c(0x34466B), floor: c(0x5F4D3F), floor2: c(0x524236), rug: c(0x8A5660), glass: c(0x1B2745), sun: c(0xF4EBC8), frame: c(0x7488B0),
    low: c(0x1C2536), quiet: c(0x2A3650), groove: c(0x2A3650), thumb: c(0x7C8DAC), dark: true,
};

pub struct Say {
    /// All, cats, dogs, rabbits, wild, mine.
    pub kinds: [&'static str; 6], pub moves: [&'static str; 8], pub size: &'static str, pub opacity: &'static str, pub speed: &'static str,
    pub roll: &'static str, pub add: &'static str, pub no: &'static str, pub again: &'static str, pub keep: &'static str, pub added: &'static str, pub bin: &'static str,
    pub rests: &'static str, pub call: &'static str, pub hint: &'static str, pub ok: &'static str, pub nobody: &'static str, pub how: &'static str, pub broken: &'static str,
    pub gear: &'static str, pub pause: &'static str, pub pointer: &'static str, pub pointers: [&'static str; 3], pub start: &'static str, pub key: &'static str, pub hide: [&'static str; 3],
    pub guide: &'static str, pub reset: &'static str, pub quit: &'static str, pub back: &'static str, pub other: &'static str,
    /// Ask for an update, looking for one, there is none, there is one (and its version follows), fetching it (and so many %), installing it.
    pub update: [&'static str; 6],
}
static THAI: Say = Say {
    kinds: ["ทั้งหมด", "แมว", "หมา", "กระต่าย", "สัตว์ป่า", "ของฉัน"], moves: ["เดิน", "วิ่ง", "คลิก", "ลาก", "กลิ้ง", "ลูบ", "ตาลาย", "หลับ"], size: "ขนาด", opacity: "ความทึบ", speed: "ความไว",
    roll: "สุ่ม", add: "เพิ่ม", no: "ไม่เอา", again: "สุ่มอีก", keep: "เก็บไว้", added: "เพิ่มแล้ว", bin: "ลบ",
    rests: "พักอยู่", call: "เรียกกลับมา", hint: "ปิดได้เลย เปิดใหม่ที่ไอคอนข้างนาฬิกา", ok: "เข้าใจแล้ว", nobody: "ยังไม่มีตัวของคุณ", how: "วิธีสร้าง", broken: "ไฟล์มีจุดผิด",
    gear: "ตั้งค่า", pause: "พัก", pointer: "ตัวชี้เมาส์", pointers: ["ลูกศรปกติ", "จุด", "อุ้งเท้า"], start: "เปิดพร้อม Windows", key: "ปุ่มลัดเปิดเมนู", hide: ["จางลงตอนพิมพ์", "ซ่อนเมื่อเต็มจอ", "ซ่อนจากภาพจับหน้าจอ"],
    guide: "คู่มือ", reset: "คืนค่าเริ่มต้น", quit: "ปิดโปรแกรม", back: "กลับ", other: "English",
    update: ["ตรวจหาอัปเดต", "กำลังตรวจ", "ล่าสุดแล้ว", "อัปเดตเป็น", "กำลังโหลด", "กำลังติดตั้ง"],
};
static ENGLISH: Say = Say {
    kinds: ["All", "Cats", "Dogs", "Rabbits", "Wild", "Mine"], moves: ["Walk", "Run", "Click", "Drag", "Tumble", "Stroke", "Dizzy", "Sleep"], size: "Size", opacity: "Opacity", speed: "Speed",
    roll: "Roll", add: "Add", no: "No", again: "Again", keep: "Keep it", added: "Added", bin: "Remove",
    rests: "Taking a break", call: "Call it back", hint: "Close this any time. The icon by the clock opens it.", ok: "Got it", nobody: "None of your own yet", how: "How to make one", broken: "mistake in the file",
    gear: "Settings", pause: "Take a break", pointer: "Pointer", pointers: ["Normal arrow", "Dot", "Paw"], start: "Start with Windows", key: "Menu shortcut", hide: ["Fade while typing", "Hide in full screen", "Hide from screenshots"],
    guide: "Guide", reset: "Reset", quit: "Quit", back: "Back", other: "ไทย",
    update: ["Check for update", "Checking", "Up to date", "Update to", "Downloading", "Installing"],
};
pub fn say(l: Language) -> &'static Say { match l { Language::Thai => &THAI, Language::English => &ENGLISH } }

/// Lines around a middle or from an upper left corner, drawn at the size they have here.
pub const ARROW: &str = "M0 0 L0 17.5 L4.1 13.8 L6.9 20.2 L9.8 18.9 L7.1 12.7 L12.6 12.3 Z";
pub const GLOBE: &str = "M1.8 9 A7.2 7.2 0 1 1 16.2 9 A7.2 7.2 0 1 1 1.8 9 Z M5.8 9 A3.2 7.2 0 1 1 12.2 9 A3.2 7.2 0 1 1 5.8 9 Z M1.8 9 H16.2";
pub const PLUS: &str = "M9 3 V15 M3 9 H15";
pub const BIN: &str = "M2.5 4 H13.5 M6 4 V2 H10 V4 M4 4 L4.7 14 H11.3 L12 4";
pub const CHECK: &str = "M3 8.5 L6.5 12 L13 4.5";
pub const DOWN: &str = "M2 4 L6 8 L10 4";
pub const BACK: &str = "M12.5 4 L6.5 10 L12.5 16";
pub const HEART: &str = "M0 3 C-4 -2 -9 2 -6 6 L0 12 L6 6 C9 2 4 -2 0 3 Z";
/// Of radius 1.
pub const STAR: &str = "M0 -1 L.3 -.3 L1 0 L.3 .3 L0 1 L-.3 .3 L-1 0 L-.3 -.3 Z";
