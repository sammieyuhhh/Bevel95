//! Quick Search's things to do (the owner, 2026-11-16: "Eventually I think the search we have
//! should become a kind of 'do anything' modern tool for bevel95"): a table of commands, made to
//! grow, each with its name, the other words it is found by, a small picture and what it does.
//! Quick Search (`find`) lists them beside the programs, in the folder "Bevel95", once something
//! typed matches them. PROVISIONAL: every name and word here.
//!
//! A command that cannot apply right now (the look already in use, the desktop already on) is
//! still listed and does nothing harmful: the bar's own handling of the menu's entries already
//! leaves such a choice alone.

use crate::bar_menu::BarCommand;
use crate::config::MENU_SCALES;
use crate::fb::Icon;
use crate::monitor_lines::Strength;
use crate::start::{StartEntry, Target};
use crate::theme::{BarStyle, Depth, Era};
use crate::window_icons::{self, ClassicWindow};

/// What a command does. The platform layer carries it out as the bar's menus do.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    /// A command of the bar (the menu's own, and those only Quick Search offers).
    Bar(BarCommand),
    /// The Theme menu's choice (`theme::LOOKS`: a classic look, Windows XP or Windows 7).
    Look(Era, BarStyle),
    /// The Size menu's choice (its way of drawing is the bar's own, not this one's).
    Size(crate::scale::Scale),
    /// The Colors menu's choice: True Color or 16 Colors.
    Colors(Depth),
    /// The Monitor Lines menu's choice (brief 102). At a size where the lines cannot show it is
    /// still saved, and shows once the size is whole again.
    MonitorLines(Strength),
    /// One of Windows' own places (brief 128): the Recycle Bin, or a page of Windows' Settings.
    Windows(Place),
}

/// Windows' own places Quick Search opens (brief 128; the owner: "You can't search for the recycle
/// bin in quick search btw. And I would prefer that my system Bluetooth options come up there also
/// because I use them a lot."). Each opens by a fixed address (`address`): the Recycle Bin as the
/// desktop's icon opens it, a Settings page by Windows' documented `ms-settings:` address.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Place {
    RecycleBin,
    /// Windows' Settings itself, its first page.
    Settings,
    Bluetooth,
    Display,
    Sound,
    Network,
    WiFi,
    Personalization,
    InstalledApps,
    WindowsUpdate,
    Mouse,
    Printers,
    Power,
    DateTime,
    Storage,
    About,
}

impl Place {
    pub const ALL: [Place; 16] = [
        Place::RecycleBin,
        Place::Settings,
        Place::Bluetooth,
        Place::Display,
        Place::Sound,
        Place::Network,
        Place::WiFi,
        Place::Personalization,
        Place::InstalledApps,
        Place::WindowsUpdate,
        Place::Mouse,
        Place::Printers,
        Place::Power,
        Place::DateTime,
        Place::Storage,
        Place::About,
    ];

    /// What the platform hands to Windows to open it (ShellExecute's "open"): fixed constants,
    /// never anything typed. The Recycle Bin's is the one the desktop's icon opens.
    pub fn address(self) -> &'static str {
        match self {
            Place::RecycleBin => "shell:RecycleBinFolder",
            Place::Settings => "ms-settings:",
            Place::Bluetooth => "ms-settings:bluetooth",
            Place::Display => "ms-settings:display",
            Place::Sound => "ms-settings:sound",
            Place::Network => "ms-settings:network-status",
            Place::WiFi => "ms-settings:network-wifi",
            Place::Personalization => "ms-settings:personalization",
            Place::InstalledApps => "ms-settings:appsfeatures",
            Place::WindowsUpdate => "ms-settings:windowsupdate",
            Place::Mouse => "ms-settings:mousetouchpad",
            Place::Printers => "ms-settings:printers",
            Place::Power => "ms-settings:powersleep",
            Place::DateTime => "ms-settings:dateandtime",
            Place::Storage => "ms-settings:storagesense",
            Place::About => "ms-settings:about",
        }
    }

    /// Its name in the list (Windows 11's own page names) and the other words it is found by.
    fn name_and_words(self) -> (&'static str, &'static [&'static str]) {
        match self {
            Place::RecycleBin => ("Recycle Bin", &["recycle bin", "recycle", "trash", "bin", "deleted", "wastebasket"]),
            Place::Settings => ("Windows Settings", &["settings", "control panel", "options"]),
            Place::Bluetooth => ("Bluetooth & devices", &["bluetooth", "devices", "headphones", "headset", "pair", "pairing"]),
            Place::Display => ("Display", &["display", "screen", "monitor", "resolution", "brightness", "night light"]),
            Place::Sound => ("Sound", &["sound", "audio", "volume", "speakers"]),
            Place::Network => ("Network & internet", &["network", "internet", "ethernet", "vpn", "proxy", "connection"]),
            Place::WiFi => ("Wi-Fi", &["wifi", "wi-fi", "wireless", "wlan", "network", "internet"]),
            Place::Personalization => ("Personalization", &["personalization", "personalisation", "personalize", "background", "lock screen", "accent"]),
            Place::InstalledApps => ("Installed apps", &["apps", "programs", "uninstall", "add or remove programs", "installed"]),
            Place::WindowsUpdate => ("Windows Update", &["update", "updates", "windows update", "patch"]),
            Place::Mouse => ("Mouse", &["mouse", "pointer", "cursor", "touchpad", "scroll", "buttons"]),
            Place::Printers => ("Printers & scanners", &["printers", "printer", "scanners", "scanner", "print"]),
            Place::Power => ("Power", &["power", "sleep", "battery", "energy", "screen off"]),
            Place::DateTime => ("Date & time", &["date", "time", "clock", "time zone"]),
            Place::Storage => ("Storage", &["storage", "disk", "space", "drive", "cleanup", "free space"]),
            Place::About => ("About", &["about", "pc name", "rename this pc", "specs", "system", "windows version"]),
        }
    }

    /// The folder the list shows for it.
    pub fn folder(self) -> &'static str {
        if self == Place::RecycleBin { WINDOWS_FOLDER } else { SETTINGS_FOLDER }
    }
}

/// One thing Quick Search can do.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Command {
    pub name: String,
    /// Other words it is found by (lowercase). Every command is also found by its folder's name
    /// ("Bevel95", "Windows", "Windows Settings").
    pub words: &'static [&'static str],
    pub action: Action,
    /// What the row's target says (unique, never a file: "bevel95:<what>", "windows:<what>").
    pub key: String,
    /// The folder the list shows for it (`FOLDER`, `WINDOWS_FOLDER`, `SETTINGS_FOLDER`).
    pub folder: &'static str,
}

/// The folder the list shows for a command of Bevel95's own.
pub const FOLDER: &str = "Bevel95";
/// The folders the list shows for Windows' own places (brief 128).
pub const WINDOWS_FOLDER: &str = "Windows";
pub const SETTINGS_FOLDER: &str = "Windows Settings";

/// The words of a look and of a size.
const LOOK_WORDS: &[&str] = &["theme", "look", "style", "classic", "era"];
const XP_WORDS: &[&str] = &["theme", "look", "style", "xp", "luna"];
const SEVEN_WORDS: &[&str] = &["theme", "look", "style", "7", "seven"];
const VISTA_WORDS: &[&str] = &["theme", "look", "style", "vista"];
const WIN31_WORDS: &[&str] = &["theme", "look", "style", "3.1", "win31", "windows 3", "program manager"];
const SIZE_WORDS: &[&str] = &["size", "scale", "zoom", "bigger", "smaller", "dpi"];
const COLORS_WORDS: &[&str] = &["color", "colors", "colour", "colours", "vga"];
const MONITOR_LINES_WORDS: &[&str] = &["monitor lines", "monitor", "lines", "crt", "scanlines", "scan lines"];

/// Every command (Windows XP's and Windows 7's looks among them: hidden in 0.1.7, always offered
/// since 0.1.8), in the table's order (the list ranks them; this order only matters as the
/// last tie-break, which never comes: no two have the same name).
pub fn commands() -> Vec<Command> {
    use BarCommand::*;
    let bar = |name: &str, words: &'static [&'static str], c: BarCommand, key: &str| Command {
        name: name.to_string(),
        words,
        action: Action::Bar(c),
        key: format!("bevel95:{key}"),
        folder: FOLDER,
    };
    let mut out = vec![
        bar("Bevel95 Settings", &["settings", "options", "preferences", "setup"], Settings, "settings"),
        bar("Taskbar Properties", &["taskbar", "start menu", "properties", "options", "clock"], Properties, "taskbar-properties"),
        bar("Date/Time Properties", &["date", "time", "clock", "time zone", "calendar"], AdjustDateTime, "date-time"),
    ];
    // Every look the Theme menu offers, Windows XP and Windows 7 after the classic ones (the review
    // of brief 114, a taste point the owner met: "I don't see the new themes in quick search").
    // (Vista among them, also while the menus do not offer it yet: `theme::VISTA_OFFERED`)
    // Windows 3.1 first once it is offered (`theme::WIN31_OFFERED`, since 2026-12-10).
    let looks: &[(crate::theme::Era, BarStyle)] =
        if crate::theme::WIN31_OFFERED { &crate::theme::ALL_SEVEN_LOOKS } else { &crate::theme::EVERY_LOOK };
    for &(era, style) in looks {
        let (words, key) = match style {
            BarStyle::Classic => (LOOK_WORDS, era.setting()),
            BarStyle::Xp => (XP_WORDS, style.setting()),
            BarStyle::Seven => (SEVEN_WORDS, style.setting()),
            BarStyle::Vista => (VISTA_WORDS, style.setting()),
            BarStyle::Win31 => (WIN31_WORDS, style.setting()),
        };
        out.push(Command {
            name: format!("{} look", crate::theme::look_title(era, style)),
            words,
            action: Action::Look(era, style),
            key: format!("bevel95:look-{key}"),
            folder: FOLDER,
        });
    }
    for scale in MENU_SCALES {
        out.push(Command {
            name: format!("Size {scale}\u{d7}"),
            words: SIZE_WORDS,
            action: Action::Size(scale),
            key: format!("bevel95:size-{scale}"),
            folder: FOLDER,
        });
    }
    for depth in Depth::ALL {
        out.push(Command {
            name: depth.title().to_string(),
            words: COLORS_WORDS,
            action: Action::Colors(depth),
            key: format!("bevel95:colors-{}", depth.setting()),
            folder: FOLDER,
        });
    }
    for strength in Strength::ALL {
        out.push(Command {
            name: format!("Monitor Lines {}", strength.title()),
            words: MONITOR_LINES_WORDS,
            action: Action::MonitorLines(strength),
            key: format!("bevel95:monitor-lines-{}", strength.setting()),
            folder: FOLDER,
        });
    }
    out.extend([
        bar("Switch back to Windows", &["taskbar", "windows 11", "switch", "restore"], SwitchToWindowsTaskbar, "windows-taskbar"),
        bar("Show the classic desktop", &["desktop", "classic", "on", "wallpaper"], DesktopOn, "desktop-on"),
        bar("Switch to Windows desktop", &["desktop", "classic", "off", "wallpaper"], DesktopOff, "desktop-off"),
        bar("Run...", &["run", "command", "open"], Run, "run"),
        bar("Shut Down...", &["shut down", "turn off", "restart", "log off", "stand by", "power"], ShutDown, "shut-down"),
        bar("Windows Explorer", &["explorer", "files", "folders", "folder", "file explorer"], Explorer, "explorer"),
        bar("My Computer", &["computer", "drives", "files", "this pc"], MyComputer, "my-computer"),
        bar("My Documents", &["documents", "my documents", "files", "folder", "folders"], MyDocuments, "my-documents"),
        bar("Restart Bevel95", &["restart", "reload"], Restart, "restart"),
        bar("Exit Bevel95", &["exit", "quit", "close"], Exit, "exit"),
        bar(concat!("About ", crate::product_name!()), &["about", "version", "build", "help", "licence", "license"], About, "about"),
        // Opens the latest release page in the browser (brief 100); Bevel95 asks nothing itself.
        bar("Check for updates", &["update", "updates", "check for updates", "new version", "release", "download"], CheckForUpdates, "check-for-updates"),
    ]);
    // Add/Remove Programs, the look's own window (2026-12-05), among Windows' own places.
    out.push(Command {
        name: "Add/Remove Programs".to_string(),
        words: &["programs", "uninstall", "remove", "add or remove programs", "installed", "software", "applications"],
        action: Action::Bar(AddRemovePrograms),
        key: "windows:add-remove-programs".to_string(),
        folder: WINDOWS_FOLDER,
    });
    // Windows' own places (brief 128): the Recycle Bin and the Settings pages a person opens often.
    out.extend(Place::ALL.iter().map(|&place| {
        let (name, words) = place.name_and_words();
        let what = place.address().trim_start_matches("shell:").trim_start_matches("ms-settings:");
        let key = if place == Place::RecycleBin {
            "windows:recycle-bin".to_string()
        } else if what.is_empty() {
            "windows:settings".to_string()
        } else {
            format!("windows:settings-{what}")
        };
        Command { name: name.to_string(), words, action: Action::Windows(place), key, folder: place.folder() }
    }));
    out
}

/// The commands that do something under the bar's `style` (the product audit of 2026-12-02,
/// finding 7: Quick Search listed rows that only the log refused, while the Bevel95 menu greys
/// them): the colors only under the classic style, and no command of the bar's that does nothing
/// there (`BarCommand::shows_nothing_under`).
pub fn commands_under(style: BarStyle) -> Vec<Command> {
    commands()
        .into_iter()
        .filter(|c| match c.action {
            Action::Colors(_) => style == BarStyle::Classic,
            Action::Bar(b) => b.shows_nothing_under(style).is_none(),
            _ => true,
        })
        .collect()
}

/// The bar's style while Quick Search is open (the bar sets it before Quick Search opens: 0 the
/// classic style, 1 XP, 2 Windows 7).
static STYLE: std::sync::atomic::AtomicU8 = std::sync::atomic::AtomicU8::new(0);

/// Sets the bar's style for the list of commands (`style`).
pub fn set_style(style: BarStyle) {
    let n = match style {
        BarStyle::Classic => 0,
        BarStyle::Xp => 1,
        BarStyle::Seven => 2,
        BarStyle::Vista => 3,
        BarStyle::Win31 => 4,
    };
    STYLE.store(n, std::sync::atomic::Ordering::Relaxed);
}

/// The bar's style last set (`set_style`; the classic one until then).
pub fn style() -> BarStyle {
    match STYLE.load(std::sync::atomic::Ordering::Relaxed) {
        1 => BarStyle::Xp,
        2 => BarStyle::Seven,
        3 => BarStyle::Vista,
        4 => BarStyle::Win31,
        _ => BarStyle::Classic,
    }
}

/// `xp_folders = own` as the bar has it (the bar sets it before Quick Search opens; own until then).
static XP_OWN_FOLDERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// Sets whether XP's folders open Bevel95's own folder windows (`xp_folders`).
pub fn set_xp_own_folders(own: bool) {
    XP_OWN_FOLDERS.store(own, std::sync::atomic::Ordering::Relaxed);
}

/// Whether Windows Explorer is Windows' own File Explorer under the bar's style now (7, Vista, XP
/// with `xp_folders = windows`: `folder::shortcut::own_folder_windows`): Quick Search then lists
/// only Windows' own row for it (`find::with_commands`; the person, 2026-12-20: "File Explorer" and
/// two "Windows Explorer" rows all opened Windows' own).
pub fn explorer_is_windows() -> bool {
    !crate::folder::shortcut::own_folder_windows(style(), XP_OWN_FOLDERS.load(std::sync::atomic::Ordering::Relaxed))
}

static XP: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);

/// Whether the bar shows XP's style (the bar sets it before Quick Search opens): the folder
/// windows' rows then show XP's own pictures.
pub fn set_xp(xp: bool) {
    XP.store(xp, std::sync::atomic::Ordering::Relaxed);
}

/// The command's small picture in `era`: that look's own picture of the same thing where it had
/// one (Run, Shut Down, the Taskbar, Windows Explorer, My Computer, Control Panel for Date/Time),
/// Bevel95's own silver B for what is Bevel95's own.
pub fn picture(era: Era, action: Action) -> Option<Icon> {
    if style() == BarStyle::Seven && let Some(icon) = seven_place(action, 16) {
        return Some(icon);
    }
    picture_in(era, XP.load(std::sync::atomic::Ordering::Relaxed), action)
}

fn seven_place(action: Action, side: i32) -> Option<Icon> {
    let kind = match action {
        Action::Bar(BarCommand::Explorer) => ClassicWindow::Folder,
        Action::Bar(BarCommand::MyComputer) => ClassicWindow::MyComputer,
        Action::Bar(BarCommand::MyDocuments) => ClassicWindow::MyDocuments,
        _ => return None,
    };
    Some(crate::seven4::icons::place_row(kind, side))
}

/// `picture` under XP's style (`xp`) or not.
pub fn picture_in(era: Era, xp: bool, action: Action) -> Option<Icon> {
    use BarCommand::*;
    // Under XP's style the folder windows' rows show XP's own 16-pixel pictures.
    if xp {
        use crate::xp_icons::{XpIcon, icon};
        match action {
            Action::Bar(Explorer) => return Some(icon(XpIcon::WindowsExplorer, 16)),
            Action::Bar(MyComputer) => return Some(icon(XpIcon::MyComputer, 16)),
            Action::Bar(MyDocuments) => return Some(icon(XpIcon::MyDocuments, 16)),
            // XP's Start menu's own Run and Turn Off Computer, its Control Panel and Recycle Bin
            // (2026-12-03). The taskbar's properties and Windows Update keep 2000's: no XP picture of
            // them was cut.
            Action::Bar(Run) => {
                return Some(crate::luna::icon_of(const { crate::art::pic("xp4/icon/run-16", crate::art::Look::WinXp) }.bytes(), 16));
            }
            Action::Bar(ShutDown) => {
                return Some(crate::luna::icon_of(const { crate::art::pic("xp4/icon/turn-off-16", crate::art::Look::WinXp) }.bytes(), 16));
            }
            Action::Bar(AdjustDateTime | AddRemovePrograms) => return Some(icon(XpIcon::ControlPanel, 16)),
            Action::Windows(Place::RecycleBin) => return Some(icon(XpIcon::RecycleEmpty, 16)),
            Action::Windows(Place::WindowsUpdate) => {}
            Action::Windows(_) => return Some(icon(XpIcon::ControlPanel, 16)),
            _ => {}
        }
    }
    match action {
        Action::Bar(MyDocuments) => Some(window_icons::icon(era, ClassicWindow::MyDocuments)),
        Action::Bar(Run) => crate::icons::start_icon_small(era, StartEntry::Run),
        Action::Bar(ShutDown) => crate::icons::start_icon_small(era, StartEntry::ShutDown),
        Action::Bar(Properties | SwitchToWindowsTaskbar) => crate::icons::target_icon(era, Target::BarSettings),
        Action::Bar(AdjustDateTime) => Some(window_icons::icon(era, ClassicWindow::ControlPanel)),
        Action::Bar(Explorer) => Some(crate::folder::tree_art::explorer(era)),
        Action::Bar(MyComputer) => Some(window_icons::icon(era, ClassicWindow::MyComputer)),
        // The applet's own small picture (APPWIZ.CPL's icon 1500, alike in 95, 98 and 2000).
        Action::Bar(AddRemovePrograms) => {
            static SMALL: crate::icons::ClassicIcon = crate::icons::ClassicIcon::art("appwiz/small", crate::art::Look::Win98);
            Some(SMALL.icon())
        }
        // Windows' own places in the look's own pictures (brief 128): the Recycle Bin's, and for
        // the Settings pages the look's Control Panel (as Date/Time Properties shows it).
        Action::Windows(Place::RecycleBin) => Some(window_icons::icon(era, ClassicWindow::RecycleBin)),
        // Windows Update in the look's own picture, the Start menu's small one (98 and 2000, and
        // 2000's under XP's style: Bevel95 has no XP picture of it); 95 had none: Control Panel's.
        Action::Windows(Place::WindowsUpdate) => crate::icons::start_icon_small(era, StartEntry::WindowsUpdate)
            .or_else(|| Some(window_icons::icon(era, ClassicWindow::ControlPanel))),
        Action::Windows(_) => Some(window_icons::icon(era, ClassicWindow::ControlPanel)),
        _ => Some(crate::bevel_icon::icon(16)),
    }
}

/// Windows' Settings app, by its place in the shell's list of apps: the picture of Windows' own
/// Settings pages (none of them has a picture of its own).
pub const SETTINGS_APP: &str = "shell:AppsFolder\\windows.immersivecontrolpanel_cw5n1h2txyewy!microsoft.windows.immersivecontrolpanel";

/// A command's row picture at its final size (2026-12-19, the person: "the app icons look low res
/// there"): where it comes from.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Sharp {
    /// The look's own picture (or Bevel95's own) drawn at that size.
    Own(Icon),
    /// Windows' own picture of this file or app (the shell's, read at that size off the window's
    /// thread); meanwhile `Smooth`'s.
    Windows(&'static str),
    /// No picture of the look's own at that size: the classic one enlarged smoothly.
    Smooth(Icon),
}

/// `action`'s row picture `n` pixels square under `style` drawn sharp above size 1: under 7 and
/// Vista Windows 7's own pictures where `art` has one (Windows Explorer, Run, Shut Down Windows'
/// computer, the property sheets' icon; 7's serve Vista, as its Run and Shut Down Windows show
/// them), Windows' own where the command opens Windows' own window (the Settings pages, Date and
/// Time, Programs and Features), Bevel95's own silver B for Bevel95's own commands, else the classic
/// picture enlarged smoothly (the Recycle Bin, Switch back to Windows, Vista's My Computer and My Documents).
/// Under XP: XP's own pictures where `xp_icons` has them, the B, else smoothly.
pub fn sharp_picture(era: Era, style: BarStyle, action: Action, n: i32) -> Sharp {
    use BarCommand::*;
    if style == BarStyle::Seven && let Some(icon) = seven_place(action, n) {
        return Sharp::Own(icon);
    }
    let smooth = || Sharp::Smooth(crate::xp4::resample(&picture_in(era, style == BarStyle::Xp, action).unwrap_or_else(|| crate::bevel_icon::icon(16)), n, n));
    let bevel = || Sharp::Own(crate::xp4::resample(&crate::bevel_icon::icon(32), n, n));
    if style == BarStyle::Xp {
        use crate::xp_icons::{XpIcon, icon};
        return match action {
            Action::Bar(Explorer) => Sharp::Own(icon(XpIcon::WindowsExplorer, n)),
            Action::Bar(MyComputer) => Sharp::Own(icon(XpIcon::MyComputer, n)),
            Action::Bar(MyDocuments) => Sharp::Own(icon(XpIcon::MyDocuments, n)),
            Action::Bar(AdjustDateTime | AddRemovePrograms) => Sharp::Own(icon(XpIcon::ControlPanel, n)),
            Action::Windows(Place::RecycleBin) => Sharp::Own(icon(XpIcon::RecycleEmpty, n)),
            Action::Windows(Place::WindowsUpdate) => smooth(),
            Action::Windows(_) => Sharp::Own(icon(XpIcon::ControlPanel, n)),
            Action::Bar(Run | ShutDown | Properties | SwitchToWindowsTaskbar) => smooth(),
            _ => bevel(),
        };
    }
    let master = |hd: u8| {
        let m = crate::aero_controls::HD[usize::from(hd)];
        let pm = crate::seven4::sample(m.pic.bytes(), m.w, crate::fb::Rect::new(0, 0, m.w, m.h), n, n);
        Sharp::Own(crate::aero_controls::straight(Icon { width: pm.w, height: pm.h, pixels: pm.px }))
    };
    let vista = style == BarStyle::Vista;
    match action {
        Action::Bar(Explorer) => Sharp::Own(crate::style_pictures::seven_window(ClassicWindow::Folder, n)),
        Action::Bar(Run) => master(crate::aero_controls::H_RUN_ICON),
        Action::Bar(ShutDown) => master(crate::aero_controls::H_SHUTDOWN_ICON),
        // Under 7 Windows 7's own Taskbar and Start Menu Properties (its caption's picture); under Vista
        // Windows' own Settings page.
        Action::Bar(Properties) if !vista => master(crate::aero_controls::H_SHEET_ICON),
        Action::Bar(Properties) => Sharp::Windows(SETTINGS_APP),
        // Under 7 Windows 7's Date and Time (timedate.cpl's own picture); under Vista Windows' own page.
        Action::Bar(AdjustDateTime) if !vista => Sharp::Windows(TIMEDATE),
        Action::Bar(AdjustDateTime) => Sharp::Windows(SETTINGS_APP),
        Action::Bar(AddRemovePrograms) => Sharp::Windows(APPWIZ),
        Action::Bar(MyComputer | MyDocuments | SwitchToWindowsTaskbar) => smooth(),
        Action::Windows(Place::RecycleBin) => smooth(),
        Action::Windows(_) => Sharp::Windows(SETTINGS_APP),
        _ => bevel(),
    }
}

/// Windows' Date and Time and Programs and Features, whose own pictures Windows shows for them (the
/// files in Windows' system folder; the platform puts the folder in front: `windows_file`).
pub const TIMEDATE: &str = "timedate.cpl";
pub const APPWIZ: &str = "appwiz.cpl";

#[cfg(test)]
mod tests {
    use super::*;

    /// Every command has a picture at the final size under 7, Vista and XP, `n` square; under 7 and
    /// Vista none is another look's (XP's) picture.
    #[test]
    fn every_command_has_a_sharp_picture() {
        for style in [BarStyle::Seven, BarStyle::Vista, BarStyle::Xp] {
            for c in commands_under(style) {
                for n in [20, 24, 28, 32, 48] {
                    match sharp_picture(Era::Win2000, style, c.action, n) {
                        Sharp::Own(i) | Sharp::Smooth(i) => assert_eq!((i.width, i.height), (n, n), "{} under {style:?}", c.name),
                        Sharp::Windows(f) => assert!(style != BarStyle::Xp && !f.is_empty(), "{}", c.name),
                    }
                }
            }
        }
        let xp_explorer = crate::xp_icons::icon(crate::xp_icons::XpIcon::WindowsExplorer, 32);
        assert_ne!(sharp_picture(Era::Win2000, BarStyle::Seven, Action::Bar(BarCommand::Explorer), 32), Sharp::Own(xp_explorer));
    }

    /// Quick Search lists only what does something under the bar's style (the product audit of
    /// 2026-12-02, finding 7): every command under the classic style; no colors under XP and 7, and
    /// under 7 not the desktop's two rows either, as the Bevel95 menu greys them.
    #[test]
    fn rows_that_do_nothing_under_a_style_are_not_listed() {
        assert_eq!(commands_under(BarStyle::Classic).len(), commands().len());
        for style in [BarStyle::Xp, BarStyle::Seven] {
            let under = commands_under(style);
            assert!(!under.iter().any(|c| matches!(c.action, Action::Colors(_))), "{style:?}");
            assert!(under.iter().all(|c| !matches!(c.action, Action::Bar(b) if b.shows_nothing_under(style).is_some())));
        }
        let seven = commands_under(BarStyle::Seven);
        assert!(!seven.iter().any(|c| c.action == Action::Bar(BarCommand::DesktopOn) || c.action == Action::Bar(BarCommand::DesktopOff)));
        assert!(commands_under(BarStyle::Xp).iter().any(|c| c.action == Action::Bar(BarCommand::DesktopOn)), "XP has its desktop");
        assert_eq!(style(), BarStyle::Classic, "the classic style until the bar says otherwise");
    }

    /// The folder windows' three rows are found by the words a person types (the owner, 2026-11-30,
    /// under XP's style) and show XP's own pictures under XP's style.
    #[test]
    fn the_folder_windows_rows_are_found_by_their_words() {
        let all = commands();
        let found = |word: &str| -> Vec<&str> { all.iter().filter(|c| c.name.to_lowercase().contains(word) || c.words.contains(&word)).map(|c| c.name.as_str()).collect() };
        assert!(found("explorer").contains(&"Windows Explorer"));
        assert!(found("computer").contains(&"My Computer"));
        assert!(found("documents").contains(&"My Documents"));
        for word in ["files", "folder"] {
            assert!(found(word).contains(&"Windows Explorer") && found(word).contains(&"My Documents"), "{word}");
        }
        let xp = picture_in(Era::Win2000, true, Action::Bar(BarCommand::Explorer)).unwrap();
        assert_eq!(xp.pixels, crate::xp_icons::icon(crate::xp_icons::XpIcon::WindowsExplorer, 16).pixels);
        let docs = picture_in(Era::Win2000, true, Action::Bar(BarCommand::MyDocuments)).unwrap();
        assert_eq!(docs.pixels, crate::xp_icons::icon(crate::xp_icons::XpIcon::MyDocuments, 16).pixels);
    }

    /// The owner (2026-12-02): "the windows update quick search item should match the start menu /
    /// normal icon for it". 98 and 2000 (and 2000's under XP's style): the Start menu's small
    /// picture; 95 had no Windows Update: Control Panel's, as the other Settings rows. It still
    /// opens Windows Update's page, the Start menu's entry's address.
    #[test]
    fn windows_update_shows_the_looks_own_picture() {
        let update = Action::Windows(Place::WindowsUpdate);
        for (era, xp) in [(Era::Win98, false), (Era::Win2000, false), (Era::Win2000, true)] {
            let own = crate::icons::start_icon_small(era, StartEntry::WindowsUpdate).unwrap();
            assert_eq!(picture_in(era, xp, update).unwrap().pixels, own.pixels, "{era:?} xp {xp}");
            assert_ne!(own.pixels, window_icons::icon(era, ClassicWindow::ControlPanel).pixels);
        }
        assert_eq!(picture_in(Era::Win95, false, update).unwrap().pixels, window_icons::icon(Era::Win95, ClassicWindow::ControlPanel).pixels);
        // The other Settings rows keep Control Panel's.
        assert_eq!(picture_in(Era::Win98, false, Action::Windows(Place::Sound)).unwrap().pixels, window_icons::icon(Era::Win98, ClassicWindow::ControlPanel).pixels);
        assert_eq!(Place::WindowsUpdate.address(), "ms-settings:windowsupdate");
        // One row of that name.
        assert_eq!(commands().iter().filter(|c| c.name == "Windows Update").count(), 1);
    }

    #[test]
    fn the_table_holds_each_thing_to_do_once() {
        let all = commands();
        let names: Vec<&str> = all.iter().map(|c| c.name.as_str()).collect();
        assert_eq!(
            names,
            [
                "Bevel95 Settings",
                "Taskbar Properties",
                "Date/Time Properties",
                "Windows 3.1 look",
                "Windows 95 look",
                "Windows 98 look",
                "Windows 2000 look",
                "Windows XP look",
                "Windows Vista look",
                "Windows 7 look",
                "Size 1\u{d7}",
                "Size 1.25\u{d7}",
                "Size 1.5\u{d7}",
                "Size 1.75\u{d7}",
                "Size 2\u{d7}",
                "Size 2.25\u{d7}",
                "Size 2.5\u{d7}",
                "Size 2.75\u{d7}",
                "Size 3\u{d7}",
                "Size 3.25\u{d7}",
                "Size 3.5\u{d7}",
                "Size 3.75\u{d7}",
                "Size 4\u{d7}",
                "16 Colors",
                "256 Colors",
                "True Color",
                "Monitor Lines Off",
                "Monitor Lines Light",
                "Monitor Lines Medium",
                "Monitor Lines Strong",
                "Switch back to Windows",
                "Show the classic desktop",
                "Switch to Windows desktop",
                "Run...",
                "Shut Down...",
                "Windows Explorer",
                "My Computer",
                "My Documents",
                "Restart Bevel95",
                "Exit Bevel95",
                "About Bevel95",
                "Check for updates",
                "Add/Remove Programs",
                "Recycle Bin",
                "Windows Settings",
                "Bluetooth & devices",
                "Display",
                "Sound",
                "Network & internet",
                "Wi-Fi",
                "Personalization",
                "Installed apps",
                "Windows Update",
                "Mouse",
                "Printers & scanners",
                "Power",
                "Date & time",
                "Storage",
                "About",
            ]
        );
        // Names and keys are unique; keys are never a file.
        let mut keys: Vec<&str> = all.iter().map(|c| c.key.as_str()).collect();
        keys.sort();
        keys.dedup();
        assert_eq!(keys.len(), all.len());
        assert!(all.iter().all(|c| c.key.starts_with(if c.folder == FOLDER { "bevel95:" } else { "windows:" })));
        // Each look and size the menus offer.
        for &(era, style) in crate::theme::LOOKS {
            assert!(all.iter().any(|c| c.action == Action::Look(era, style)));
        }
        let seven = all.iter().find(|c| c.action == Action::Look(Era::Win2000, BarStyle::Seven)).unwrap();
        assert_eq!(seven.key, "bevel95:look-7");
        assert!(seven.words.contains(&"seven") && !seven.words.contains(&"classic"));
        for s in MENU_SCALES {
            assert!(all.iter().any(|c| c.action == Action::Size(s)));
        }
        for d in Depth::ALL {
            assert!(all.iter().any(|c| c.action == Action::Colors(d) && c.words.contains(&"color") && c.words.contains(&"colors")));
        }
        // Monitor Lines' four, found by its other words too (brief 102).
        for s in Strength::ALL {
            let c = all.iter().find(|c| c.action == Action::MonitorLines(s)).expect("each strength");
            for word in ["crt", "scanlines", "lines", "monitor lines"] {
                assert!(c.words.contains(&word), "{word}");
            }
        }
        assert!(all.iter().all(|c| c.words.iter().all(|w| *w == w.to_lowercase())));
        // Every command has a picture in every look.
        for era in Era::ALL {
            for c in &all {
                assert!(picture(era, c.action).is_some_and(|i| i.width == 16 && i.height == 16), "{era:?} {}", c.name);
            }
        }
    }

    /// Brief 128: Windows' own places, each opened by a fixed address (the Recycle Bin as the
    /// desktop's icon, the Settings pages by `ms-settings:`), in the look's own pictures, shown
    /// under every style.
    #[test]
    fn windows_places_open_by_fixed_addresses() {
        let all = commands();
        let places: Vec<&Command> = all.iter().filter(|c| matches!(c.action, Action::Windows(_))).collect();
        assert_eq!(places.len(), Place::ALL.len());
        for c in &places {
            let Action::Windows(place) = c.action else { unreachable!() };
            let address = place.address();
            if place == Place::RecycleBin {
                assert_eq!(address, "shell:RecycleBinFolder", "what the desktop's Recycle Bin opens");
                assert_eq!(c.folder, WINDOWS_FOLDER);
            } else {
                assert!(address.starts_with("ms-settings:"), "{address}");
                assert!(address.bytes().all(|b| b.is_ascii_lowercase() || b == b'-' || b == b':'), "{address}");
                assert_eq!(c.folder, SETTINGS_FOLDER);
            }
        }
        let addresses: Vec<&str> = Place::ALL.iter().map(|p| p.address()).collect();
        let mut unique = addresses.clone();
        unique.sort();
        unique.dedup();
        assert_eq!(unique.len(), addresses.len());
        // The look's own pictures: the Recycle Bin's, and Control Panel's for the Settings pages.
        for era in Era::ALL {
            assert_eq!(picture(era, Action::Windows(Place::RecycleBin)), Some(window_icons::icon(era, ClassicWindow::RecycleBin)));
            assert_eq!(picture(era, Action::Windows(Place::Bluetooth)), Some(window_icons::icon(era, ClassicWindow::ControlPanel)));
        }
        assert_eq!(commands().iter().filter(|c| matches!(c.action, Action::Windows(_))).count(), Place::ALL.len());
    }
}
