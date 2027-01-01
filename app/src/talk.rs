//! What is told and asked in a small box of Windows, and what needs such an answer.
use crate::settings::Settings;
use std::{os::windows::ffi::OsStrExt, path::Path};
use windows_sys::core::w;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::GetActiveWindow;
use windows_sys::Win32::UI::Shell::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

fn open(text: &str, kind: MESSAGEBOX_STYLE) -> MESSAGEBOX_RESULT {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    // SAFETY: both strings end in zero. If a window of ours is in front, it waits for the answer.
    unsafe { MessageBoxW(GetActiveWindow(), text.as_ptr(), w!("PawsomePointer"), kind | MB_SETFOREGROUND) }
}
pub fn complain(e: &str) { open(e, MB_OK | MB_ICONERROR); }
/// Asks before something is lost. No is the answer that is ready.
pub fn sure(question: &str) -> bool { open(question, MB_YESNO | MB_ICONQUESTION | MB_DEFBUTTON2) == IDYES }

/// Everything is kept next to the program, so it has to be allowed to write there.
pub fn refused(s: &Settings, e: &str) {
    complain(&format!("{e}\n\n{}", s.language.say("PawsomePointer เก็บทุกอย่างไว้ในโฟลเดอร์ของตัวเอง ถ้าเขียนไม่ได้ (เช่นอยู่ใน Program Files) ให้ปิดแล้วย้ายไปโฟลเดอร์อื่น",
        "PawsomePointer keeps everything in its own folder. If it may not write there (in Program Files, for example), quit it and move it to another folder.")));
}

/// Moves a file to the Recycle Bin. On a drive that has none, Windows asks first. Returns whether the file is gone.
pub fn recycle(file: &Path) -> Result<bool, String> {
    let from: Vec<u16> = file.as_os_str().encode_wide().chain([0, 0]).collect();
    // SAFETY: plain data; the list of files ends in two zeros and outlives the call.
    let (failed, stopped) = unsafe {
        let mut job: SHFILEOPSTRUCTW = std::mem::zeroed();
        (job.wFunc, job.pFrom, job.fFlags) = (FO_DELETE, from.as_ptr(), (FOF_ALLOWUNDO | FOF_WANTNUKEWARNING | FOF_NOCONFIRMATION | FOF_SILENT | FOF_NOERRORUI) as u16);
        (SHFileOperationW(&mut job) != 0, job.fAnyOperationsAborted != 0)
    };
    if stopped { Ok(false) } else if failed || file.exists() { Err(file.display().to_string()) } else { Ok(true) }
}
