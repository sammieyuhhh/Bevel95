//! The one way Bevel95 starts something for the person (GitHub issue 82, 2026-12-19): the Start
//! menu, Quick Launch, Windows 7's pinned slots and new copies of a running program, Quick Search,
//! the Jump Lists, the desktop's icons, the folder windows, Run and "Run as administrator" all start
//! a program, document or place here, as Windows' Explorer starts it (`bevel_core::launch`):
//!
//! - the working folder by Explorer's rules (`folder_for`; a shortcut's "Start in" is applied by
//!   Windows over the folder handed to it, measured);
//! - the environment Explorer's own programs get: this program's, from which `environment` took out
//!   what Explorer's programs do not have and into which it takes Windows' announced changes;
//! - ShellExecuteEx with the window shown as asked, on the screen of the pointer (Explorer names the
//!   screen too), no handles handed on (ShellExecute hands none), no job of Bevel95's (it makes none).

use std::path::{Path, PathBuf};
use std::ptr::null;

use windows_sys::Win32::Foundation::{GetLastError, HWND};
use windows_sys::Win32::UI::Shell::{SEE_MASK_FLAG_NO_UI, SEE_MASK_HMONITOR, SEE_MASK_NOASYNC, SHELLEXECUTEINFOW, ShellExecuteExW};
use windows_sys::Win32::UI::WindowsAndMessaging::SW_SHOWNORMAL;

use crate::util::wide;

/// Where the started item's working folder comes from.
#[derive(Clone, Copy, Debug)]
pub enum Folder<'a> {
    /// Decided here by Explorer's rules (`folder_for` with nothing shown): the Start menu, Quick
    /// Launch, the 7 bar, Quick Search, a Jump List.
    Decide,
    /// Opened from this folder shown (a folder window, the desktop): Explorer's folder view.
    ShownIn(&'a Path),
    /// Given by the caller as it is (Run's: the person's own folder, as Windows' Run box starts it).
    Given(&'a Path),
    /// None handed to Windows: the started program gets this program's working folder (the
    /// person's own: `shell::start_in_profile`), or a shortcut's "Start in".
    Keep,
}

impl<'a> Folder<'a> {
    /// `Given` when there is a folder, else `Keep`.
    pub fn given_or_keep(dir: Option<&'a Path>) -> Self {
        dir.map_or(Folder::Keep, Folder::Given)
    }
}

/// One start.
#[derive(Clone, Copy, Debug)]
pub struct Open<'a> {
    /// What is started: a whole path, a shortcut, a name, a shell place or an address.
    pub target: &'a str,
    /// Its arguments, if any.
    pub args: Option<&'a str>,
    /// ShellExecute's verb ("open", "runas", ...); `None`: the item's default command.
    pub verb: Option<&'a str>,
    /// Its working folder.
    pub folder: Folder<'a>,
    /// How its window shows (SW_SHOWNORMAL, Run's minimized start).
    pub show: i32,
    /// Waits until Windows has started it (SEE_MASK_NOASYNC): from a thread that ends right after,
    /// or one that must know whether a prompt was answered.
    pub wait: bool,
    /// The window Windows' messages and prompts come in front of.
    pub owner: HWND,
    /// No error box of Windows' on a failure (SEE_MASK_FLAG_NO_UI, what ShellExecute did for every
    /// start before 2026-12-19: measured, a missing file came back as error 2 without a box); the
    /// failure is logged by the caller. Off for the verbs' starts, as before (Windows' own words).
    pub quiet: bool,
}

impl<'a> Open<'a> {
    /// `target` with the verb "open", its folder by Explorer's rules, shown normally, not waited for,
    /// quiet.
    pub fn new(target: &'a str) -> Self {
        Open { target, args: None, verb: Some("open"), folder: Folder::Decide, show: SW_SHOWNORMAL, wait: false, owner: std::ptr::null_mut(), quiet: true }
    }
}

/// Starts it. `Err`: Windows' error number (ERROR_CANCELLED when the person declined a prompt).
/// Reads a shortcut to decide its folder (COM is made usable on this thread): a shortcut on a place
/// that does not answer holds the caller as ShellExecute itself would.
pub fn open(o: &Open) -> Result<(), u32> {
    crate::com::init();
    let folder = match o.folder {
        Folder::Decide => folder_for(o.target, None),
        Folder::ShownIn(shown) => folder_for(o.target, Some(shown)),
        Folder::Given(given) => Some(given.to_path_buf()),
        Folder::Keep => None,
    };
    let file = wide(o.target);
    let verb = o.verb.map(wide);
    let args = o.args.filter(|a| !a.is_empty()).map(wide);
    let dir = folder.as_ref().map(|d| wide(&d.to_string_lossy()));
    let mut info = SHELLEXECUTEINFOW {
        cbSize: size_of::<SHELLEXECUTEINFOW>() as u32,
        fMask: SEE_MASK_HMONITOR | if o.wait { SEE_MASK_NOASYNC } else { 0 } | if o.quiet { SEE_MASK_FLAG_NO_UI } else { 0 },
        hwnd: o.owner,
        lpVerb: verb.as_ref().map_or(null(), |v| v.as_ptr()),
        lpFile: file.as_ptr(),
        lpParameters: args.as_ref().map_or(null(), |a| a.as_ptr()),
        lpDirectory: dir.as_ref().map_or(null(), |d| d.as_ptr()),
        nShow: o.show,
        ..Default::default()
    };
    info.Anonymous.hMonitor = pointer_screen();
    // SAFETY: a correctly sized structure whose strings live until the call returns.
    if unsafe { ShellExecuteExW(&mut info) } != 0 {
        Ok(())
    } else {
        // SAFETY: a plain query, right after the call.
        Err(unsafe { GetLastError() })
    }
}

/// The working folder for `target` by Explorer's rules (`bevel_core::launch::folder`), `shown_in`
/// the folder it was opened from if any; a shortcut started from anywhere else is read for its
/// target (only read: nothing is resolved). `None` for a folder that is not there. COM must be
/// usable on this thread.
pub fn folder_for(target: &str, shown_in: Option<&Path>) -> Option<PathBuf> {
    use bevel_core::launch::LinkTarget;
    let read = (shown_in.is_none() && bevel_core::folder::shortcut::is_shortcut(target) && bevel_core::launch::is_whole_path(target))
        .then(|| link_path_within(target, crate::elevate::MENU_PATIENCE));
    let points = match &read {
        None => LinkTarget::NotALink,
        Some(Some(path)) => LinkTarget::Path(path),
        Some(None) => LinkTarget::Unknown,
    };
    let bevel = own_folders();
    let bevel: Vec<String> = bevel.iter().map(|b| b.to_string_lossy().into_owned()).collect();
    let bevel: Vec<&str> = bevel.iter().map(String::as_str).collect();
    let shown = shown_in.map(|s| s.to_string_lossy().into_owned());
    let dir = bevel_core::launch::folder(target, shown.as_deref(), points, &bevel)?;
    let dir = PathBuf::from(dir);
    dir.is_dir().then_some(dir)
}

/// The path the shortcut `link` points at, read on a thread of its own and waited for at most
/// `patience` (a start from the bar's thread must never wait on a shortcut on a place that does not
/// answer; the review of 2026-12-19): `None` when it cannot be read, has no path or took longer (its
/// thread ends by itself later; Windows' own rule then decides the folder).
fn link_path_within(link: &str, patience: std::time::Duration) -> Option<String> {
    let (tx, rx) = std::sync::mpsc::channel();
    let link = link.to_string();
    let spawned = crate::worker::spawn("start shortcut reading", move || {
        // An empty drive fails the reading instead of bringing up Windows' "no disk" box.
        // SAFETY: a plain setting of this thread; the old mode is not needed.
        unsafe {
            windows_sys::Win32::System::Diagnostics::Debug::SetThreadErrorMode(windows_sys::Win32::System::Diagnostics::Debug::SEM_FAILCRITICALERRORS, std::ptr::null_mut())
        };
        crate::com::init();
        let path = match crate::shortcut::link_target(&link) {
            Some(crate::shortcut::Link::Path { path, .. }) => Some(path),
            _ => None,
        };
        let _ = tx.send(path);
    });
    if spawned.is_err() {
        return None;
    }
    rx.recv_timeout(patience).ok().flatten()
}

/// Bevel95's own folders: the installed copy's and this program's copy's, each with its `programs`.
pub fn own_folders() -> Vec<PathBuf> {
    let exe_dir = std::env::current_exe().ok().and_then(|e| e.parent().map(Path::to_path_buf));
    let root = exe_dir.map(|d| if d.file_name().is_some_and(|n| n.eq_ignore_ascii_case("programs")) { d.parent().map_or(d.clone(), Path::to_path_buf) } else { d });
    let installed = crate::log::installed_dir();
    let mut bevel = vec![installed.join("programs"), installed];
    if let Some(root) = root {
        bevel.push(root.join("programs"));
        bevel.push(root);
    }
    bevel
}

/// The screen under the pointer, where Windows shows what starts (as Explorer names the screen of
/// the click).
fn pointer_screen() -> windows_sys::Win32::Foundation::HANDLE {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{MONITOR_DEFAULTTOPRIMARY, MonitorFromPoint};
    let mut at = POINT::default();
    // SAFETY: plain queries with a valid out-pointer.
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::GetCursorPos(&mut at);
        MonitorFromPoint(at, MONITOR_DEFAULTTOPRIMARY) as _
    }
}
