//! How Bevel95 starts a program, a document or a place for the person (GitHub issue 82, 2026-12-19:
//! a launcher that ran when started from Windows failed when started with Bevel95 running). Every
//! start goes through one function on the Windows side (`winkit::open`); its two decisions are here,
//! without Windows: the working folder the started program gets, and what of Bevel95's own
//! environment must not reach it.
//!
//! What Windows' Explorer does was measured with a test program of the project's own on Windows 11
//! (2026-12-19; decisions.md, "How a program is started"):
//!
//! - In a folder window and on the desktop (Explorer's folder view: a double-click or Enter), a file
//!   starts in the folder shown, and so does a shortcut without "Start in".
//! - A shortcut's "Start in" always wins over the folder handed to Windows.
//! - Explorer's ShellExecute without a folder leaves its own, System32: no use to a program that
//!   looks for its files beside itself.
//!
//! So: a shortcut keeps its "Start in" (Windows applies it); otherwise an item opened from a folder
//! window or the desktop starts in the folder shown, as Explorer's folder view starts it; anything
//! else started by its whole path (the Start menu's, Quick Launch's and Windows 7's pinned
//! shortcuts without "Start in", a program's own file, Quick Search's results, a Jump List's tasks)
//! starts in its target's own folder, the one every program can count on. Bevel95's own programs,
//! shell places, web addresses and names that are not a whole path keep the working folder every
//! Bevel95 program has (the person's own folder: Windows' Run box starts programs there too).

/// What a shortcut was read to point at (only shortcuts are read; anything else is `NotALink`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum LinkTarget<'a> {
    /// Not a shortcut, or one opened from a folder shown (the folder decides).
    NotALink,
    /// A shortcut to this path, as it stands in the shortcut.
    Path(&'a str),
    /// A shortcut that could not be read, has no path (an advertised Windows Installer shortcut, an
    /// app's item) or did not answer in time: Windows' own rule (its "Start in", else ours).
    Unknown,
}

/// Whether `name` is a whole path to a file or folder: a drive's (`C:\...`) or a network share's
/// (`\\server\share\...`). Not: a relative name, a shell place (`shell:`, `::{...}`), a web address
/// or any other scheme (`ms-settings:`), a device path (`\\?\`, `\\.\`).
pub fn is_whole_path(name: &str) -> bool {
    let b = name.as_bytes();
    let drive = b.len() >= 3 && b[0].is_ascii_alphabetic() && b[1] == b':' && (b[2] == b'\\' || b[2] == b'/');
    let share = name.starts_with("\\\\") && !name.starts_with("\\\\?\\") && !name.starts_with("\\\\.\\") && name.len() > 2;
    drive || share
}

/// The folder `path` is in (`C:\a\b.exe` -> `C:\a`, `C:\b.exe` -> `C:\`), when there is one.
pub fn parent_of(path: &str) -> Option<String> {
    let cut = path.trim_end_matches(['\\', '/']).rfind(['\\', '/'])?;
    let dir = &path[..cut];
    match dir.len() {
        // `C:` alone means the drive's working folder, not its root.
        2 if dir.as_bytes()[1] == b':' => Some(format!("{dir}\\")),
        0 => None,
        // `\\server` alone is no folder.
        _ if dir.starts_with("\\\\") && !dir[2..].contains(['\\', '/']) => None,
        _ => Some(dir.to_string()),
    }
}

/// Two folders compared as Windows compares names (letter case and a final backslash do not count).
fn same_folder(a: &str, b: &str) -> bool {
    a.trim_end_matches(['\\', '/']).eq_ignore_ascii_case(b.trim_end_matches(['\\', '/']))
}

/// The working folder to hand Windows for a start of `target` (`None`: none; Windows then leaves
/// the program the starting Bevel95 program's own, the person's folder).
///
/// - `shown_in`: the folder window's or desktop's folder it was opened from (Explorer's folder view).
/// - `link`: what a shortcut started from anywhere else points at.
/// - `bevel`: Bevel95's own folders: its programs never run with one of them as their working folder.
pub fn folder(target: &str, shown_in: Option<&str>, link: LinkTarget, bevel: &[&str]) -> Option<String> {
    if !is_whole_path(target) {
        return None;
    }
    let dir = match (shown_in, link) {
        (Some(shown), _) => Some(shown.to_string()),
        (None, LinkTarget::Path(points)) if is_whole_path(points) => parent_of(points),
        (None, LinkTarget::Path(_) | LinkTarget::Unknown) => None,
        (None, LinkTarget::NotALink) => parent_of(target),
    }?;
    // Bevel95's own program (or a shortcut to one): its folder is never a working folder.
    let own = |d: &str| bevel.iter().any(|b| same_folder(d, b));
    if own(&dir) || parent_of(target).is_some_and(|d| own(&d)) {
        return None;
    }
    Some(dir)
}

/// Variables a Bevel95 program takes out of its own environment as it starts, so that nothing it
/// starts gets them: Explorer's own children do not have them.
///
/// - `__COMPAT_LAYER`: Windows' compatibility layer of this one start. Explorer starts a program
///   file it has not seen before with `DetectorsAppHealth` (the Program Compatibility Assistant's
///   look at a new program; measured 2026-12-19), and every new Bevel95 build is such a file:
///   without this, the layer went on to every program the bar started, and to theirs (the person's
///   bar had it). A compatibility mode chosen for Bevel95 in its Properties is Bevel95's alone too.
/// - `FPS_BROWSER_APP_PROFILE_STRING`, `FPS_BROWSER_USER_PROFILE_STRING`: put in by a web browser
///   for what it starts (an installer run from its downloads, and the bar that installer started):
///   the person's bar had them, Explorer has not.
pub const LEFT_OUT: [&str; 3] = ["__COMPAT_LAYER", "FPS_BROWSER_APP_PROFILE_STRING", "FPS_BROWSER_USER_PROFILE_STRING"];

/// Whether the variable `name` is one of `LEFT_OUT` (names compared as Windows compares them).
pub fn left_out(name: &str) -> bool {
    LEFT_OUT.iter().any(|n| n.eq_ignore_ascii_case(name))
}

/// One change to a program's environment: the variable `0` set to `Some(value)` or taken out.
pub type Change = (String, Option<String>);

/// What changes in a program's environment when Windows says the person's environment changed
/// (WM_SETTINGCHANGE "Environment": an installer added a folder to PATH, a variable was set in
/// System Properties), as Explorer takes it in for the programs it starts from then on.
///
/// `before` and `now` are Windows' environment for the person as built from the registry
/// (CreateEnvironmentBlock) when the program started (or at the last change) and now; `current` the
/// program's own. Only what changed between `before` and `now` is changed: a variable set, changed
/// or taken out in Windows' settings. What the program was started with otherwise stays (a test's
/// stand-in folder, a variable Explorer gave it). `LEFT_OUT` stays out. Values that still name
/// other variables (`%ProgramFiles%\...`) are given with those filled in from `now`.
pub fn on_notice(current: &[(String, String)], before: &[(String, String)], now: &[(String, String)]) -> Vec<Change> {
    let find = |list: &[(String, String)], name: &str| list.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)).map(|(_, v)| v.clone());
    let mut changes = Vec::new();
    for (name, value) in now {
        if name.starts_with('=') || left_out(name) {
            continue;
        }
        let value = expand(value, now);
        let was = find(before, name).map(|v| expand(&v, before));
        if was.as_deref() == Some(value.as_str()) {
            continue;
        }
        if find(current, name).as_deref() != Some(value.as_str()) {
            changes.push((name.clone(), Some(value)));
        }
    }
    for (name, value) in before {
        if name.starts_with('=') || left_out(name) || find(now, name).is_some() {
            continue;
        }
        // Taken out in Windows' settings: out here too, unless the program was given another value.
        if find(current, name).is_some_and(|v| v == expand(value, before) || v == *value) {
            changes.push((name.clone(), None));
        }
    }
    changes
}

/// `value` with each `%NAME%` that `vars` has filled in (as ExpandEnvironmentStrings would; an
/// unknown name stays as written).
pub fn expand(value: &str, vars: &[(String, String)]) -> String {
    let mut out = String::new();
    let mut rest = value;
    while let Some(start) = rest.find('%') {
        out.push_str(&rest[..start]);
        let after = &rest[start + 1..];
        match after.find('%') {
            Some(end) if end > 0 => {
                let name = &after[..end];
                match vars.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) {
                    Some((_, v)) if !v.contains('%') => out.push_str(v),
                    _ => {
                        out.push('%');
                        out.push_str(name);
                        out.push('%');
                    }
                }
                rest = &after[end + 1..];
            }
            _ => {
                out.push('%');
                rest = after;
            }
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    // (A made-up profile on D:, so no path here looks like a real person's folder.)
    const BEVEL: [&str; 2] = ["D:\\Home\\a\\AppData\\Local\\Bevel95", "D:\\Home\\a\\AppData\\Local\\Bevel95\\programs"];

    fn vars(list: &[(&str, &str)]) -> Vec<(String, String)> {
        list.iter().map(|(n, v)| (n.to_string(), v.to_string())).collect()
    }

    #[test]
    fn whole_paths() {
        for yes in ["C:\\Games\\launcher.exe", "d:/x/y.lnk", "\\\\server\\share\\a.exe"] {
            assert!(is_whole_path(yes), "{yes}");
        }
        for no in ["notepad", "launcher.exe", "shell:MyComputerFolder", "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}", "https://example.com/", "ms-settings:windowsupdate", "C:", "C:x.exe", "\\\\?\\C:\\a.exe", "\\\\.\\pipe\\x", "\\\\", ""] {
            assert!(!is_whole_path(no), "{no}");
        }
    }

    #[test]
    fn parents() {
        assert_eq!(parent_of("C:\\Games\\Launcher\\launcher.exe").as_deref(), Some("C:\\Games\\Launcher"));
        assert_eq!(parent_of("C:\\launcher.exe").as_deref(), Some("C:\\"));
        assert_eq!(parent_of("\\\\server\\share\\a.exe").as_deref(), Some("\\\\server\\share"));
        assert_eq!(parent_of("\\\\server\\share"), None);
        assert_eq!(parent_of("launcher.exe"), None);
    }

    /// The table of decisions.md's "How a program is started": each way, each kind of target.
    #[test]
    fn the_folder_each_way() {
        let exe = "C:\\Games\\Launcher\\launcher.exe";
        let link = "D:\\Home\\a\\AppData\\Roaming\\Microsoft\\Windows\\Start Menu\\Programs\\Launcher.lnk";
        // The Start menu, Quick Launch, a 7 pinned slot, Quick Search, a Jump List's task: a shortcut
        // without "Start in" starts in its target's folder (with one, Windows applies it over this).
        assert_eq!(folder(link, None, LinkTarget::Path(exe), &BEVEL).as_deref(), Some("C:\\Games\\Launcher"));
        // A program file by its path (a new copy of a running program, Quick Search): its own folder.
        assert_eq!(folder(exe, None, LinkTarget::NotALink, &BEVEL).as_deref(), Some("C:\\Games\\Launcher"));
        // A batch file and a document too.
        assert_eq!(folder("D:\\Tools\\go.bat", None, LinkTarget::NotALink, &BEVEL).as_deref(), Some("D:\\Tools"));
        assert_eq!(folder("D:\\Notes\\a.txt", None, LinkTarget::NotALink, &BEVEL).as_deref(), Some("D:\\Notes"));
        // The desktop and a folder window: the folder shown, also for a shortcut (Explorer's view).
        let desk = "D:\\Home\\a\\Desktop";
        assert_eq!(folder("D:\\Home\\a\\Desktop\\Launcher.lnk", Some(desk), LinkTarget::NotALink, &BEVEL).as_deref(), Some(desk));
        assert_eq!(folder("D:\\Home\\a\\Desktop\\tool.exe", Some(desk), LinkTarget::NotALink, &BEVEL).as_deref(), Some(desk));
        // A shortcut that cannot be read or has no path (advertised, an app): Windows' own rule.
        assert_eq!(folder(link, None, LinkTarget::Unknown, &BEVEL), None);
        assert_eq!(folder(link, None, LinkTarget::Path("%ProgramFiles%\\x.exe"), &BEVEL), None);
        // Names, places and addresses: none (Run's names start in the person's folder).
        for t in ["notepad", "shell:MyComputerFolder", "https://example.com/", "ms-settings:windowsupdate", "::{645FF040-5081-101B-9F08-00AA002F954E}"] {
            assert_eq!(folder(t, None, LinkTarget::NotALink, &BEVEL), None, "{t}");
        }
        // Bevel95's own programs, and shortcuts to them: never their folder.
        assert_eq!(folder("D:\\Home\\a\\AppData\\Local\\Bevel95\\programs\\notepad.exe", None, LinkTarget::NotALink, &BEVEL), None);
        assert_eq!(folder("d:\\home\\A\\appdata\\local\\bevel95\\bevel95.exe", None, LinkTarget::NotALink, &BEVEL), None);
        assert_eq!(folder(link, None, LinkTarget::Path("D:\\Home\\a\\AppData\\Local\\Bevel95\\programs\\paint.exe"), &BEVEL), None);
        // A file inside Bevel95's folder opened from a folder window showing it: none either.
        assert_eq!(folder("D:\\Home\\a\\AppData\\Local\\Bevel95\\bevel95.log", Some(BEVEL[0]), LinkTarget::NotALink, &BEVEL), None);
    }

    #[test]
    fn left_out_names() {
        assert!(left_out("__COMPAT_LAYER") && left_out("__compat_layer") && left_out("FPS_BROWSER_USER_PROFILE_STRING"));
        assert!(!left_out("PATH") && !left_out("BEVEL95_TEST_OPEN") && !left_out("COMPAT_LAYER"));
    }

    #[test]
    fn expanding() {
        let v = vars(&[("ProgramFiles", "C:\\Program Files"), ("Odd", "%x%")]);
        assert_eq!(expand("%ProgramFiles%\\WindowsPowerShell\\Modules", &v), "C:\\Program Files\\WindowsPowerShell\\Modules");
        assert_eq!(expand("%programfiles%;%Nope%;%Odd%;50%;%", &v), "C:\\Program Files;%Nope%;%Odd%;50%;%");
        assert_eq!(expand("plain", &v), "plain");
    }

    /// Windows' notice: only what changed in the person's settings changes in the program.
    #[test]
    fn a_notice() {
        let before = vars(&[("Path", "C:\\Windows"), ("TEMP", "C:\\T"), ("Gone", "1"), ("PSModulePath", "%ProgramFiles%\\M"), ("ProgramFiles", "C:\\PF")]);
        let now = vars(&[("Path", "C:\\Windows;C:\\New"), ("TEMP", "C:\\T"), ("DOTNET_ROOT", "C:\\PF\\dotnet"), ("PSModulePath", "%ProgramFiles%\\M"), ("ProgramFiles", "C:\\PF"), ("__COMPAT_LAYER", "X")]);
        let current = vars(&[("Path", "C:\\Windows"), ("TEMP", "C:\\Scratch"), ("Gone", "1"), ("PSModulePath", "C:\\PF\\M"), ("ProgramFiles", "C:\\PF"), ("BEVEL95_TEST_OPEN", "1"), ("=C:", "C:\\")]);
        let mut got = on_notice(&current, &before, &now);
        got.sort();
        assert_eq!(
            got,
            vec![
                ("DOTNET_ROOT".to_string(), Some("C:\\PF\\dotnet".to_string())),
                ("Gone".to_string(), None),
                ("Path".to_string(), Some("C:\\Windows;C:\\New".to_string())),
            ],
            "TEMP's stand-in, PSModulePath, BEVEL95_* and the drive folders stay; the layer never comes back"
        );
        // Nothing changed: nothing to do.
        assert!(on_notice(&current, &before, &before).is_empty());
        // A variable taken out that the program had been given otherwise stays.
        let mine = vars(&[("Gone", "mine")]);
        assert!(on_notice(&mine, &vars(&[("Gone", "1")]), &[]).is_empty());
    }
}
