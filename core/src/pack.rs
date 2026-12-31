//! Character files: only data, no code.
use serde::{de, Deserialize, Deserializer};
use std::fmt;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Color { pub r: u8, pub g: u8, pub b: u8 }

impl Color {
    pub const fn hex(v: u32) -> Color { Color { r: (v >> 16) as u8, g: (v >> 8) as u8, b: v as u8 } }
    pub fn mix(self, o: Color, t: f32) -> Color {
        let f = |a: u8, b: u8| (a as f32 + (b as f32 - a as f32) * t).round() as u8;
        Color { r: f(self.r, o.r), g: f(self.g, o.g), b: f(self.b, o.b) }
    }
    /// Perceived brightness, 0 to 1.
    pub fn luma(self) -> f32 { (0.299 * self.r as f32 + 0.587 * self.g as f32 + 0.114 * self.b as f32) / 255.0 }
    /// How different two colours look, 0 to 1.
    pub fn distance(self, o: Color) -> f32 {
        let d = |a: u8, b: u8| (a as f32 - b as f32) / 255.0;
        let (r, g, b) = (d(self.r, o.r), d(self.g, o.g), d(self.b, o.b));
        (0.3 * r * r + 0.59 * g * g + 0.11 * b * b).sqrt()
    }
    fn parse(s: &str) -> Option<Color> {
        let h = s.strip_prefix('#')?;
        if h.len() != 6 || !h.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
        u32::from_str_radix(h, 16).ok().map(Color::hex)
    }
}
impl<'de> Deserialize<'de> for Color {
    fn deserialize<D: Deserializer<'de>>(d: D) -> Result<Color, D::Error> {
        let s = String::deserialize(d)?;
        Color::parse(&s).ok_or_else(|| de::Error::custom(format!("\"{s}\" is not a colour like \"#F2A04E\"")))
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EarShape { Pointed, Round, Floppy, Long, Curved }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum TailShape { Thin, Fluffy, Curl, Stub, Plume, Rudder, Brush, Bushy }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum EyeShape { Big, Bead }
#[derive(Clone, Copy, Debug, PartialEq, Eq, Deserialize)]
#[serde(rename_all = "lowercase")]
pub enum Pattern { Solid, Tabby, Patches, Points, Tuxedo, Ragdoll, Fox, Panda, RedPanda, Otter }

macro_rules! section {
    ($(#[$m:meta])* $name:ident { $($field:ident: $ty:ty = $def:expr),* $(,)? }) => {
        $(#[$m])* #[derive(Clone, Debug, PartialEq, Deserialize)]
        #[serde(default, deny_unknown_fields)]
        pub struct $name { $(pub $field: $ty),* }
        impl Default for $name { fn default() -> Self { $name { $($field: $def),* } } }
    };
}
section!(Body { length: f32 = 1.0, girth: f32 = 1.0, legs: f32 = 1.0, neck: f32 = 0.0 });
section!(Head { size: f32 = 1.0, cheeks: f32 = 1.0, muzzle: f32 = 1.0, snout: f32 = 0.0, tuck: f32 = 0.0, mouth: bool = true });
section!(Ears { shape: EarShape = EarShape::Pointed, size: f32 = 1.0, spread: f32 = 1.0, low: f32 = 0.0, color: Option<Color> = None });
section!(Tail { shape: TailShape = TailShape::Thin, length: f32 = 1.0 });
section!(Coat {
    base: Color = Color::hex(0xD9D4CC), belly: Color = Color::hex(0xFFFFFF),
    pattern: Pattern = Pattern::Solid, pattern_color: Color = Color::hex(0x8C857B),
    fluff: f32 = 0.0, bib: f32 = 1.0, locks: f32 = 1.0,
    inner_ear: Color = Color::hex(0xF2B8B5), nose: Color = Color::hex(0xD9695F),
});
section!(Eyes { shape: EyeShape = EyeShape::Big, color: Color = Color::hex(0x4E7A3E), size: f32 = 1.0 });
section!(Extras { collar: Option<Color> = None });
section!(Motion { bounce: f32 = 1.0 });

#[derive(Clone, Debug, PartialEq, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Character {
    pub format: u32,
    pub id: String,
    pub name: String,
    /// For the English menu. Without it the menu shows `name`.
    #[serde(default)] pub name_en: Option<String>,
    #[serde(default)] pub body: Body,
    #[serde(default)] pub head: Head,
    #[serde(default)] pub ears: Ears,
    #[serde(default)] pub tail: Tail,
    #[serde(default)] pub coat: Coat,
    #[serde(default)] pub eyes: Eyes,
    #[serde(default)] pub extras: Extras,
    #[serde(default)] pub motion: Motion,
}

pub struct Limits { pub scale: (f32, f32), pub long: (f32, f32), pub ear: (f32, f32), pub bounce: (f32, f32) }
pub const fn limits() -> Limits { Limits { scale: (0.75, 1.3), long: (0.75, 1.6), ear: (0.6, 1.5), bounce: (0.0, 1.6) } }

#[derive(Debug)]
pub struct PackError(pub Vec<String>);
impl fmt::Display for PackError { fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result { f.write_str(&self.0.join("\n")) } }
impl std::error::Error for PackError {}

impl Character {
    pub fn parse(text: &str) -> Result<Character, PackError> {
        let c: Character = toml::from_str(text).map_err(|e| PackError(vec![e.to_string()]))?;
        let mut bad = vec![];
        if c.format != 1 { bad.push(format!("format: {} is not supported, use 1", c.format)); }
        if c.id.is_empty() || c.id.len() > 40 || !c.id.bytes().all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-') {
            bad.push(format!("id: \"{}\" may only have a-z, 0-9 and -", c.id));
        }
        if c.name.trim().is_empty() || c.name.chars().count() > 40 { bad.push("name: must have 1 to 40 characters".into()); }
        if c.name_en.as_ref().is_some_and(|n| n.trim().is_empty() || n.chars().count() > 40) { bad.push("name_en: must have 1 to 40 characters".into()); }
        let l = limits();
        for (field, value, (lo, hi)) in [
            ("body.length", c.body.length, l.long), ("body.girth", c.body.girth, l.scale), ("body.legs", c.body.legs, l.scale),
            ("head.size", c.head.size, l.scale), ("head.cheeks", c.head.cheeks, (0.2, l.scale.1)), ("head.muzzle", c.head.muzzle, l.scale),
            ("ears.size", c.ears.size, l.ear), ("ears.spread", c.ears.spread, l.scale), ("ears.low", c.ears.low, (0.0, 1.0)), ("tail.length", c.tail.length, l.scale),
            ("eyes.size", c.eyes.size, (0.4, l.scale.1)), ("motion.bounce", c.motion.bounce, l.bounce), ("coat.fluff", c.coat.fluff, (0.0, 1.0)), ("coat.bib", c.coat.bib, (0.0, 1.6)), ("coat.locks", c.coat.locks, (0.0, 1.0)),
            ("body.neck", c.body.neck, (0.0, 1.0)), ("head.snout", c.head.snout, (0.0, 1.0)), ("head.tuck", c.head.tuck, (0.0, 1.0)),
        ] {
            if !(lo..=hi).contains(&value) { bad.push(format!("{field}: {value} must be between {lo} and {hi}")); }
        }
        if bad.is_empty() { Ok(c) } else { Err(PackError(bad)) }
    }
    /// The colour the eyes sit on.
    pub fn face(&self) -> Color { if matches!(self.coat.pattern, Pattern::Points | Pattern::Ragdoll | Pattern::Panda) { self.coat.pattern_color } else { self.coat.base } }
    /// Things that are allowed but will probably look wrong.
    pub fn warnings(&self) -> Vec<String> {
        let mut w = vec![];
        if self.eyes.color.distance(self.face()) < 0.18 { w.push("eyes.color: too close to the coat, the eyes will be hard to see".into()); }
        // A tuxedo wears its belly colour, and nothing uses pattern_color.
        if self.coat.pattern == Pattern::Tuxedo && self.coat.belly.distance(self.coat.base) < 0.08 { w.push("coat.belly: too close to coat.base, the tuxedo will be hard to see".into()); }
        if !matches!(self.coat.pattern, Pattern::Solid | Pattern::Tuxedo | Pattern::Otter) && self.coat.pattern_color.distance(self.coat.base) < 0.08 {
            w.push("coat.pattern_color: too close to coat.base, the pattern will be hard to see".into());
        }
        // Where the nose sits. Black all over is a look of its own.
        let muzzle = if self.coat.pattern == Pattern::Points { self.coat.pattern_color } else { self.coat.belly };
        if self.coat.nose.distance(muzzle) < 0.08 && muzzle.luma() > 0.15 { w.push("coat.nose: too close to the muzzle, the nose will be hard to see".into()); }
        if self.extras.collar.is_some_and(|c| c.distance(self.coat.base) < 0.08) { w.push("extras.collar: too close to coat.base, the collar will be hard to see".into()); }
        w
    }
}
