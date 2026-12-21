//! The programs started most often through Bevel95's Start menu and Quick Search (brief 112), for
//! Windows XP's Start menu: `often.txt` in Bevel95's data folder, read and written whole through
//! `state_file` (never replaced unread). It keeps only programs' names and their shortcuts; nothing
//! of it is ever logged. It starts empty.

use bevel_core::language::{self, Language, tr};
use bevel_core::xp_start::{often_counted, often_top};

use crate::log::data_dir;

fn path() -> std::path::PathBuf {
    data_dir().join("often.txt")
}

/// Program `target` (shown as `name`) was started once more. Counted only under XP's and 7's bar
/// styles: a classic look writes no new file and behaves as before.
pub fn count(name: &str, target: &str) {
    // Programs only, never a document or folder (the review of brief 112, finding 7).
    if name.is_empty() || !bevel_core::xp_start::often_counts(target) || !crate::bar::with_app(|app| app.xp()).unwrap_or(false) {
        return;
    }
    // A translated program name follows the current language each time Start opens.
    let name = if language::current() == Language::En {
        name
    } else {
        crate::start_menu::built_in_name(target).filter(|english| tr(english) == name).unwrap_or(name)
    };
    match bevel_winkit::state_file::change(&path(), "", |text| often_counted(text, name, target)) {
        // The rows of the next Start menu may have changed: their large pictures are asked for
        // now, in the background (brief 125).
        Ok(()) => crate::bar::ask_start_pictures_now(),
        Err(e) if !bevel_winkit::state_file::already_logged(&e) => crate::log::log("often.txt could not be saved"),
        Err(_) => {}
    }
}

/// The `n` programs started most often (name, target). A remembered Windows Explorer that is
/// Bevel95's own folder program (its saved path exactly, nothing else) starts Windows' own File
/// Explorer where the style in use has no folder windows of Bevel95's (7, Vista: an outside review
/// of 2026-12-16 found an entry remembered under a classic look still starting folders.exe), one
/// entry per program after that.
pub fn top(n: usize) -> Vec<(String, String)> {
    let found = often_top(&bevel_winkit::state_file::read(&path()).text().unwrap_or_default(), n.saturating_mul(2));
    let own = (!crate::start_menu::own_folders_now()).then(|| crate::start_menu::own_program_target("folders.exe")).flatten();
    let mut top = current_targets(found, own.as_deref(), &crate::start_menu::windows_explorer(), n);
    if language::current() != Language::En {
        for (name, target) in &mut top {
            if let Some(english) = crate::start_menu::built_in_name(target)
                && name.as_str() == english
            {
                *name = tr(english).into();
            }
        }
    }
    top
}

/// `found` with Bevel95's own folder program `own` (when it does not open folders now) as Windows'
/// own `explorer`, each program once, the first `n`.
fn current_targets(found: Vec<(String, String)>, own: Option<&str>, explorer: &str, n: usize) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (name, target) in found {
        let target = match own {
            Some(own) if target.eq_ignore_ascii_case(own) => explorer.to_string(),
            _ => target,
        };
        if !out.iter().any(|(_, t)| t.eq_ignore_ascii_case(&target)) {
            out.push((name, target));
        }
    }
    out.truncate(n);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Only Bevel95's own saved folder program becomes Windows' File Explorer, and a program
    /// remembered twice that way is listed once (another program named folders.exe elsewhere stays).
    #[test]
    fn a_remembered_bevel95_explorer_starts_windows_own_under_7_and_vista() {
        let own = "C:\\Data\\Bevel95\\programs\\folders.exe";
        let found = vec![
            ("Windows Explorer".to_string(), own.to_string()),
            ("Notepad".to_string(), "C:\\Windows\\notepad.exe".to_string()),
            ("File Explorer".to_string(), "C:\\Windows\\explorer.exe".to_string()),
            ("Other".to_string(), "D:\\tools\\folders.exe".to_string()),
        ];
        let got = current_targets(found.clone(), Some(own), "C:\\Windows\\explorer.exe", 6);
        assert_eq!(got.iter().map(|(_, t)| t.as_str()).collect::<Vec<_>>(), ["C:\\Windows\\explorer.exe", "C:\\Windows\\notepad.exe", "D:\\tools\\folders.exe"]);
        // Where Bevel95's folders open folders (classic, XP): as remembered.
        assert_eq!(current_targets(found.clone(), None, "C:\\Windows\\explorer.exe", 6), found);
        assert_eq!(current_targets(found, None, "x", 2).len(), 2);
    }
}
