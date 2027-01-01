//! The shelf of characters: those that come with the program, and the files in the characters folder.
use crate::pack::Character;
use crate::random;
use std::{fs, path::{Path, PathBuf}};

/// The characters inside the program: the id and the file. A file in the folder with the same id takes its place.
pub const BUILT_IN: [(&str, &str); 12] = [
    ("som", include_str!("../../characters/som.toml")),
    ("mek", include_str!("../../characters/mek.toml")),
    ("muek", include_str!("../../characters/muek.toml")),
    ("kuki", include_str!("../../characters/kuki.toml")),
    ("pui", include_str!("../../characters/pui.toml")),
    ("pearl", include_str!("../../characters/pearl.toml")),
    ("khaofang", include_str!("../../characters/khaofang.toml")),
    ("carrot", include_str!("../../characters/carrot.toml")),
    ("koko", include_str!("../../characters/koko.toml")),
    ("salapao", include_str!("../../characters/salapao.toml")),
    ("obchoei", include_str!("../../characters/obchoei.toml")),
    ("plathu", include_str!("../../characters/plathu.toml")),
];

/// The kinds of animals that come with the program, each in the order they stand in.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind { Cat, Dog, Rabbit, Wild }
pub const KINDS: [(Kind, &[&str]); 4] = [(Kind::Cat, &["som", "mek", "muek", "pearl"]), (Kind::Dog, &["kuki", "khaofang"]), (Kind::Rabbit, &["pui"]), (Kind::Wild, &["carrot", "koko", "salapao", "obchoei", "plathu"])];
/// What kind an animal of the program is, and its place among all of them. None for one that somebody added.
pub fn kind(id: &str) -> Option<(Kind, usize)> {
    KINDS.iter().flat_map(|(k, ids)| ids.iter().map(move |i| (*k, *i))).enumerate().find(|(_, (_, i))| *i == id).map(|(n, (k, _))| (k, n))
}

/// One place on the shelf. A file with a mistake in it stays visible, with the reason.
#[derive(Debug)]
pub enum Item { Good { id: String, name: String, name_en: String, file: Option<PathBuf> }, Bad { file: PathBuf, why: String } }

/// Where the characters of this copy of the program are: next to it, wherever it was put. It need not exist yet.
/// Only a program that cargo has just built uses the folder of the project it belongs to.
pub fn folder(exe: &Path) -> PathBuf {
    let own = exe.with_file_name("characters");
    if own.is_dir() { return own; }
    let project = exe.ancestors().skip(1).find(|d| d.ends_with("target")).and_then(Path::parent);
    project.filter(|p| p.join("Cargo.toml").is_file()).map(|p| p.join("characters")).filter(|c| c.is_dir()).unwrap_or(own)
}

pub fn read(file: &Path) -> Result<Character, String> {
    // No character is anywhere near this large, so whatever it is, it is not one.
    if fs::metadata(file).map_err(|e| e.to_string())?.len() > 64 * 1024 { return Err("too large for a character".into()); }
    Character::parse(&fs::read_to_string(file).map_err(|e| e.to_string())?).map_err(|e| e.to_string())
}

fn good(c: Character, file: Option<PathBuf>) -> Item { Item::Good { id: c.id, name_en: c.name_en.unwrap_or_else(|| c.name.clone()), name: c.name, file } }

pub fn list(folder: Option<&Path>) -> Vec<Item> {
    let mut files: Vec<PathBuf> = folder.and_then(|f| fs::read_dir(f).ok()).into_iter().flatten().flatten().map(|e| e.path())
        .filter(|p| p.extension().is_some_and(|e| e == "toml") && p.is_file()).collect();
    // By name, with a number at the end counted as a number: mine-2 before mine-10.
    files.sort_by_cached_key(|f| {
        let name = f.file_stem().unwrap_or_default().to_string_lossy().into_owned();
        let word = name.trim_end_matches(|c: char| c.is_ascii_digit()).len();
        (name[..word].to_string(), name[word..].parse::<u64>().unwrap_or(0), name)
    });
    let mut all: Vec<Item> = BUILT_IN.iter().filter_map(|(id, text)| Some(good(Character::parse(text).ok().filter(|c| c.id == *id)?, None))).collect();
    let mut bad = vec![];
    for file in files {
        match read(&file) {
            Ok(c) => {
                let same = all.iter_mut().find(|i| matches!(i, Item::Good { id, .. } if *id == c.id));
                let named = file.file_stem().is_some_and(|s| *s == *c.id);
                let new = good(c, Some(file));
                match same {
                    Some(old @ Item::Good { file: None, .. }) => *old = new,
                    // Two files with one id: the one that is named after it, or else the first.
                    Some(old) => if named { *old = new; },
                    None => all.push(new),
                }
            }
            Err(why) => bad.push(Item::Bad { file, why }),
        }
    }
    all.extend(bad);
    all
}

/// The character in a place on the shelf.
pub fn take(item: &Item) -> Result<Character, String> {
    match item {
        Item::Good { file: Some(f), .. } => read(f),
        Item::Good { id, .. } => BUILT_IN.iter().find(|b| b.0 == id).and_then(|b| Character::parse(b.1).ok()).ok_or_else(|| id.clone()),
        Item::Bad { why, .. } => Err(why.clone()),
    }
}

/// The character with this id, and its file if it is not the one inside the program.
pub fn find(id: &str, folder: Option<&Path>) -> Result<(Character, Option<PathBuf>), String> {
    let all = list(folder);
    for i in &all { if let Item::Good { id: found, file, .. } = i { if found == id {
        return take(i).map(|c| (c, file.clone()));
    } } }
    for i in all { if let Item::Bad { file, why } = i { if file.file_stem().is_some_and(|s| s == id) { return Err(format!("{}:\n{why}", file.display())); } } }
    Err(format!("{id}: no such character"))
}

/// Puts a character into the folder, which is made if need be. Unless `replace`, a different one with the same id stays.
/// One with another id always does, also if its file has the name that this one would get.
pub fn install(text: &str, folder: &Path, replace: bool) -> Result<PathBuf, String> {
    let c = Character::parse(text).map_err(|e| e.to_string())?;
    let old = find(&c.id, Some(folder)).ok();
    let file = match &old { Some((_, Some(f))) if replace => f.clone(), _ => folder.join(format!("{}.toml", c.id)) };
    let here = file.exists().then(|| read(&file));
    if !replace {
        if let Some((old, _)) = old.filter(|o| o.0 != c) { return Err(format!("{}: there is another character with this id already, called {}", c.id, old.name)); }
        if here.as_ref().is_some_and(|h| h.as_ref() != Ok(&c)) { return Err(format!("{}: in the way", file.display())); }
    }
    put(text, &c.id, file)
}
/// Writes the character with this id into the file, unless another one lives there.
fn put(text: &str, id: &str, file: PathBuf) -> Result<PathBuf, String> {
    if let Some(other) = read(&file).ok().filter(|c| c.id != id) { return Err(format!("{}: this is the file of {}", file.display(), other.name)); }
    file.parent().map_or(Ok(()), fs::create_dir_all).and_then(|_| write(&file, text)).map_err(|e| format!("{}: {e}", file.display()))?;
    Ok(file)
}

/// Writes a file in one step, so that nobody ever reads half of it, whatever happens in between.
pub fn write(file: &Path, text: &str) -> std::io::Result<()> {
    let half = file.with_extension("new");
    if let Err(e) = fs::write(&half, text) { let _ = fs::remove_file(&half); return Err(e); }
    let mut done = fs::rename(&half, file);
    // Somebody may be looking at it just now, a virus scanner for example.
    for _ in 0..5 {
        if !done.as_ref().is_err_and(|e| e.kind() == std::io::ErrorKind::PermissionDenied) { break; }
        std::thread::sleep(std::time::Duration::from_millis(50));
        done = fs::rename(&half, file);
    }
    if done.is_err() { let _ = fs::remove_file(&half); }
    done
}

/// The id of the animal that was rolled last. There is only ever one, so that trying many leaves nothing behind.
pub const RANDOM: &str = "random";
pub fn roll(folder: &Path, seed: u64) -> Result<(), String> {
    let before = read(&folder.join("random.toml")).ok();
    // Whoever rolls again wants to see something else.
    for seed in (0..).map(|i| seed.wrapping_add(i)) {
        let text = random::character(seed).replacen(&format!("\nid = \"random-{seed}\"\n"), "\nid = \"random\"\n", 1);
        let new = Character::parse(&text).map_err(|e| e.to_string())?;
        if before.as_ref().is_some_and(|b| (b.coat.pattern, b.coat.base) == (new.coat.pattern, new.coat.base)) { continue; }
        // Always this file: others with that id are copies somebody made.
        let file = folder.join("random.toml");
        // Somebody works on the last one by hand and is not done yet. It steps aside.
        if file.exists() && read(&file).is_err() {
            let aside = (1..).map(|i| folder.join(format!("random-{i}.toml"))).find(|f| !f.exists()).expect("there is a number left");
            fs::rename(&file, aside).map_err(|e| format!("{}: {e}", file.display()))?;
        }
        return put(&text, RANDOM, file).map(drop);
    }
    unreachable!()
}

/// The file of a character that somebody added, and may therefore remove. Those of the program itself stay.
pub fn added(id: &str, folder: &Path) -> Option<PathBuf> {
    if BUILT_IN.iter().any(|b| b.0 == id) { return None; }
    list(Some(folder)).into_iter().find_map(|i| match i { Item::Good { id: found, file, .. } if found == id => file, _ => None })
}

/// Copies the animal that was rolled last to a file of its own and gives back its id.
pub fn keep(folder: &Path) -> Result<String, String> {
    let file = folder.join("random.toml");
    let (c, text) = (read(&file)?, fs::read_to_string(&file).map_err(|e| e.to_string())?);
    number(&c, &text, folder)
}

/// Takes in a file from elsewhere and gives back the id. One that was rolled has a number that only counts in the folder it is from:
/// where that is taken by another animal it gets a new one. None: some other id is taken, if only by a file with a mistake in it, and
/// `replace` was not said.
pub fn adopt(text: &str, folder: &Path, replace: bool) -> Result<Option<String>, String> {
    let c = Character::parse(text).map_err(|e| e.to_string())?;
    let other = added(&c.id, folder).is_some_and(|f| read(&f).ok().as_ref() != Some(&c));
    if c.id == RANDOM || other && c.id.strip_prefix("mine-").is_some_and(|n| n.parse::<u32>().is_ok()) { return number(&c, text, folder).map(Some); }
    let own = folder.join(format!("{}.toml", c.id));
    let taken = other || own.exists() && read(&own).is_err();
    if taken && !replace { return Ok(None); }
    install(text, folder, taken).map(|_| Some(c.id))
}

/// Puts an animal into the folder under the next number.
fn number(c: &Character, text: &str, folder: &Path) -> Result<String, String> {
    let all = list(Some(folder));
    // After all others, also when one before them has been removed or has got another file name. A broken file keeps its number too.
    let number = |name: &str| name.strip_prefix("mine-")?.parse::<u32>().ok();
    let files = fs::read_dir(folder).into_iter().flatten().flatten().filter_map(|e| number(e.path().file_stem()?.to_str()?));
    let last = files.chain(all.iter().filter_map(|i| match i { Item::Good { id, .. } => number(id), _ => None })).max().unwrap_or(0);
    let id = format!("mine-{}", last.checked_add(1).ok_or("mine-: no number is left")?);
    // Two of one name could not be told apart in the menu.
    let name_en = c.name_en.clone().unwrap_or_else(|| c.name.clone());
    let taken = |n: &str, e: &str| all.iter().any(|i| matches!(i, Item::Good { id, name, name_en, .. } if id != RANDOM && (name == n || name_en == e)));
    let (name, name_en) = (1..).map(|n| if n == 1 { (c.name.clone(), name_en.clone()) } else { (format!("{} {n}", c.name), format!("{name_en} {n}")) }).find(|(n, e)| !taken(n, e)).unwrap();
    let text: String = text.lines().map(|l| match l.split('=').next().map(str::trim) {
        Some("id") => format!("id = \"{id}\"\n"),
        Some("name") => format!("name = \"{name}\"\n"),
        Some("name_en") => format!("name_en = \"{name_en}\"\n"),
        _ => format!("{l}\n"),
    }).collect();
    install(&text, folder, false).map(|_| id)
}
