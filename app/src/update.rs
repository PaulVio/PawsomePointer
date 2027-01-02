//! Looks for a newer version and puts it in the place of this one. The network is used only when somebody asks for it, and only by
//! the window with the settings. Nothing is believed that is not signed; see tools/keys.ps1 for how it gets signed.
//!
//! The new files wait in a folder of their own, until the program in there has shown that it starts and the pet has ended. Then it
//! takes their places itself, the program last and in one step. So whenever the power fails, there is one that works.
use crate::settings::{Language, Settings};
use crate::{arrow, link, talk::complain};
use std::{fs, io::{self, Write}, os::windows::fs::OpenOptionsExt, path::{Path, PathBuf}, ptr::{null, null_mut}, sync::Mutex, time::Duration};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, WAIT_OBJECT_0};
use windows_sys::Win32::Networking::WinHttp::*;
use windows_sys::Win32::Security::Cryptography::*;
use windows_sys::Win32::System::Diagnostics::Debug::{SetErrorMode, SEM_NOGPFAULTERRORBOX};
use windows_sys::Win32::System::Registry::*;
use windows_sys::Win32::System::Threading::*;

/// Only tools/update.ps1 builds with other ones, to have a place, a key and a version to try it all with.
const SITE: &str = match option_env!("PAW_TEST_SITE") { Some(s) => s, None => "https://github.com/PaulVio/PawsomePointer/releases" };
const KEYS: &str = match option_env!("PAW_TEST_KEYS") { Some(k) => k, None => include_str!("../update-keys.txt") };
pub const OWN: &str = match option_env!("PAW_TEST_VERSION") { Some(v) => v, None => env!("CARGO_PKG_VERSION") };

/// Ends the new pet with an error, for the same script.
pub fn fail_if_asked() { if option_env!("PAW_TEST_FAILS").is_some() { std::thread::sleep(Duration::from_secs(2)); panic!(); } }

const PROGRAM: &str = "pawsomepointer.exe";
const ROOM: &str = ".update";
/// The list is a thousand letters, and all files together are four million.
const MOST: (usize, usize) = (16 * 1024, 64 * 1024 * 1024);

/// What the page shows.
#[derive(Clone, Debug, PartialEq)]
pub enum Step { Ask, Looking, Newest, Found(String), Loading(u32), Installing }

#[derive(Debug, PartialEq)]
pub enum Trouble { Offline(String), Forged, Folder(String), Deaf, Unfit, Stuck }
impl Trouble {
    pub fn say(&self, t: Language) -> String {
        match self {
            Trouble::Offline(e) => format!("{}\n\n{e}", t.say("ต่อ GitHub ไม่ได้ ลองใหม่ทีหลัง", "GitHub could not be reached. Try again later.")),
            Trouble::Forged => t.say("ไฟล์อัปเดตไม่ครบหรือไม่ใช่ของแท้ จึงไม่ได้ติดตั้ง", "The update is incomplete or not genuine. Nothing was installed.").into(),
            Trouble::Folder(e) => format!("{}\n\n{e}", t.say("เขียนไฟล์ในโฟลเดอร์ของโปรแกรมไม่ได้ ยังใช้รุ่นเดิมอยู่", "The files in the folder of the program could not be changed. It is still the old version.")),
            Trouble::Deaf => t.say("PawsomePointer ยังรอคำตอบในกล่องข้อความอยู่ ตอบก่อน แล้วลองใหม่จากหน้าตั้งค่า", "PawsomePointer is still waiting for an answer in a message. Answer it, then try again from the settings.").into(),
            Trouble::Unfit => t.say("รุ่นใหม่เปิดบนเครื่องนี้ไม่ได้ จึงใช้รุ่นเดิมต่อ", "The new version does not start on this computer. The old one stays.").into(),
            Trouble::Stuck => t.say("รุ่นใหม่เปิดบนเครื่องนี้ไม่ได้ และเปลี่ยนกลับไม่สำเร็จ ให้ดาวน์โหลดโปรแกรมมาวางทับในโฟลเดอร์เดิม ตัวละครและการตั้งค่ายังอยู่ครบ", "The new version does not start on this computer, and the old one could not be brought back. Download the program and put it into the same folder. Your characters and settings are still there.").into(),
        }
    }
}

/// Three numbers, to be compared.
pub fn version(text: &str) -> Option<[u32; 3]> {
    let all: Vec<u32> = text.split('.').map(|n| n.parse().ok().filter(|_| n.bytes().all(|b| b.is_ascii_digit()))).collect::<Option<_>>()?;
    all.try_into().ok()
}
pub fn is_newer(text: &str) -> bool { version(text) > version(OWN) }

/// A new version as the signed list describes it.
#[derive(Debug, PartialEq)]
pub struct Offer { pub version: String, files: Vec<(String, usize, String)>, list: Vec<u8> }

fn hex(bytes: &[u8]) -> String { bytes.iter().map(|b| format!("{b:02x}")).collect() }
fn unhex(text: &str) -> Option<[u8; 64]> {
    if text.len() != 128 || !text.bytes().all(|b| b.is_ascii_hexdigit()) { return None; }
    let all: Vec<u8> = (0..64).map(|i| u8::from_str_radix(&text[2 * i..2 * i + 2], 16).expect("is hex")).collect();
    all.try_into().ok()
}
fn sum(bytes: &[u8]) -> [u8; 32] {
    let mut out = [0; 32];
    // SAFETY: both buffers are passed with their size. The result is checked, for zeros would be a sum like any other.
    let e = unsafe { BCryptHash(BCRYPT_SHA256_ALG_HANDLE, null(), 0, bytes.as_ptr(), bytes.len() as u32, out.as_mut_ptr(), 32) };
    assert_eq!(e, 0, "Windows has no SHA-256");
    out
}
/// ECDSA on the curve P-256 over the SHA-256 of the bytes.
fn is_signed(bytes: &[u8], signature: &[u8; 64], key: &[u8; 64]) -> bool {
    let (sum, mut blob) = (sum(bytes), [0u8; 72]);
    blob[..4].copy_from_slice(&BCRYPT_ECDSA_PUBLIC_P256_MAGIC.to_le_bytes());
    blob[4] = 32;
    blob[8..].copy_from_slice(key);
    // SAFETY: all buffers are passed with their size, and the key is checked and destroyed.
    unsafe {
        let mut k = null_mut();
        if BCryptImportKeyPair(BCRYPT_ECDSA_P256_ALG_HANDLE, null_mut(), BCRYPT_ECCPUBLIC_BLOB, &mut k, blob.as_ptr(), 72, 0) != 0 { return false; }
        let good = BCryptVerifySignature(k, null(), sum.as_ptr(), 32, signature.as_ptr(), 64, 0) == 0;
        BCryptDestroyKey(k);
        good
    }
}

/// Only plain names of files that belong to the program. No way out of its folder, and nothing of the user's.
fn is_plain(name: &str) -> bool {
    let stem = name.split('.').next().unwrap_or("").to_ascii_lowercase();
    let device = ["con", "prn", "aux", "nul"].contains(&stem.as_str()) || stem.len() == 4 && (stem.starts_with("com") || stem.starts_with("lpt"));
    let ends = |c: Option<char>| c.is_some_and(|c| c.is_ascii_alphanumeric());
    name.len() < 64 && !device && ends(name.chars().next()) && ends(name.chars().last()) && !name.contains("..")
        && name.chars().all(|c| c.is_ascii_alphanumeric() || "._-".contains(c)) && !name.to_ascii_lowercase().ends_with(".toml")
}

/// Reads the list. None, unless every byte of it is signed with one of the keys.
fn read(list: &[u8], keys: &str) -> Option<Offer> {
    let at = list.windows(11).position(|w| w == b"\nsignature ")? + 1;
    let signature = unhex(std::str::from_utf8(&list[at + 10..]).ok()?.strip_suffix('\n')?)?;
    if !keys.lines().filter_map(|k| unhex(k.trim())).any(|k| is_signed(&list[..at], &signature, &k)) { return None; }
    let mut lines = std::str::from_utf8(&list[..at]).ok()?.lines();
    let version = lines.next()?.strip_prefix("PawsomePointer ").filter(|v| self::version(v).is_some())?.to_string();
    let files: Vec<(String, usize, String)> = lines.map(|l| {
        let [sum, size, name] = l.split(' ').collect::<Vec<_>>().try_into().ok()?;
        Some((sum.to_string(), size.parse().ok()?, name.to_string()))
    }).collect::<Option<_>>()?;
    let mut names: Vec<String> = files.iter().map(|f| f.2.to_ascii_lowercase()).collect();
    names.sort();
    names.dedup();
    let good = files.iter().all(|f| is_plain(&f.2)) && names.len() == files.len() && files.iter().any(|f| f.2 == PROGRAM);
    good.then(|| Offer { version, files, list: list.into() })
}
impl Offer {
    fn size(&self) -> usize { self.files.iter().fold(0, |n, f| n.saturating_add(f.1)) }
    /// Cuts what was fetched into the files, if that is what it is.
    fn cut<'a>(&'a self, mut all: &'a [u8]) -> Option<Vec<(&'a str, &'a [u8])>> {
        if all.len() != self.size() { return None; }
        self.files.iter().map(|(sum, size, name)| { let (one, rest) = all.split_at(*size); all = rest; (hex(&self::sum(one)) == *sum).then_some((name.as_str(), one)) }).collect()
    }
}

struct Net(*mut core::ffi::c_void);
// SAFETY: each handle is checked when it is made and closed once.
impl Drop for Net { fn drop(&mut self) { unsafe { WinHttpCloseHandle(self.0); } } }

/// Fetches what is at an address, which must not be longer than `most`. Uses the proxy that Windows has, and says nothing about the computer.
fn get(url: &str, most: usize, mut far: impl FnMut(usize)) -> Result<Vec<u8>, String> {
    let wide = |s: &str| s.encode_utf16().chain([0]).collect::<Vec<u16>>();
    let (kind, rest) = url.split_once("://").ok_or("address")?;
    let (host, path) = rest.split_once('/').ok_or("address")?;
    let (name, port) = host.split_once(':').map_or(Ok((host, if kind == "https" { 443 } else { 80 })), |(h, p)| p.parse().map(|p| (h, p)).map_err(|_| "address"))?;
    let (agent, name, path) = (wide("PawsomePointer"), wide(name), wide(&format!("/{path}")));
    let net = |h: *mut core::ffi::c_void| if h.is_null() { Err(io::Error::last_os_error().to_string()) } else { Ok(Net(h)) };
    let yes = |b: i32| if b == 0 { Err(io::Error::last_os_error().to_string()) } else { Ok(()) };
    // SAFETY: all strings end in zero and outlive the calls, buffers are passed with their size, and everything is checked.
    unsafe {
        let session = net(WinHttpOpen(agent.as_ptr(), WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY, null(), null(), 0))?;
        WinHttpSetTimeouts(session.0, 10_000, 10_000, 15_000, 15_000);
        let there = net(WinHttpConnect(session.0, name.as_ptr(), port, 0))?;
        let ask = net(WinHttpOpenRequest(there.0, null(), path.as_ptr(), null(), null(), null(), if kind == "https" { WINHTTP_FLAG_SECURE } else { 0 }))?;
        yes(WinHttpSendRequest(ask.0, null(), 0, null(), 0, 0, 0))?;
        yes(WinHttpReceiveResponse(ask.0, null_mut()))?;
        let (mut status, mut four) = (0u32, 4u32);
        yes(WinHttpQueryHeaders(ask.0, WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER, null(), (&raw mut status).cast(), &mut four, null_mut()))?;
        if status != 200 { return Err(format!("HTTP {status}")); }
        let (mut all, mut some) = (vec![], vec![0u8; 64 * 1024]);
        loop {
            let mut n = 0;
            yes(WinHttpReadData(ask.0, some.as_mut_ptr().cast(), some.len() as u32, &mut n))?;
            if n == 0 { return Ok(all); }
            all.extend_from_slice(&some[..n as usize]);
            if all.len() > most { return Err("too long".into()); }
            far(all.len());
        }
    }
}

/// Whether there is something newer.
pub fn look() -> Result<Option<Offer>, Trouble> {
    let list = get(&format!("{SITE}/latest/download/update.txt"), MOST.0, |_| {}).map_err(Trouble::Offline)?;
    let offer = read(&list, KEYS).ok_or(Trouble::Forged)?;
    Ok(Some(offer).filter(|o| is_newer(&o.version)))
}

/// Held by whoever is at work in the folder with the new files.
fn lock(room: &Path) -> io::Result<fs::File> { fs::OpenOptions::new().write(true).create(true).truncate(true).share_mode(0).open(room.join("lock")) }
/// Writes a file so that it is on the disk when this comes back.
fn write(file: &Path, bytes: &[u8]) -> io::Result<()> { let mut f = fs::File::create(file)?; f.write_all(bytes)?; f.sync_all() }
/// Virus scanners hold on to a program that is new, and the guard of the arrow ends a moment after the pet.
fn patiently(mut what: impl FnMut() -> io::Result<()>) -> io::Result<()> {
    for _ in 0..50 { match what() { Err(e) if is_held(&e) => std::thread::sleep(Duration::from_millis(100)), other => return other } }
    what()
}
fn is_held(e: &io::Error) -> bool { matches!(e.raw_os_error(), Some(5 | 32 | 33)) }

/// Whether there are new files that are still needed. Held while the folder is emptied or removed.
static WANTED: Mutex<bool> = Mutex::new(false);

/// Fetches the files, and puts them into the folder `.update` of `home`. `far` hears how many % there are.
pub fn fetch(offer: &Offer, home: &Path, mut far: impl FnMut(u32)) -> Result<(), Trouble> {
    let (room, bad) = (home.join(ROOM), |e: io::Error| Trouble::Folder(e.to_string()));
    *WANTED.lock().unwrap() = true;
    // First of all, whether anything can be written here.
    fs::create_dir_all(&room).map_err(bad)?;
    let _one = lock(&room).map_err(bad)?;
    for old in fs::read_dir(&room).map_err(bad)?.flatten() { if old.file_name() != "lock" { fs::remove_file(old.path()).map_err(bad)?; } }
    let size = offer.size();
    if size > MOST.1 { return Err(Trouble::Forged); }
    let mut last = 0;
    let all = get(&format!("{SITE}/download/v{}/update.bin", offer.version), size, |n| { let now = (n * 100 / size.max(1)) as u32; if now != last { last = now; far(now); } }).map_err(Trouble::Offline)?;
    for (name, bytes) in offer.cut(&all).ok_or(Trouble::Forged)? { write(&room.join(name), bytes).map_err(bad)?; }
    write(&room.join("update.txt"), &offer.list).map_err(bad)
}

/// Whether the program ends within that time, and with which number.
fn ended(process: HANDLE, ms: u32) -> Option<u32> {
    let mut code = 0;
    // SAFETY: the handle is open.
    unsafe { (WaitForSingleObject(process, ms) == WAIT_OBJECT_0 && GetExitCodeProcess(process, &mut code) != 0).then_some(code) }
}

/// Has the new program show that it starts here, ends the pet, and leaves the rest to the new one. This program has to end then.
pub fn hand_over(home: &Path) -> Result<(), Trouble> {
    let new = home.join(ROOM).join(PROGRAM);
    let start = |what: &str| arrow::launch(&new, what).map_err(|e| Trouble::Folder(e.to_string()));
    let try_it = start("--check")?;
    let fit = ended(try_it, 15_000) == Some(0);
    // SAFETY: a handle of ours.
    unsafe { if !fit { TerminateProcess(try_it, 1); } CloseHandle(try_it); }
    if !fit { return Err(Trouble::Unfit); }
    let pet = match link::pet() { link::Reach::Nobody => false, link::Reach::Busy => return Err(Trouble::Deaf), link::Reach::Took => { if !link::end_pet() { return Err(Trouble::Deaf); } true } };
    let go = start(&format!("--install {} {}", std::process::id(), if pet { "pet" } else { "rest" }));
    match go {
        // SAFETY: as above.
        Ok(p) => { unsafe { CloseHandle(p); } Ok(()) }
        Err(e) => { if pet { let _ = arrow::start(""); } Err(e) }
    }
}

/// Where a new program that is still in its folder is to go. Nobody has to tell it, and no path has to be written down and read again.
fn goal(exe: &Path) -> Option<&Path> { exe.parent().filter(|p| p.file_name().is_some_and(|n| n == ROOM))?.parent() }
/// `--check`: whether this program starts, and can read what is there.
pub fn check() -> bool { std::env::current_exe().is_ok_and(|e| goal(&e).is_some_and(|home| Settings::read(home).is_ok())) }

/// Puts the files into their places. If one of them cannot go there, all is as it was.
fn swap(room: &Path, home: &Path, names: &[&str]) -> io::Result<()> {
    let named = |n: &str, end: &str| home.join(format!("{n}{end}"));
    for n in names { let old = named(n, ".old"); if old.exists() { patiently(|| fs::remove_file(&old))?; } }
    let mut done = vec![];
    // The program itself last: until then the old one is whole and can do this again.
    for n in names.iter().filter(|n| **n != PROGRAM).chain(names.iter().filter(|n| **n == PROGRAM)) {
        let now = home.join(n);
        let did = (|| {
            if now.exists() { write(&named(n, ".old"), &fs::read(&now)?)?; }
            write(&named(n, ".new"), &fs::read(room.join(n))?)?;
            patiently(|| fs::rename(named(n, ".new"), &now))
        })();
        if let Err(e) = did { let _ = fs::remove_file(named(n, ".new")); let _ = fs::remove_file(named(n, ".old")); undo(home, &done); return Err(e); }
        done.push(*n);
    }
    Ok(())
}
/// Brings back what was there before. What was not there goes. The program first: if it has to stay, so do the others. Returns whether it is the old one again.
fn undo(home: &Path, names: &[&str]) -> bool {
    for n in names.iter().filter(|n| **n == PROGRAM).chain(names.iter().filter(|n| **n != PROGRAM)) {
        let (now, old) = (home.join(n), home.join(format!("{n}.old")));
        let did = patiently(|| if old.exists() { fs::rename(&old, &now) } else { fs::remove_file(&now) });
        if did.is_err() && *n == PROGRAM { return false; }
    }
    true
}

/// `--install`: this is the new program, and still in the folder where it was put. `window` is the process that has started it.
pub fn install(window: u32, pet: bool) {
    let exe = std::env::current_exe().unwrap_or_default();
    let Some(home) = goal(&exe) else { return };
    let room = home.join(ROOM);
    let say = Settings::read(home).unwrap_or_default().language;
    // SAFETY: the handle is checked and closed.
    let open = unsafe { let w = OpenProcess(PROCESS_SYNCHRONIZE, 0, window); !w.is_null() && { let open = WaitForSingleObject(w, 20_000) != WAIT_OBJECT_0; CloseHandle(w); open } };
    let program = home.join(PROGRAM);
    let back = |t: Trouble| {
        if let Ok(p) = arrow::launch(&program, if pet { "" } else { "--settings" }) { unsafe { CloseHandle(p); } }
        complain(&t.say(say));
    };
    // It has a list or a question of its own open.
    if open { return back(Trouble::Deaf); }
    let one = match lock(&room) { Ok(l) => l, Err(e) => return back(Trouble::Folder(e.to_string())) };
    let Some(offer) = fs::read(room.join("update.txt")).ok().and_then(|l| read(&l, KEYS)) else { return back(Trouble::Forged) };
    let names: Vec<&str> = offer.files.iter().map(|f| f.2.as_str()).collect();
    noted(home, &names);
    if let Err(e) = swap(&room, home, &names) { return back(Trouble::Folder(e.to_string())); }
    // One that fails at once was no improvement. It has to end then, and not wait while Windows writes a report about it.
    // SAFETY: a number. What is started from here inherits it.
    unsafe { SetErrorMode(SEM_NOGPFAULTERRORBOX); }
    let all: Vec<_> = ["--updated", "--settings --updated"][!pet as usize..].iter().map(|what| arrow::launch(&program, what)).collect();
    let bad = |p: &io::Result<HANDLE>| p.as_ref().map_or(true, |p| ended(*p, 0).is_some_and(|code| code != 0));
    let failed = (0..60).any(|_| { std::thread::sleep(Duration::from_millis(100)); all.iter().any(bad) });
    for p in all.into_iter().flatten() {
        // SAFETY: handles of ours. As long as one of them runs its file cannot be changed back.
        unsafe { if failed { TerminateProcess(p, 1); WaitForSingleObject(p, 5_000); } CloseHandle(p); }
    }
    if failed {
        let old = undo(home, &names);
        drop(one);
        return if old { back(Trouble::Unfit) } else { complain(&Trouble::Stuck.say(say)) };
    }
    listed(home);
    for n in &names { let old = home.join(format!("{n}.old")); let _ = patiently(|| if old.exists() { fs::remove_file(&old) } else { Ok(()) }); }
}

/// Whether nobody is at work in the folder with the new files, or finishes soon. For the installer.
/// The new program holds the lock only from when the old window has ended, but it runs before that, and nobody may write to one that runs.
pub fn is_over() -> bool {
    let room = link::own_home().join(ROOM);
    let free = || { lock(&room)?; fs::OpenOptions::new().write(true).open(room.join(PROGRAM)).map(drop) };
    !room.exists() || (0..3).any(|_| !patiently(free).is_err_and(|e| is_held(&e)))
}

/// The entry in the list of programs that Windows keeps. It is the installer that made it, see tools/setup/setup.iss.
const ENTRY: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Uninstall\\PawsomePointer_is1");
fn entry(name: *const u16) -> Option<String> {
    let (mut text, mut bytes) = (vec![0u16; 8192], 16384u32);
    // SAFETY: the size of the buffer is passed along; RRF_RT_REG_SZ makes sure of the zero at the end.
    let found = unsafe { RegGetValueW(HKEY_CURRENT_USER, ENTRY, name, RRF_RT_REG_SZ, null_mut(), text.as_mut_ptr().cast(), &mut bytes) } == 0;
    found.then(|| String::from_utf16_lossy(&text[..text.iter().position(|c| *c == 0).unwrap_or(0)]))
}
fn set_entry(name: *const u16, value: &str) {
    let value: Vec<u16> = value.encode_utf16().chain([0]).collect();
    // SAFETY: the length is that of the string, in bytes.
    unsafe { RegSetKeyValueW(HKEY_CURRENT_USER, ENTRY, name, REG_SZ, value.as_ptr().cast(), value.len() as u32 * 2); }
}
/// Whether it is this copy that was installed. It may be one from elsewhere, next to that one.
fn is_installed(home: &Path) -> bool {
    let Some(there) = entry(w!("InstallLocation")).filter(|t| !t.is_empty()) else { return false };
    matches!((fs::canonicalize(there), fs::canonicalize(home)), (Ok(a), Ok(b)) if a == b)
}
/// Corrects the version there.
fn listed(home: &Path) { if is_installed(home) { set_entry(w!("DisplayVersion"), OWN); } }
/// The installer knows only of the files that it brought itself. Before others come their names are put down for it, to be removed one day.
fn noted(home: &Path, names: &[&str]) {
    if !is_installed(home) { return; }
    let known = entry(w!("UpdateFiles")).unwrap_or_default();
    set_entry(w!("UpdateFiles"), &both(&known, names));
}
fn both(known: &str, names: &[&str]) -> String {
    let mut all: Vec<&str> = known.split('|').filter(|n| !n.is_empty()).collect();
    for n in names { if !all.contains(n) { all.push(n); } }
    all.join("|")
}

/// After an update, or one that did not get to its end: removes the folder of the new files as soon as the program in there has ended.
pub fn tidy(home: PathBuf) {
    if !home.join(ROOM).exists() { return; }
    std::thread::spawn(move || for _ in 0..30 {
        std::thread::sleep(Duration::from_secs(1));
        let (room, wanted) = (home.join(ROOM), WANTED.lock().unwrap());
        if *wanted || !room.exists() { return; }
        if lock(&room).is_err() { continue; }
        // The power may have failed before this was done.
        listed(&home);
        if let Some(offer) = fs::read(room.join("update.txt")).ok().and_then(|l| read(&l, KEYS)) { for f in offer.files { for end in [".old", ".new"] { let _ = fs::remove_file(home.join(format!("{}{end}", f.2))); } } }
        if fs::remove_dir_all(&room).is_ok() { return; }
    });
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::io::Read;
    use std::net::TcpListener;
    /// Made by tools/keys.ps1 with a key that is used for nothing else.
    const KEY: &str = "ddef080b82dc41df4f4a625df0fc87204b93989db9ef068742875c46623266bb9e534e01f503d2752a6177734174a7d1a88b384780b995d0b01424ebf79e0d3a";
    const LIST: &str = "PawsomePointer 9.9.9\ne5dcffe836b6ec8a58e492419b550e65fb8cbdc308503979e5dacb33ac7ea3b7 3 LICENSE\n2cf24dba5fb0a30e26e83b2ac5b9e29e1b161e5c1fa7425e73043362938b9824 5 pawsomepointer.exe\nsignature 5728938a9d5de1c0e5abab6831e85f6d74a6c66004cede4abeae574d4d6020e8601aa4499925d8d5cb3fa6617deaf446998a1ab2a8759d7442066b06b8ecb633\n";

    struct Temp(PathBuf);
    impl Temp { fn new(name: &str) -> Temp { let p = std::env::temp_dir().join(format!("paw-update-{}-{name}", std::process::id())); let _ = fs::remove_dir_all(&p); fs::create_dir_all(p.join(ROOM)).unwrap(); Temp(p) } }
    impl Drop for Temp { fn drop(&mut self) { let _ = fs::remove_dir_all(&self.0); } }

    #[test]
    fn only_a_list_that_is_signed_to_the_last_byte_is_read() {
        let offer = read(LIST.as_bytes(), KEY).expect("signed by tools/keys.ps1");
        assert!(offer.version == "9.9.9" && offer.size() == 8 && is_newer(&offer.version));
        assert!(read(LIST.as_bytes(), &format!("# note\n{}\n{KEY}\n", "1".repeat(128))).is_some(), "the second key counts as well");
        for i in 0..LIST.len() { let mut bad = LIST.as_bytes().to_vec(); bad[i] ^= 1; assert!(read(&bad, KEY).is_none(), "byte {i}"); }
        for bad in [format!("{LIST}more\n"), format!("{LIST}\n"), LIST.replace("\nsign", "\nextra\nsign"), LIST[..LIST.len() - 1].into(), String::new()] { assert!(read(bad.as_bytes(), KEY).is_none(), "{bad}"); }
        assert!(read(LIST.as_bytes(), "").is_none() && read(LIST.as_bytes(), &"0".repeat(128)).is_none());
        assert_eq!(KEYS.lines().filter(|k| unhex(k.trim()).is_some()).count(), 2, "one in use and a spare");
    }
    /// tools/release.ps1 has made them: PAW_RELEASE is the folder.
    #[test]
    #[ignore = "reads what tools/release.ps1 has made"]
    fn a_release_is_what_the_programs_out_there_take() {
        let dir = PathBuf::from(std::env::var("PAW_RELEASE").expect("the folder"));
        let offer = read(&fs::read(dir.join("update.txt")).unwrap(), KEYS).expect("signed with the key in use");
        assert!(offer.version == env!("CARGO_PKG_VERSION") && offer.cut(&fs::read(dir.join("update.bin")).unwrap()).is_some());
    }
    #[test]
    fn only_a_higher_version_is_newer() {
        assert!(version("0.10.0") > version("0.9.9") && version("1.0.0") > version("0.99.0"));
        for bad in ["", "1", "1.2", "1.2.3.4", "1.2.x", "+1.2.3", "1.2.-3", "1.2.3-beta"] { assert_eq!(version(bad), None, "{bad}"); assert!(!is_newer(bad)); }
        assert!(!is_newer(OWN) && !is_newer("0.0.1"));
    }
    #[test]
    fn a_list_names_only_files_of_the_program() {
        for good in ["pawsomepointer.exe", "LICENSE", "README.th.md", "RUST-LIBRARY-LICENSES.html"] { assert!(is_plain(good), "{good}"); }
        for bad in ["", "config.toml", "CONFIG.TOML", "config.toml.", "..", "../x", "a/b", "a\\b", "C:x", ".update", "nul", "NUL.txt", "com1.txt", "a b", "a..b", "ชื่อ"] { assert!(!is_plain(bad), "{bad}"); }
    }
    #[test]
    fn what_was_fetched_has_to_be_what_the_list_says() {
        let offer = read(LIST.as_bytes(), KEY).unwrap();
        assert_eq!(offer.cut(b"MIThello").unwrap(), [("LICENSE", &b"MIT"[..]), ("pawsomepointer.exe", b"hello")]);
        for bad in [&b"MIThellO"[..], b"MIThell", b"MIThello!", b""] { assert!(offer.cut(bad).is_none()); }
    }

    #[test]
    fn the_new_program_knows_where_it_is_to_go() {
        for (exe, home) in [(r"E:\.update\pawsomepointer.exe", Some(r"E:\")), (r"D:\My แมว\.update\pawsomepointer.exe", Some(r"D:\My แมว")), (r"D:\Paw\pawsomepointer.exe", None), (r"E:\pawsomepointer.exe", None)] { assert_eq!(goal(Path::new(exe)), home.map(Path::new), "{exe}"); }
    }

    fn there(t: &Temp) -> Vec<(String, String)> {
        let mut all: Vec<_> = fs::read_dir(&t.0).unwrap().flatten().filter(|e| e.path().is_file()).map(|e| (e.file_name().to_string_lossy().into(), fs::read_to_string(e.path()).unwrap())).collect();
        all.sort();
        all
    }
    fn old_and_new(name: &str) -> Temp {
        let t = Temp::new(name);
        for (f, text) in [("pawsomepointer.exe", "old"), ("LICENSE", "old"), ("config.toml", "mine")] { fs::write(t.0.join(f), text).unwrap(); }
        for f in ["pawsomepointer.exe", "LICENSE", "extra.txt"] { fs::write(t.0.join(ROOM).join(f), "new").unwrap(); }
        t
    }
    #[test]
    fn the_installer_hears_of_every_file_once() {
        assert_eq!(both("", &["a.exe", "LICENSE"]), "a.exe|LICENSE");
        assert_eq!(both("a.exe|gone.txt", &["a.exe", "LICENSE"]), "a.exe|gone.txt|LICENSE", "what a later version no longer brings is still there");
    }
    const NAMES: [&str; 3] = ["pawsomepointer.exe", "LICENSE", "extra.txt"];
    #[test]
    fn the_files_change_places_and_can_change_back() {
        let t = old_and_new("swap");
        let before = there(&t);
        // Left from a time when it did not get to the end.
        fs::write(t.0.join("extra.txt.old"), "older").unwrap();
        swap(&t.0.join(ROOM), &t.0, &NAMES).unwrap();
        let read = |f: &str| fs::read_to_string(t.0.join(f)).unwrap();
        assert!(NAMES.iter().all(|n| read(n) == "new") && read("config.toml") == "mine" && read("pawsomepointer.exe.old") == "old");
        undo(&t.0, &NAMES);
        assert_eq!(there(&t), before);
    }
    #[test]
    fn if_the_program_cannot_change_back_nothing_does() {
        let t = old_and_new("stuck");
        swap(&t.0.join(ROOM), &t.0, &NAMES).unwrap();
        let after = there(&t);
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(t.0.join(PROGRAM)).unwrap();
        assert!(!undo(&t.0, &NAMES), "it has to say so");
        drop(held);
        assert_eq!(there(&t), after, "half of each would be worse");
        assert!(undo(&t.0, &NAMES));
    }
    #[test]
    fn if_one_file_cannot_be_changed_none_is() {
        let t = old_and_new("held");
        let before = there(&t);
        // It can be read, and not replaced.
        let held = fs::OpenOptions::new().read(true).share_mode(1).open(t.0.join(PROGRAM)).unwrap();
        assert!(swap(&t.0.join(ROOM), &t.0, &NAMES).is_err());
        drop(held);
        assert_eq!(there(&t), before);
    }

    /// Answers one request after the other with what is given.
    fn serve(answers: Vec<String>) -> String {
        let all = TcpListener::bind("127.0.0.1:0").unwrap();
        let at = format!("http://{}", all.local_addr().unwrap());
        std::thread::spawn(move || for a in answers { let (mut s, _) = all.accept().unwrap(); let _ = s.read(&mut [0; 4096]); let _ = s.write_all(a.as_bytes()); });
        at
    }
    fn answer(status: &str, more: &str, body: &str) -> String { format!("HTTP/1.1 {status}\r\n{more}Content-Length: {}\r\nConnection: close\r\n\r\n{body}", body.len()) }
    #[test]
    fn it_fetches_what_is_there_and_no_more_than_it_asked_for() {
        let at = serve(vec![answer("302 Found", "Location: /b\r\n", ""), answer("200 OK", "", "hello"), answer("404 Not Found", "", "hello"), answer("200 OK", "", "hello")]);
        let mut far = 0;
        assert_eq!(get(&format!("{at}/a"), 5, |n| far = n).unwrap(), b"hello");
        assert_eq!(far, 5);
        assert_eq!(get(&format!("{at}/a"), 5, |_| {}), Err("HTTP 404".into()));
        assert_eq!(get(&format!("{at}/a"), 4, |_| {}), Err("too long".into()));
        assert!(get("http://127.0.0.1:1/a", 5, |_| {}).is_err() && get("nonsense", 5, |_| {}).is_err());
    }
}
