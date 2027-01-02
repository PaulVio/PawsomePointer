//! What only the window with the settings needs of Windows is loaded when it is used, so that the pet stays as light as it was.
//! The exe gets its icon and version: Windows shows them in the folder, the start menu and the task manager, and the installer
//! tells by them which of two is newer. What Windows calls a resource is written here byte by byte, which saves a tool.
use std::{env, fs, path::Path};

fn main() {
    for f in ["build.rs", "icon.ico"] { println!("cargo:rerun-if-changed={f}"); }
    println!("cargo:rerun-if-env-changed=PAW_TEST_VERSION");
    for dll in ["winhttp.dll", "bcrypt.dll"] { println!("cargo:rustc-link-arg-bins=/DELAYLOAD:{dll}"); }
    println!("cargo:rustc-link-arg-bins=delayimp.lib");

    let version = env::var("PAW_TEST_VERSION").or_else(|_| env::var("CARGO_PKG_VERSION")).expect("cargo tells it");
    let ico = fs::read("icon.ico").expect("icon.ico");
    let out = Path::new(&env::var("OUT_DIR").expect("cargo tells it")).join("exe.res");
    fs::write(&out, resources(&ico, &version)).expect("writes");
    println!("cargo:rustc-link-arg-bins={}", out.display());
}

fn resources(ico: &[u8], version: &str) -> Vec<u8> {
    // An empty one says that this is a file of the newer kind.
    let mut all = resource(0, 0, 0, &[]);
    // The file names the place of every picture, and the exe its number. All else of the 16 and 14 bytes is the same.
    let n = u16::from_le_bytes([ico[4], ico[5]]) as usize;
    let mut group = ico[..6].to_vec();
    for i in 0..n {
        let about = &ico[6 + 16 * i..][..16];
        let [size, at] = [8, 12].map(|k| u32::from_le_bytes(about[k..k + 4].try_into().expect("four")) as usize);
        all.extend(resource(3, i as u16 + 1, 0, &ico[at..at + size]));
        group.extend(&about[..12]);
        group.extend((i as u16 + 1).to_le_bytes());
    }
    all.extend(resource(14, 1, 0, &group));
    all.extend(resource(16, 1, 0x409, &about(version)));
    all
}
fn resource(kind: u16, name: u16, language: u16, data: &[u8]) -> Vec<u8> {
    let mut r = vec![];
    for n in [data.len() as u32, 32] { r.extend(n.to_le_bytes()); }
    for n in [0xFFFFu16, kind, 0xFFFF, name, 0, 0, 0x1030, language, 0, 0, 0, 0] { r.extend(n.to_le_bytes()); }
    r.extend(data);
    even(&mut r);
    r
}
/// Everything begins at a multiple of four.
fn even(r: &mut Vec<u8>) { r.resize(r.len().next_multiple_of(4), 0); }

/// A piece of the description: its name, its value, and the pieces in it. `letters`: how long the value is if it is a text.
fn piece(name: &str, letters: Option<usize>, value: &[u8], inside: &[Vec<u8>]) -> Vec<u8> {
    let mut r = vec![];
    for n in [0, letters.unwrap_or(value.len()) as u16, letters.is_some() as u16] { r.extend(n.to_le_bytes()); }
    r.extend(wide(name));
    even(&mut r);
    r.extend(value);
    for i in inside { even(&mut r); r.extend(i); }
    let long = r.len() as u16;
    r[..2].copy_from_slice(&long.to_le_bytes());
    r
}
fn wide(text: &str) -> Vec<u8> { text.encode_utf16().chain([0]).flat_map(u16::to_le_bytes).collect() }

fn about(version: &str) -> Vec<u8> {
    let n: Vec<u32> = version.split('.').map(|n| n.parse().expect("three numbers")).collect();
    let (high, low) = (n[0] << 16 | n[1], n[2] << 16);
    // VS_FIXEDFILEINFO: a program for Windows, nothing special about it.
    let fixed: Vec<u8> = [0xFEEF04BD, 0x10000, high, low, high, low, 0x3F, 0, 0x40004, 1, 0, 0, 0].into_iter().flat_map(u32::to_le_bytes).collect();
    let texts: Vec<Vec<u8>> = [("CompanyName", "PawsomePointer"), ("FileDescription", "PawsomePointer"), ("FileVersion", version), ("InternalName", "pawsomepointer"), ("LegalCopyright", "GPL-3.0-or-later"), ("OriginalFilename", "pawsomepointer.exe"), ("ProductName", "PawsomePointer"), ("ProductVersion", version)]
        .into_iter().map(|(k, v)| piece(k, Some(v.len() + 1), &wide(v), &[])).collect();
    let texts = piece("StringFileInfo", Some(0), &[], &[piece("040904B0", Some(0), &[], &texts)]);
    let language = piece("VarFileInfo", Some(0), &[], &[piece("Translation", None, &[0x09, 0x04, 0xB0, 0x04], &[])]);
    piece("VS_VERSION_INFO", None, &fixed, &[texts, language])
}
