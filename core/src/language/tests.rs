use super::*;
use std::collections::BTreeSet;
use std::path::Path;

#[test]
fn display_languages_are_resolved_independently_of_the_keyboard() {
    use Language::*;
    for lang in Language::ALL {
        assert_eq!(Language::parse(&lang.code().to_ascii_uppercase()), Some(lang));
        assert_eq!(Language::ALL[lang as usize], lang);
    }
    assert_eq!(Language::parse("zz"), None);
    for (id, expected) in [
        (0x0419, Ru),
        (0x0415, Pl),
        (0x0411, Ja),
        (0x0804, ZhCn),
        (0x1004, ZhCn),
        (0x0404, ZhTw),
        (0x0c04, ZhTw),
        (0x1404, ZhTw),
        (0x040a, Es),
        (0x080a, Es),
        (0x0c0a, Es),
        (0x580a, Es),
        (0x0416, PtBr),
        (0x0816, PtPt),
        (0x0016, PtPt),
        (0x041d, Sv),
        (0x081d, Sv),
        (0x040c, En),
        (0, En),
    ] {
        let windows = Language::from_windows(id);
        assert_eq!(resolved(Auto, windows), expected);
        assert_eq!(resolved(Ja, windows), Ja);
        assert_eq!(resolved(En, windows), En);
    }
}

#[test]
fn malformed_lines_are_isolated_and_the_log_never_contains_the_text() {
    let words = read(
        b"\xef\xbb\xbf# words\r\nA = fine\r\nno separator\n = no key\nBad=\xff\n\
        Missing= \nExtra={n}\nHi {user}=Hi {name}\n&New=New\nA=duplicate\n\
        &Run=Ru&\nB=one\0two\n{time} {n} = {n} then {time}\nC=ok",
    );
    assert_eq!(words.entries.len(), 3);
    assert_eq!(words.entries["A"], "fine");
    assert_eq!(words.entries["C"], "ok");
    assert_eq!(words.entries["{time} {n}"], "{n} then {time}");
    assert_eq!(words.errors.iter().map(|e| e.0).collect::<Vec<_>>(), [3, 4, 5, 7, 8, 9, 10, 11, 12]);
    assert!(words.errors.iter().all(|(_, s)| !s.contains("no separator")));
    assert!(add(&mut HashMap::new(), b"A && &B = &B").is_ok());
}

/// A review of 2026-12-18: one line of thousands of letters (from a pull request) is skipped, so no
/// menu or window grows to thousands of pixels; a phrase up to four times its English (at least 32
/// characters) stays.
#[test]
fn an_overlong_phrase_is_skipped_and_never_widens_a_menu() {
    let long = |n: usize, c: char| std::iter::repeat_n(c, n).collect::<String>();
    let file = format!(
        "Run = {}\nHelp = {}\nShut Down = {}\nShut = {}\n{} = ok\nB = {}\n",
        long(10_000, 'x'),
        long(5_000, '漢'),
        long(36, 'ж'),
        long(33, 'y'),
        long(100, 'k'),
        long(32, 'z'),
    );
    let words = read(Box::leak(file.into_bytes().into_boxed_slice()));
    assert_eq!(words.errors, [(1, "phrase too long"), (2, "phrase too long"), (4, "phrase too long")]);
    assert_eq!(words.entries.len(), 3);
    assert_eq!(words.entries["Shut Down"].chars().count(), 36);
    assert_eq!(words.entries["B"].chars().count(), 32);
    // The limit is in characters, not bytes: 36 Cyrillic letters are 72 bytes.
    assert!(words.entries["Shut Down"].len() > 36);
    // Every supplied phrase is within its limit.
    for lang in Language::TRANSLATED {
        assert!(lang.words().errors.is_empty(), "{lang:?} {:?}", lang.words().errors);
    }
}

#[test]
fn absent_phrases_and_look_specific_keys_have_plain_english_fallbacks() {
    with_language(Language::Pl, || {
        assert_eq!(current(), Language::Pl);
        assert_eq!(tr("Unlisted"), "Unlisted");
        assert_eq!(tr("95: Unlisted"), "Unlisted");
        assert_eq!(tr("Speed: unknown"), "Speed: unknown");
        with_language(Language::En, || assert_eq!(tr("2000: Sh&ut Down..."), "Sh&ut Down..."));
        assert_eq!(current(), Language::Pl);
    });
}

// An inventory only for indirect calls such as tr(entry.label), where the
// argument lives in an existing static menu or table. Direct calls are found
// from the code below. The English text stays in the code that draws it.
const INDIRECT: &[&str] = &[
    "&Address",
    "&Adjust date/time",
    "&Close all programs and log on as a different user?",
    "&Control Panel",
    "&Customize notification icons",
    "&Desktop",
    "&File",
    "&Files or Folders...",
    "&Folder Options...",
    "&Help and Support",
    "&Hibernate",
    "&Language:",
    "&Links",
    "&Lock the taskbar",
    "&Log off",
    "&Network and Dial-up Connections",
    "&New Toolbar...",
    "&New toolbar...",
    "&Options",
    "&Playback devices",
    "&Printers",
    "&Quick Search...",
    "&Recording devices",
    "&Restart the computer?",
    "&Restart",
    "&Search",
    "&Show open windows",
    "&Show the desktop",
    "&Shut down the computer?",
    "&Shut down",
    "&Sleep",
    "&Sounds",
    "&Stand By",
    "&Switch User",
    "&Taskbar && Start Menu...",
    "&Taskbar...",
    "&Toolbars",
    "&Undo Cascade",
    "&Undo Show side by side",
    "&Undo Show stacked",
    "&Volume control options",
    "&Window",
    "16 Colors",
    "256 Colors",
    "About Bevel95",
    "Adjust Date/Time",
    "Automatic (Windows' language)",
    "Bevel95 (Ctrl+Win+T switches back)",
    "Bevel95 Settings",
    "Calculator",
    "Casca&de windows",
    "Close programs and log off.",
    "Closes all open programs, shuts down Windows, and then starts Windows again.",
    "Closes all open programs, shuts down Windows, and then turns off your computer.",
    "Colors",
    "Computer",
    "Connect To",
    "Control P&anel",
    "Customize...",
    "Default Programs",
    "Devices and Printers",
    "Ends your session and shuts down Windows so that you can safely turn off power.",
    "Ends your session, leaving the computer running on full power.",
    "Ends your session, shuts down Windows, and starts Windows again.",
    "Exit",
    "For &Files or Folders...",
    "Hearts",
    "Help and Support",
    "Hibernate",
    "Keeps your session in memory and puts the computer in a low-power state so that you can quickly resume working.",
    "L&ock",
    "Lets another user log on while your programs and files remain open.",
    "Light",
    "Log off",
    "Maintains your session, keeping the computer running on low power with data still in memory.",
    "Medium",
    "Minesweeper",
    "Monitor Lines",
    "My &Computer",
    "My &Documents",
    "My &Music",
    "My &Pictures",
    "My &Recent Documents",
    "Network",
    "Notepad",
    "Off",
    "On the &Internet...",
    "Open Volume &Mixer",
    "Paint",
    "Printers and &Faxes",
    "Properties",
    "Quick Search",
    "Recent Items",
    "Restart in &MS-DOS mode",
    "Restart the computer in &MS-DOS mode?",
    "Restart",
    "S&tand by",
    "S&witch user",
    "Saves your session and turns off the computer. When you turn on the computer, Windows restores your session.",
    "Search the Internet",
    "Search",
    "See all results",
    "See more results",
    "Show windows s&ide by side",
    "Show windows s&tacked",
    "Shut &Down",
    "Size",
    "Sleep",
    "Solitaire",
    "Stand by",
    "Start Tas&k Manager",
    "Strong",
    "Support Bevel95...",
    "Switch &User",
    "Switch User",
    "Switch back to Windows",
    "Switch to Bevel95",
    "Switch to Windows desktop",
    "Switch to classic desktop",
    "Switch user",
    "Switch users without closing programs.",
    "T&urn Off",
    "Tablet PC Input Panel",
    "Theme",
    "This will end your Windows session.",
    "True Color",
    "Updated version available!",
    "Windows Explorer",
    "Windows Update...",
];

fn visit(path: &Path, keys: &mut BTreeSet<String>, indirect: &mut BTreeSet<&str>) {
    for f in std::fs::read_dir(path).unwrap() {
        let path = f.unwrap().path();
        if path.is_dir() {
            visit(&path, keys, indirect);
        } else if path.extension().is_some_and(|x| x == "rs") && !path.ends_with("language/tests.rs") {
            let source = std::fs::read_to_string(&path).unwrap();
            let source = source.split("#[cfg(test)]\nmod tests {").next().unwrap();
            for (i, _) in source.match_indices("tr(\"") {
                // Ignore calls such as push_str and as_str.
                if !source[..i].ends_with(|c: char| c.is_alphanumeric() || c == '_')
                    && let Some((key, _)) = source[i + 4..].split_once('"')
                {
                    keys.insert(key.to_owned());
                }
            }
            for literal in source.split('"') {
                indirect.remove(literal);
            }
        }
    }
}

#[test]
fn every_file_names_real_phrases_and_reports_missing_translations() {
    let root = Path::new(env!("CARGO_MANIFEST_DIR")).parent().unwrap();
    let mut keys = BTreeSet::new();
    let mut unseen: BTreeSet<_> = INDIRECT.iter().copied().collect();
    // The tray icon joins words to the product name using concat! at compile time.
    unseen.remove(crate::tray_icon::TOOLTIP);
    for entry in crate::tray_icon::menu().entries {
        unseen.remove(entry.label.as_str());
    }
    for dir in ["core/src", "platform/win/src", "platform/winkit/src", "programs/progman/src"] {
        visit(&root.join(dir), &mut keys, &mut unseen);
    }
    assert!(unseen.is_empty(), "unused indirect keys {unseen:?}");
    keys.extend(INDIRECT.iter().map(|&s| s.to_owned()));
    report_errors(|s| panic!("{s}"));
    for lang in Language::TRANSLATED {
        let table = &lang.words().entries;
        let unused: Vec<_> = table.keys().filter(|&&k| !keys.contains(k)).collect();
        assert!(unused.is_empty(), "{lang:?} unknown keys {unused:?}");
        let missing: Vec<_> = keys.iter().filter(|k| !table.contains_key(k.as_str())).collect();
        println!("{} of {} translated in {}. Missing {missing:?}", table.len(), keys.len(), lang.code());
    }
}
