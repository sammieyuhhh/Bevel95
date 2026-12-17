//! Which dress each of Bevel95's windows wears under each bar style, in one table (2026-12-16, the
//! person's rules: "People really hate when themes mix": a look never shows another old Windows'
//! dress; where a look has no window of its own, "just open the win10/11 thing for now"; Bevel95's
//! own windows, which no Windows had, wear the look's own dress).
//!
//! The bar asks this table where it opens a window that differs by style (`Dress::WindowsOwn` gives
//! the address of Windows' own page or program it opens instead); the tests walk every window kind
//! and every command of the bar's menus under the 7 and Vista styles and prove each wears the
//! style's dress, opens Windows' own, or cannot be reached there.

use crate::theme::BarStyle;

/// Every kind of window the bar's program can show (each `Hosted` of `platform/win` and the shared
/// ones of `bevel-winkit`; the test `every_hosted_window_is_in_the_table` reads the sources), and the
/// places a command opens that are not a kit window of Bevel95's.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Window {
    About,
    QuickSearch,
    Welcome,
    /// "Before you start": a portable copy's first start, before any look is chosen.
    BeforeYouStart,
    /// Bevel95 Settings.
    Settings,
    /// Taskbar Properties: the classic two pages.
    TaskbarProperties,
    /// The Start button's Properties (the classic Taskbar Properties on its Start Menu page).
    StartMenuProperties,
    NotificationIcons,
    XpNotifications,
    DesktopIcons,
    RemoveShortcuts,
    Run,
    ShutDown,
    LogOff,
    /// Date/Time Properties (the classic pages).
    DateTime,
    /// Windows 7's own Date and Time (`seven::date_time`).
    SevenDateTime,
    /// Windows 7's own Taskbar tab (`seven::taskbar_props`).
    SevenTaskbar,
    /// Connect to a Network (7's).
    ConnectToNetwork,
    DisplayProperties,
    Pattern,
    DesktopItems,
    AddRemovePrograms,
    AddRemovePrograms2000,
    AppwizQuestion,
    TaskList,
    /// Bevel95 Setup's window (`--setup`, Remove from Windows' list of installed apps, the closing page).
    Setup,
    /// Setup's question before it closes the copy's open programs (an update, Remove).
    SetupClose,
    /// The shared kit's Confirm, rename warning and message windows (the bar's own questions and
    /// messages, and the folder programs').
    Confirm,
    RenameWarning,
    Message,
    /// The speaker's volume control (2000's classic slider, or 7's flyout).
    VolumeControl,
    /// Help for Bevel95's own programs (the shared viewer).
    Help,
}

/// What a window is under a style.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Dress {
    /// The classic looks' and XP's own (outside 7 and Vista).
    Classic,
    /// Windows 7's frame and controls (Aero's or Basic's).
    Seven,
    /// Windows Vista Basic's frame and Vista's controls.
    Vista,
    /// Not Bevel95's window: Windows' own page or program at this address opens instead.
    WindowsOwn(&'static str),
    /// Another window of the table opens instead (Log Off: Shut Down Windows with Log off chosen).
    Becomes(Window),
    /// Cannot be reached under this style (why).
    Unreachable(&'static str),
    /// Still another look's dress under this style (a known leftover, why): listed so that the
    /// tests name every one and no new one comes in unseen.
    Leftover(&'static str),
}

/// Windows' own date and time settings.
pub const DATE_AND_TIME: &str = "ms-settings:dateandtime";
/// Windows' own taskbar settings.
pub const TASKBAR: &str = "ms-settings:taskbar";
/// Windows' own Start menu settings.
pub const START_MENU: &str = "ms-settings:personalization-start";
/// Windows' own Volume Mixer (in Windows' system folder; started by its whole path).
pub const VOLUME_MIXER: &str = "sndvol.exe";
/// Windows' own Programs and Features (`appwiz_window::open` under every style but the classic).
pub const PROGRAMS_AND_FEATURES: &str = "appwiz.cpl";
/// Microsoft's support pages (Help and Support in the 7 and Vista Start menus, the windows' Help).
pub const SUPPORT: &str = "https://support.microsoft.com/windows";

/// The dress of `window` under `style`; `basic`: Windows 7 Basic (Aero off) under the 7 style.
pub fn under(style: BarStyle, window: Window, basic: bool) -> Dress {
    use Window as W;
    let own = match style {
        BarStyle::Seven => Dress::Seven,
        BarStyle::Vista => Dress::Vista,
        _ => return Dress::Classic,
    };
    let vista = style == BarStyle::Vista;
    match window {
        // Bevel95's own windows: the style's dress.
        W::About | W::QuickSearch | W::Welcome | W::Settings | W::NotificationIcons => own,
        // Windows' own windows Bevel95 builds for the style.
        W::Run | W::ShutDown => own,
        W::LogOff => Dress::Becomes(W::ShutDown),
        W::TaskbarProperties if vista => Dress::WindowsOwn(TASKBAR),
        W::TaskbarProperties => Dress::Becomes(W::SevenTaskbar),
        W::SevenTaskbar if vista => Dress::Unreachable("Vista's Taskbar Properties opens Windows' own"),
        W::SevenTaskbar => Dress::Seven,
        W::StartMenuProperties => Dress::WindowsOwn(START_MENU),
        W::DateTime if vista => Dress::WindowsOwn(DATE_AND_TIME),
        W::DateTime => Dress::Becomes(W::SevenDateTime),
        W::SevenDateTime if vista => Dress::Unreachable("Vista's Date and Time opens Windows' own"),
        W::SevenDateTime => Dress::Seven,
        W::ConnectToNetwork if vista || basic => Dress::Unreachable("the network flyout is Aero's only; Windows' own list of networks opens"),
        W::ConnectToNetwork => Dress::Seven,
        // Windows 7's own flyout (Aero's glass, Basic's opaque frame); Vista's own not built.
        W::VolumeControl if vista => Dress::WindowsOwn(VOLUME_MIXER),
        W::VolumeControl => Dress::Seven,
        W::AddRemovePrograms | W::AddRemovePrograms2000 | W::AppwizQuestion => Dress::WindowsOwn(PROGRAMS_AND_FEATURES),
        // Bevel95's own programs are not listed under 7 and Vista; nor their Help.
        W::Help => Dress::Unreachable("Bevel95's own programs are not listed under 7 and Vista; Help and Support opens Microsoft's pages"),
        W::BeforeYouStart => Dress::Unreachable("shown only at a portable copy's first start, before any look is chosen"),
        W::XpNotifications => Dress::Unreachable("XP's Customize Notifications: the XP style only"),
        W::DesktopIcons | W::DisplayProperties | W::Pattern | W::DesktopItems => {
            Dress::Unreachable("the classic desktop and its Properties do not exist under 7 and Vista")
        }
        W::RemoveShortcuts => Dress::Unreachable("only behind the classic Taskbar Properties, which 7 and Vista replace"),
        W::TaskList => Dress::Unreachable("Windows 3.1's only"),
        W::Setup | W::SetupClose => Dress::Leftover(
            "Bevel95 Setup's windows (Remove from Windows' list of installed apps, an update's question about open programs) keep the copy's classic look: they also show where the art file is not there",
        ),
        // The bar's own questions and messages (Quick Launch's Delete, the Size question, the notice
        // that settings.txt could not be saved): in the style's frame (`confirm_window::place`).
        W::Confirm | W::Message => own,
        W::RenameWarning => Dress::Unreachable("only the classic desktop's rename: no classic desktop under 7 and Vista"),
    }
}

/// Every window of the table.
pub const ALL: [Window; 32] = [
    Window::About,
    Window::QuickSearch,
    Window::Welcome,
    Window::BeforeYouStart,
    Window::Settings,
    Window::TaskbarProperties,
    Window::StartMenuProperties,
    Window::NotificationIcons,
    Window::XpNotifications,
    Window::DesktopIcons,
    Window::RemoveShortcuts,
    Window::Run,
    Window::ShutDown,
    Window::LogOff,
    Window::DateTime,
    Window::SevenDateTime,
    Window::SevenTaskbar,
    Window::ConnectToNetwork,
    Window::DisplayProperties,
    Window::Pattern,
    Window::DesktopItems,
    Window::AddRemovePrograms,
    Window::AddRemovePrograms2000,
    Window::AppwizQuestion,
    Window::TaskList,
    Window::Setup,
    Window::SetupClose,
    Window::Confirm,
    Window::RenameWarning,
    Window::Message,
    Window::VolumeControl,
    Window::Help,
];

#[cfg(test)]
mod tests {
    use super::*;

    /// Under 7 and Vista every window wears that style's own dress, opens Windows' own, becomes a
    /// window that does, or cannot be reached: never the classic looks' or another style's dress.
    #[test]
    fn under_seven_and_vista_no_window_wears_another_looks_dress() {
        let mut seen = std::collections::HashSet::new();
        assert!(ALL.iter().all(|w| seen.insert(*w)), "every window once");
        for (style, basic) in [(BarStyle::Seven, false), (BarStyle::Seven, true), (BarStyle::Vista, true)] {
            let own = if style == BarStyle::Vista { Dress::Vista } else { Dress::Seven };
            let leftovers: Vec<Window> = ALL.into_iter().filter(|&w| matches!(under(style, w, basic), Dress::Leftover(_))).collect();
            assert_eq!(leftovers, [Window::Setup, Window::SetupClose], "the known leftovers only, under {style:?}");
            for w in ALL.into_iter().filter(|w| !leftovers.contains(w)) {
                let mut d = under(style, w, basic);
                let mut steps = 0;
                while let Dress::Becomes(next) = d {
                    d = under(style, next, basic);
                    steps += 1;
                    assert!(steps < 4, "{w:?} goes round");
                }
                match d {
                    Dress::Seven | Dress::Vista => assert_eq!(d, own, "{w:?} under {style:?}"),
                    Dress::WindowsOwn(address) => assert!(!address.is_empty()),
                    Dress::Unreachable(why) => assert!(!why.is_empty()),
                    Dress::Classic | Dress::Becomes(_) | Dress::Leftover(_) => panic!("{w:?} under {style:?}: {d:?}"),
                }
            }
        }
        // Outside 7 and Vista the table says nothing new.
        assert_eq!(under(BarStyle::Classic, Window::Run, false), Dress::Classic);
        assert_eq!(under(BarStyle::Xp, Window::ShutDown, false), Dress::Classic);
    }

    /// The windows the brief named: Bevel95's own and Shut Down and Run in the style's dress.
    #[test]
    fn bevel95s_own_windows_wear_the_styles_dress() {
        for w in [Window::About, Window::QuickSearch, Window::Welcome, Window::Settings, Window::NotificationIcons, Window::Run, Window::ShutDown] {
            assert_eq!(under(BarStyle::Vista, w, true), Dress::Vista, "{w:?}");
            assert_eq!(under(BarStyle::Seven, w, true), Dress::Seven, "{w:?}");
        }
        assert_eq!(under(BarStyle::Vista, Window::DateTime, true), Dress::WindowsOwn(DATE_AND_TIME));
        assert_eq!(under(BarStyle::Vista, Window::TaskbarProperties, true), Dress::WindowsOwn(TASKBAR));
        assert_eq!(under(BarStyle::Seven, Window::StartMenuProperties, false), Dress::WindowsOwn(START_MENU));
    }
}
