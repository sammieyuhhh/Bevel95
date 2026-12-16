//! What the real desktop holds, for the classic desktop's icons: the owner's Desktop folder and
//! the public one (Explorer shows both), and whether the Recycle Bin has anything in it. Read on
//! a thread of its own ("desktop items") once a second; when anything changed (a file came,
//! went, was renamed or changed, the Recycle Bin filled or emptied) the new list goes to the
//! desktop window (`crate::desktop::items_ready`). Pictures are read from the shell only for
//! items that are new or changed. Nothing is ever written: this module only reads. How one file
//! becomes an icon is shared with the folder windows (`bevel_winkit::shell`).

use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::ptr::null_mut;
use std::sync::Mutex;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::time::{Duration, Instant};

use bevel_core::desktop_icons::Item;
use bevel_core::theme::Era;
use bevel_winkit::shell::{self, Seen};
use windows_sys::Win32::UI::Shell::{FOLDERID_Desktop, FOLDERID_PublicDesktop, SHQUERYRBINFO, SHQueryRecycleBinW};

use crate::log::log;

/// What was read last: the owner's items and whether the Recycle Bin is full.
pub struct Snapshot {
    pub files: Vec<Item>,
    pub recycle_full: bool,
    /// The hidden items among them (by id: Windows shows hidden items): drawn faded.
    pub hidden: Vec<String>,
}

static LATEST: Mutex<Option<Snapshot>> = Mutex::new(None);
/// A copy of the owner's items for the Desktop toolbar (the desktop takes `LATEST` when it is new).
static BAND: Mutex<Vec<Item>> = Mutex::new(Vec::new());

/// The owner's items as last read, for the Desktop toolbar.
pub fn band_items() -> Vec<Item> {
    BAND.lock().map(|b| b.clone()).unwrap_or_default()
}
static RUNNING: AtomicBool = AtomicBool::new(false);
static STOP: AtomicBool = AtomicBool::new(false);
/// Read again now (Refresh, or a new item made by the desktop's menu).
static AGAIN: AtomicBool = AtomicBool::new(false);

/// How often the folders are looked at.
const EVERY: Duration = Duration::from_millis(1000);

/// Takes what was read last, if it is new since the last call.
pub fn take() -> Option<Snapshot> {
    LATEST.lock().ok()?.take()
}

/// The look the items are read for (`Era::ALL`'s index): each look knew its own kinds of file
/// (`bevel_core::file_kinds`).
static ERA: AtomicU8 = AtomicU8::new(0);

fn era() -> Era {
    Era::ALL.get(usize::from(ERA.load(Ordering::SeqCst))).copied().unwrap_or(Era::Win95)
}

/// Starts reading (once), for as long as the desktop shows; everything is read again (in `era`,
/// the look shown now).
pub fn start(era: Era) {
    // The desktop's file commands log as "desktop" and have the folders read again at once.
    bevel_winkit::file_ops::set_hooks("desktop", read_again);
    ERA.store(Era::ALL.iter().position(|&e| e == era).unwrap_or(0) as u8, Ordering::SeqCst);
    STOP.store(false, Ordering::SeqCst);
    AGAIN.store(true, Ordering::SeqCst);
    if RUNNING.swap(true, Ordering::SeqCst) {
        return;
    }
    if let Err(e) = bevel_winkit::worker::spawn("desktop items", run) {
        RUNNING.store(false, Ordering::SeqCst);
        log(&format!("desktop: could not start reading its items: {e}"));
    }
}

pub fn stop() {
    STOP.store(true, Ordering::SeqCst);
}

/// Reads everything again at once.
pub fn read_again() {
    AGAIN.store(true, Ordering::SeqCst);
}

/// The owner's Desktop folder (where the desktop's New makes things). A live test's scratch copy
/// shows a test folder instead (`test_desktop`).
pub fn desktop_folder() -> Option<PathBuf> {
    test_folder().or_else(|| crate::start_menu::known_folder(&FOLDERID_Desktop))
}

/// A live test's own desktop folder (2026-12-09): `BEVEL95_TEST_DESKTOP` names it, and only a
/// portable copy takes it, only a folder named "Bevel95 test..." that exists. The classic desktop then
/// shows that folder alone (not the person's Desktop folder nor the Public Desktop), and its New,
/// Paste and drops go there, so a live test never touches the person's own icons.
fn test_folder() -> Option<PathBuf> {
    static FOLDER: std::sync::OnceLock<Option<PathBuf>> = std::sync::OnceLock::new();
    FOLDER
        .get_or_init(|| {
            let named = std::env::var_os("BEVEL95_TEST_DESKTOP").map(PathBuf::from);
            let chosen = test_desktop(named, crate::portable_links::portable_folder().is_some()).filter(|p| p.is_dir());
            if chosen.is_some() {
                log("desktop: a live test's own desktop folder is shown (BEVEL95_TEST_DESKTOP, a portable copy)");
            }
            chosen
        })
        .clone()
}

/// The rule of `test_folder`, without the drive: the named folder, if this is a portable copy and
/// the folder's own name begins with "Bevel95 test".
fn test_desktop(named: Option<PathBuf>, portable: bool) -> Option<PathBuf> {
    let named = named.filter(|_| portable)?;
    named.file_name().is_some_and(|n| n.to_string_lossy().starts_with("Bevel95 test")).then_some(named)
}

fn run() {
    // COM for this thread (the shell's icon lists and file information need it).
    bevel_winkit::com::init();
    let mut last: Option<(Vec<Seen>, bool)> = None;
    // Pictures and names already read, by place and time of the last change.
    let mut known: HashMap<(PathBuf, u64), Item> = HashMap::new();
    let mut watches = watch_folders();
    let mut watch_failed = false;
    let mut pace = bevel_core::reread::Pace::default();
    let started = Instant::now();
    let ms = || started.elapsed().as_millis() as u64;
    // This copy's bar, whose start shortcut the classic desktop leaves out, and what was found of
    // each shortcut so far (by place and time of the last change: read once).
    let bar = std::env::current_exe().ok();
    let mut starts: HashMap<(PathBuf, u64), bool> = HashMap::new();
    while !STOP.load(Ordering::SeqCst) {
        // A Desktop folder that cannot be read now (OneDrive busy?) is not an empty desktop:
        // the icons would lose their places. Read again a moment later.
        let Some(mut seen) = list() else {
            std::thread::sleep(Duration::from_millis(500));
            continue;
        };
        if let Some(bar) = &bar {
            let mut found = HashMap::new();
            seen.retain(|s| {
                let key = (s.path.clone(), s.modified);
                let start = starts.get(&key).copied().unwrap_or_else(|| starts_the_bar(s, bar));
                found.insert(key, start);
                !start
            });
            starts = found;
        }
        let full = recycle_full();
        let again = AGAIN.swap(false, Ordering::SeqCst);
        if again || last.as_ref() != Some(&(seen.clone(), full)) {
            let started = Instant::now();
            let mut files = Vec::with_capacity(seen.len());
            let mut fresh = HashMap::new();
            for s in &seen {
                let key = (s.path.clone(), s.modified);
                let item = match known.remove(&key) {
                    Some(item) if !again => item,
                    _ => shell::read_item(s, era()),
                };
                files.push(item.clone());
                fresh.insert(key, item);
            }
            known = fresh;
            let took = started.elapsed().as_millis();
            if took > 500 {
                log(&format!("desktop: reading {} items took {took} ms", files.len()));
            }
            if last.as_ref().map(|(s, _)| s.len()) != Some(seen.len()) {
                log(&format!("desktop: {} items of the owner's", seen.len()));
            }
            if let Ok(mut band) = BAND.lock() {
                let changed = band.len() != files.len() || band.iter().zip(&files).any(|(a, b)| a.id != b.id || a.name != b.name);
                band.clone_from(&files);
                if changed {
                    crate::bar::desktop_items_changed();
                }
            }
            if let Ok(mut latest) = LATEST.lock() {
                let hidden = seen.iter().filter(|s| s.hidden()).map(|s| s.path.to_string_lossy().into_owned()).collect();
                *latest = Some(Snapshot { files, recycle_full: full, hidden });
            }
            crate::desktop::items_ready();
            last = Some((seen, full));
        }
        // Read again when Windows says one of the two desktop folders changed, else after a
        // while (the Recycle Bin's full or empty picture follows a delete made elsewhere within
        // `BACKSTOP`); without Windows' word (a folder it cannot watch), every second as before
        // (the audit of 2026-12-02, finding 8).
        // At most one reading a second however many changes come (`bevel_core::reread`: a
        // download written to the Desktop sends a storm of them); a watch that fails is dropped
        // for good and the folders are read by time (the review of 2026-12-03, B2).
        pace.read_at(ms());
        if watches.len() != watched() && !watch_failed {
            watches = watch_folders();
        }
        loop {
            if STOP.load(Ordering::SeqCst) || AGAIN.load(Ordering::SeqCst) {
                break;
            }
            for w in &mut watches {
                match w.look() {
                    bevel_winkit::change_watch::Change::Changed => pace.changed_at(ms()),
                    bevel_winkit::change_watch::Change::Failed => watch_failed = true,
                    bevel_winkit::change_watch::Change::Nothing => {}
                }
            }
            if watch_failed && !watches.is_empty() {
                log("desktop: Windows stopped watching a desktop folder; it is read by time");
                watches.clear();
            }
            let every = if watches.len() == watched() { BACKSTOP } else { EVERY };
            if pace.due(ms(), every.as_millis() as u64) {
                break;
            }
            std::thread::sleep(Duration::from_millis(50));
        }
    }
    RUNNING.store(false, Ordering::SeqCst);
}

/// How long the desktop waits between readings while Windows watches both its folders.
const BACKSTOP: Duration = Duration::from_secs(5);
/// The folders watched: the owner's Desktop and the Public Desktop.
/// (A live test's own desktop folder alone: one.)
fn watched() -> usize {
    if test_folder().is_some() { 1 } else { 2 }
}

/// Windows' watches on the two desktop folders (fewer when one cannot be watched).
fn watch_folders() -> Vec<bevel_winkit::change_watch::ChangeWatch> {
    let public = if test_folder().is_some() { None } else { crate::start_menu::known_folder(&windows_sys::Win32::UI::Shell::FOLDERID_PublicDesktop) };
    [desktop_folder(), public]
        .into_iter()
        .flatten()
        .filter_map(|f| bevel_winkit::change_watch::ChangeWatch::new(&f))
        .collect()
}

/// Everything in the two desktop folders that Windows' two switches show (`shell::list_folder`,
/// `bevel_core::hidden`), in the order of their paths. `None` if the owner's Desktop folder could
/// not be read.
fn list() -> Option<Vec<Seen>> {
    let mut out = Vec::new();
    let public = if test_folder().is_some() { None } else { crate::start_menu::known_folder(&FOLDERID_PublicDesktop) };
    let folders = [desktop_folder(), public];
    for (n, dir) in folders.into_iter().enumerate() {
        let Some(dir) = dir else { continue };
        match shell::list_folder(&dir) {
            Some((seen, _)) => out.extend(seen),
            None if n == 0 => return None,
            None => {}
        }
    }
    out.sort_by(|a, b| a.path.cmp(&b.path));
    Some(out)
}

/// Whether the desktop item `s` is a shortcut that starts this copy's bar `bar` (its target that
/// very program, with no argument or only the portable flag: `own_shortcuts::starts_the_bar`). It
/// starts what already runs, so the classic desktop leaves it out (the owner, 2026-12-03: "I don't
/// think we need the Bevel95 icon on the simulated desktops"), in every look; it stays on Windows'
/// own desktop and in the folder windows, and nothing is written about it. Decided by what the
/// shortcut does, never by its name: the exit shortcut (`--restore`) stays. COM must be usable here.
fn starts_the_bar(s: &Seen, bar: &Path) -> bool {
    !s.folder
        && s.path.extension().is_some_and(|e| e.eq_ignore_ascii_case("lnk"))
        && crate::install::link_to(&s.path, bar).is_some_and(|args| bevel_core::own_shortcuts::starts_the_bar(&args))
}

/// Whether the Recycle Bin (of every drive) holds anything.
fn recycle_full() -> bool {
    let mut info = SHQUERYRBINFO { cbSize: size_of::<SHQUERYRBINFO>() as u32, ..Default::default() };
    // SAFETY: a correctly sized out-struct; a null root means every drive.
    unsafe { SHQueryRecycleBinW(null_mut(), &mut info) == 0 && info.i64NumItems > 0 }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::fs;

    /// A live test's own desktop folder only in a portable copy and only by a "Bevel95 test" name.
    #[test]
    fn a_tests_desktop_folder_is_taken_only_so() {
        let named = || Some(PathBuf::from(r"C:\scratch\Bevel95 test desktop"));
        assert_eq!(test_desktop(named(), true), named());
        assert_eq!(test_desktop(named(), false), None, "never in the installed copy");
        assert_eq!(test_desktop(Some(PathBuf::from(r"C:\Users\Someone\Desktop")), true), None, "never another folder");
        assert_eq!(test_desktop(None, true), None);
    }

    /// The classic desktop leaves out the shortcut that starts this copy's bar (no argument, or only
    /// the portable flag), whatever its name, and keeps the exit shortcut, a shortcut to the bar
    /// with another argument, one to another copy's bevel95.exe or another program, a folder named
    /// like a shortcut, and a file. All on a scratch folder (never the person's desktop).
    #[test]
    fn the_start_shortcut_is_left_out_and_the_exit_shortcut_is_not() {
        crate::audio::init();
        let root = std::env::temp_dir().join(format!("bevel95-desktop-items-start-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let (desktop, copy, other_copy) = (root.join("Desktop"), root.join("Copy"), root.join("Other"));
        for d in [&desktop, &copy, &other_copy] {
            fs::create_dir_all(d).unwrap();
        }
        let bar = copy.join("bevel95.exe");
        fs::write(&bar, b"MZ this copy").unwrap();
        let other_bar = other_copy.join("bevel95.exe");
        fs::write(&other_bar, b"MZ another copy").unwrap();
        let notepad = root.join("notepad.exe");
        fs::write(&notepad, b"MZ").unwrap();
        let link = |name: &str, target: &Path, args: &str| {
            crate::install::save_shortcut(&desktop.join(name), target, args, "test", &root).unwrap();
        };
        link("Bevel95.lnk", &bar, "");
        link("Renamed by the person.lnk", &bar, "");
        link("Portable start.lnk", &bar, "--portable-copy");
        link("Exit Bevel95 - Return to Windows 11.lnk", &bar, "--restore");
        link("Restore Windows taskbar.lnk", &bar, "--restore");
        link("Setup.lnk", &bar, "--setup");
        link("Another copy.lnk", &other_bar, "");
        link("Notepad.lnk", &notepad, "");
        fs::create_dir_all(desktop.join("Folder.lnk")).unwrap();
        fs::write(desktop.join("Bevel95 note.doc"), b"a note").unwrap();

        let (seen, _) = bevel_winkit::shell::list_folder(&desktop).unwrap();
        let mut left_out: Vec<String> = seen.iter().filter(|s| starts_the_bar(s, &bar)).map(|s| s.path.file_name().unwrap().to_string_lossy().into_owned()).collect();
        left_out.sort();
        assert_eq!(left_out, ["Bevel95.lnk", "Portable start.lnk", "Renamed by the person.lnk"]);
        assert_eq!(seen.len(), 10, "everything is listed (a folder window shows them all)");
        let _ = fs::remove_dir_all(&root);
    }
}
