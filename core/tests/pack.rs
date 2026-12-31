use paw_core::pack::{Character, Color, EarShape, Pattern, TailShape};

const SOM: &str = include_str!("../../characters/som.toml");

#[test]
fn reads_a_full_character_file() {
    let c = Character::parse(SOM).unwrap();
    assert_eq!(c.id, "som");
    assert_eq!(c.name, "ส้ม");
    assert_eq!(c.coat.base, Color { r: 0xF2, g: 0xA0, b: 0x4E });
    assert_eq!(c.coat.pattern, Pattern::Tabby);
    assert_eq!(c.ears.shape, EarShape::Pointed);
    assert_eq!(c.tail.shape, TailShape::Thin);
}

#[test]
fn missing_sections_fall_back_to_defaults() {
    let c = Character::parse("format = 1\nid = \"tiny\"\nname = \"Tiny\"\n").unwrap();
    assert_eq!(c.head.size, 1.0);
    assert_eq!(c.coat.pattern, Pattern::Solid);
    assert_eq!(c.extras.collar, None);
}

#[test]
fn misspelled_field_is_named_in_the_error() {
    let e = Character::parse("format = 1\nid = \"a\"\nname = \"A\"\n[ears]\nsizee = 1.0\n").unwrap_err();
    assert!(e.to_string().contains("sizee"), "{e}");
}

#[test]
fn every_out_of_range_value_is_reported_at_once() {
    let e = Character::parse("format = 1\nid = \"a\"\nname = \"A\"\n[head]\nsize = 9.0\n[tail]\nlength = -1.0\n").unwrap_err();
    let s = e.to_string();
    assert!(s.contains("head.size") && s.contains("tail.length"), "{s}");
}

#[test]
fn not_a_number_is_rejected() {
    let e = Character::parse("format = 1\nid = \"a\"\nname = \"A\"\n[head]\nsize = nan\n").unwrap_err();
    assert!(e.to_string().contains("head.size"), "{e}");
}

#[test]
fn bad_colour_is_rejected() {
    for bad in ["red", "#12345", "#GGGGGG", "#ก123"] {
        let t = format!("format = 1\nid = \"a\"\nname = \"A\"\n[coat]\nbase = \"{bad}\"\n");
        let e = Character::parse(&t).unwrap_err().to_string();
        assert!(e.contains(bad), "{e}");
    }
}

#[test]
fn id_must_be_safe_as_a_file_name() {
    for bad in ["", "../x", "Big Cat", "a/b"] {
        let e = Character::parse(&format!("format = 1\nid = \"{bad}\"\nname = \"A\"\n")).unwrap_err();
        assert!(e.to_string().contains("id"), "{e}");
    }
}

#[test]
fn unknown_format_version_is_rejected() {
    let e = Character::parse("format = 2\nid = \"a\"\nname = \"A\"\n").unwrap_err();
    assert!(e.to_string().contains("format"), "{e}");
}

#[test]
fn warns_when_eyes_vanish_into_the_coat() {
    let t = "format = 1\nid = \"a\"\nname = \"A\"\n[coat]\nbase = \"#202020\"\n[eyes]\ncolor = \"#242424\"\n";
    let w = Character::parse(t).unwrap().warnings();
    assert!(w.iter().any(|w| w.contains("eyes.color")), "{w:?}");
    assert!(Character::parse(SOM).unwrap().warnings().is_empty());
}

#[test]
fn fluff_goes_from_none_to_full() {
    let coat = |v: &str| Character::parse(&format!("format = 1\nid = \"a\"\nname = \"A\"\n[coat]\nfluff = {v}\n"));
    assert_eq!(coat("0.8").unwrap().coat.fluff, 0.8);
    assert!(coat("1.5").unwrap_err().to_string().contains("coat.fluff"));
}

/// The warnings of a cat with these lines in its coat.
fn coat(lines: &str) -> Vec<String> { Character::parse(&format!("format = 1\nid = \"a\"\nname = \"A\"\n[coat]\n{lines}\n")).unwrap().warnings() }

#[test]
fn warns_when_the_nose_vanishes_into_the_muzzle() {
    assert!(coat("belly = \"#F2B8B5\"\nnose = \"#F2B4B0\"").iter().any(|w| w.contains("coat.nose")));
    assert!(coat("belly = \"#FFFFFF\"\nnose = \"#D9695F\"").is_empty());
    // An animal that is black all over is meant to show nothing but its eyes.
    assert!(!coat("base = \"#1C1A20\"\nbelly = \"#1C1A20\"\nnose = \"#1C1A20\"").iter().any(|w| w.contains("coat.nose")));
}

#[test]
fn warns_when_the_collar_vanishes_into_the_fur() {
    let c = |v: &str| Character::parse(&format!("format = 1\nid = \"a\"\nname = \"A\"\n[coat]\nbase = \"#8899AA\"\nbelly = \"#8899AA\"\n[extras]\ncollar = \"{v}\"\n")).unwrap().warnings();
    assert!(c("#8698A8").iter().any(|w| w.contains("extras.collar")) && !c("#C0392B").iter().any(|w| w.contains("extras.collar")));
}

#[test]
fn a_tuxedo_is_drawn_with_the_belly_colour() {
    let t = "pattern = \"tuxedo\"\npattern_color = \"#2B2930\"\nbase = \"#2B2930\"\n";
    assert!(coat(&format!("{t}belly = \"#FFFFFF\"")).is_empty());
    assert!(coat(&format!("{t}belly = \"#302E35\"")).iter().any(|w| w.contains("coat.belly")));
}

#[test]
fn an_english_name_is_optional_and_checked() {
    let c = |extra: &str| Character::parse(&format!("format = 1\nid = \"a\"\nname = \"ก\"\n{extra}\n"));
    assert_eq!(c("").unwrap().name_en, None);
    assert_eq!(c("name_en = \"Kai\"").unwrap().name_en.as_deref(), Some("Kai"));
    assert!(c("name_en = \" \"").unwrap_err().to_string().contains("name_en"));
}
