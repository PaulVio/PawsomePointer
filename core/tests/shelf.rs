use paw_core::shelf::{added, adopt, find, folder, install, keep, list, roll, kind, take, Item, Kind, BUILT_IN, RANDOM};
use std::{env, fs, path::{Path, PathBuf}};

/// A folder of its own for each test, gone afterwards.
struct Temp(PathBuf);
impl Temp {
    fn new(name: &str) -> Temp { let p = env::temp_dir().join(format!("paw-shelf-{}-{name}", std::process::id())); let _ = fs::remove_dir_all(&p); fs::create_dir_all(&p).unwrap(); Temp(p) }
}
impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

fn text(id: &str, name: &str) -> String { format!("format = 1\nid = \"{id}\"\nname = \"{name}\"\n") }
fn ids(folder: Option<&Path>) -> Vec<String> { list(folder).iter().filter_map(|i| match i { Item::Good { id, .. } => Some(id.clone()), _ => None }).collect() }

#[test]
fn every_animal_of_the_program_has_a_kind_and_no_other_has() {
    let mut places: Vec<usize> = BUILT_IN.iter().map(|b| kind(b.0).unwrap_or_else(|| panic!("{}: no kind", b.0)).1).collect();
    places.sort();
    assert_eq!(places, (0..BUILT_IN.len()).collect::<Vec<_>>());
    assert!(kind("pui").unwrap().0 == Kind::Rabbit && kind("mine-1").is_none() && kind(RANDOM).is_none());
}
#[test]
fn whatever_stands_on_the_shelf_can_be_taken() {
    let t = Temp::new("take");
    fs::write(t.0.join("a.toml"), text("abe", "Abe")).unwrap();
    fs::write(t.0.join("b.toml"), "format = nonsense").unwrap();
    let all = list(Some(&t.0));
    for i in &all { match i { Item::Good { id, .. } => assert_eq!(take(i).unwrap().id, *id), Item::Bad { .. } => assert!(!take(i).unwrap_err().is_empty()) } }
    assert_eq!(all.len(), BUILT_IN.len() + 2);
}

#[test]
fn without_a_folder_there_are_the_built_in_ones() {
    assert_eq!(ids(None), BUILT_IN.map(|b| b.0));
    assert_eq!(find("mek", None).unwrap().0.id, "mek");
    assert!(find("nobody", None).unwrap_err().contains("nobody"));
}

#[test]
fn files_in_the_folder_come_after_them_in_a_steady_order() {
    let t = Temp::new("order");
    for id in ["zed", "abe"] { fs::write(t.0.join(format!("{id}.toml")), text(id, id)).unwrap(); }
    fs::write(t.0.join("notes.txt"), "not a character").unwrap();
    assert_eq!(ids(Some(&t.0)), BUILT_IN.map(|b| b.0).into_iter().chain(["abe", "zed"]).collect::<Vec<_>>());
    let (c, file) = find("abe", Some(&t.0)).unwrap();
    assert!(c.name == "abe" && file == Some(t.0.join("abe.toml")));
}

#[test]
fn a_file_takes_the_place_of_the_built_in_one() {
    let t = Temp::new("instead");
    fs::write(t.0.join("som.toml"), text("som", "Other")).unwrap();
    assert_eq!(ids(Some(&t.0)), BUILT_IN.map(|b| b.0));
    assert_eq!(find("som", Some(&t.0)).unwrap().0.name, "Other");
}

#[test]
fn a_broken_file_is_shown_with_its_reason_and_hides_nothing() {
    let t = Temp::new("broken");
    fs::write(t.0.join("bad.toml"), "format = 1\nid = \"bad\"\nname = \"B\"\n[head]\nsize = 9\n").unwrap();
    fs::write(t.0.join("som.toml"), "nonsense").unwrap();
    let l = list(Some(&t.0));
    assert_eq!(ids(Some(&t.0)), BUILT_IN.map(|b| b.0));
    assert_eq!(l.iter().filter(|i| matches!(i, Item::Bad { .. })).count(), 2);
    assert!(l.iter().any(|i| matches!(i, Item::Bad { why, .. } if why.contains("head.size"))));
    assert!(find("bad", Some(&t.0)).unwrap_err().contains("head.size"));
}

#[test]
fn installing_never_overwrites_by_accident() {
    let t = Temp::new("install");
    let dir = t.0.join("characters"); // it does not exist yet
    let file = install(&text("toe", "One"), &dir, false).unwrap();
    assert_eq!(file, dir.join("toe.toml"));
    assert!(install(&text("toe", "One"), &dir, false).is_ok(), "the same again is fine");
    assert!(install(&text("toe", "Two"), &dir, false).unwrap_err().contains("toe"));
    assert_eq!(find("toe", Some(&dir)).unwrap().0.name, "One");
    install(&text("toe", "Two"), &dir, true).unwrap();
    assert_eq!(find("toe", Some(&dir)).unwrap().0.name, "Two");
    assert!(install(&text("som", "Fake"), &dir, false).unwrap_err().contains("som"), "a built-in one counts too");
    assert!(install("format = 1\nid = \"x\"\n", &dir, true).unwrap_err().contains("name"));
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "leaves something behind");
}

#[test]
fn the_folder_is_the_one_next_to_the_program_and_no_other() {
    let t = Temp::new("where");
    // Someone else's folder of the same name, further up.
    fs::create_dir_all(t.0.join("characters")).unwrap();
    let app = t.0.join("Apps").join("PawsomePointer");
    fs::create_dir_all(&app).unwrap();
    assert_eq!(folder(&app.join("pawsomepointer.exe")), app.join("characters"));
}

#[test]
fn a_program_that_was_just_built_uses_the_folder_of_the_project() {
    let t = Temp::new("project");
    let out = t.0.join("target").join("work").join("release");
    fs::create_dir_all(&out).unwrap();
    let exe = out.join("pawsomepointer.exe");
    assert_eq!(folder(&exe), out.join("characters"), "a folder called target proves nothing");
    fs::write(t.0.join("Cargo.toml"), "").unwrap();
    assert_eq!(folder(&exe), out.join("characters"), "nor does somebody else's project");
    fs::create_dir_all(t.0.join("characters")).unwrap();
    assert_eq!(folder(&exe), t.0.join("characters"));
    fs::create_dir_all(out.join("characters")).unwrap();
    assert_eq!(folder(&exe), out.join("characters"), "one of its own comes first");
}

#[test]
fn only_what_was_added_can_be_removed() {
    let t = Temp::new("remove");
    fs::write(t.0.join("som.toml"), text("som", "Other")).unwrap();
    fs::write(t.0.join("toe.toml"), text("toe", "Toe")).unwrap();
    roll(&t.0, 1).unwrap();
    let kept = keep(&t.0).unwrap();
    assert_eq!(added(&kept, &t.0), Some(t.0.join(format!("{kept}.toml"))));
    assert_eq!(added("toe", &t.0), Some(t.0.join("toe.toml")));
    assert_eq!(added(RANDOM, &t.0), Some(t.0.join("random.toml")));
    for id in ["som", "mek", "nobody", "..\\secret"] { assert_eq!(added(id, &t.0), None, "{id}"); }
}

#[test]
fn the_next_one_kept_comes_last_even_after_one_was_removed() {
    let t = Temp::new("gap");
    let two = || { roll(&t.0, 5).unwrap(); keep(&t.0).unwrap() };
    assert_eq!([two(), two(), two()], ["mine-1", "mine-2", "mine-3"]);
    fs::remove_file(t.0.join("mine-1.toml")).unwrap();
    assert_eq!(two(), "mine-4");
}

#[test]
fn rolling_puts_another_animal_in_the_same_place() {
    let t = Temp::new("roll");
    let dir = t.0.join("characters");
    let mut last = None;
    for seed in 0..60 {
        roll(&dir, seed).unwrap();
        let (c, file) = find(RANDOM, Some(&dir)).unwrap();
        assert!(c.id == RANDOM && file == Some(dir.join("random.toml")));
        let looks = (c.coat.pattern, c.coat.base);
        assert_ne!(last, Some(looks), "seed {seed} looks like the one before");
        last = Some(looks);
    }
    assert_eq!(fs::read_dir(&dir).unwrap().count(), 1, "one file, however often it is rolled");
}

#[test]
fn a_file_with_a_mistake_is_not_lost_when_the_next_is_rolled() {
    let t = Temp::new("aside");
    roll(&t.0, 1).unwrap();
    fs::write(t.0.join("random.toml"), "half of my work").unwrap();
    for seed in [2, 3] { roll(&t.0, seed).unwrap(); }
    assert_eq!(fs::read_to_string(t.0.join("random-1.toml")).unwrap(), "half of my work");
    assert_eq!(fs::read_dir(&t.0).unwrap().count(), 2);
}
#[test]
fn one_that_is_kept_stays_when_the_next_is_rolled() {
    let t = Temp::new("keep");
    assert!(keep(&t.0).is_err(), "nothing has been rolled yet");
    let mut kept = vec![];
    for seed in 0..40 {
        roll(&t.0, seed).unwrap();
        let rolled = find(RANDOM, Some(&t.0)).unwrap().0;
        let id = keep(&t.0).unwrap();
        let c = find(&id, Some(&t.0)).unwrap().0;
        assert!(id != RANDOM && c.coat == rolled.coat && c.ears == rolled.ears && c.tail == rolled.tail);
        kept.push((id, c));
    }
    for (id, c) in &kept { assert_eq!(&find(id, Some(&t.0)).unwrap().0, c, "{id} has changed"); }
    // More animals than there are names, and still no two alike in the menu, in either language.
    let mut names: Vec<_> = kept.iter().flat_map(|(_, c)| [c.name.clone(), c.name_en.clone().unwrap()]).collect();
    names.sort();
    names.dedup();
    assert_eq!(names.len(), 80);
}

#[test]
fn everyone_that_comes_with_the_program_has_an_english_name() {
    for i in list(None) { let Item::Good { name, name_en, .. } = i else { panic!() }; assert!(name_en.is_ascii() && !name.is_ascii(), "{name} {name_en}"); }
}

#[test]
fn numbered_ones_come_in_the_order_of_their_numbers() {
    let t = Temp::new("numbers");
    for id in ["mine-10", "mine-2", "mine-100", "abe", "mine-1", "zed"] { fs::write(t.0.join(format!("{id}.toml")), text(id, id)).unwrap(); }
    assert_eq!(ids(Some(&t.0))[BUILT_IN.len()..], ["abe", "mine-1", "mine-2", "mine-10", "mine-100", "zed"]);
}

#[test]
fn twelve_sound_characters_come_with_the_program() {
    let all: Vec<_> = BUILT_IN.iter().map(|(id, text)| { let c = paw_core::pack::Character::parse(text).unwrap(); assert_eq!(c.id, *id); assert!(c.warnings().is_empty(), "{id}: {:?}", c.warnings()); c }).collect();
    assert_eq!(all.len(), 12);
    for (i, a) in all.iter().enumerate() { for b in &all[..i] { assert!(a.name != b.name && a.name_en != b.name_en && a.coat != b.coat, "{} and {}", a.id, b.id); } }
}

#[test]
fn a_file_of_that_name_with_somebody_else_in_it_stays() {
    let t = Temp::new("other-id");
    fs::write(t.0.join("fluffy.toml"), text("cat-one", "One")).unwrap();
    assert!(install(&text("fluffy", "Fluffy"), &t.0, false).is_err());
    assert_eq!(find("cat-one", Some(&t.0)).unwrap().0.name, "One");
}

#[test]
fn keeping_works_after_a_kept_file_got_another_name() {
    let t = Temp::new("renamed");
    let two = || { roll(&t.0, 5).unwrap(); keep(&t.0) };
    assert_eq!(two().unwrap(), "mine-1");
    fs::rename(t.0.join("mine-1.toml"), t.0.join("mochi.toml")).unwrap();
    assert_eq!(two().unwrap(), "mine-2");
    fs::write(t.0.join(format!("mine-{}.toml", u32::MAX)), "").unwrap();
    assert!(two().is_err(), "no number is left, and nothing is overwritten");
}

#[test]
fn a_file_that_may_not_be_written_leaves_nothing_half_done() {
    let t = Temp::new("read-only");
    roll(&t.0, 1).unwrap();
    let file = t.0.join("random.toml");
    let before = fs::read_to_string(&file).unwrap();
    let mut may = fs::metadata(&file).unwrap().permissions();
    may.set_readonly(true);
    fs::set_permissions(&file, may.clone()).unwrap();
    assert!(roll(&t.0, 2).is_err());
    assert!(fs::read_to_string(&file).unwrap() == before && fs::read_dir(&t.0).unwrap().count() == 1);
    #[allow(clippy::permissions_set_readonly_false)]
    may.set_readonly(false);
    fs::set_permissions(&file, may).unwrap();
}

#[test]
fn a_file_that_somebody_is_just_reading_is_waited_for() {
    use std::os::windows::fs::OpenOptionsExt;
    let t = Temp::new("busy");
    let file = t.0.join("a.toml");
    fs::write(&file, "old").unwrap();
    // Others may read and write, but not replace it.
    let reader = fs::OpenOptions::new().read(true).share_mode(3).open(&file).unwrap();
    let done = std::thread::spawn(move || { std::thread::sleep(std::time::Duration::from_millis(120)); drop(reader); });
    paw_core::shelf::write(&file, "new").unwrap();
    done.join().unwrap();
    assert_eq!(fs::read_to_string(&file).unwrap(), "new");
}

#[test]
fn a_folder_that_lets_nobody_write_says_so() {
    let t = Temp::new("shut");
    // Nothing can be written here because a folder has the name, and that is "access denied" too.
    fs::create_dir(t.0.join("a.new")).unwrap();
    let e = paw_core::shelf::write(&t.0.join("a.toml"), "new").unwrap_err();
    assert_eq!(e.kind(), std::io::ErrorKind::PermissionDenied);
    assert!(!t.0.join("a.toml").exists());
}

#[test]
fn what_was_rolled_in_another_folder_never_takes_the_place_of_one_that_is_here() {
    let (here, there) = (Temp::new("adopt-here"), Temp::new("adopt-there"));
    for (t, seed) in [(&here, 5), (&there, 6)] { roll(&t.0, seed).unwrap(); assert_eq!(keep(&t.0).unwrap(), "mine-1"); }
    let text = |t: &Temp, id: &str| fs::read_to_string(t.0.join(format!("{id}.toml"))).unwrap();
    let (mine, theirs) = (text(&here, "mine-1"), text(&there, "mine-1"));
    assert_eq!(adopt(&theirs, &here.0, false).unwrap().as_deref(), Some("mine-2"));
    assert_eq!(text(&here, "mine-1"), mine);
    let looks = |t: &str| t.lines().filter(|l| !l.starts_with("id ") && !l.starts_with("name")).collect::<Vec<_>>().join("\n");
    assert_eq!(looks(&text(&here, "mine-2")), looks(&theirs));
    // The same once more is the same, and the last roll from there gets a number as well.
    assert_eq!(adopt(&mine, &here.0, false).unwrap().as_deref(), Some("mine-1"));
    assert_eq!(adopt(&text(&there, "random"), &here.0, false).unwrap().as_deref(), Some("mine-3"));
    // Into a folder that is not there yet.
    assert_eq!(adopt(&theirs, &here.0.join("new"), false).unwrap().as_deref(), Some("mine-1"));
    // An id somebody chose is asked about.
    let named = |base: &str| format!("format = 1\nid = \"probe\"\nname = \"Probe\"\n[coat]\nbase = \"{base}\"\nbelly = \"{base}\"\n");
    assert_eq!(adopt(&named("#D03030"), &here.0, false).unwrap().as_deref(), Some("probe"));
    assert_eq!(adopt(&named("#30B040"), &here.0, false).unwrap(), None);
    assert!(text(&here, "probe").contains("D03030"));
    assert_eq!(adopt(&named("#30B040"), &here.0, true).unwrap().as_deref(), Some("probe"));
}

/// Three ways in which an animal that somebody had was written over without a word.
#[test]
fn a_file_taken_in_never_writes_over_another_animal_unasked() {
    let t = Temp::new("adopt-over");
    let at = |f: &str| t.0.join(f);
    let read = |f: &str| fs::read_to_string(at(f)).unwrap();
    // Somebody else lives in the file with that name.
    fs::write(at("fluffy.toml"), text("cat-one", "One")).unwrap();
    for replace in [false, true] { assert!(adopt(&text("fluffy", "Fluffy"), &t.0, replace).is_err()); }
    assert_eq!(read("fluffy.toml"), text("cat-one", "One"));
    // So does one with a mistake in it, which can be mended: it is asked about.
    fs::write(at("probe.toml"), "my work, nearly done").unwrap();
    assert_eq!(adopt(&text("probe", "Probe"), &t.0, false).unwrap(), None);
    assert_eq!(read("probe.toml"), "my work, nearly done");
    assert_eq!(adopt(&text("probe", "Probe"), &t.0, true).unwrap().as_deref(), Some("probe"));
    assert_eq!(find("probe", Some(&t.0)).unwrap().0.name, "Probe");
    // Replaced is the one that is meant, whatever its file is called, and no second one of that id comes up.
    fs::write(at("a.toml"), text("zoe", "Old")).unwrap();
    assert_eq!(adopt(&text("zoe", "New"), &t.0, true).unwrap().as_deref(), Some("zoe"));
    assert!(find("zoe", Some(&t.0)).unwrap().0.name == "New" && !at("zoe.toml").exists());
}

#[test]
fn the_file_named_after_its_animal_comes_before_a_copy_of_it() {
    let t = Temp::new("copy");
    roll(&t.0, 1).unwrap();
    fs::copy(t.0.join("random.toml"), t.0.join("my-cat.toml")).unwrap();
    let mine = fs::read_to_string(t.0.join("my-cat.toml")).unwrap();
    fs::remove_file(t.0.join("random.toml")).unwrap();
    roll(&t.0, 2).unwrap();
    assert_eq!(fs::read_to_string(t.0.join("my-cat.toml")).unwrap(), mine, "rolled over somebody's copy");
    assert_eq!(find(RANDOM, Some(&t.0)).unwrap().1, Some(t.0.join("random.toml")));
    assert_eq!(added(RANDOM, &t.0), Some(t.0.join("random.toml")));
}
