//! What a program paints with, as the bar is set up: the look (Windows 95, 98 or 2000), its
//! colors (True Color, 256 Colors or 16 Colors) and the size from Bevel95's settings.txt, and that look's
//! letters (stored in the program: `font::letters`). A program reads it when it
//! starts and again when the bar says its look or size changed (`kit::Hosted::look_changed`).
//! While the bar's welcome holds the settings, what it previews is read instead (`preview`).


use bevel_core::config;
use bevel_core::language::{self, Language};
use bevel_core::scale::Scale;
use bevel_core::theme::{self, Depth, Era};
use windows_sys::Win32::Foundation::{POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint};
use windows_sys::Win32::UI::HiDpi::{
    DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2, GetDpiForMonitor, MDT_EFFECTIVE_DPI, SetProcessDpiAwarenessContext,
};

use crate::font;
use crate::kit::Look;
use crate::log::data_dir;

/// The display language is independent of the keyboard layout and regional date format.
/// Let only the programs with translated menus link the words into their executables.
pub fn select_language(requested: Language) {
    static CHECKED: std::sync::Once = std::sync::Once::new();
    CHECKED.call_once(|| language::report_errors(crate::log::log));
    let display = if requested == Language::Auto { windows_language() } else { Language::En };
    language::select(requested, display);
}

/// What `auto` means on this PC: Windows' display language where Bevel95 has its words, else
/// English (never `Auto`). The welcome's Language list shows its label in it.
pub fn windows_language() -> Language {
    // SAFETY: this reads a LANGID for the current user and takes no arguments.
    let id = unsafe { windows_sys::Win32::Globalization::GetUserDefaultUILanguage() };
    // A supplemental display language can share the same placeholder LANGID
    // (LOCALE_CUSTOM_UI_DEFAULT) with unrelated languages. Only then ask for a name.
    if id == 0x1400 { supplemental_display_language() } else { Language::from_windows(id) }
}

fn supplemental_display_language() -> Language {
    use windows_sys::Win32::Globalization::{GetUserPreferredUILanguages, MUI_LANGUAGE_NAME};
    let (mut count, mut length) = (0, 0);
    // SAFETY: with a null buffer this returns the required number of UTF-16 code units.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, std::ptr::null_mut(), &mut length) } == 0 {
        crate::log::log_win32("GetUserPreferredUILanguages (length)");
        return Language::En;
    }
    if length == 0 {
        return Language::En;
    }
    let mut names = vec![0; length as usize];
    // SAFETY: the buffer holds length code units. A changed list that no longer fits fails the call.
    if unsafe { GetUserPreferredUILanguages(MUI_LANGUAGE_NAME, &mut count, names.as_mut_ptr(), &mut length) } == 0 {
        crate::log::log_win32("GetUserPreferredUILanguages (names)");
        return Language::En;
    }
    first_display_language(&names)
}

fn first_display_language(names: &[u16]) -> Language {
    let first = names.split(|&c| c == 0).next().unwrap_or_default();
    let tag = String::from_utf16_lossy(first);
    match tag.split('-').next() {
        Some(code) if code.eq_ignore_ascii_case("es") => Language::Es,
        Some(code) if code.eq_ignore_ascii_case("sv") => Language::Sv,
        _ if tag.eq_ignore_ascii_case("pt-BR") => Language::PtBr,
        Some(code) if code.eq_ignore_ascii_case("pt") => Language::PtPt,
        _ => Language::En,
    }
}

/// Program Manager reads the language at startup and when the bar sends a change of look.
pub fn load_language() {
    select_language(settings().language);
}

/// Makes this process draw in real screen pixels (the pictures are enlarged by whole numbers
/// here, never smoothed by Windows). Once, before any window.
pub fn dpi_aware() {
    // SAFETY: a plain call with a predefined constant (failing because it is already set is fine).
    unsafe { SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2) };
}

/// The main screen without the taskbar's strip, and its DPI.
pub fn main_screen() -> (RECT, u32) {
    // SAFETY: valid out-pointers.
    unsafe {
        let monitor = MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY);
        let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        GetMonitorInfoW(monitor, &mut info);
        let (mut dpi_x, mut dpi_y) = (96, 96);
        GetDpiForMonitor(monitor, MDT_EFFECTIVE_DPI, &mut dpi_x, &mut dpi_y);
        (info.rcWork, dpi_x)
    }
}

/// The look and size Bevel95 is set to (settings.txt in Bevel95's folder; the defaults without
/// one), with the look's letters.
pub fn load() -> (Era, Look) {
    let settings = settings();
    let scale = settings.scale_at(main_screen().1);
    (settings.era, for_settings(&settings, scale))
}

/// The look of `settings` at `scale`: under Windows XP's bar style the 2000 look's theme as the
/// bar's XP style holds it (`theme::WINXP`: every window then gets XP's frame, `luna`; XP folder windows).
fn for_settings(settings: &config::Config, scale: Scale) -> Look {
    bevel_core::luna::set_upscaled(settings.xp_upscaled);
    bevel_core::aero_controls::set_upscaled(settings.seven_upscaled);
    bevel_core::aero_controls::set_vista_upscaled(settings.vista_upscaled);
    bevel_core::aero_controls::set_smooth_letters(settings.seven_smooth_letters, settings.vista_smooth_letters);
    let look = for_look(settings.era, settings.colors, scale);
    if xp_frame(settings.bar_style) { Look { theme: &theme::WINXP_DIALOGS, ..look } } else { look }
}

/// Whether windows get XP's frame under the bar style `style`: under XP's, when the shared art
/// file's pictures can be drawn. Without them (Setup's windows before anything is installed, its
/// messages) the window keeps the 2000 look's classic frame (decisions.md, "The shared art file").
fn xp_frame(style: theme::BarStyle) -> bool {
    style == theme::BarStyle::Xp && bevel_core::art_file::available()
}

fn settings() -> config::Config {
    // Missing or unreadable: the defaults (only read here; the bar keeps the file).
    let text = settings_read().text().unwrap_or_default();
    with_icon_style(xp_as_2000(config::parse(&text).0))
}

/// settings.txt as the programs see it: while the bar's welcome holds the settings (nothing saved
/// before its OK), the settings it previews, as if saved (`preview`); else the file.
fn settings_read() -> crate::state_file::Read {
    crate::preview::or_file(crate::preview::text(), || crate::state_file::read(&data_dir().join("settings.txt")))
}

/// Today's icons in the old style or not (`icon_style`, by hand only): the program follows the
/// line each time it reads its look.
fn with_icon_style(settings: config::Config) -> config::Config {
    bevel_core::icon_style::set_style(settings.icon_style);
    settings
}

/// Under Windows XP's bar style (brief 112) every program shows the 2000 look in True Color.
/// Under Windows 3.1's (2026-12-10) the 95 look in 16 colors (`BarStyle::windows_look`).
fn xp_as_2000(mut settings: config::Config) -> config::Config {
    let (era, colors) = settings.bar_style.windows_look(settings.era, settings.colors);
    settings.era = era;
    settings.colors = colors;
    settings
}

/// Tabs in folder windows (brief 110): where the row goes and where its X goes.
pub type FolderTabs = (bevel_core::folder::tabs::Place, bevel_core::folder::tabs::CloseAt);

/// The look and size as `load` gives them, and the folder windows' tabs, from ONE read of
/// settings.txt (the second review's N1). The tabs are None when the file is there but cannot
/// be read, or is empty for a moment (a save caught half way): then nothing is known of them,
/// and a window keeps its tabs as they are; an unreadable file is never taken for "off". (The
/// look itself still falls back to the defaults on such a file, as it always did.)
pub fn load_with_tabs() -> (Era, Look, Option<FolderTabs>) {
    let (era, look, tabs, _) = folder_settings();
    (era, look, tabs)
}

/// Explorer's frame and tabs must come from the same settings read as its scale.
pub type FolderGlass = (bevel_core::seven::glass::Colorization, bool, bool);

pub fn folder_settings() -> (Era, Look, Option<FolderTabs>, Option<FolderGlass>) {
    let (settings, tabs) = settings_and_tabs(settings_read());
    let scale = settings.scale_at(main_screen().1);
    let glass = (settings.bar_style == theme::BarStyle::Seven).then_some((settings.seven_color, settings.seven_aero, settings.seven_transparency));
    (settings.era, for_settings(&settings, scale), tabs, glass)
}

/// The settings a reading gives, and the tabs when the reading says what they are.
fn settings_and_tabs(read: crate::state_file::Read) -> (config::Config, Option<FolderTabs>) {
    use crate::state_file::Read;
    let known = match &read {
        Read::Missing => true,
        Read::Text(text) => !text.trim().is_empty(),
        Read::Unreadable(_) => false,
    };
    let settings = xp_as_2000(config::parse(&read.text().unwrap_or_default()).0);
    if known {
        bevel_core::icon_style::set_style(settings.icon_style);
    }
    // Tabs in XP's folder windows as in the classic looks, drawn as XP's tab control (the owner,
    // 2026-11-30: "the normal shell tabs will work fine actually"; `folder::tabs::paint_xp`).
    let place = settings.folder_tabs;
    let tabs = known.then_some((place, settings.folder_tabs_close));
    (settings, tabs)
}

/// The colors Bevel95 is set to (True Color, 256 Colors or 16 Colors; settings.txt).
pub fn colors() -> Depth {
    settings().colors
}

/// The bar's style as settings.txt has it (Program Manager is the shell only under Windows 3.1's).
pub fn bar_style() -> theme::BarStyle {
    settings().bar_style
}

/// What the Programs menu shows (`programs` in settings.txt): Program Manager's groups follow it.
pub fn programs_shown() -> bevel_core::programs::Shown {
    settings().programs
}

/// The same letters and theme for a caller that supplies its own era and logical scale (in the
/// colors Bevel95 is set to).
pub fn for_era(era: Era, scale: Scale) -> Look {
    let settings = settings();
    let look = for_look(era, settings.colors, scale);
    // The 2000 look under XP's bar style: XP's frame (XP folder windows).
    if era == Era::Win2000 && xp_frame(settings.bar_style) { Look { theme: &theme::WINXP_DIALOGS, ..look } } else { look }
}

/// `for_look` with the bar's style: the 2000 look under XP's style gets XP's frame (XP folder windows).
pub fn for_look_in(era: Era, depth: Depth, scale: Scale, style: theme::BarStyle) -> Look {
    let look = for_look(era, depth, scale);
    if era == Era::Win2000 && xp_frame(style) { Look { theme: &theme::WINXP_DIALOGS, ..look } } else { look }
}

/// The stored letters and theme of `era` in `depth` colors at `scale`. Nothing here asks Windows:
/// since 0.1.5 (brief 89) the letters are stored in the program, so a look can always be made.
pub fn for_look(era: Era, depth: Depth, scale: Scale) -> Look {
    let theme = theme::theme_in(era, depth);
    let regular = font::letters(theme.font_face, theme.font_px, false).with_period_glyphs();
    let bold = font::letters(theme.font_face, theme.font_px, true).with_period_glyphs();
    Look { theme, regular, bold, scale }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::state_file::Read;
    use bevel_core::folder::tabs::{CloseAt, Place};

    #[test]
    fn supplemental_locales_follow_only_the_first_display_language() {
        for (tag, expected) in [
            ("es-419", Language::Es),
            ("es-MX", Language::Es),
            ("sv-FI", Language::Sv),
            ("pt-br", Language::PtBr),
            ("pt-PT", Language::PtPt),
            ("pt-AO", Language::PtPt),
            ("pt-MZ", Language::PtPt),
            ("pt", Language::PtPt),
            ("esx", Language::En),
            ("fr-FR", Language::En),
        ] {
            let list: Vec<u16> = format!("{tag}\0pt-BR\0\0").encode_utf16().collect();
            assert_eq!(first_display_language(&list), expected);
        }
        assert_eq!(first_display_language(&[]), Language::En);
    }

    /// N1 of the second review: a settings.txt that cannot be read (or is empty for a moment)
    /// never says "tabs off"; a missing one is the defaults; a readable one says what it holds,
    /// and the look comes from the same read.
    #[test]
    fn an_unreadable_settings_file_says_nothing_of_the_tabs() {
        let (s, tabs) = settings_and_tabs(Read::Unreadable("not UTF-8".into()));
        assert_eq!(tabs, None);
        assert_eq!(s.era, config::Config::default().era, "the look falls back to the defaults, as before");
        assert_eq!(settings_and_tabs(Read::Text("  \r\n".into())).1, None);
        // The defaults: on since the owner's change of 2026-11-25.
        assert_eq!(settings_and_tabs(Read::Missing).1, Some((Place::OverFiles, CloseAt::Tab)));
        let text = "era = win2000\nfolder_tabs = above_menu\nfolder_tabs_close = tab\n";
        let (s, tabs) = settings_and_tabs(Read::Text(text.into()));
        assert_eq!(tabs, Some((Place::AboveMenu, CloseAt::Tab)));
        assert_eq!(s.era, Era::Win2000);
        let (_, tabs) = settings_and_tabs(Read::Text("folder_tabs = off\n".into()));
        assert_eq!(tabs.map(|t| t.0), Some(Place::Off), "a file that says off is off");
    }
}
