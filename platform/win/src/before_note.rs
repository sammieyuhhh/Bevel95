//! "Before you start": the note a portable copy shows at its first start, before anything else
//! (`bevel_core::before_note`; decisions.md, "Bevel95 Setup", the note before anything else). The
//! installer shows the same words as its first page; an installed copy never shows this window.
//!
//! `main` asks `at_start` right before the bar would start (after the data folder is decided, the
//! copy checked and the art file read: each of those ends the program writing nothing when it
//! fails), before Windows' taskbar is touched, before the bar, the desktop, the watcher, the
//! keyboard hook or any companion, and before any file is written. While the note is up the log's
//! lines are held in memory (`log::hold_lines`). Cancel (also Esc, the title's X, Alt+F4, the
//! window closed in any other way) ends the program with nothing written: no settings.txt change,
//! no log, no folder. Continue writes the line `start_note = seen` into the copy's settings.txt
//! (`state_file::change_settings`, which writes only a settings.txt with Bevel95's mark), then the
//! held lines, and the start goes on as before (the welcome follows).

use std::cell::Cell;
use std::path::{Path, PathBuf};

use bevel_core::before_note::{self, Facts, NoteWindow, Part};
use bevel_core::kit::Form;
use bevel_core::scale::{Scale, scale_for_dpi};
use bevel_core::theme::Depth;
use bevel_winkit::state_file::{self, Read};

use crate::kit::{self, Hosted, Kind};
use crate::log;
use crate::util::{rect_h, rect_w, wide};

/// What the person answered.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Answer {
    Continue,
    Cancel,
}

thread_local! {
    /// The answer, once a button was chosen (None: the window went without one, as Cancel).
    static ANSWER: Cell<Option<Answer>> = const { Cell::new(None) };
}

/// The window, while it is open.
pub struct NoteHost {
    form: NoteWindow,
}

impl Hosted for NoteHost {
    type F = NoteWindow;
    fn form(&self) -> &NoteWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut NoteWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        ANSWER.with(|a| a.set(Some(if part == Part::Continue { Answer::Continue } else { Answer::Cancel })));
        kit::close::<NoteHost>();
    }
    /// Alt+F4: as Cancel.
    fn request_close() {
        Self::activate(Part::Cancel);
    }
}

/// The portable copy's settings.txt, when this run keeps its data in a portable copy's folder.
fn portable_settings() -> Option<PathBuf> {
    match log::home() {
        log::Home::Portable(dir) if log::is_portable_run() => Some(dir.join("settings.txt")),
        _ => None,
    }
}

/// This start's facts. `flagged`: the start carried `--portable-copy` (a program of the copy started
/// it); `args`: its arguments without that flag. Reads settings.txt only, logs nothing.
pub fn facts(flagged: bool, args: &[String]) -> Facts {
    let settings = portable_settings();
    let text = settings.as_deref().map(state_file::read);
    let (first_start, seen) = match &text {
        Some(Read::Text(t)) => (bevel_core::welcome::wanted(Some(t)), before_note::seen(t)),
        Some(Read::Missing) => (bevel_core::welcome::wanted(None), false),
        Some(Read::Unreadable(_)) | None => (false, false),
    };
    Facts {
        plain_start: args.is_empty(),
        flagged,
        portable: settings.is_some(),
        first_start,
        seen,
        no_setup: std::env::var_os("BEVEL95_NO_SETUP").is_some(),
        setup_test: std::env::var_os("BEVEL95_SETUP_TEST").is_some(),
    }
}

/// When the note will show at this start: from now until its answer no line reaches the log's file
/// (also a line the copy check writes before it; a start that ends before the note, refused by the
/// copy check or for want of its art file, so writes no line either).
pub fn hold_log_if_shown(facts: &Facts) {
    if before_note::shows(facts) {
        log::hold_lines();
    }
}

/// The note at this start, when `facts` say so. True: the start goes on (no note, or Continue);
/// false: Cancel, and the program must end at once (nothing was written).
pub fn at_start(facts: &Facts) -> bool {
    if !before_note::shows(facts) {
        return true;
    }
    let Some(path) = portable_settings() else {
        log::write_held();
        return true;
    };
    log::hold_lines();
    let answer = ask();
    let go_on = settle(answer, &path);
    if go_on {
        log::write_held();
        log::log("before you start: the note was shown; Continue (settings.txt: start_note = seen)");
    } else {
        log::drop_held();
    }
    go_on
}

/// After the answer: Continue writes the line that the note was seen into the copy's settings.txt
/// (only a file with Bevel95's mark is ever written; a write that fails is logged and the start goes
/// on: the note then shows again at the next start) and says go on; Cancel writes nothing.
fn settle(answer: Answer, settings: &Path) -> bool {
    match answer {
        Answer::Cancel => false,
        Answer::Continue => {
            if let Err(e) = state_file::change_settings(settings, before_note::with_seen)
                && !state_file::already_logged(&e)
            {
                log::log(&format!("before you start: settings.txt could not be written ({e}); the note shows again at the next start"));
            }
            true
        }
    }
}

/// Shows the note and waits for the answer: in the look the welcome opens in at a first start
/// (Windows 98, True Color), at the screen's size (lowered to the largest whole size at which it
/// fits the main screen's work area), centered there, with a button on Windows' taskbar (still
/// Windows' own now) and in Alt+Tab, so it cannot get lost. If the window cannot be made, Windows'
/// own message box says the same with OK and Cancel.
fn ask() -> Answer {
    bevel_winkit::look::dpi_aware();
    let (work, dpi) = bevel_winkit::look::main_screen();
    let era = bevel_core::welcome::START_ERA;
    let at_one = bevel_winkit::look::for_look(era, Depth::TrueColor, Scale::whole(1));
    let mut probe = NoteWindow::new(era);
    probe.layout(&at_one.fonts());
    let n = before_note::size_that_fits(probe.size(), scale_for_dpi(dpi), rect_w(&work), rect_h(&work));
    let look = bevel_winkit::look::for_look(era, Depth::TrueColor, Scale::whole(n));
    let kind = Kind::Program { small: Some(bevel_core::bevel_icon::icon(16)), big: Some(bevel_core::bevel_icon::icon(32)) };
    ANSWER.with(|a| a.set(None));
    let opened = kit::open_as(kind, NoteHost { form: NoteWindow::new(era) }, look, |w, h| {
        let x = work.left + (rect_w(&work) - w) / 2;
        let y = work.top + (rect_h(&work) - h) / 2;
        (x.min(work.right - w).max(work.left), y.min(work.bottom - h).max(work.top))
    });
    if opened.is_none() {
        // (`CreateWindowExW`'s failure is logged where it failed, held with the rest.)
        return ask_plainly();
    }
    kit::run_until_closed::<NoteHost>();
    ANSWER.with(Cell::take).unwrap_or(Answer::Cancel)
}

/// Windows' own message box with the note's words, OK and Cancel (OK the default).
fn ask_plainly() -> Answer {
    use windows_sys::Win32::UI::WindowsAndMessaging::{IDOK, MB_ICONINFORMATION, MB_OKCANCEL, MB_SETFOREGROUND, MessageBoxW};
    let text = wide(&before_note::start_text());
    let title = wide(before_note::START_TITLE);
    // SAFETY: null-terminated strings; no owner window.
    let answer = unsafe { MessageBoxW(std::ptr::null_mut(), text.as_ptr(), title.as_ptr(), MB_OKCANCEL | MB_ICONINFORMATION | MB_SETFOREGROUND) };
    if answer == IDOK { Answer::Continue } else { Answer::Cancel }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every file of a folder with its size and contents.
    fn listing(dir: &Path) -> Vec<(String, Vec<u8>)> {
        let mut all: Vec<(String, Vec<u8>)> = std::fs::read_dir(dir)
            .unwrap()
            .map(|e| {
                let e = e.unwrap();
                let bytes = if e.path().is_file() { std::fs::read(e.path()).unwrap() } else { b"(a folder)".to_vec() };
                (e.file_name().to_string_lossy().into_owned(), bytes)
            })
            .collect();
        all.sort();
        all
    }

    /// A fresh portable copy's folder (the zip's settings.txt, a program file): Cancel leaves it as it
    /// was, byte for byte, nothing added; Continue adds the one line to settings.txt and nothing else,
    /// after which the note no longer shows, and the welcome still does.
    #[test]
    fn cancel_writes_nothing_and_continue_writes_one_line() {
        let dir = std::env::temp_dir().join(format!("Bevel95 test before note {}", std::process::id()));
        let _ = std::fs::remove_dir_all(&dir);
        std::fs::create_dir_all(dir.join("programs")).unwrap();
        let path = dir.join("settings.txt");
        std::fs::write(&path, bevel_core::welcome::portable_file()).unwrap();
        std::fs::write(dir.join("bevel95.exe"), b"bar").unwrap();
        let before = listing(&dir);
        assert!(!settle(Answer::Cancel, &path), "Cancel: the program ends");
        assert_eq!(listing(&dir), before, "Cancel changed nothing in the folder");
        assert!(settle(Answer::Continue, &path), "Continue: the start goes on");
        let after = listing(&dir);
        assert_eq!(after.len(), before.len(), "no file added (no log, no temporary file left)");
        let text = std::fs::read_to_string(&path).unwrap();
        assert_eq!(text, before_note::with_seen(&bevel_core::welcome::portable_file()));
        assert!(before_note::seen(&text) && bevel_core::welcome::wanted(Some(&text)));
        let fresh = Facts { plain_start: true, portable: true, first_start: true, ..Facts::default() };
        assert!(!before_note::shows(&Facts { seen: before_note::seen(&text), ..fresh }), "not again for this copy");
        let _ = std::fs::remove_dir_all(&dir);
    }

    /// The order in `main`: the facts are read after the data folder is decided, and the note comes
    /// before the bar's panic hook and its start (so before Windows' taskbar is touched, before the
    /// watcher, the keyboard hook, the desktop and every companion), only in the plain start's arm,
    /// once Setup and the art file let the start go on.
    #[test]
    fn the_note_comes_before_the_bar_starts() {
        let main = include_str!("main.rs");
        let at = |what: &str| main.find(what).unwrap_or_else(|| panic!("main.rs has no {what}"));
        let decided = at("if !log::decide_at_start(&mut args, unflagged)");
        let facts = at("let note = before_note::facts(");
        let asked = at("if !before_note::at_start(&note)");
        let setup = at("if !install::setup(!args.is_empty())");
        let art = at("if !art_ready(art) {");
        let hook = at("install_panic_hook();\n            let code = bar::run();");
        assert!(decided < facts && facts < setup && setup < art && art < asked && asked < hook, "{decided} {facts} {setup} {art} {asked} {hook}");
        // The bar's other start (a Restart's --after) never shows it.
        let after_arm = at("Some(\"--after\") => {");
        assert!(asked < after_arm);
    }
}
