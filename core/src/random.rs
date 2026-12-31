//! Rolls a character from a seed: the same number always gives the same animal.

use crate::pack::Character;

/// SplitMix64: small, and spreads neighbouring seeds well.
struct Dice(u64);
impl Dice {
    fn roll(&mut self) -> u64 {
        self.0 = self.0.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.0;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }
    fn pick<T: Copy>(&mut self, from: &[T]) -> T { from[(self.roll() % from.len() as u64) as usize] }
    fn chance(&mut self, percent: u64) -> bool { self.roll() % 100 < percent }
    /// In steps of a hundredth, as a person would write it.
    fn between(&mut self, lo: u64, hi: u64) -> f32 { (lo + self.roll() % (hi - lo + 1)) as f32 / 100.0 }
}

/// Colours that go together: base, belly, pattern, inside of the ear, nose.
type Palette = [&'static str; 5];
const WARM: [Palette; 6] = [
    ["#F2A04E", "#FFF1DC", "#D9772B", "#F7B9A8", "#D9695F"], ["#E8C08A", "#FFF6E6", "#C18F52", "#F3BFB0", "#C76A5E"],
    ["#B98A62", "#F3E3CF", "#7E5638", "#E8AE9F", "#8E4A44"], ["#A9A6A3", "#F4F1EC", "#6F6C6B", "#E9B4AE", "#B9615C"],
    ["#8FA0AE", "#EDF1F3", "#5D6E7D", "#E3B3B5", "#A85F66"], ["#C9B2C2", "#FBF3F8", "#97798F", "#EFB9C2", "#B9607A"],
];
/// Dark all over, with white where the pattern is.
const DARK: [Palette; 3] = [["#2B2930", "#FAF7F2", "#2B2930", "#C98F92", "#D98C88"], ["#4A3A34", "#FBF3E8", "#4A3A34", "#D19C90", "#D98C88"], ["#4C5866", "#F6F8FA", "#4C5866", "#CF9DA2", "#CE7F86"]];
/// Pale, with a dark face, ears and tail.
const PALE: [Palette; 4] = [["#F3E7D6", "#FFF9F0", "#5B443B", "#8E6A62", "#B98079"], ["#EFEAE6", "#FFFFFF", "#75706F", "#C79E9C", "#D98C88"], ["#F6E6D2", "#FFFAF2", "#B5764A", "#E6A58F", "#8C3F3A"], ["#ECE6EE", "#FFFFFF", "#6D6480", "#BFA0B5", "#D48BA0"]];
/// White, with patches of a colour.
const PATCHY: [Palette; 4] = [["#FBF6EE", "#FFFFFF", "#E0893A", "#F7B9A8", "#D9695F"], ["#F7F4F0", "#FFFFFF", "#3A3538", "#EDB3AF", "#C9665F"], ["#FAF3E6", "#FFFFFF", "#A9764C", "#F0B5A6", "#B95B52"], ["#F4F5F7", "#FFFFFF", "#7C8B9A", "#E8B4B6", "#B9626A"]];
const EYES: [&str; 8] = ["#5E8C4A", "#3B70BE", "#F4C430", "#C9772B", "#2F8F8A", "#7A4A2A", "#8E5BB0", "#3E2C28"];
const COLLARS: [&str; 6] = ["#3E7CB1", "#C0392B", "#2E8B57", "#E3B23C", "#7D4FA0", "#E27396"];
const NAMES: [(&str, &str); 20] = [
    ("ขนุน", "Jackfruit"), ("ถั่วแดง", "Red Bean"), ("มะลิ", "Jasmine"), ("ปุยฝ้าย", "Cotton"), ("โมจิ", "Mochi"), ("กาแฟ", "Coffee"), ("ทองหยิบ", "Thong Yip"), ("ลูกชิ้น", "Meatball"),
    ("เฉาก๊วย", "Grass Jelly"), ("บัวลอย", "Bua Loi"), ("ข้าวปั้น", "Onigiri"), ("วุ้นเส้น", "Noodle"), ("มะตูม", "Bael"), ("ชาเย็น", "Thai Tea"), ("น้ำผึ้ง", "Honey"), ("เผือก", "Taro"), ("งาดำ", "Sesame"), ("ลอดช่อง", "Lod Chong"), ("ขิง", "Ginger"), ("ฟักทอง", "Pumpkin"),
];

/// A character file for this seed.
pub fn character(seed: u64) -> String {
    let mut d = Dice(seed);
    loop {
        // Now and then the eyes or the collar vanish into the fur. Then it is rolled again.
        let text = attempt(seed, &mut d);
        if Character::parse(&text).is_ok_and(|c| c.warnings().is_empty()) { return text; }
    }
}

fn attempt(seed: u64, d: &mut Dice) -> String {
    let pattern = d.pick(&["solid", "tabby", "patches", "points", "tuxedo", "ragdoll"]);
    let [base, belly, color, inner, nose] = match pattern { "points" | "ragdoll" => d.pick(&PALE), "tuxedo" => d.pick(&DARK), "patches" => d.pick(&PATCHY), _ => d.pick(&WARM) };
    let fluff = if pattern == "ragdoll" { d.between(60, 90) } else if d.chance(25) { d.between(20, 70) } else { 0.0 };
    let (ears, tail) = (d.pick(&["pointed", "pointed", "round", "floppy", "long"]), d.pick(&["thin", "fluffy", "curl", "stub"]));
    let collar = if d.chance(40) { format!("\n[extras]\ncollar = \"{}\"\n", d.pick(&COLLARS)) } else { String::new() };
    let (name, name_en) = d.pick(&NAMES);
    format!("# rolled with paw-studio random --seed {seed}\nformat = 1\nid = \"random-{seed}\"\nname = \"{name}\"\nname_en = \"{name_en}\"\n\n\
        [body]\nlength = {}\ngirth = {}\nlegs = {}\n\n[head]\nsize = {}\ncheeks = {}\nmuzzle = {}\n\n\
        [ears]\nshape = \"{ears}\"\nsize = {}\nspread = {}\n\n[tail]\nshape = \"{tail}\"\nlength = {}\n\n\
        [coat]\nbase = \"{base}\"\nbelly = \"{belly}\"\npattern = \"{pattern}\"\npattern_color = \"{color}\"\nfluff = {fluff}\ninner_ear = \"{inner}\"\nnose = \"{nose}\"\n\n\
        [eyes]\ncolor = \"{}\"\nsize = {}\n{collar}\n[motion]\nbounce = {}\n",
        d.between(90, 115), d.between(90, 116), d.between(82, 120), d.between(94, 110), d.between(88, 120), d.between(88, 120),
        d.between(80, 125), d.between(90, 110), d.between(80, 120), d.pick(&EYES), d.between(94, 110), d.between(70, 140))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::pack::{Character, EarShape, Pattern, TailShape};
    use std::collections::HashSet;

    #[test]
    fn every_seed_gives_a_sound_character() {
        for seed in (0..2000).chain([u64::MAX]) {
            let c = Character::parse(&character(seed)).unwrap_or_else(|e| panic!("{seed}: {e}"));
            assert!(c.warnings().is_empty(), "{seed}: {:?}", c.warnings());
        }
    }
    #[test]
    fn the_same_seed_gives_the_same_and_others_differ() {
        assert_eq!(character(7), character(7));
        let all: HashSet<String> = (0..200).map(|s| character(s).lines().filter(|l| !l.starts_with("id") && !l.starts_with("name") && !l.starts_with('#')).collect()).collect();
        assert!(all.len() > 195, "{}", all.len());
    }
    #[test]
    fn everything_there_is_turns_up() {
        let all: Vec<Character> = (0..300).map(|s| Character::parse(&character(s)).unwrap()).collect();
        for e in [EarShape::Pointed, EarShape::Round, EarShape::Floppy, EarShape::Long] { assert!(all.iter().any(|c| c.ears.shape == e), "{e:?}"); }
        for t in [TailShape::Thin, TailShape::Fluffy, TailShape::Curl, TailShape::Stub] { assert!(all.iter().any(|c| c.tail.shape == t), "{t:?}"); }
        for p in [Pattern::Solid, Pattern::Tabby, Pattern::Patches, Pattern::Points, Pattern::Tuxedo, Pattern::Ragdoll] { assert!(all.iter().any(|c| c.coat.pattern == p), "{p:?}"); }
    }
}
