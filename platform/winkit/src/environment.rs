//! A Bevel95 program's environment, which everything it starts inherits, kept as Explorer keeps its
//! own (GitHub issue 82; the rules are `bevel_core::launch`'s): what must not reach the person's
//! programs is taken out as the program starts (`leave_out`), and a change Windows announces
//! (WM_SETTINGCHANGE "Environment": an installer adding a folder to PATH or setting a variable) is
//! taken in as Explorer takes it in (`heard_change`), so a program started from the bar after an
//! install finds what the install set, as one started from Windows does.
//!
//! Windows' environment for the person is read with CreateEnvironmentBlock (the registry's, nothing
//! inherited), off every window's thread. The log names no variable and no value of the person's.

use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, Ordering};

use crate::log::log;
use crate::util::wide;

/// Windows' environment for the person when this program started (or at the last change heard):
/// what a change is measured against. `None` until read (a moment after the start).
static BEFORE: Mutex<Option<Vec<(String, String)>>> = Mutex::new(None);
/// A change heard and not yet taken in (one reading for the many windows that hear it).
static PENDING: AtomicBool = AtomicBool::new(false);

/// Takes `bevel_core::launch::LEFT_OUT` out of this program's environment, and reads Windows' own
/// for the person on a thread of its own (what a later change is measured against). Called once,
/// first thing at every Bevel95 program's start (`shell::start_in_profile`), before its threads.
pub fn leave_out() {
    let mut taken = Vec::new();
    for name in bevel_core::launch::LEFT_OUT {
        if std::env::var_os(name).is_some() {
            let w = wide(name);
            // SAFETY: a null-terminated name; a null value takes the variable out. Windows guards its
            // environment block itself; no other thread of this program runs yet.
            if unsafe { windows_sys::Win32::System::Environment::SetEnvironmentVariableW(w.as_ptr(), std::ptr::null()) } != 0 {
                taken.push(name);
            }
        }
    }
    if !taken.is_empty() {
        // (Bevel95's own fixed names, never a value.)
        log(&format!("environment: {} taken out of what this program hands on (Explorer's own programs do not get it)", taken.join(", ")));
    }
    let spawned = crate::worker::spawn("environment reading", || {
        if let Some(now) = windows_own() {
            let mut before = BEFORE.lock().unwrap_or_else(|e| e.into_inner());
            if before.is_none() {
                *before = Some(now);
            }
        }
    });
    if let Err(e) = spawned {
        log(&format!("environment: Windows' own could not be read ({e}); a change announced later is not taken in"));
    }
}

/// Whether WM_SETTINGCHANGE's `wparam` and `lparam` announce a change of the environment (lparam
/// names "Environment"; at most 64 characters read).
pub fn is_notice(wparam: usize, lparam: isize) -> bool {
    if wparam != 0 || lparam == 0 {
        return false;
    }
    let want: Vec<u16> = "Environment".encode_utf16().collect();
    // SAFETY: WM_SETTINGCHANGE's lParam is null or a null-terminated string; reading stops at its end
    // or one past the word compared.
    unsafe {
        let p = lparam as *const u16;
        for (i, &c) in want.iter().enumerate() {
            if *p.add(i) != c {
                return false;
            }
        }
        *p.add(want.len()) == 0
    }
}

/// Windows announced a change of the person's environment: taken in on a thread of its own (once,
/// however many of this program's windows heard it).
pub fn heard_change() {
    if PENDING.swap(true, Ordering::SeqCst) {
        return;
    }
    let spawned = crate::worker::spawn("environment change", || {
        // The other windows' copies of the notice come in the same moment.
        std::thread::sleep(std::time::Duration::from_millis(100));
        PENDING.store(false, Ordering::SeqCst);
        take_in();
    });
    if let Err(e) = spawned {
        PENDING.store(false, Ordering::SeqCst);
        log(&format!("environment: a change could not be taken in ({e})"));
    }
}

/// The change measured against `BEFORE` and carried out (`bevel_core::launch::on_notice`).
fn take_in() {
    let Some(now) = windows_own() else {
        log("environment: Windows announced a change; its environment could not be read, nothing taken in");
        return;
    };
    let mut before = BEFORE.lock().unwrap_or_else(|e| e.into_inner());
    let Some(was) = before.as_ref() else {
        // (Not read yet: from now on a change is measured against this.)
        *before = Some(now);
        log("environment: Windows announced a change before its environment was first read; nothing taken in");
        return;
    };
    let current: Vec<(String, String)> = std::env::vars_os().map(|(n, v)| (n.to_string_lossy().into_owned(), v.to_string_lossy().into_owned())).collect();
    let changes = bevel_core::launch::on_notice(&current, was, &now);
    let mut done = 0;
    for (name, value) in &changes {
        let n = wide(name);
        let v = value.as_deref().map(wide);
        // SAFETY: null-terminated strings (a null value takes the variable out); Windows guards its
        // environment block against the other threads.
        if unsafe { windows_sys::Win32::System::Environment::SetEnvironmentVariableW(n.as_ptr(), v.as_ref().map_or(std::ptr::null(), |v| v.as_ptr())) } != 0 {
            done += 1;
        }
    }
    *before = Some(now);
    log(&format!("environment: Windows announced a change; {done} of {} variable changes taken in for the programs started from now on", changes.len()));
}

/// Windows' environment for the person as the registry has it now (CreateEnvironmentBlock, nothing
/// inherited): what Explorer builds the environment of the programs it starts from. `None` when it
/// cannot be read.
pub fn windows_own() -> Option<Vec<(String, String)>> {
    use windows_sys::Win32::Foundation::{CloseHandle, HANDLE};
    use windows_sys::Win32::Security::{TOKEN_DUPLICATE, TOKEN_IMPERSONATE, TOKEN_QUERY};
    use windows_sys::Win32::System::Environment::{CreateEnvironmentBlock, DestroyEnvironmentBlock};
    use windows_sys::Win32::System::Threading::{GetCurrentProcess, OpenProcessToken};
    let mut token: HANDLE = std::ptr::null_mut();
    // SAFETY: this process's own token, opened to read (CreateEnvironmentBlock needs query, duplicate
    // and impersonate access to fill in the person's name and domain) and closed below.
    if unsafe { OpenProcessToken(GetCurrentProcess(), TOKEN_QUERY | TOKEN_DUPLICATE | TOKEN_IMPERSONATE, &mut token) } == 0 {
        return None;
    }
    let mut block: *mut core::ffi::c_void = std::ptr::null_mut();
    // SAFETY: a valid token and out-pointer; the block is read up to its double null and destroyed.
    let list = unsafe {
        let made = CreateEnvironmentBlock(&mut block, token, 0) != 0 && !block.is_null();
        CloseHandle(token);
        if !made {
            return None;
        }
        let mut list = Vec::new();
        let mut p = block as *const u16;
        loop {
            let len = (0..).take_while(|&i| *p.add(i) != 0).count();
            if len == 0 {
                break;
            }
            let entry = String::from_utf16_lossy(std::slice::from_raw_parts(p, len));
            // (A name may begin with "=": the drives' working folders.)
            if let Some(at) = entry.char_indices().skip(1).find(|&(_, c)| c == '=').map(|(i, _)| i) {
                list.push((entry[..at].to_string(), entry[at + 1..].to_string()));
            }
            p = p.add(len + 1);
        }
        DestroyEnvironmentBlock(block);
        list
    };
    Some(list)
}
