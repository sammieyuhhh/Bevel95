//! The bar's windows on the control kit: the shared window host (`bevel_winkit::kit`) with what
//! the bar paints with. Each window's state lives in the host's list, not in the bar's `App`;
//! the look, the fonts and the size are copied from the bar when a window opens (`retheme`
//! after a look change), so painting never waits for the bar.

pub use bevel_winkit::kit::*;
use windows_sys::Win32::Foundation::HWND;
use windows_sys::Win32::UI::WindowsAndMessaging::{HWND_TOPMOST, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SetWindowPos};

use crate::bar::with_app;

/// What the bar paints with now.
fn bar_look() -> Option<Look> {
    with_app(|app| {
        let fonts = app.fonts();
        Look { theme: bevel_core::theme::windows_theme(app.theme), regular: fonts.regular.clone(), bold: fonts.bold.clone(), scale: app.scale }
    })
}

/// What the property sheets paint with: the bar's look; under the 7 style Windows 7's dialog colours
/// and controls (`WIN7_DIALOGS`; the sheets put Windows 7's frame round themselves, Aero's or, since
/// 2026-12-16, Basic's: the person lifted the earlier rule that Windows 7 Basic keeps the sheets'
/// classic look once Basic's frame art came). Above size 1 with `seven_drawn = upscaled` the host lays
/// the 7 skin's parts again from their masters (stage 8, `aero_controls::upscaled`, winkit's
/// `kit/paint.rs`).
fn sheet_look() -> Option<Look> {
    let look = bar_look()?;
    if !with_app(|app| app.seven_style() || app.vista()).unwrap_or(false) {
        return Some(look);
    }
    Some(seven_dialog_look(look))
}

/// The bar's look with Windows 7's dialog colours, controls and letters; under the Vista style
/// (2026-12-16) Vista's (`VISTA_DIALOGS`: the host dresses the window in Vista's own controls).
fn seven_dialog_look(look: Look) -> Look {
    let (regular, bold) = (bevel_core::text::tahoma_cleartype(false).clone(), bevel_core::text::tahoma_cleartype(true).clone());
    let vista = with_app(|app| app.vista()).unwrap_or(false);
    let theme = if vista { &bevel_core::theme::VISTA_DIALOGS } else { &bevel_core::theme::WIN7_DIALOGS };
    Look { theme, regular, bold, ..look }
}

/// Under the 7 style (2026-12-16, the person's decision): the glass of Windows 7's frame round one of
/// Bevel95's classic kit windows (`bevel_core::seven::framed::SevenFramed`), Aero's or Basic's as the
/// bar has it, one colour (the screen behind is never read for it, as Connect to a Network); under
/// the Vista style (2026-12-16, the person's rule that a look never shows another Windows' dress)
/// Vista Basic's frame (`Glass::vista`; its corners show the 7 style's default colour, as behind any
/// window: one colour, never read from the screen); `None` under every other style (the window as it
/// ever was).
pub fn seven_glass() -> Option<bevel_core::aero_controls::Glass> {
    with_app(|app| {
        let vista = app.vista();
        (app.seven_style() || vista).then(|| bevel_core::aero_controls::Glass {
            glass: bevel_core::fb::Framebuffer::new(1, 1, app.seven_color.opaque()),
            at: (0, 0),
            screen: (1, 1),
            basic: vista || !app.aero_glass(),
            active: true,
            vista,
        })
    })
    .flatten()
}

/// What the bar paints with, or (`framed`) the 7 or Vista dialog look for a window in that frame.
pub fn look_framed(framed: bool) -> Option<Look> {
    let look = bar_look()?;
    Some(if framed { seven_dialog_look(look) } else { look })
}

/// `open` for a classic kit window wrapped in `SevenFramed`: in Windows 7's dialog look (its colours,
/// controls and letters) when it has the 7 frame (`seven`), else as `open`.
pub fn open_framed<H: Hosted>(hosted: H, seven: bool, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    if seven { open_as(Kind::Tool, hosted, seven_dialog_look(bar_look()?), place) } else { open(hosted, place) }
}

/// `open_framed` for a window that belongs to a full-screen window of the bar's (`owner`: the gray or
/// dotted screen behind a power window): owned by it, so that it always stays above it.
pub fn open_framed_over<H: Hosted>(hosted: H, seven: bool, owner: HWND, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    let look = if seven { seven_dialog_look(bar_look()?) } else { bar_look()? };
    let kind = if owner.is_null() { Kind::Tool } else { Kind::ToolOver { owner } };
    open_as(kind, hosted, look, place)
}

/// `retheme` for a window wrapped in `SevenFramed`: Windows 7's dialog look while it has the frame.
pub fn retheme_framed<H: Hosted>(seven: bool, place: impl FnOnce(i32, i32) -> (i32, i32)) {
    if let Some(look) = bar_look() {
        let look = if seven { seven_dialog_look(look) } else { look };
        retheme_with::<H>(look, |w, h, _| place(w, h));
    }
}

/// `open` for a property sheet (`sheet_look`).
pub fn open_sheet<H: Hosted>(hosted: H, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    open_as(Kind::Tool, hosted, sheet_look()?, place)
}

/// `open` for a window that exists only under the 7 style (Connect to a Network): Windows 7's
/// dialog look under Aero and Basic alike (its frame says which).
pub fn open_seven_window<H: Hosted>(hosted: H, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    open_as(Kind::Tool, hosted, seven_dialog_look(bar_look()?), place)
}

/// `retheme` for a property sheet (`sheet_look`).
pub fn retheme_sheet<H: Hosted>(place: impl FnOnce(i32, i32) -> (i32, i32)) {
    if let Some(look) = sheet_look() {
        retheme_with::<H>(look, |w, h, _| place(w, h));
    }
}

/// Opens a window of kind `H` with what the bar paints with; `place` gets its size in screen
/// pixels and says where it goes. An open one of the same kind is closed first.
pub fn open<H: Hosted>(hosted: H, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    open_as(Kind::Tool, hosted, bar_look()?, place)
}

/// Opens a window of kind `H` as a program's main window with what the bar paints with: a task
/// button with `small` as its picture, not above every window (2000's Add/Remove Programs).
pub fn open_program<H: Hosted>(hosted: H, small: bevel_core::fb::Icon, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    open_as(Kind::Program { small: Some(small), big: None }, hosted, bar_look()?, place)
}

/// Opens a window of kind `H` as a dialog of `owner`, one of the bar's own windows: it stays
/// above its owner, which cannot be used until the dialog is closed, and like its owner above
/// every other window.
pub fn open_dialog<H: Hosted>(owner: HWND, hosted: H, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    open_dialog_framed(owner, hosted, false, place)
}

/// `open_dialog` for a window wrapped in `SevenFramed`: in the 7 or Vista dialog look while it has
/// the frame (`framed`).
pub fn open_dialog_framed<H: Hosted>(owner: HWND, hosted: H, framed: bool, place: impl FnOnce(i32, i32) -> (i32, i32)) -> Option<HWND> {
    let look = if framed { seven_dialog_look(bar_look()?) } else { bar_look()? };
    let hwnd = open_as(Kind::Dialog { owner }, hosted, look, place)?;
    // SAFETY: our own window, just made; only its place among the windows changes.
    let raised = unsafe { SetWindowPos(hwnd, HWND_TOPMOST, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
    if raised == 0 {
        crate::log::log("a dialog could not be put above every window (SetWindowPos failed)");
    }
    Some(hwnd)
}

/// After the bar's look or size changed: the open window of kind `H` paints with the new fonts
/// and size, laid out again; `place` says where it goes now (given its size in screen pixels).
pub fn retheme<H: Hosted>(place: impl FnOnce(i32, i32) -> (i32, i32)) {
    if let Some(look) = bar_look() {
        retheme_with::<H>(look, |w, h, _| place(w, h));
    }
}
