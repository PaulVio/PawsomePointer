//! Start with Windows: one value in the registry of this user, which needs no administrator.
use std::{env, ptr::null_mut};
use windows_sys::core::w;
use windows_sys::Win32::Foundation::ERROR_SUCCESS;
use windows_sys::Win32::System::Registry::*;

const RUN: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Run");
/// Where Windows itself keeps what was switched off in its settings or the task manager.
const APPROVED: *const u16 = w!("Software\\Microsoft\\Windows\\CurrentVersion\\Explorer\\StartupApproved\\Run");
const NAME: *const u16 = w!("PawsomePointer");

/// This program, in quotes and with a zero at the end.
fn command() -> Vec<u16> { format!("\"{}\"\0", env::current_exe().unwrap_or_default().display()).encode_utf16().collect() }

/// Whether Windows starts this very copy.
pub fn is_on() -> bool {
    let (mut text, mut bytes) = ([0u16; 1024], 2048u32);
    // SAFETY: the size of the buffer is passed along; RRF_RT_REG_SZ makes sure of the zero at the end.
    let found = unsafe { RegGetValueW(HKEY_CURRENT_USER, RUN, NAME, RRF_RT_REG_SZ, null_mut(), text.as_mut_ptr().cast(), &mut bytes) } == ERROR_SUCCESS;
    found && text.starts_with(&command()) && !is_switched_off()
}
fn is_switched_off() -> bool {
    let (mut value, mut bytes) = ([0u8; 12], 12u32);
    // SAFETY: the size of the buffer is passed along.
    let found = unsafe { RegGetValueW(HKEY_CURRENT_USER, APPROVED, NAME, RRF_RT_REG_BINARY, null_mut(), value.as_mut_ptr().cast(), &mut bytes) } == ERROR_SUCCESS;
    found && value[0] & 1 == 1 // 2 is on, 3 is off, and the time of it follows
}

/// The error is the number Windows gives.
pub fn set(on: bool) -> Result<(), u32> {
    let text = command();
    // SAFETY: the length is that of the string, in bytes.
    let e = unsafe {
        RegDeleteKeyValueW(HKEY_CURRENT_USER, APPROVED, NAME); // chosen anew, or gone; usually there is none
        if on { RegSetKeyValueW(HKEY_CURRENT_USER, RUN, NAME, REG_SZ, text.as_ptr().cast(), text.len() as u32 * 2) }
        else { RegDeleteKeyValueW(HKEY_CURRENT_USER, RUN, NAME) }
    };
    if e == ERROR_SUCCESS { Ok(()) } else { Err(e) }
}
