//! Windows' own pages and programs that open where a style has no window of its own (2026-12-16, the
//! person's rule: "just open the win10/11 thing for now", never another look's dress). The table of
//! which window opens what under which style is `bevel_core::dress`; this starts what it names: a
//! Settings page by its documented address, a program of Windows' system folder by its whole path.

use bevel_core::dress::{Dress, Window};

/// Opens `address` (one of `bevel_core::dress`'s): a program by its whole path in Windows' system
/// folder, anything else (an `ms-settings:` page, a web address) as it is.
pub fn open(address: &str) {
    let lower = address.to_ascii_lowercase();
    if lower.ends_with(".exe") || lower.ends_with(".cpl") {
        crate::window_list::launch(&bevel_winkit::shell::system_program(address));
    } else {
        crate::window_list::launch(address);
    }
    crate::log::log(&format!("opened Windows' own {address}"));
}

/// The dress of `window` under the bar's style now (`bevel_core::dress::under`).
pub fn dress(window: Window) -> Dress {
    crate::bar::with_app(|app| bevel_core::dress::under(app.bar_style, window, !app.aero_glass())).unwrap_or(Dress::Classic)
}

/// When `window` opens Windows' own under the bar's style now: opens it and says so (true); else
/// false (Bevel95's window opens).
pub fn instead(window: Window) -> bool {
    match dress(window) {
        Dress::WindowsOwn(address) => {
            open(address);
            true
        }
        _ => false,
    }
}

/// The proof (2026-12-16) that nothing reachable under the 7 and Vista styles shows another look's
/// dress: every kit window kind of the bar's program is in `bevel_core::dress`'s table, every
/// window the table dresses shows that dress in its opening code, every window the table sends to
/// Windows' own is routed through this module, and every command of the bar's menus and Quick
/// Search opens a window the table answers for.
#[cfg(test)]
mod tests {
    use bevel_core::bar_menu::BarCommand;
    use bevel_core::dress::{Dress, Window, under};
    use bevel_core::theme::BarStyle;

    /// Every `Hosted` of the bar's program and the shared kit, by its name, and the table's window.
    const HOSTS: &[(&str, &[Window])] = &[
        ("AboutHost", &[Window::About]),
        ("AppwizHost", &[Window::AddRemovePrograms]),
        ("Appwiz2000Host", &[Window::AddRemovePrograms2000]),
        ("QuestionHost", &[Window::AppwizQuestion]),
        ("NoteHost", &[Window::BeforeYouStart]),
        ("DateTimeHost", &[Window::DateTime]),
        ("DialogHost", &[Window::Run, Window::ShutDown, Window::LogOff]),
        ("DisplayHost", &[Window::DisplayProperties]),
        ("PatternHost", &[Window::Pattern]),
        ("ItemsHost", &[Window::DesktopItems]),
        ("FindHost", &[Window::QuickSearch]),
        ("SetupHost", &[Window::Setup]),
        ("KeyHost", &[Window::ConnectToNetwork]),
        ("NotifyHost", &[Window::NotificationIcons]),
        ("XpNotifyHost", &[Window::XpNotifications]),
        ("OwnIconsHost", &[Window::DesktopIcons]),
        ("SheetHost", &[Window::Settings, Window::TaskbarProperties, Window::StartMenuProperties]),
        ("RemoveHost", &[Window::RemoveShortcuts]),
        ("CloseHost", &[Window::SetupClose]),
        ("SevenDateTimeHost", &[Window::SevenDateTime]),
        ("ShutDownHost", &[Window::ShutDown]),
        ("SevenTaskbarHost", &[Window::SevenTaskbar]),
        ("TaskListHost", &[Window::TaskList]),
        ("WelcomeHost", &[Window::Welcome]),
        ("ConfirmHost", &[Window::Confirm]),
        ("RenameWarningHost", &[Window::RenameWarning]),
        ("MessageHost", &[Window::Message]),
    ];

    /// Where the code shows each dressed window's dress (its file, and what it must hold).
    const DRESSED: &[(Window, &str, &str)] = &[
        (Window::About, "src/about_window.rs", "SevenFramed::new(form, seven)"),
        (Window::QuickSearch, "src/find_window.rs", "SevenFramed::new(form, seven)"),
        (Window::Welcome, "src/welcome_window.rs", "SevenFramed::new(form, seven)"),
        (Window::Settings, "src/properties_window.rs", "form.seven = seven_frame()"),
        (Window::NotificationIcons, "src/notify_window.rs", "SevenFramed::new(form, seven)"),
        (Window::Run, "src/dialogs.rs", "SevenFramed::new(form, seven)"),
        (Window::ShutDown, "src/seven_shut_down.rs", "active: true, vista }"),
        (Window::SevenDateTime, "src/seven_datetime_window.rs", "open_seven_window"),
        (Window::SevenTaskbar, "src/seven_taskbar_window.rs", "open_seven_window"),
        (Window::ConnectToNetwork, "src/key_dialog.rs", "open_seven_window"),
        (Window::Confirm, "src/confirm_window.rs", "seven })"),
        (Window::Message, "src/confirm_window.rs", "seven })"),
        (Window::VolumeControl, "src/volume_popup.rs", "seven_volume::open(owner)"),
    ];

    /// Where the code asks the table before it opens a window that may be Windows' own.
    const ROUTED: &[(Window, &str, &str)] = &[
        (Window::DateTime, "src/datetime_window.rs", "dress(bevel_core::dress::Window::DateTime)"),
        (Window::TaskbarProperties, "src/properties_window.rs", "Window::TaskbarProperties"),
        (Window::StartMenuProperties, "src/properties_window.rs", "Window::StartMenuProperties"),
        (Window::VolumeControl, "src/volume_popup.rs", "instead(bevel_core::dress::Window::VolumeControl)"),
        (Window::AddRemovePrograms, "src/appwiz_window.rs", "if style != BarStyle::Classic {"),
        (Window::AddRemovePrograms2000, "src/appwiz_window.rs", "system_program(\"appwiz.cpl\")"),
        (Window::AppwizQuestion, "src/appwiz_window.rs", "system_program(\"appwiz.cpl\")"),
    ];

    const STYLES: [(BarStyle, bool); 3] = [(BarStyle::Seven, false), (BarStyle::Seven, true), (BarStyle::Vista, true)];

    fn source(path: &str) -> String {
        let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
        let p = if let Some(rest) = path.strip_prefix("winkit/") { root.join("..").join("winkit").join(rest) } else { root.join(path) };
        std::fs::read_to_string(&p).unwrap_or_else(|e| panic!("{}: {e}", p.display()))
    }

    /// The dress a window ends in under a style (through `Becomes`).
    fn resolved(style: BarStyle, basic: bool, mut w: Window) -> Dress {
        loop {
            match under(style, w, basic) {
                Dress::Becomes(next) => w = next,
                d => return d,
            }
        }
    }

    #[test]
    fn every_hosted_window_is_in_the_table() {
        let mut found = Vec::new();
        for dir in ["src", "winkit/src"] {
            let root = std::path::Path::new(env!("CARGO_MANIFEST_DIR"));
            let dir = if dir == "src" { root.join("src") } else { root.join("..").join("winkit").join("src") };
            for entry in std::fs::read_dir(&dir).unwrap() {
                let path = entry.unwrap().path();
                if path.extension().is_none_or(|e| e != "rs") {
                    continue;
                }
                for line in std::fs::read_to_string(&path).unwrap().lines() {
                    let t = line.trim_start();
                    if t.starts_with("impl") && t.contains(" Hosted for ") {
                        let name = t.split(" Hosted for ").nth(1).unwrap().split(['<', ' ', '{']).next().unwrap().to_string();
                        found.push(name);
                    }
                }
            }
        }
        assert!(found.len() >= 25, "the hosts were found: {found:?}");
        for name in &found {
            assert!(HOSTS.iter().any(|(n, _)| n == name), "{name} is not in the table: say which window it is (bevel_core::dress)");
        }
        // Every window of the table that a host shows is in the table.
        for (_, windows) in HOSTS {
            for w in *windows {
                assert!(bevel_core::dress::ALL.contains(w));
            }
        }
    }

    #[test]
    fn every_dressed_window_shows_its_dress_and_every_other_is_routed() {
        for &(style, basic) in &STYLES {
            for w in bevel_core::dress::ALL {
                match resolved(style, basic, w) {
                    Dress::Seven | Dress::Vista => {
                        // A window that becomes another: the other's proof.
                        let mut v = w;
                        while let Dress::Becomes(next) = under(style, v, basic) {
                            v = next;
                        }
                        let (_, file, sign) = DRESSED.iter().find(|(d, ..)| *d == v).unwrap_or_else(|| panic!("{w:?} under {style:?}: no proof of its dress"));
                        assert!(source(file).contains(sign), "{w:?}: {file} has no {sign:?}");
                    }
                    Dress::WindowsOwn(_) => {
                        let shown_by_table = matches!(w, Window::LogOff) || ROUTED.iter().any(|(r, ..)| *r == w);
                        assert!(shown_by_table, "{w:?} under {style:?} opens Windows' own: where is it routed?");
                    }
                    Dress::Unreachable(_) | Dress::Leftover(_) => {}
                    d => panic!("{w:?} under {style:?}: {d:?}"),
                }
            }
        }
        for (w, file, sign) in ROUTED {
            assert!(source(file).contains(sign), "{w:?}: {file} has no {sign:?}");
        }
        // The confirmations and messages wrap their windows in the frame.
        let confirm = source("winkit/src/confirm.rs");
        assert!(confirm.contains("SevenFramed::new(form, place.seven)"));
        assert!(confirm.contains("SevenFramed::new(bevel_core::disk_box::DiskBox::message"));
    }

    /// Every command of the bar's menus and Quick Search (`BarCommand`, by its code): the window it
    /// opens (read in `run_command`) is answered for by the table under 7 and Vista; a command that
    /// opens none (a switch, a web page, Windows' own Explorer under 7 and Vista) opens none.
    #[test]
    fn every_command_opens_a_window_the_table_answers_for() {
        let bar = source("src/bar.rs");
        let body = &bar[bar.find("fn run_command(").unwrap()..];
        let body = &body[..body.find("\n}\n").unwrap()];
        let arm = |name: &str| -> String {
            let at = body.find(&format!("BarCommand::{name}")).unwrap_or_else(|| panic!("{name} has no arm"));
            let rest = &body[at..];
            let end = rest[1..].find("\n        BarCommand::").map_or(rest.len(), |e| e + 1);
            rest[..end].to_string()
        };
        let opens: &[(&str, Option<Window>, &str)] = &[
            ("AdjustDateTime", Some(Window::DateTime), "datetime_window::open()"),
            ("Properties", Some(Window::TaskbarProperties), "properties_window::open()"),
            ("Settings", Some(Window::Settings), "open_settings()"),
            ("Find", Some(Window::QuickSearch), "open_find()"),
            ("Run", Some(Window::Run), "DialogKind::Run"),
            ("ShutDown", Some(Window::ShutDown), "DialogKind::ShutDown"),
            ("StartMenuProperties", Some(Window::StartMenuProperties), "Page::StartMenuPrograms"),
            ("About", Some(Window::About), "about_window::open()"),
            ("CustomizeIcons", Some(Window::NotificationIcons), "notify_window::open"),
            ("AddRemovePrograms", Some(Window::AddRemovePrograms), "appwiz_window::open()"),
            ("TaskList", Some(Window::TaskList), "task_list::open"),
            // Windows' own File Explorer under 7 and Vista (`start_menu::own_folders_now`).
            ("Explorer", None, "xp_explorer()"),
            ("MyComputer", None, "desktop::open_item"),
            ("MyDocuments", None, "desktop::open_item"),
            ("CheckForUpdates", None, "open_page"),
            ("Support", None, "open_page"),
        ];
        let mut code = 0;
        while let Some(command) = BarCommand::from_code(code) {
            let name = format!("{command:?}");
            let text = arm(&name);
            if let Some((_, window, call)) = opens.iter().find(|(n, ..)| *n == name) {
                assert!(text.contains(call), "{name}: its arm has no {call:?}:\n{text}");
                if let Some(w) = window {
                    for &(style, basic) in &STYLES {
                        let d = resolved(style, basic, *w);
                        assert!(!matches!(d, Dress::Classic | Dress::Leftover(_)), "{name} under {style:?}: {d:?}");
                    }
                }
            } else {
                // The rest open no window of Bevel95's: nothing in their arm names one.
                for window_call in ["_window::open", "dialogs::open", "open_find", "open_settings"] {
                    assert!(!text.contains(window_call), "{name} opens a window ({window_call}): add it to the list");
                }
            }
            code += 1;
        }
        assert!(code >= 34, "every command walked ({code})");
    }
}
