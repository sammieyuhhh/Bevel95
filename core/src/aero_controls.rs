//! The Aero skin of the control kit (Windows 7's controls in Bevel95's property sheets, 2026-12-09):
//! under the 7 style Bevel95 Settings and Taskbar Properties draw their controls as Windows 7's
//! aero.msstyles drew them. The shared control painters (`dialog::push_button`, `drop_down`,
//! `properties::check_box`, `group_box`, `tab`, `page_frame`, the option buttons) ask the theme's
//! colours (`Colors::aero`, only `theme::WIN7_DIALOGS`) and hand over to this table, as they do to
//! `luna_controls` under the XP style; every other look's path is untouched.
//!
//! The table: one row per part, aero.msstyles' own 96-DPI picture (`seven/aero-*` in bevel-art),
//! its states one under the other and its sizing margins (left, right, top, bottom), drawn by the
//! theme rule every themed part is drawn by (`xp::paint_part`). The pictures and numbers are the
//! theme's: Button parts 1 (push button: 6 states, margins 6, 6, 5, 5, its disabled text 838383),
//! 2 (radio button, 8), 3 (check box, 20; their disabled text 6D6D6D) and 4 (group box: 2, 2, 2,
//! 3, tiled, its middle see-through); ComboBox part 5 (read-only drop-down list: 4 states, 3, 3, 4,
//! 4); Tab part 1 (5 states, 2, 2, 13, 4). Drawn by hand, being plain lines: the drop-down glyph
//! (part 6's 96-DPI picture: a 7 x 4 arrow, black, AFAFAF disabled), the first tab's one pixel
//! that part 2 keeps (the pane's left line under the tab in front), the pane (part 9: an 898C95
//! line) and the body (part 10: white). Above size 1 they are enlarged with the window (shortcut:
//! no 120- to 192-DPI pictures, as Windows 7 had for the boxes and the glyph; take them from the
//! theme when the sheets get native sizes). Hot states come from the pointer the host follows
//! (`luna_controls::with_hot`).

use bevel_art::seven_theme::CAPTION_ADVANCES;

use crate::art::Look;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::luna_controls::{State, is_hot, state_of};
use crate::text::Font;

/// Text on the controls, and grayed text: the push button's (838383) and the boxes' (6D6D6D).
pub const TEXT: u32 = 0xFF00_0000;
pub const BUTTON_DISABLED_TEXT: u32 = 0xFF83_8383;
pub const DISABLED_TEXT: u32 = 0xFF6D_6D6D;
/// The page inside the tab control (Tab part 10's one pixel) and the pane's line (part 9).
pub const BODY: u32 = 0xFFFF_FFFF;
pub const PANE_LINE: u32 = 0xFF89_8C95;
/// The drop-down glyph's arrow, grayed.
pub const GLYPH_DISABLED: u32 = 0xFFAF_AFAF;

/// One part: its picture, how many states it holds, its sizing margins and whether its middle is
/// tiled (else stretched).
#[derive(Clone, Copy, Debug)]
pub struct Row {
    pub name: &'static str,
    pub(crate) bytes: crate::art::Pic,
    pub width: i32,
    pub states: i32,
    pub margins: (i32, i32, i32, i32),
    pub tile: bool,
    /// aero.msstyles' own pictures hold their colours premultiplied (measured: the drop-down
    /// list's half-seen corners over white); the DWM atlas's are straight.
    pub premultiplied: bool,
    /// Its master above size 1 (an index into `HD`; stage 8).
    pub hd: u8,
}

// ---------------------------------------------------------------------------------------------
// Above size 1, the upscaled way (2026-12-15, stage 8 of the 7 style from its masters): every part
// of this table is noted while a window paints at 1x (`luna_masters`, as XP's window parts) and laid
// again over the enlarged picture from its 4x master (`art` `seven4/...`, the hand-off's `caption`,
// `dialog`, `checks`, `scroll` and Basic's `chrome`), sampled straight to the part's final size and
// its slices (`seven4::nine_slice_px`), premultiplied over the picture; the 1x pixels the parts do not
// explain (the drop-down glyph, the pane's line) stay as the exact way enlarged them. The letters are
// drawn at the final size (`kit_letters`) and, in a layered window, the whole frame (DWM's glass frame
// under Aero, Basic's four parts) from its masters (`sharp_frame`, 2026-12-17). Size 1 and
// `seven_drawn = exact` never come here.

/// One part's 4x master: its art, one state's size in the master's pixels, how many states, and its
/// slice margins at 1x (the master's are four times them).
#[derive(Clone, Copy, Debug)]
pub struct Hd {
    pub key: &'static str,
    pub pic: crate::art::Pic,
    pub w: i32,
    pub h: i32,
    pub states: i32,
    pub margins: (i32, i32, i32, i32),
}

macro_rules! hd {
    ($key:literal, $w:literal, $h:literal, $states:literal, $m:expr) => {
        Hd { key: $key, pic: crate::art::pic_exactly::<{ $w * $h * $states * 4 }>($key, Look::Win7), w: $w, h: $h, states: $states, margins: $m }
    };
}

/// No master (a row of the table every look has).
const NO_HD: u8 = u8::MAX;
const H_PUSH: u8 = 0;
const H_CHECK: u8 = 1;
const H_RADIO: u8 = 2;
const H_GROUP: u8 = 3;
const H_DROP: u8 = 4;
const H_TAB: u8 = 5;
const H_SCROLL_ARROW: u8 = 6;
const H_SCROLL_GLYPH: u8 = 7;
const H_SCROLL_THUMB: u8 = 8;
const H_SCROLL_GRIPPER: u8 = 9;
const H_SCROLL_TRACK: u8 = 10;
const H_CLOSE: u8 = 11;
const H_CLOSE_INACTIVE: u8 = 12;
const H_CLOSE_GLYPH: u8 = 13;
const H_CLOSE_GLOW: u8 = 14;
const H_BASIC_CAPTION: u8 = 15;
const H_BASIC_LEFT: u8 = 16;
const H_BASIC_RIGHT: u8 = 17;
const H_BASIC_BOTTOM: u8 = 18;
const H_BASIC_CLOSE: u8 = 19;
const H_BASIC_CLOSE_GLYPH: u8 = 20;
const H_ICON: u8 = 21;
/// The property sheet's caption picture (Windows 7's Taskbar and Start Menu Properties): Quick
/// Search's Taskbar Properties row above size 1 (`quick::sharp_picture`).
pub const H_SHEET_ICON: u8 = H_ICON;
const H_BASIC_ICON: u8 = 22;
/// Windows 7's Date and Time clock: its face and its glass (the dialog masters of 2026-12-16).
pub const H_CLOCK_FACE: u8 = 23;
pub const H_CLOCK_GLASS: u8 = 24;
/// Vista's own dialog parts (the dialog masters of 2026-12-16: V-push, V-combo, V-close).
const H_VISTA_PUSH: u8 = 25;
const H_VISTA_DROP: u8 = 26;
const H_VISTA_CLOSE: u8 = 27;
/// Shut Down Windows' banners (7's and Vista's) and computer picture, Run's picture (7's pictures
/// serve Vista: the same bytes at 100%, `vista_pc.rs cut_vista_dialog_art`).
pub const H_SEVEN_BANNER: u8 = 28;
pub const H_VISTA_BANNER: u8 = 29;
pub const H_SHUTDOWN_ICON: u8 = 30;
pub const H_RUN_ICON: u8 = 31;
/// The editable box's border (Run's box, `7-edit-border`: 7:526 = 7:529 = Vista's 523).
const H_EDIT_BORDER: u8 = 32;
/// The list box's border (7:712 = Vista's 661), a list's chosen row (7's 601, Vista's 565: the
/// pack's list selection, frame 1).
const H_LIST_BORDER: u8 = 33;
const H_SEVEN_SELECTED: u8 = 34;
const H_VISTA_SELECTED: u8 = 35;

/// One of Vista's masters (`vista4/...`).
macro_rules! hdv {
    ($key:literal, $w:literal, $h:literal, $states:literal, $m:expr) => {
        Hd { key: $key, pic: crate::art::pic_exactly::<{ $w * $h * $states * 4 }>($key, Look::Vista), w: $w, h: $h, states: $states, margins: $m }
    };
}

/// The masters, by `Row::hd` (and `luna::Part::Seven`).
#[rustfmt::skip]
pub const HD: [Hd; 36] = [
    hd!("seven4/aero-push-button", 52, 92, 6, (6, 6, 5, 5)),
    hd!("seven4/aero-check-box", 52, 52, 20, (0, 0, 0, 0)),
    hd!("seven4/aero-radio-button", 52, 52, 8, (0, 0, 0, 0)),
    hd!("seven4/aero-group-box", 20, 24, 1, (2, 2, 2, 3)),
    hd!("seven4/aero-combo-readonly", 28, 84, 4, (3, 3, 4, 4)),
    hd!("seven4/aero-tab-item", 20, 76, 5, (2, 2, 13, 4)),
    hd!("seven4/scroll-button-717", 68, 68, 20, (8, 8, 8, 8)),
    hd!("seven4/scroll-glyph-13", 52, 52, 20, (0, 0, 0, 0)),
    hd!("seven4/scroll-thumb-733", 68, 88, 5, (8, 8, 5, 5)),
    hd!("seven4/scroll-gripper-96", 36, 40, 5, (0, 0, 0, 0)),
    hd!("seven4/scroll-track-728", 56, 4, 5, (10, 3, 0, 0)),
    hd!("seven4/dwm-close", 204, 88, 4, (20, 20, 6, 8)),
    hd!("seven4/dwm-close-inactive", 200, 88, 4, (20, 20, 6, 8)),
    hd!("seven4/dwm-close-glyph", 52, 56, 4, (0, 0, 0, 0)),
    hd!("seven4/dwm-close-glow", 264, 160, 1, (9, 8, 8, 7)),
    hd!("seven4/basic/basic-caption", 264, 116, 2, (28, 35, 9, 17)),
    hd!("seven4/basic/basic-frame-left", 32, 368, 2, (2, 1, 91, 0)),
    hd!("seven4/basic/basic-frame-right", 32, 368, 2, (1, 2, 91, 0)),
    hd!("seven4/basic/basic-frame-bottom", 20, 12, 2, (2, 2, 0, 2)),
    hd!("seven4/basic/basic-close", 112, 68, 8, (2, 2, 7, 7)),
    hd!("seven4/basic/basic-close-glyph", 52, 52, 8, (0, 0, 0, 0)),
    hd!("seven4/sheet-icon", 64, 64, 1, (0, 0, 0, 0)),
    hd!("seven4/basic/sheet-icon-basic", 64, 64, 1, (0, 0, 0, 0)),
    hd!("seven4/dialogs/7-clock-face", 520, 520, 1, (0, 0, 0, 0)),
    hd!("seven4/dialogs/7-clock-glass", 520, 520, 1, (0, 0, 0, 0)),
    hdv!("vista4/dialogs/V-push", 88, 92, 6, (4, 4, 4, 4)),
    hdv!("vista4/dialogs/V-combo", 44, 84, 4, (5, 5, 4, 4)),
    hdv!("vista4/dialogs/V-close", 100, 60, 8, (2, 2, 7, 7)),
    hd!("seven4/dialogs/7-banner", 1448, 144, 1, (0, 0, 0, 0)),
    hdv!("vista4/dialogs/V-banner", 1644, 308, 1, (0, 0, 0, 0)),
    hd!("seven4/dialogs/7-shutdown-icon", 128, 128, 1, (0, 0, 0, 0)),
    hd!("seven4/dialogs/7-run-icon", 128, 128, 1, (0, 0, 0, 0)),
    hd!("seven4/dialogs/7-edit-border", 20, 20, 4, (2, 2, 2, 2)),
    hd!("seven4/dialogs/7-listbox-border", 12, 12, 4, (1, 1, 1, 1)),
    hd!("seven4/menu-search-selected-601", 28, 296, 1, (3, 3, 3, 3)),
    hdv!("vista4/dialogs/V-list-selected", 28, 296, 4, (3, 3, 3, 3)),
];

/// Registered only by folder windows. A reference here to the actual table would
/// put Explorer's entire set of masters into every program using dialog controls.
pub(crate) static FOLDER_MASTERS: std::sync::OnceLock<&'static [Hd]> = std::sync::OnceLock::new();

pub(crate) fn master(i: u8) -> Option<&'static Hd> {
    let n = usize::from(i);
    HD.get(n).or_else(|| FOLDER_MASTERS.get()?.get(n.checked_sub(HD.len())?))
}

static UPSCALED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// `seven_drawn` as the program read it (the bar at its start and when it changes; another program
/// from its look): whether the 7 skin's parts are laid from their masters above size 1.
pub fn set_upscaled(upscaled: bool) {
    UPSCALED.store(upscaled, std::sync::atomic::Ordering::Relaxed);
}

/// Whether the 7 skin's parts are laid from their masters above size 1 (`seven_drawn = upscaled`).
pub fn upscaled() -> bool {
    UPSCALED.load(std::sync::atomic::Ordering::Relaxed)
}

static VISTA_UPSCALED: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// `vista_drawn` as the program read it: whether Vista's dress (`theme::VISTA_DIALOGS`) is laid from
/// its masters above size 1.
pub fn set_vista_upscaled(upscaled: bool) {
    VISTA_UPSCALED.store(upscaled, std::sync::atomic::Ordering::Relaxed);
}

/// Whether Vista's dress is laid from its masters above size 1 (`vista_drawn = upscaled`).
pub fn vista_upscaled() -> bool {
    VISTA_UPSCALED.load(std::sync::atomic::Ordering::Relaxed)
}

static SMOOTH_LETTERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);
static VISTA_SMOOTH_LETTERS: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(true);

/// `seven_letters` and `vista_letters` as the program read them: whether the letters of a window in
/// the 7 or Vista dress drawn from its masters are Windows 7's Segoe UI at the final size
/// (`kit_letters`), or the 100% letters enlarged.
pub fn set_smooth_letters(seven: bool, vista: bool) {
    SMOOTH_LETTERS.store(seven, std::sync::atomic::Ordering::Relaxed);
    VISTA_SMOOTH_LETTERS.store(vista, std::sync::atomic::Ordering::Relaxed);
}

/// Whether a window in the 7 (`vista` false) or Vista dress draws its letters at the final size.
pub fn smooth_letters(vista: bool) -> bool {
    if vista { VISTA_SMOOTH_LETTERS.load(std::sync::atomic::Ordering::Relaxed) } else { SMOOTH_LETTERS.load(std::sync::atomic::Ordering::Relaxed) }
}

/// Notes `row`'s part laid at `r` in `state` (before it is painted: what lies under it is kept) while
/// a window's parts are noted (`luna::parts`), drawn only within `clip` (None: its rectangle).
fn note(fb: &Framebuffer, row: &Row, state: i32, r: Rect, clip: Option<Rect>) {
    if row.hd != NO_HD && crate::luna_masters::noting() {
        crate::luna_masters::note_seven(fb, row.hd, &row.picture(), row.states, state, row.margins, r, clip);
    }
}

impl Row {
    pub fn picture(&self) -> Icon {
        let mut icon = crate::luna::icon_of(self.bytes, self.width);
        if self.premultiplied {
            // The straight colour whose premultiplying (`xp::paint_part`, rounding down) gives
            // back the stored one exactly.
            for p in &mut icon.pixels {
                let a = *p >> 24;
                if a > 0 && a < 255 {
                    let up = |s: u32| ((((*p >> s) & 255) * 255).div_ceil(a)).min(255) << s;
                    *p = a << 24 | up(16) | up(8) | up(0);
                }
            }
        }
        icon
    }
}

/// A theme picture stored premultiplied as the straight colours whose premultiplying by
/// `xp::paint_part` gives back the stored ones exactly (as `Row::picture` does for the table's rows).
pub fn straight(mut icon: Icon) -> Icon {
    for p in &mut icon.pixels {
        let a = *p >> 24;
        if a > 0 && a < 255 {
            let up = |s: u32| ((((*p >> s) & 255) * 255).div_ceil(a)).min(255) << s;
            *p = a << 24 | up(16) | up(8) | up(0);
        }
    }
    icon
}

macro_rules! pic {
    ($name:literal, $w:literal, $h:literal) => {
        crate::art::pic_exactly::<{ $w * $h * 4 }>($name, Look::Win7)
    };
}

macro_rules! pic_v {
    ($name:literal, $w:literal, $h:literal) => {
        crate::art::pic_exactly::<{ $w * $h * 4 }>($name, Look::Vista)
    };
}

pub const PUSH_BUTTON: Row =
    Row { name: "push button", bytes: pic!("seven/aero-push-button", 13, 138), width: 13, states: 6, margins: (6, 6, 5, 5), tile: false, premultiplied: true, hd: H_PUSH };
/// Vista's push button (Button part 1, picture 515: 22 x 23 a state, margins 4; its states as 7's).
pub const VISTA_PUSH_BUTTON: Row =
    Row { name: "push button", bytes: pic_v!("vista/dlg-push-515-pm", 22, 138), width: 22, states: 6, margins: (4, 4, 4, 4), tile: false, premultiplied: true, hd: H_VISTA_PUSH };
/// Vista's read-only drop-down (Combobox part 5, picture 524: 11 x 21 a state, margins 5, 5, 4, 4).
pub const VISTA_DROP_LIST: Row =
    Row { name: "drop-down list", bytes: pic_v!("vista/dlg-combo-524-pm", 11, 84), width: 11, states: 4, margins: (5, 5, 4, 4), tile: false, premultiplied: true, hd: H_VISTA_DROP };
pub const CHECK_BOX: Row =
    Row { name: "check box", bytes: pic!("seven/aero-check-box", 13, 260), width: 13, states: 20, margins: (0, 0, 0, 0), tile: false, premultiplied: true, hd: H_CHECK };
pub const RADIO_BUTTON: Row =
    Row { name: "radio button", bytes: pic!("seven/aero-radio-button", 13, 104), width: 13, states: 8, margins: (0, 0, 0, 0), tile: false, premultiplied: true, hd: H_RADIO };
pub const GROUP_BOX: Row =
    Row { name: "group box", bytes: pic!("seven/aero-group-box", 5, 6), width: 5, states: 1, margins: (2, 2, 2, 3), tile: true, premultiplied: true, hd: H_GROUP };
pub const DROP_LIST: Row =
    Row { name: "drop-down list", bytes: pic!("seven/aero-combo-readonly", 7, 84), width: 7, states: 4, margins: (3, 3, 4, 4), tile: false, premultiplied: true, hd: H_DROP };
const SCROLL_ARROW: Row =
    Row { name: "scroll arrow", bytes: pic!("seven/aero-scroll-arrow", 17, 340), width: 17, states: 20, margins: (8, 8, 8, 8), tile: false, premultiplied: true, hd: H_SCROLL_ARROW };
const SCROLL_GLYPH: Row =
    Row { name: "scroll glyph", bytes: pic!("seven/aero-scroll-glyph", 13, 260), width: 13, states: 20, margins: (0, 0, 0, 0), tile: false, premultiplied: true, hd: H_SCROLL_GLYPH };
const SCROLL_THUMB: Row =
    Row { name: "scroll thumb", bytes: pic!("seven/aero-scroll-thumb", 17, 110), width: 17, states: 5, margins: (8, 8, 5, 5), tile: false, premultiplied: true, hd: H_SCROLL_THUMB };
const SCROLL_GRIPPER: Row =
    Row { name: "scroll gripper", bytes: pic!("seven/aero-scroll-gripper", 9, 50), width: 9, states: 5, margins: (0, 0, 0, 0), tile: false, premultiplied: true, hd: H_SCROLL_GRIPPER };
const SCROLL_TRACK: Row =
    Row { name: "scroll track", bytes: pic!("seven/aero-scroll-track", 14, 5), width: 14, states: 5, margins: (10, 3, 0, 0), tile: false, premultiplied: true, hd: H_SCROLL_TRACK };

/// Windows 7's vertical scroll bar (aero.msstyles' ScrollBar parts, measured on the contributor's VM's Customize
/// Start Menu list: the track, each arrow button with its 13 x 13 glyph two pixels in, the thumb
/// with its gripper in the middle) in `bar` with the thumb at `thumb`, an arrow pressed while held
/// and hot under the pointer. The pictures are 17 wide; in the 16 of Bevel95's bars the middle
/// column is left out (PROVISIONAL: Windows 7's bars are 17 wide).
pub fn scroll_bar(fb: &mut Framebuffer, bar: Rect, thumb: Rect, up_held: bool, down_held: bool) {
    lay(fb, &SCROLL_TRACK, 0, Rect::new(bar.x, bar.y, bar.w, bar.h));
    let state = |r: Rect, held: bool| if held { 2 } else { i32::from(is_hot(r)) };
    let side = bar.w.min(17);
    for (r, base, held) in [(Rect::new(bar.x, bar.y, bar.w, side), 0, up_held), (Rect::new(bar.x, bar.bottom() - side, bar.w, side), 4, down_held)] {
        let s = base + state(r, held);
        lay(fb, &SCROLL_ARROW, s, r);
        lay(fb, &SCROLL_GLYPH, s, Rect::new(r.x + (r.w - 13 + 1) / 2, r.y + 2, 13, 13));
    }
    let s = state(thumb, false);
    lay(fb, &SCROLL_THUMB, s, thumb);
    if thumb.h >= 14 {
        lay(fb, &SCROLL_GRIPPER, s, Rect::new(thumb.x + (thumb.w - 9 + 1) / 2, thumb.y + (thumb.h - 10 + 1) / 2, 9, 10));
    }
}

/// The same scroll bar when it cannot be used (everything fits: Run's short list): the track and
/// both arrows in their disabled states, no thumb (the theme's state 4 of each arrow, 4 of the track).
pub fn scroll_bar_disabled(fb: &mut Framebuffer, bar: Rect) {
    lay(fb, &SCROLL_TRACK, 3, Rect::new(bar.x, bar.y, bar.w, bar.h));
    let side = bar.w.min(17).min(bar.h / 2);
    for (r, s) in [(Rect::new(bar.x, bar.y, bar.w, side), 3), (Rect::new(bar.x, bar.bottom() - side, bar.w, side), 7)] {
        lay(fb, &SCROLL_ARROW, s, r);
        lay(fb, &SCROLL_GLYPH, s, Rect::new(r.x + (r.w - 13 + 1) / 2, r.y + 2, 13, 13));
    }
}

pub const TAB: Row = Row { name: "tab", bytes: pic!("seven/aero-tab-item", 5, 95), width: 5, states: 5, margins: (2, 2, 13, 4), tile: false, premultiplied: true, hd: H_TAB };

/// Every row of the table.
pub const TABLE: [Row; 6] = [PUSH_BUTTON, CHECK_BOX, RADIO_BUTTON, GROUP_BOX, DROP_LIST, TAB];

/// The editable box's border (Combobox part 4, 7:526, the same bytes as Vista's 523: 4 states of 5 x
/// 5, normal, hot, focused, disabled, margins 2), Run's box under 7 and Vista; above size 1 from the
/// art pack's `7-edit-border` (which is 7-combo-edit-border's picture).
const EDIT_BORDER: Row = Row {
    name: "edit border",
    bytes: pic!("seven/combo-border-526-pm", 5, 20),
    width: 5,
    states: 4,
    margins: (2, 2, 2, 2),
    tile: false,
    premultiplied: true,
    hd: H_EDIT_BORDER,
};

/// The editable box's border over `r` in `state` (0 normal, 1 hot, 2 focused, 3 disabled).
pub fn edit_border(fb: &mut Framebuffer, r: Rect, state: i32) {
    lay(fb, &EDIT_BORDER, state, r);
}

/// An edit field where the classic looks have their sunken well (`dialog::well`): the editable box's
/// border, hot under the pointer, white within (the same picture under 7 and Vista). Gives back its
/// inside, 2 in as the classic well's.
pub fn field(fb: &mut Framebuffer, r: Rect) -> Rect {
    edit_border(fb, r, i32::from(is_hot(r)));
    let inside = r.inset(2, 2, 2, 2);
    fb.fill(inside, BODY);
    inside
}

const LIST_BORDER: Row = Row {
    name: "list border",
    bytes: pic!("seven/listbox-border-712-pm", 3, 12),
    width: 3,
    states: 4,
    margins: (1, 1, 1, 1),
    tile: false,
    premultiplied: true,
    hd: H_LIST_BORDER,
};

/// A list box round `r` (Listbox part 1: Windows 7's 712, Vista's 661 the same bytes), white
/// within; gives back its inside, 1 in.
pub fn list_box(fb: &mut Framebuffer, r: Rect) -> Rect {
    lay(fb, &LIST_BORDER, 0, r);
    let inside = r.inset(1, 1, 1, 1);
    fb.fill(inside, BODY);
    inside
}

/// Windows 7's chosen row (TopMatch::ListView part 1 state 5, picture 601 = Explorer::ListView's
/// selected item: the art pack's `7-list-selected` frame 1), margins 3.
const SEVEN_SELECTED: Row = Row {
    name: "list selection",
    bytes: pic!("seven/menu-search-selected-601-pm", 7, 74),
    width: 7,
    states: 1,
    margins: (3, 3, 3, 3),
    tile: false,
    premultiplied: true,
    hd: H_SEVEN_SELECTED,
};
/// Vista's (picture 565: Explorer::ListView part 1 state 3, `V-list-selected` frame 1).
const VISTA_SELECTED: crate::art::Pic = pic_v!("vista/sm-search-selected-565-pm", 7, 74);

/// A list's chosen row over `r` (Quick Search's): Windows 7's or Vista's light blue selection, the
/// row's text staying black over it.
pub fn selected_row(fb: &mut Framebuffer, r: Rect) {
    if !vista() {
        lay(fb, &SEVEN_SELECTED, 0, r);
        return;
    }
    // The master holds the selection's four frames (hot, selected, selected without focus, hot
    // selected); 565 is frame 1: noted as that frame of a picture of four alike.
    let one = straight(crate::luna::icon_of(VISTA_SELECTED, 7));
    let four = Icon { width: 7, height: one.height * 4, pixels: one.pixels.repeat(4) };
    if crate::luna_masters::noting() {
        crate::luna_masters::note_seven(fb, H_VISTA_SELECTED, &four, 4, 1, (3, 3, 3, 3), r, None);
    }
    crate::xp::paint_part(fb, &four, 4, 1, (3, 3, 3, 3), r, false);
}

/// A fixed picture of a window at `at` (Run's and Shut Down Windows' pictures, the banners), noted
/// for its master `hd` above size 1.
pub fn picture(fb: &mut Framebuffer, pic: &Icon, hd: u8, at: (i32, i32)) {
    if crate::luna_masters::noting() {
        crate::luna_masters::note_seven_icon(fb, hd, pic, at);
    }
    fb.draw_icon(pic, at.0, at.1);
}

/// The push button's room for its focus rectangle (ContentMargins 3).
pub const FOCUS_INSET: i32 = 3;

pub(crate) fn lay(fb: &mut Framebuffer, row: &Row, state: i32, r: Rect) {
    lay_fading(fb, row, state, r, None);
}

/// `lay`, cross-fading from what the part showed when its state changed (`aero_motion`); `pulse`:
/// the state the default button pulses towards. Above size 1 the part is noted for its master, the
/// fade's two states and share with it.
fn lay_fading(fb: &mut Framebuffer, row: &Row, state: i32, r: Rect, pulse: Option<i32>) {
    note(fb, row, state, r, None);
    let picture = row.picture();
    let blend = crate::aero_motion::fade(fb, row.name, state, r, pulse, |fb, s| crate::xp::paint_part(fb, &picture, row.states, s, row.margins, r, row.tile));
    if row.hd != NO_HD
        && let Some(b) = blend
    {
        crate::luna_masters::blend_last_seven(row.hd, b);
    }
}

/// A push button over `r`: its state (the default button's blue rim at rest), the label centred,
/// black or grayed 838383, and the focus dots 3 inside while it has the focus and keys show.
#[allow(clippy::too_many_arguments)]
pub fn push_button(fb: &mut Framebuffer, font: &Font, r: Rect, label: &str, default: bool, pressed: bool, focused: bool, enabled: bool, keys: bool) {
    let state = match state_of(r, pressed, enabled) {
        State::Normal if default => 4,
        s => s as i32,
    };
    // The default button at rest pulses towards its next state (PBS_DEFAULTED_ANIMATING).
    let row = if vista() { &VISTA_PUSH_BUTTON } else { &PUSH_BUTTON };
    lay_fading(fb, row, state, r, (state == 4).then_some(5));
    let w = font.measure_label(label);
    let at = (r.x + (r.w - w) / 2, r.y + (r.h - font.height) / 2);
    font.draw_label(fb, at, label, i32::MAX, if enabled { TEXT } else { BUTTON_DISABLED_TEXT }, keys);
    if focused {
        focus(fb, r.inset(FOCUS_INSET, FOCUS_INSET, FOCUS_INSET, FOCUS_INSET));
    }
}

/// The focus rectangle round `r`: DrawFocusRect's dots, every other pixel from the one after its
/// corner, each what was under it XOR F0F0F0 (measured: 0F0F0F on the white page).
pub fn focus(fb: &mut Framebuffer, r: Rect) {
    // (above size 1 drawn again at the final size with one-pixel dots: `kit_letters`)
    if crate::kit_letters::note_focus(fb, r, 0x00F0_F0F0) {
        return;
    }
    let mut dot = |x: i32, y: i32| {
        if (x - r.x + y - r.y) % 2 == 1 {
            fb.set(x, y, fb.get(x, y) ^ 0x00F0_F0F0);
        }
    };
    for x in r.x..r.right() {
        dot(x, r.y);
        dot(x, r.bottom() - 1);
    }
    for y in r.y + 1..r.bottom() - 1 {
        dot(r.x, y);
        dot(r.right() - 1, y);
    }
}

/// Runs `f` (a box's painting at `at`) lit as Windows 7 lights a check box or radio button: hot
/// while the pointer is anywhere on the control's `area`, its label too (measured on the contributor's VM;
/// the sheets' boxes, and Connect to a Network's Hide characters too).
pub fn lit_by<R>(area: Option<Rect>, at: (i32, i32), f: impl FnOnce() -> R) -> R {
    match area {
        Some(a) => crate::luna_controls::with_hot(is_hot(a).then_some(at), f),
        None => f(),
    }
}

/// A check box's 13-pixel picture at (x, y): unchecked or checked, each normal, hot, pressed,
/// disabled.
pub fn check_box(fb: &mut Framebuffer, x: i32, y: i32, checked: bool, pressed: bool, enabled: bool) {
    let r = Rect::new(x, y, 13, 13);
    lay(fb, &CHECK_BOX, i32::from(checked) * 4 + state_of(r, pressed, enabled) as i32, r);
}

/// A radio button's 13-pixel picture at (x, y).
pub fn radio_button(fb: &mut Framebuffer, x: i32, y: i32, checked: bool, pressed: bool, enabled: bool) {
    let r = Rect::new(x, y, 13, 13);
    lay(fb, &RADIO_BUTTON, i32::from(checked) * 4 + state_of(r, pressed, enabled) as i32, r);
}

/// A group box over `r` (the classic group box's rectangle): its rounded D5DFE5 line with the white
/// inside it, the caption where the classic one stands, on a gap in the top line that shows what
/// was under it.
pub fn group_box(fb: &mut Framebuffer, font: &Font, r: Rect, label: &str, keys: bool) {
    let text_x = r.x + 9;
    let gap = Rect::new(text_x - 2, r.y, font.measure_label(label) + 4, 2);
    let under: Vec<u32> = (0..gap.h).flat_map(|dy| (0..gap.w).map(move |dx| (gap.x + dx, gap.y + dy))).map(|(x, y)| fb.get(x, y)).collect();
    lay(fb, &GROUP_BOX, 0, r);
    if !label.is_empty() {
        for dy in 0..gap.h {
            for dx in 0..gap.w {
                fb.set(gap.x + dx, gap.y + dy, under[(dy * gap.w + dx) as usize]);
            }
        }
    }
    font.draw_label(fb, (text_x, r.y - 6), label, i32::MAX, TEXT, keys);
}

/// A drop-down list's field over `r`: the read-only box in its state, and the glyph where the
/// theme's 10 x 19 glyph centred in the classic drop button (`button`) puts its arrow. Gives back
/// where the chosen entry's text goes (the classic well's inside, so every caller's text stays).
pub fn drop_list(fb: &mut Framebuffer, r: Rect, button: Rect, pressed: bool, enabled: bool) -> Rect {
    let vista = vista();
    lay(fb, if vista { &VISTA_DROP_LIST } else { &DROP_LIST }, state_of(r, pressed, enabled) as i32, r);
    // Vista's glyph: its 10 x 19 picture 14 left of the box's right edge (the arrow 2 further in,
    // measured on Vista's Shut Down Windows); Windows 7's centred in the classic drop button.
    let x = if vista { r.right() - 12 } else { button.x + (button.w - 10) / 2 + 3 };
    let y = r.y + (r.h - 19) / 2 + 8;
    for row in 0..4 {
        fb.hline(x + row, y + row, 7 - 2 * row, if enabled { TEXT } else { GLYPH_DISABLED });
    }
    r.inset(2, 2, 2, 2)
}

/// A tab over `r` (the classic tab's rectangle; the tab in front is given 2 taller and 2 wider
/// each side), one row taller so the tab in front opens into the page: selected in front, else hot
/// under the pointer. The first tab in front keeps the pane's left line under it (Tab part 2).
pub fn tab(fb: &mut Framebuffer, r: Rect, front: bool, first: bool) {
    let state = if front { 2 } else { i32::from(is_hot(r)) };
    lay(fb, &TAB, state, r);
    if front && first {
        fb.set(r.x, r.bottom(), PANE_LINE);
    }
}

/// A property sheet's page over `r` (the classic page frame's rectangle): the pane's 898C95 line
/// and the white body inside and round it.
pub fn page(fb: &mut Framebuffer, r: Rect) {
    fb.fill(r, BODY);
    // Measured: the line stops 2 short of the right and 1 above the bottom, white beyond it.
    fb.frame(Rect::new(r.x, r.y, r.w - 2, r.h - 1), PANE_LINE, PANE_LINE);
}

/// Windows 7's frame round a property sheet: what is behind it. `glass` is the window's glass (its
/// size; Enable transparency cleared, one colour: `seven::glass`), `at` its top-left corner on its
/// screen of `screen` pixels (for the reflection).
#[derive(Clone, Debug, PartialEq)]
pub struct Glass {
    pub glass: Framebuffer,
    pub at: (i32, i32),
    pub screen: (i32, i32),
    /// Windows 7 Basic (Aero off): Basic's opaque frame, the glass only seen in its round corners.
    pub basic: bool,
    /// The window is the one in front (its frame and X lighter, the inactive X's picture, when not).
    pub active: bool,
    /// Windows Vista Basic's frame and controls (the Vista style, 2026-12-16): Basic's caption and
    /// sides (Windows 7 Basic's pictures, byte for byte Vista's) two rows lower (`VISTA_TOP`), Vista's
    /// own close face, push button and drop-down (`dressed`). Always with `basic`.
    pub vista: bool,
}

impl Glass {
    /// The rows above the client: 30 (Windows 7), 28 (Vista Basic).
    pub const fn top(&self) -> i32 {
        if self.vista { VISTA_TOP } else { TOP }
    }

    /// Where a classic picture's client goes in this frame (`OFFSET` for Windows 7's).
    pub const fn offset(&self) -> (i32, i32) {
        (BORDER - crate::window::FRAME, self.top() - crate::window::CLIENT_Y)
    }

    /// The window's size round a classic window of `classic` size.
    pub const fn outer(&self, classic: (i32, i32)) -> (i32, i32) {
        let (dx, dy) = self.offset();
        (classic.0 + 2 * dx, classic.1 + dy + dx)
    }

    /// The client inside a window `w` x `h`.
    pub const fn client(&self, w: i32, h: i32) -> Rect {
        let top = self.top();
        Rect::new(BORDER, top, w - 2 * BORDER, h - top - BORDER)
    }

    /// The caption's X in a window `width` wide (`close_button`; Vista's 28 x 15, 38 from the right
    /// and 10 down: measured on Vista's Run, Date and Time and Taskbar Properties).
    pub const fn close(&self, width: i32) -> Rect {
        if self.vista { Rect::new(width - 38, 10, 28, 15) } else { close_button(width, self.basic) }
    }
}

thread_local! {
    /// Vista's controls in place of Windows 7's (`dressed`).
    static VISTA: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Runs `f` (a window's painting) with Vista's own controls where they differ from Windows 7's (the
/// push button, the read-only drop-down, the grey of a box's label) when `vista`, else Windows 7's.
/// The kit's host dresses every window painted with `theme::VISTA_DIALOGS` so; a window that knows
/// its glass (`Glass::vista`) dresses itself.
pub fn dressed<R>(vista: bool, f: impl FnOnce() -> R) -> R {
    struct Back(bool);
    impl Drop for Back {
        fn drop(&mut self) {
            VISTA.with(|v| v.set(self.0));
        }
    }
    let _back = Back(VISTA.with(|v| v.replace(vista)));
    f()
}

/// Whether Vista's controls are drawn now (`dressed`).
pub fn vista() -> bool {
    VISTA.with(std::cell::Cell::get)
}

/// A grayed box's label and a grayed drop-down's text: Windows 7's 6D6D6D, Vista's 808080 (the two
/// themes' TEXTCOLOR of their disabled states).
pub fn disabled_text() -> u32 {
    if vista() { VISTA_DISABLED_TEXT } else { DISABLED_TEXT }
}

/// Vista's grey for a grayed box's label and drop-down text.
pub const VISTA_DISABLED_TEXT: u32 = 0xFF80_8080;

/// The frame's thickness left, right and below, and the rows above the client (frame and
/// caption), at 96 DPI: Windows 7's Taskbar and Start Menu Properties, measured (414 x 461, its
/// client 8 in and 30 down).
pub const BORDER: i32 = 8;
pub const TOP: i32 = 30;
/// Vista Basic's rows above the client (Shut Down Windows 427 x 264, its client 8 in and 28 down;
/// Run 413 x 210 against Windows 7's 413 x 212: `vista-dlg-shutdown`, `vista-dlg-run`).
pub const VISTA_TOP: i32 = 28;

/// Where the classic picture goes in the window: its client (inside the classic frame of
/// `window::FRAME` and below its `window::CLIENT_Y` caption rows) stays where Windows 7 puts it.
pub const OFFSET: (i32, i32) = (BORDER - crate::window::FRAME, TOP - crate::window::CLIENT_Y);

/// The window's size round a classic window of `classic` size.
pub const fn outer(classic: (i32, i32)) -> (i32, i32) {
    (classic.0 + 2 * OFFSET.0, classic.1 + OFFSET.1 + OFFSET.0)
}

/// The client inside a window `w` x `h`.
pub const fn client(w: i32, h: i32) -> Rect {
    Rect::new(BORDER, TOP, w - 2 * BORDER, h - TOP - BORDER)
}

/// The caption's X in a window `width` wide: 49 x 21, 6 from the right (DWM's caption button
/// bounds, measured: 359 to 408 in a 414-wide sheet); under Basic 31 x 17, 10 from the right and
/// 10 down (the contributor's VM's sheet with DWM's frame off: 373 to 403, rows 10 to 26). Windows 7's sheet has
/// no "?".
pub const fn close_button(width: i32, basic: bool) -> Rect {
    if basic { Rect::new(width - 41, 10, 31, 17) } else { Rect::new(width - 55, 0, 49, 21) }
}

const CLOSE: Row =
    Row { name: "close button", bytes: pic!("seven/dwm-close", 51, 88), width: 51, states: 4, margins: (20, 20, 6, 8), tile: false, premultiplied: false, hd: H_CLOSE };
const CLOSE_INACTIVE: Row = Row {
    name: "inactive close button",
    bytes: pic!("seven/dwm-close-inactive", 50, 88),
    width: 50,
    states: 4,
    margins: (20, 20, 6, 8),
    tile: false,
    premultiplied: false,
    hd: H_CLOSE_INACTIVE,
};
const CLOSE_GLYPH: Row =
    Row { name: "close glyph", bytes: pic!("seven/dwm-close-glyph", 13, 56), width: 13, states: 4, margins: (0, 0, 0, 0), tile: false, premultiplied: false, hd: H_CLOSE_GLYPH };
const CLOSE_GLOW: Row =
    Row { name: "close glow", bytes: pic!("seven/dwm-close-glow", 66, 40), width: 66, states: 1, margins: (9, 8, 8, 7), tile: false, premultiplied: false, hd: H_CLOSE_GLOW };

const BASIC_CAPTION: Row =
    Row { name: "Basic caption", bytes: pic!("seven/basic-caption", 66, 58), width: 66, states: 2, margins: (28, 35, 9, 17), tile: false, premultiplied: true, hd: H_BASIC_CAPTION };
const BASIC_LEFT: Row =
    Row { name: "Basic frame left", bytes: pic!("seven/basic-frame-left", 8, 184), width: 8, states: 2, margins: (2, 1, 91, 0), tile: false, premultiplied: true, hd: H_BASIC_LEFT };
const BASIC_RIGHT: Row =
    Row { name: "Basic frame right", bytes: pic!("seven/basic-frame-right", 8, 184), width: 8, states: 2, margins: (1, 2, 91, 0), tile: false, premultiplied: true, hd: H_BASIC_RIGHT };
const BASIC_BOTTOM: Row =
    Row { name: "Basic frame bottom", bytes: pic!("seven/basic-frame-bottom", 5, 6), width: 5, states: 2, margins: (2, 2, 0, 2), tile: false, premultiplied: true, hd: H_BASIC_BOTTOM };
const BASIC_CLOSE: Row =
    Row { name: "Basic close", bytes: pic!("seven/basic-close", 28, 136), width: 28, states: 8, margins: (2, 2, 7, 7), tile: false, premultiplied: true, hd: H_BASIC_CLOSE };
const BASIC_CLOSE_GLYPH: Row = Row {
    name: "Basic close glyph",
    bytes: pic!("seven/basic-close-glyph", 13, 104),
    width: 13,
    states: 8,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: H_BASIC_CLOSE_GLYPH,
};

/// Vista Basic's close face (Window part 18, picture 815: 25 x 15 a state, opaque; its states as 7
/// Basic's: active normal, hot, pressed, disabled, then the same when the window is not in front).
const VISTA_CLOSE: Row =
    Row { name: "Vista close", bytes: pic_v!("vista/dlg-close-815", 25, 120), width: 25, states: 8, margins: (2, 2, 7, 7), tile: false, premultiplied: false, hd: H_VISTA_CLOSE };

/// The caption's title: Segoe UI 9 pt, black on a white glow, where Windows 7 puts it after the
/// sheet's 16-pixel icon at (8, 7) (measured: ink from x 29, capitals on rows 10 to 18).
const TITLE_X: i32 = 29;
const TITLE_Y: i32 = 7;
const ICON: crate::art::Pic = pic!("seven/sheet-icon", 16, 16);
const BASIC_ICON: crate::art::Pic = pic!("seven/sheet-icon-basic", 16, 16);

/// Taskbar and Start Menu Properties' icon where Windows 7's caption puts it (the property sheets
/// draw it over `frame`'s caption; other windows have their own).
pub fn sheet_icon(fb: &mut Framebuffer, glass: &Glass) {
    // Basic's caption is taller round its icon and title (measured as for `close_button`).
    let (icon, at, hd) = if glass.basic { (BASIC_ICON, (10, 10), H_BASIC_ICON) } else { (ICON, (8, 7), H_ICON) };
    let picture = crate::luna::icon_of(icon, 16);
    if crate::luna_masters::noting() {
        crate::luna_masters::note_seven_icon(fb, hd, &picture, at);
    }
    fb.draw_icon(&picture, at.0, at.1);
}

/// Paints Windows 7's frame round the client already in `fb` (the whole window): DWM's glass frame
/// and caption (`seven::flyout`'s, round this client), the title on its glow, and the X
/// alone (DWMWindow part 9, or 10 when the window is not in front) with its state (hot under the
/// pointer, held down) and its glow while hot.
pub fn frame(fb: &mut Framebuffer, glass: &Glass, title: &str, close: (Rect, bool)) {
    frame_with(fb, glass, title, TITLE_X, Some(close));
}

/// Windows 7's frame round a dialog without a system menu (no icon, no X: Shut Down Windows,
/// measured on both Reference PCs, 2026-12-16): the title where the icon would stand, 8 in from
/// the window's left under Aero, 12 under Basic (each 21 and 18 left of the titles after an icon).
pub fn frame_plain(fb: &mut Framebuffer, glass: &Glass, title: &str) {
    frame_with(fb, glass, title, PLAIN_TITLE_X, None);
}

/// Windows 7's frame with its X but no icon (Bevel95's own windows and Run under the 7 style:
/// `seven::framed`): the title where `frame_plain` puts it.
pub fn frame_no_icon(fb: &mut Framebuffer, glass: &Glass, title: &str, close: (Rect, bool)) {
    frame_with(fb, glass, title, PLAIN_TITLE_X, Some(close));
}

/// The title's place in a frame without an icon (Aero's; Basic's is one further right, as after an
/// icon: `basic_frame`).
const PLAIN_TITLE_X: i32 = 8;

fn frame_with(fb: &mut Framebuffer, glass: &Glass, title: &str, title_x: i32, close: Option<(Rect, bool)>) {
    draw_frame(fb, glass, title, title_x, close, client(fb.width, fb.height));
}

/// Explorer extends the caption's glass down behind the navigation row.
pub(crate) fn folder_frame(fb: &mut Framebuffer, glass: &Glass, inside: Rect) {
    draw_frame(fb, glass, "", PLAIN_TITLE_X, None, inside);
}

/// Explorer supplies the face that joins Maximize. Reuse the dialog's X, glow and timing.
pub(crate) fn folder_close(fb: &mut Framebuffer, glass: &Glass, r: Rect, held: bool, end: &Row) {
    let state = if held && is_hot(r) { 2 } else { i32::from(is_hot(r)) };
    if glass.basic {
        let n = state + 4 * i32::from(!glass.active);
        lay(fb, &BASIC_CLOSE, n, r);
        lay(fb, &BASIC_CLOSE_GLYPH, n, Rect::new(r.x + 9, r.y + 2, 13, 13));
    } else {
        close_x(fb, end, r, state);
    }
}

fn draw_frame(fb: &mut Framebuffer, glass: &Glass, title: &str, title_x: i32, close: Option<(Rect, bool)>, inside: Rect) {
    let (w, h) = (fb.width, fb.height);
    if glass.basic {
        basic_frame(fb, glass, title, title_x, close);
        return;
    }
    let [l, t, r, b] = crate::seven::flyout::SHADOW;
    // What is behind the frame's see-through edge: the glass (the screen, blurred) stands in.
    let mut canvas = Framebuffer::new(w + l + r, h + t + b, 0xFF00_0000);
    canvas.blit(&glass.glass, l, t);
    crate::seven::flyout::paint_around(&mut canvas, crate::seven::Dpi::P100, l, t, w, h, inside, &glass.glass, glass.at, glass.screen);
    for y in 0..h {
        for x in 0..w {
            if !inside.contains(x, y) {
                let p = canvas.get(x + l, y + t);
                fb.set(x, y, if glass.active { p } else { paler(p) });
            }
        }
    }
    let font = crate::text::segoe_caption();
    // (above size 1 the whole frame and the glow are drawn again at the final size: `sharp_frame`)
    if crate::luna_masters::noting() {
        let note = FrameNote { client_top: inside.y, title: title.to_string(), at: (title_x, TITLE_Y), color: TEXT, aero: true, letters: crate::kit_letters::noting() };
        FRAME_NOTE.with(|n| *n.borrow_mut() = Some(note));
    }
    if !title.is_empty() {
        glow(fb, title_x, TITLE_Y, title);
    }
    // ClearType over the glow, colour fringes and all (the contributor's VM's caption; not composited grey).
    caption_title(fb, font, title, (title_x, TITLE_Y));
    let Some((r, held)) = close else {
        return;
    };
    let state = if held && is_hot(r) { 2 } else { i32::from(is_hot(r)) };
    let row = if glass.active { &CLOSE } else { &CLOSE_INACTIVE };
    // DWM fades the X, its glow and all (`aero_motion`).
    close_x(fb, row, r, state);
}

/// Keep the recorded master and its 1x coverage identical throughout a fade. If just
/// the final 1x composite is faded, coverage restoration alternates between the master
/// and enlarged pixels, especially over the X's white strokes.
fn caption_part(fb: &mut Framebuffer, row: &Row, r: Rect, clip: Option<Rect>, state: i32, fade: Option<(i32, u32)>) {
    let picture = row.picture();
    note(fb, row, state, r, clip);
    let draw = |fb: &mut Framebuffer, s| crate::xp::paint_part(fb, &picture, row.states, s, row.margins, r, row.tile);
    if let Some((hot, t)) = fade {
        let (a, b) = if row.hd == H_CLOSE_GLOW { (-1, 0) } else { (0, hot) };
        crate::luna_masters::blend_last_seven(row.hd, (a, b, t));
        let mut rest = crate::luna_masters::snapshot(fb, r);
        if a >= 0 {
            crate::xp::paint_part(&mut rest, &picture, row.states, a, row.margins, Rect::new(0, 0, r.w, r.h), row.tile);
        }
        draw(fb, b);
        for y in r.y.max(0)..r.bottom().min(fb.height) {
            for x in r.x.max(0)..r.right().min(fb.width) {
                fb.set(x, y, crate::aero_motion::mix(rest.get(x - r.x, y - r.y), fb.get(x, y), t));
            }
        }
    } else {
        draw(fb, state);
    }
}

/// The caption's X over `r` in `state` (normal, hot, pressed) with its glow while hot.
fn close_x(fb: &mut Framebuffer, row: &Row, r: Rect, state: i32) {
    // The picture keeps a padding column left and right and a row below, and its first row lies
    // under the frame's top line: DWM shows it clipped to the button below that line (the contributor's VM at 96
    // DPI, 2026-12-10: row 0 is the frame's dark line, rows 1 on the picture's).
    // The glow under the button, hot and held (the contributor's VM's X matched within 7 levels on average
    // both ways, its top line the glow over the frame's).
    let (state, fade) = match crate::aero_motion::caption(state) {
        Some((_, 0)) => (0, None),
        Some((face, 256)) => (face, None),
        fade => (state, fade),
    };
    if state != 0 || fade.is_some() {
        caption_part(fb, &CLOSE_GLOW, Rect::new(r.x - 9, r.y - 8, r.w + 18, r.h + 15), None, 0, fade);
    }
    let outside: Vec<(i32, i32, u32)> = (r.y..=r.bottom())
        .flat_map(|y| (r.x - 1..=r.right()).map(move |x| (x, y)))
        .filter(|&(x, y)| !r.contains(x, y) || y == r.y)
        .map(|(x, y)| (x, y, fb.get(x, y)))
        .collect();
    // (above size 1 noted as what shows: the button below the frame's top line, within its bounds)
    let button = Rect::new(r.x - 1, r.y, r.w + 2, r.h + 1);
    caption_part(fb, row, button, Some(Rect::new(r.x, r.y + 1, r.w, r.h - 1)), state, fade);
    for (x, y, c) in outside {
        fb.set(x, y, c);
    }
    // The glyph's picture repeats its outer columns: DWM shows its 11 middle ones (the contributor's VM at 96
    // DPI, 2026-12-10: the X's ink from column 20 to 30 of the button).
    let g = Rect::new(r.x + 19, r.y + 3, CLOSE_GLYPH.width, CLOSE_GLYPH.picture().height / CLOSE_GLYPH.states);
    let edges: Vec<(i32, i32, u32)> = (g.y..g.bottom()).flat_map(|y| [(g.x, y), (g.right() - 1, y)]).map(|(x, y)| (x, y, fb.get(x, y))).collect();
    caption_part(fb, &CLOSE_GLYPH, g, Some(Rect::new(g.x + 1, g.y, g.w - 2, g.h)), state, fade);
    for (x, y, c) in edges {
        fb.set(x, y, c);
    }
}

/// A window's frame when it is not in front: its active glass made paler, channel by channel (fitted
/// to the contributor's VM's sheet in front and not over the same screen, the caption's glass: within 7 for half
/// the pixels, PROVISIONAL elsewhere on the frame).
fn paler(p: u32) -> u32 {
    let ch = |s: u32, k: f32, c: f32| ((((p >> s) & 255) as f32 * k + c + 0.5) as u32).min(255) << s;
    0xFF00_0000 | ch(16, 0.777, 1.8) | ch(8, 0.884, 21.1) | ch(0, 1.104, 12.1)
}

/// The rows of a window `w` x `h` in this frame whose ends show what is behind it, as (row, first
/// column shown, last column shown + 1) at 1x (`Form::cut_rows`; the host shapes the window by them,
/// following their round at the final size above 1: `kit::smooth_cuts`). Aero: DWM's round corners
/// (`seven::flyout::cut_rows`). Basic (Windows 7's and Vista's): the caption's own round top corners,
/// where its picture is less than half covered (the person's report of 2026-12-16: Vista's Shut Down
/// Windows showed square corners of the glass colour round its caption; until then a Basic frame was
/// not cut at all, at any size).
pub fn corner_cuts(glass: &Glass, w: i32, h: i32) -> Vec<(i32, i32, i32)> {
    if !glass.basic {
        return crate::seven::flyout::cut_rows(crate::seven::Dpi::P100, w, h);
    }
    let pic = BASIC_CAPTION.picture();
    let (pw, (ml, mr, mt, _)) = (pic.width, BASIC_CAPTION.margins);
    let covered = |x: i32, y: i32| (pic.pixels[(y * pw + x) as usize] >> 24) >= 128;
    (0..mt.min(h))
        .filter_map(|v| {
            let left = (0..ml).find(|&x| covered(x, v)).unwrap_or(ml);
            let right = (pw - mr..pw).rev().find(|&x| covered(x, v)).map_or(pw - mr, |x| x + 1);
            let (x0, x1) = (left, w - (pw - right));
            (x0 > 0 || x1 < w).then_some((v, x0, x1))
        })
        .collect()
}

/// What a window's frame noted while it was painted at 1x for its drawing at the final size
/// (`sharp_frame`): its caption title, where its pen starts (1x, the window's), its colour, whether it
/// was laid letter by letter at Windows 7's unrounded pen (Aero's `caption_title`) or as one line
/// (Basic's), whether it has Aero's glow, and whether its letters were noted to be drawn at the final
/// size (`kit_letters`; else they are the 1x letters, enlarged, laid again over the frame here).
#[derive(Clone, Debug, PartialEq)]
pub struct FrameNote {
    pub client_top: i32,
    pub title: String,
    pub at: (i32, i32),
    pub color: u32,
    pub aero: bool,
    pub letters: bool,
}

thread_local! {
    static FRAME_NOTE: std::cell::RefCell<Option<FrameNote>> = const { std::cell::RefCell::new(None) };
}

/// The frame's note of the last window painted on this thread while its parts were noted (and
/// forgets it): None when no Aero frame was painted since the last call.
pub fn take_frame_note() -> Option<FrameNote> {
    FRAME_NOTE.with(|n| n.borrow_mut().take())
}

/// A window's frame above size 1 from its frame's masters at `scale` (`kit_corners`; the person's
/// enlarged corner of 2026-12-17, "a staircase", and the same day: "Seems like a weird thing to mix
/// after all of that work"), a window `w` x `h` (1x) whose top-left is at `origin` (1x) in the
/// picture, its right and bottom ends there `ends` (final pixels: one past `Scale::at` of its edge
/// where the picture's last pixel is only partly the window's): each pixel (x, y) in the picture's
/// final pixels that the masters give here, what lies there under the parts laid again from their
/// masters, over black (0xFF alpha byte), and the pixel's share (0 see-through, 255 opaque).
/// - Basic's and Vista Basic's: the WHOLE frame outside the client from its four parts' masters
///   (`basic_frame_at`: the caption with its round top corners, the sides, the bottom, by area on the
///   window's 1x plan, so they meet without a seam), each pixel's share the masters' alpha, the
///   window's last screen column and row between whole sizes partly see-through; those parts are then
///   not laid again one by one (`drawn_with_the_frame`). The X, its glyph and a sheet's icon are parts
///   laid over it.
/// - Aero's: the WHOLE frame outside the client from DWM's frame field at the final size
///   (`seven4::frame::kit_frame`: sides, bottom, round corners, outer and inner lines, the caption's
///   glass, the white glow and band, the glass behind and the reflection), paler when the window is
///   not in front, as at 1x; the title's white glow drawn at the final size round the title (`note`;
///   its letters drawn after at the final size by `kit_letters`, or, with original letters, the 1x
///   letters' levels laid over each final pixel of their 1x pixel). The caption's X, its glow and a
///   sheet's icon are parts laid over it.
pub fn sharp_frame(glass: &Glass, w: i32, h: i32, scale: crate::scale::Scale, origin: (i32, i32), ends: (i32, i32), note: Option<&FrameNote>) -> Vec<(i32, i32, u32, u8)> {
    if scale.quarters() <= 4 {
        return Vec::new();
    }
    // (Explorer extends the glass down behind its navigation row. The inner bevel belongs below the
    // row at every scale, including fractional sizes.)
    let inside = frame_inside(glass, w, h, note);
    if glass.basic {
        let caption_end = scale.at(origin.1 + inside.y);
        // (original letters: each 1x pixel's ClearType levels of the title, laid over its final pixels
        // as at 1x; with smooth letters they are drawn after at the final size, `kit_letters`)
        let levels = note.filter(|n| !n.letters).map(title_levels);
        let lay_title = |x: i32, y: i32, mut c: u32, color: u32| {
            if let Some(list) = levels.as_ref().filter(|_| y < caption_end).and_then(|l| l.get(&(scale.old(x) - origin.0, scale.old(y) - origin.1))) {
                for &k in list {
                    c = crate::cleartype::blend(c, color, k);
                }
            }
            c
        };
        let color = note.map_or(TEXT, |n| n.color);
        return basic_frame_at(glass, w, h, scale, origin, ends).iter().map(|&(x, y, c, a)| (x, y, if a == 255 { lay_title(x, y, c, color) } else { c }, a)).collect();
    }
    aero_frame(glass, w, h, scale, origin, ends, note, inside, None)
}

/// `sharp_frame`'s pixels numbered `which` (their places in its list) alone, over the glass `glass`:
/// equal, byte for byte, to those of `sharp_frame` over the same glass. Aero's frame only (Basic's
/// and Vista's have no glass that changes: empty), above size 1.
#[allow(clippy::too_many_arguments)]
pub fn sharp_frame_some(glass: &Glass, w: i32, h: i32, scale: crate::scale::Scale, origin: (i32, i32), ends: (i32, i32), note: Option<&FrameNote>, which: &[u32]) -> Vec<(i32, i32, u32, u8)> {
    if scale.quarters() <= 4 || glass.basic {
        return Vec::new();
    }
    aero_frame(glass, w, h, scale, origin, ends, note, frame_inside(glass, w, h, note), Some(which))
}

/// The part of a window `w` x `h` in `glass`'s frame inside its frame (`Glass::client`), Explorer's
/// carried down to the row its note gives (`FrameNote::client_top`).
pub fn frame_inside(glass: &Glass, w: i32, h: i32, note: Option<&FrameNote>) -> Rect {
    let mut inside = glass.client(w, h);
    if let Some(note) = note {
        inside.h += inside.y - note.client_top;
        inside.y = note.client_top;
    }
    inside
}

/// Aero's frame at the final size (`sharp_frame`), all its pixels or those numbered `which`.
#[allow(clippy::too_many_arguments)]
fn aero_frame(glass: &Glass, w: i32, h: i32, scale: crate::scale::Scale, origin: (i32, i32), ends: (i32, i32), note: Option<&FrameNote>, inside: Rect, which: Option<&[u32]>) -> Vec<(i32, i32, u32, u8)> {
    let caption_end = scale.at(origin.1 + inside.y);
    let levels = note.filter(|n| !n.letters).map(title_levels);
    let lay_title = |x: i32, y: i32, mut c: u32, color: u32| {
        if let Some(list) = levels.as_ref().filter(|_| y < caption_end).and_then(|l| l.get(&(scale.old(x) - origin.0, scale.old(y) - origin.1))) {
            for &k in list {
                c = crate::cleartype::blend(c, color, k);
            }
        }
        c
    };
    let behind = crate::seven4::frame::Behind { glass: &glass.glass, at: glass.at, screen: glass.screen };
    let k = crate::seven4::frame::KitWindow { w, h, client: (inside.x, inside.y, inside.w, inside.h), origin, ends };
    let pixels = match which {
        None => crate::seven4::frame::kit_frame(k, scale, behind),
        Some(which) => crate::seven4::frame::kit_frame_some(k, scale, behind, which),
    };
    let f = scale.quarters() as f32 / 4.0;
    let (x0, y0) = (scale.at(origin.0), scale.at(origin.1));
    let shine = note.filter(|n| n.aero && !n.title.is_empty()).map(|n| glow_share(&n.title, n.at.0, n.at.1));
    pixels
        .into_iter()
        .map(|(x, y, c, share)| {
            if share == 0 {
                return (x, y, 0xFF00_0000, 0);
            }
            let mut c = if glass.active { c } else { paler(c) };
            if y < caption_end {
                if let Some(shine) = &shine {
                    let alpha = shine((x - x0) as f32 / f + 0.5 / f, (y - y0) as f32 / f + 0.5 / f);
                    if alpha > 0.0 {
                        let mix = |s: u32| (((c >> s) & 255) as f32 * (1.0 - alpha) + 255.0 * alpha + 0.5) as u32;
                        c = 0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0);
                    }
                }
                c = lay_title(x, y, c, TEXT);
            }
            let a = u32::from(share);
            let over_black = [16, 8, 0].iter().fold(0xFF00_0000, |acc, &s| acc | ((((c >> s) & 255) * a + 127) / 255) << s);
            (x, y, over_black, share)
        })
        .collect()
}

/// The parts of Basic's and Vista Basic's frame (`basic_frame`), drawn whole at the final size by
/// `sharp_frame` where the window is shown layered: not laid again one by one from their masters
/// (`luna_masters::lay_masters_over` with the frame's pixels known).
pub fn drawn_with_the_frame(hd: u8) -> bool {
    matches!(hd, H_BASIC_CAPTION | H_BASIC_LEFT | H_BASIC_RIGHT | H_BASIC_BOTTOM)
}

/// Where one 1x coordinate `t` of a part `n` 1x pixels long with margins `a` and `b` (1x) falls in its
/// master `m` source pixels long (four a 1x pixel): the margins at their own size (squeezed in
/// proportion where they do not fit, as `seven4::snapped_edges` squeezes them), the middle stretched.
fn sliced_at(t: f64, n: f64, a: f64, b: f64, m: f64) -> f64 {
    let (a1, b1) = if a + b > n && a + b > 0.0 { (a * n / (a + b), n - a * n / (a + b)) } else { (a, b) };
    if t <= a1 {
        if a1 > 0.0 { t * 4.0 * a / a1 } else { 0.0 }
    } else if t >= n - b1 {
        if b1 > 0.0 { m - (n - t) * 4.0 * b / b1 } else { m }
    } else {
        4.0 * a + (t - a1) * (m - 4.0 * a - 4.0 * b) / (n - a1 - b1)
    }
}

/// The premultiplied colour and alpha of master `hd` in `state` over its source rectangle [x0, x1) x
/// [y0, y1) (fractional), each source pixel weighted by the part of it covered, times `area`.
fn master_area(hd: &Hd, state: i32, (x0, x1): (f64, f64), (y0, y1): (f64, f64), area: f64) -> [f64; 4] {
    let bytes = hd.pic.bytes();
    let mut sum = [0f64; 4];
    let mut weight = 0.0;
    let (x0, x1) = (x0.clamp(0.0, f64::from(hd.w)), x1.clamp(0.0, f64::from(hd.w)));
    let (y0, y1) = (y0.clamp(0.0, f64::from(hd.h)), y1.clamp(0.0, f64::from(hd.h)));
    // (a span thinner than a source pixel at the master's edge: that edge pixel)
    let (x0, x1) = if x1 - x0 < 1e-9 { ((x0 - 0.5).max(0.0).min(f64::from(hd.w) - 1.0), (x0 - 0.5).max(0.0).min(f64::from(hd.w) - 1.0) + 1.0) } else { (x0, x1) };
    let (y0, y1) = if y1 - y0 < 1e-9 { ((y0 - 0.5).max(0.0).min(f64::from(hd.h) - 1.0), (y0 - 0.5).max(0.0).min(f64::from(hd.h) - 1.0) + 1.0) } else { (y0, y1) };
    for y in y0.floor() as i32..(y1.ceil() as i32).min(hd.h) {
        let wy = (y1.min(f64::from(y) + 1.0) - y0.max(f64::from(y))).max(0.0);
        let row = ((state * hd.h + y) * hd.w) as usize;
        for x in x0.floor() as i32..(x1.ceil() as i32).min(hd.w) {
            let wx = (x1.min(f64::from(x) + 1.0) - x0.max(f64::from(x))).max(0.0);
            let i = (row + x as usize) * 4;
            for (k, s) in sum.iter_mut().enumerate() {
                *s += f64::from(bytes[i + k]) * wx * wy;
            }
            weight += wx * wy;
        }
    }
    if weight <= 0.0 { sum } else { sum.map(|s| s * area / weight) }
}

/// One frame of Basic's drawn at a size: its window and state, and its pixels.
type BasicKey = (i32, i32, i32, i32, (i32, i32), (i32, i32), i32);

/// A frame's pixels: (x, y, colour over black, share).
type FramePixels = std::rc::Rc<Vec<(i32, i32, u32, u8)>>;

thread_local! {
    static BASIC: std::cell::RefCell<Vec<(BasicKey, FramePixels)>> = const { std::cell::RefCell::new(Vec::new()) };
}

/// Basic's and Vista Basic's whole frame at the final size (`sharp_frame`): its four parts (the
/// caption, the sides, the bottom: `basic_frame`'s pictures) from their masters, each final pixel the
/// area of the parts its own square covers on the window's 1x plan (each part's margins at their own
/// size, its middle stretched), so where two parts meet between whole sizes a pixel is each one's by
/// area and the lines go on across (before 2026-12-17 each part was laid in slices snapped to the
/// screen's pixels on its own, and at 1.25 a side's line stepped by 51 levels where it met the
/// caption). Its share the parts' alpha, the window's outside see-through; the client left out.
fn basic_frame_at(glass: &Glass, w: i32, h: i32, scale: crate::scale::Scale, origin: (i32, i32), ends: (i32, i32)) -> FramePixels {
    let state = i32::from(!glass.active);
    let top = glass.top();
    let key = (w, h, top, scale.quarters(), origin, ends, state);
    if let Some(found) = BASIC.with(|c| c.borrow().iter().find(|(k, _)| *k == key).map(|(_, p)| p.clone())) {
        return found;
    }
    let parts = [
        (H_BASIC_CAPTION, Rect::new(0, 0, w, top)),
        (H_BASIC_LEFT, Rect::new(0, top, BORDER, h - top - BORDER)),
        (H_BASIC_RIGHT, Rect::new(w - BORDER, top, BORDER, h - top - BORDER)),
        (H_BASIC_BOTTOM, Rect::new(0, h - BORDER, w, BORDER)),
    ];
    let s = f64::from(scale.quarters()) / 4.0;
    let (x0, y0) = (scale.at(origin.0), scale.at(origin.1));
    let (fw, fh) = (scale.at(origin.0 + w) - x0, scale.at(origin.1 + h) - y0);
    // A final pixel's square in the window's 1x pixels, from the window's nearer end (so the frame's
    // lines meet the enlarged client's edges, which lie on `Scale::at` of them).
    let span = |p: i32, full: i32, n: i32| -> (f64, f64) {
        if 2 * p < full { (f64::from(p) / s, f64::from(p + 1) / s) } else { (f64::from(n) - f64::from(full - p) / s, f64::from(n) - f64::from(full - p - 1) / s) }
    };
    let inside = glass.client(w, h);
    let client = Rect::new(scale.at(origin.0 + inside.x) - x0, scale.at(origin.1 + inside.y) - y0, scale.at(origin.0 + inside.right()) - scale.at(origin.0 + inside.x), scale.at(origin.1 + inside.bottom()) - scale.at(origin.1 + inside.y));
    let (wr, hb) = (ends.0 - x0, ends.1 - y0);
    let mut out = Vec::new();
    for v in 0..hb {
        let (b0, b1) = span(v, fh, h);
        for u in 0..wr {
            if client.contains(u, v) {
                continue;
            }
            let (a0, a1) = span(u, fw, w);
            let mut sum = [0f64; 4];
            // (the window's outside counts as see-through; the client's part of the square is not the frame's)
            let mut counted = (a1 - a0) * (b1 - b0);
            let ix = |lo: f64, hi: f64, r0: i32, r1: i32| (lo.max(f64::from(r0)), hi.min(f64::from(r1)));
            let (cx, cy) = (ix(a0, a1, inside.x, inside.right()), ix(b0, b1, inside.y, inside.bottom()));
            if cx.1 > cx.0 && cy.1 > cy.0 {
                counted -= (cx.1 - cx.0) * (cy.1 - cy.0);
            }
            for &(hd, r) in &parts {
                let (px, py) = (ix(a0, a1, r.x, r.right()), ix(b0, b1, r.y, r.bottom()));
                if px.1 <= px.0 || py.1 <= py.0 {
                    continue;
                }
                let hd = HD[usize::from(hd)];
                let (ml, mr, mt, mb) = hd.margins;
                let along = |t: f64| sliced_at(t - f64::from(r.x), f64::from(r.w), f64::from(ml), f64::from(mr), f64::from(hd.w));
                let down = |t: f64| sliced_at(t - f64::from(r.y), f64::from(r.h), f64::from(mt), f64::from(mb), f64::from(hd.h));
                let part = master_area(&hd, state.min(hd.states - 1), (along(px.0), along(px.1)), (down(py.0), down(py.1)), (px.1 - px.0) * (py.1 - py.0));
                for (s, p) in sum.iter_mut().zip(part) {
                    *s += p;
                }
            }
            if counted <= 0.0 {
                continue;
            }
            let [r, g, b, a] = sum.map(|v| (v / counted + 0.5).clamp(0.0, 255.0) as u32);
            let (r, g, b) = (r.min(a), g.min(a), b.min(a));
            // (bytes R, G, B, A in the master: over black, the colour as `Framebuffer` holds it)
            out.push((u + x0, v + y0, 0xFF00_0000 | r << 16 | g << 8 | b, a as u8));
        }
    }
    let out = std::rc::Rc::new(out);
    BASIC.with(|c| {
        let mut c = c.borrow_mut();
        c.retain(|(k, _)| *k != key);
        c.push((key, out.clone()));
        if c.len() > 3 {
            c.remove(0);
        }
    });
    out
}

/// The caption title's ClearType levels at 1x as the frame laid them (Aero's `caption_title` letter
/// by letter at Windows 7's unrounded pen, Basic's as one line), by 1x pixel, in the order laid.
fn title_levels(note: &FrameNote) -> std::collections::HashMap<(i32, i32), Vec<[u8; 3]>> {
    let font = crate::text::segoe_caption();
    let mut out: std::collections::HashMap<(i32, i32), Vec<[u8; 3]>> = std::collections::HashMap::new();
    let (x, y) = note.at;
    if !note.aero {
        for ((dx, dy), k) in font.coverage(&note.title) {
            out.entry((x + dx, y + dy)).or_default().push(k);
        }
        return out;
    }
    let mut pen = x as f32;
    let mut buf = [0; 4];
    for ch in note.title.chars() {
        let at = pen.ceil() as i32;
        for ((dx, dy), k) in font.coverage(ch.encode_utf8(&mut buf)) {
            out.entry((at + dx, y + dy)).or_default().push(k);
        }
        pen += caption_advance(ch);
    }
    out
}

/// Windows 7 Basic's frame (uxtheme's Window parts, opaque) round the client in `fb`: the caption,
/// the frame's sides and bottom, the title in black, the "?" and the X with their state.
fn basic_frame(fb: &mut Framebuffer, glass: &Glass, title: &str, title_x: i32, close: Option<(Rect, bool)>) {
    let (w, h) = (fb.width, fb.height);
    let inside = glass.client(w, h);
    // The round corners show what is behind the window: the glass stands in.
    for y in 0..h {
        for x in 0..w {
            if !inside.contains(x, y) {
                fb.set(x, y, glass.glass.get(x.min(glass.glass.width - 1), y.min(glass.glass.height - 1)));
            }
        }
    }
    // The pictures' second state, and the X's last four, are the window's when it is not in front.
    // Vista Basic lays the same caption (its 29 rows) into 28 and its sides from there (the art
    // pack's notes, and Vista's captures).
    let behind = i32::from(!glass.active);
    let top = glass.top();
    lay(fb, &BASIC_CAPTION, behind, Rect::new(0, 0, w, top));
    lay(fb, &BASIC_LEFT, behind, Rect::new(0, top, BORDER, h - top - BORDER));
    lay(fb, &BASIC_RIGHT, behind, Rect::new(w - BORDER, top, BORDER, h - top - BORDER));
    lay(fb, &BASIC_BOTTOM, behind, Rect::new(0, h - BORDER, w, BORDER));
    let font = crate::text::segoe_caption();
    // One pixel right of and four below DWM's, at GDI's whole-pixel advances (measured as for
    // `close_button`); Vista's one row higher (its caption two rows shorter: ink on rows 13 to 21
    // of Shut Down Windows against Windows 7 Basic's 14 to 22, from the same column).
    // Behind, the title is the theme's inactive caption text, 434E54 (the contributor's VM's).
    // (Without an icon: 12 in, as measured on Shut Down Windows.)
    let x = if title_x == TITLE_X { TITLE_X + 1 } else { title_x + 4 };
    let y = TITLE_Y + 4 - i32::from(glass.vista);
    let color = if glass.active { TEXT } else { 0xFF43_4E54 };
    // (above size 1 the whole frame is drawn again at the final size: `sharp_frame`)
    if crate::luna_masters::noting() {
        let note = FrameNote { client_top: inside.y, title: title.to_string(), at: (x, y), color, aero: false, letters: crate::kit_letters::noting() };
        FRAME_NOTE.with(|n| *n.borrow_mut() = Some(note));
    }
    font.draw(fb, x, y, title, color);
    let Some((r, held)) = close else {
        return;
    };
    let state = if held && is_hot(r) { 2 } else { i32::from(is_hot(r)) } + 4 * behind;
    lay(fb, if glass.vista { &VISTA_CLOSE } else { &BASIC_CLOSE }, state, r);
    let gh = BASIC_CLOSE_GLYPH.picture().height / BASIC_CLOSE_GLYPH.states;
    lay(fb, &BASIC_CLOSE_GLYPH, state, Rect::new(r.x + (r.w - BASIC_CLOSE_GLYPH.width) / 2, r.y + (r.h - gh) / 2, BASIC_CLOSE_GLYPH.width, gh));
}

/// The glow's strength inside and its blur across and down (1x pixels).
const GLOW_STRENGTH: f32 = 0.42;
const GLOW_ACROSS: f32 = 8.2;
const GLOW_DOWN: f32 = 2.5;

/// The glow's share of white (`glow`) at a point (`t`, `u`) of the window in 1x pixels (a pixel's
/// centre at 1x: x + 0.5; above size 1 a final pixel's centre over the size), the title `text` at
/// (`x`, `y`): one shape at every size, drawn at each size's own pixels.
fn glow_share(text: &str, x: i32, y: i32) -> impl Fn(f32, f32) -> f32 {
    let font = crate::text::segoe_caption();
    let (x0, x1) = (x as f32 - 4.1, x as f32 + caption_width(text) + 0.6);
    let (y0, y1) = (y as f32 - 1.3, (y + font.height) as f32 + 2.4);
    // The share of a Gaussian-blurred edge from `a` to `b` at `t` (a pixel's centre).
    let inside = |t: f32, a: f32, b: f32, s: f32| 0.5 * (erf((t - a) / (s * std::f32::consts::SQRT_2)) - erf((t - b) / (s * std::f32::consts::SQRT_2)));
    move |t: f32, u: f32| GLOW_STRENGTH * inside(t, x0, x1, GLOW_ACROSS) * inside(u, y0, y1, GLOW_DOWN)
}

/// The white glow behind a caption's title (DrawThemeTextEx's): a soft white box round the title's
/// line, not round each letter (fitted on the contributor's VM over its known glass, within 0.05: 0.42 inside, its
/// edges blurred as by a Gaussian of 8.2 pixels across and 2.5 down, half way 4.1 left of where the
/// title starts, 0.6 past its end, 1.3 above its cell and 2.4 below).
fn glow(fb: &mut Framebuffer, x: i32, y: i32, text: &str) {
    let font = crate::text::segoe_caption();
    let (x0, x1) = (x as f32 - 4.1, x as f32 + caption_width(text) + 0.6);
    let (y0, y1) = (y as f32 - 1.3, (y + font.height) as f32 + 2.4);
    let share = glow_share(text, x, y);
    let reach = 3 * GLOW_ACROSS as i32;
    for py in (y0 as i32 - 3 * GLOW_DOWN as i32).max(0)..((y1 as i32) + 3 * GLOW_DOWN as i32).min(fb.height) {
        for px in (x0 as i32 - reach).max(0)..((x1 as i32) + reach).min(fb.width) {
            let alpha = share(px as f32 + 0.5, py as f32 + 0.5);
            let under = fb.get(px, py);
            let mix = |s: u32| (((under >> s) & 255) as f32 * (1.0 - alpha) + 255.0 * alpha + 0.5) as u32;
            fb.set(px, py, 0xFF00_0000 | mix(16) << 16 | mix(8) << 8 | mix(0));
        }
    }
}

/// Windows 7's open drop-down list over `fb` at `frame` (the list window: rows of 13 from one row
/// down), measured on the contributor's VM's Taskbar location list: the top line ABADB3, the sides DBDCE3, the
/// bottom E3E9EF with F6F6F8 corners, white rows, the one under the pointer 3399FF with white text,
/// the text two pixels in (the top's corners EAEBEC); and its drop shadow (CS_DROPSHADOW): black
/// at 0.443 at most, fading out over 5 pixels right and below, in over 5 from 5 in from the left
/// and top.
pub fn open_list(fb: &mut Framebuffer, font: &Font, frame: Rect, choices: &[&str], hover: usize) {
    let (r, b) = (frame.right(), frame.bottom());
    // (above size 1 drawn sharp, nothing noted before the list is laid again over it: `kit_letters`)
    crate::kit_letters::cover(fb, frame, true);
    // The shadow, only where it falls on the canvas.
    for y in (frame.y + 4).max(0)..(b + 5).min(fb.height) {
        for x in (frame.x + 4).max(0)..(r + 5).min(fb.width) {
            if frame.contains(x, y) {
                continue;
            }
            let alpha = list_shadow(frame, x, y);
            let under = fb.get(x, y);
            let dim = |s: u32| ((((under >> s) & 255) as f32 * (1.0 - alpha) + 0.5) as u32) << s;
            fb.set(x, y, 0xFF00_0000 | dim(16) | dim(8) | dim(0));
        }
    }
    fb.fill(frame, 0xFFFF_FFFF);
    fb.fill(Rect::new(frame.x, frame.y, frame.w, 1), 0xFFAB_ADB3);
    fb.fill(Rect::new(frame.x, frame.y + 1, 1, frame.h - 1), 0xFFDB_DCE3);
    fb.fill(Rect::new(r - 1, frame.y + 1, 1, frame.h - 1), 0xFFDB_DCE3);
    fb.fill(Rect::new(frame.x, b - 1, frame.w, 1), 0xFFE3_E9EF);
    fb.set(frame.x, frame.y, 0xFFEA_EBEC);
    fb.set(r - 1, frame.y, 0xFFEA_EBEC);
    fb.set(frame.x, b - 1, 0xFFF6_F6F8);
    fb.set(r - 1, b - 1, 0xFFF6_F6F8);
    for (i, label) in choices.iter().enumerate() {
        let row = Rect::new(frame.x + 1, frame.y + 1 + 13 * i as i32, frame.w - 2, 13);
        let color = if i == hover {
            fb.fill(row, 0xFF33_99FF);
            0xFFFF_FFFF
        } else {
            TEXT
        };
        font.draw_clipped(fb, row.x, row.x + 2, row.y, label, color);
    }
}

/// What an open list at `frame` darkens with its drop shadow (`open_list`; 1x): from 4 in from its
/// left and top to 5 past its right and bottom.
pub(crate) fn list_shadow_reach(frame: Rect) -> Rect {
    Rect::new(frame.x + 4, frame.y + 4, frame.w + 1, frame.h + 1)
}

/// The share of black the drop shadow of an open list at `frame` lays over the 1x pixel (x, y)
/// (`open_list`): none inside the list or outside its reach.
pub(crate) fn list_shadow(frame: Rect, x: i32, y: i32) -> f32 {
    const FADE: [f32; 5] = [0.027, 0.124, 0.38, 0.74, 1.0];
    const LEAD: [f32; 5] = [0.0, 0.115, 0.336, 0.664, 0.885];
    if frame.contains(x, y) || !list_shadow_reach(frame).contains(x, y) {
        return 0.0;
    }
    let (r, b) = (frame.right(), frame.bottom());
    let along = |v: i32, lo: i32, hi: i32| if v - lo < 5 { LEAD[(v - lo) as usize] } else { FADE[(hi + 4 - v).clamp(0, 4) as usize] };
    0.443 * along(x, frame.x + 4, r) * along(y, frame.y + 4, b)
}

fn caption_advance(ch: char) -> f32 {
    let units = (ch as usize).checked_sub(32).and_then(|i| CAPTION_ADVANCES.get(i)).copied().unwrap_or(1104);
    f32::from(units) * 12.0 / 2048.0
}

fn caption_width(title: &str) -> f32 {
    title.chars().map(caption_advance).sum()
}

/// The caption's title, letter by letter at Windows 7's unrounded pen.
fn caption_title(fb: &mut Framebuffer, font: &Font, title: &str, (x, y): (i32, i32)) {
    // Above size 1 with the letters drawn again at the final size (`kit_letters`), the title is one
    // line, Segoe UI's own advances at that size (2026-12-17: noted letter by letter, each letter stood
    // at its 1x pen rounded up times the size, up to a 1x pixel off apiece: "Bevel95 Settings" at 1.5
    // showed a wide gap between its words).
    if crate::kit_letters::noting() {
        font.draw(fb, x, y, title, TEXT);
        return;
    }
    let mut pen = x as f32;
    let mut buf = [0; 4];
    for ch in title.chars() {
        font.draw(fb, pen.ceil() as i32, y, ch.encode_utf8(&mut buf), TEXT);
        pen += caption_advance(ch);
    }
}

/// The error function (Abramowitz and Stegun 7.1.26, within 1.5e-7).
fn erf(x: f32) -> f32 {
    let t = 1.0 / (1.0 + 0.327_591_1 * x.abs());
    let y = 1.0 - (((((1.061_405_4 * t - 1.453_152_1) * t) + 1.421_413_8) * t - 0.284_496_74) * t + 0.254_829_6) * t * (-x * x).exp();
    y.copysign(x)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reversing_a_caption_fade_keeps_the_same_pixels_at_all_sizes() {
        use crate::{aero_motion, luna_masters, scale::Scale};
        for row in [&CLOSE, &CLOSE_INACTIVE] {
            for q in [4, 6, 8] {
                let mut motion = aero_motion::Motion::started();
                let mut draw = |time, state| {
                    let mut fb = Framebuffer::new(88, 40, 0xFF60_91B0);
                    let (_, ops) = luna_masters::parts(true, || {
                        aero_motion::with_motion(&mut motion, time, 1, false, || {
                            close_x(&mut fb, row, Rect::new(20, 0, 49, 21), state);
                        });
                    });
                    if time == 60 || time == 61 {
                        assert_eq!(ops.len(), 3);
                        assert_eq!(ops[0].blend, Some((-1, 0, 128)));
                        assert_eq!(ops[1].blend, Some((0, 1, 128)));
                        assert_eq!(ops[2].blend, ops[1].blend);
                    }
                    let scale = Scale::from_quarters(q);
                    let mut big = scale.enlarge(&fb);
                    luna_masters::lay_masters(&mut big, &fb, &ops, scale);
                    big.pixels
                };
                let rest = draw(0, 0);
                assert!(draw(10, 1) == rest);
                let half = draw(60, 1);
                assert!(half != rest);
                assert!(draw(61, 0) == half, "reversal at {q} quarters");
                assert!(draw(236, 0) == rest);
            }
        }
    }

    /// A list past the canvas's edge casts its shadow only on the canvas (reading under it
    /// past the bottom panicked).
    #[test]
    fn an_open_lists_shadow_stays_on_the_canvas() {
        let mut fb = Framebuffer::new(40, 30, 0xFFFF_FFFF);
        open_list(&mut fb, crate::text::tahoma_cleartype(false), Rect::new(10, 5, 30, 28), &["A", "B"], 0);
        assert_eq!((fb.width, fb.height, fb.pixels.len()), (40, 30, 1200));
    }

    /// Every picture holds its states whole (the art's sizes against the table).
    #[test]
    fn every_part_holds_its_states() {
        let frame = [CLOSE, CLOSE_GLYPH, CLOSE_GLOW, BASIC_CAPTION, BASIC_LEFT, BASIC_RIGHT, BASIC_BOTTOM, BASIC_CLOSE, BASIC_CLOSE_GLYPH];
        for row in TABLE.into_iter().chain(frame) {
            let p = row.picture();
            assert_eq!(p.height % row.states, 0, "{}", row.name);
            assert!(p.width > row.margins.0 + row.margins.1 || row.tile || row.margins == (0, 0, 0, 0), "{}", row.name);
        }
    }

    /// A 75 x 23 push button at rest is aero.msstyles' first state, its middle stretched: its top
    /// row see-through (the face shows), then the 707070 line, and its middle column the picture's.
    #[test]
    fn a_push_button_is_the_themes_picture() {
        let mut fb = Framebuffer::new(75, 23, 0xFFF0_F0F0);
        crate::luna_controls::with_hot(None, || {
            let font = crate::text::segoe(12, false);
            push_button(&mut fb, font, Rect::new(0, 0, 75, 23), "", false, false, false, true, false);
        });
        let pic = PUSH_BUTTON.picture();
        assert_eq!(fb.get(37, 0), 0xFFF0_F0F0);
        assert_eq!(fb.get(37, 1) & 0xFF_FFFF, pic.pixels[13 + 6] & 0xFF_FFFF);
        assert_eq!(fb.get(37, 11) & 0xFF_FFFF, pic.pixels[11 * 13 + 6] & 0xFF_FFFF);
    }

    /// At whole sizes (2 and 3) Basic's and Vista Basic's frame drawn whole on the window's 1x plan
    /// (`sharp_frame`) is, pixel for pixel, each of its four parts' masters sampled on its own into its
    /// slices (`seven4::nine_slice_px`, as the parts were laid one by one): where no pixel straddles two
    /// parts the two ways agree; the client is left out.
    #[test]
    fn basic_frame_at_whole_sizes_is_each_part_s_master() {
        use crate::scale::Scale;
        for vista in [false, true] {
            for active in [true, false] {
                for q in [8, 12] {
                    let s = Scale::from_quarters(q);
                    let glass = Glass { glass: Framebuffer::new(1, 1, 0), at: (0, 0), screen: (1920, 1080), basic: true, active, vista };
                    let (w, h) = (413, 212);
                    let got: std::collections::HashMap<(i32, i32), (u32, u8)> =
                        sharp_frame(&glass, w, h, s, (0, 0), (s.len(w), s.len(h)), None).into_iter().map(|(x, y, c, a)| ((x, y), (c, a))).collect();
                    let top = glass.top();
                    let client = s.rect(glass.client(w, h));
                    let mut checked = 0;
                    for (row, r) in [
                        (BASIC_CAPTION, Rect::new(0, 0, w, top)),
                        (BASIC_LEFT, Rect::new(0, top, BORDER, h - top - BORDER)),
                        (BASIC_RIGHT, Rect::new(w - BORDER, top, BORDER, h - top - BORDER)),
                        (BASIC_BOTTOM, Rect::new(0, h - BORDER, w, BORDER)),
                    ] {
                        let hd = HD[usize::from(row.hd)];
                        let (ml, mr, mt, mb) = hd.margins;
                        let xs = crate::seven4::snapped_edges(s, r.x, r.w, ml, mr);
                        let ys = crate::seven4::snapped_edges(s, r.y, r.h, mt, mb);
                        let state = i32::from(!active);
                        let pm = crate::seven4::nine_slice_px(hd.pic.bytes(), hd.w, Rect::new(0, state * hd.h, hd.w, hd.h), (4 * ml, 4 * mr, 4 * mt, 4 * mb), xs, ys);
                        for y in ys[0]..ys[3] {
                            for x in xs[0]..xs[3] {
                                if client.contains(x, y) {
                                    continue;
                                }
                                let p = pm.get(x - xs[0], y - ys[0]);
                                let (c, a) = got[&(x, y)];
                                let off = [24, 16, 8, 0].iter().map(|sh| ((c >> sh) & 255).abs_diff(((0xFF00_0000 | p) >> sh) & 255)).max().unwrap();
                                assert!(off <= 1 && u32::from(a).abs_diff(p >> 24) <= 1, "vista {vista} active {active} q {q} {} ({x}, {y}): {c:08X} {a}, the master's {p:08X}", row.name);
                                checked += 1;
                            }
                        }
                    }
                    assert!(checked > 5000, "{checked}");
                }
            }
        }
    }

    /// With the original letters (`seven_letters = original`) the caption's title is the 1x letters'
    /// own levels laid over the frame drawn at the final size, each over the final pixels of its 1x
    /// pixel; with smooth letters nothing of it (they are drawn after, at the final size).
    #[test]
    fn the_original_letters_stay_on_the_frame_drawn_at_the_size() {
        use crate::scale::Scale;
        let s = Scale::from_quarters(6);
        for basic in [false, true] {
            let glass = Glass { glass: Framebuffer::new(300, 200, 0xFF6F_8DB4), at: (0, 0), screen: (1920, 1080), basic, active: true, vista: false };
            let at = if basic { (12, 11) } else { (8, 7) };
            let note = |letters: bool| FrameNote { client_top: TOP, title: "Run".into(), at, color: TEXT, aero: !basic, letters };
            let plain = sharp_frame(&glass, 300, 200, s, (0, 0), (s.len(300), s.len(200)), Some(&note(true)));
            let lettered = sharp_frame(&glass, 300, 200, s, (0, 0), (s.len(300), s.len(200)), Some(&note(false)));
            let changed: Vec<_> = plain.iter().zip(&lettered).filter(|(a, b)| a != b).map(|(a, b)| (a.0, a.1, a.2, b.2)).collect();
            assert!(changed.len() > 30, "basic {basic}: {} pixels", changed.len());
            // Darker (black letters), and only where the 1x title has ink.
            let ink = title_levels(&note(false));
            for (x, y, before, after) in changed {
                assert!(ink.contains_key(&(s.old(x), s.old(y))), "basic {basic} ({x}, {y})");
                assert!((after & 0xFF) <= (before & 0xFF), "basic {basic} ({x}, {y})");
            }
        }
    }

    /// Windows 7's Taskbar and Start Menu Properties, measured on the contributor's VM: a 414 x 461 window,
    /// its client from (8, 30) 398 x 423, its X over 359 to 408 and rows 0 to 20.
    #[test]
    fn the_frame_is_windows_7s_sheet() {
        assert_eq!(client(414, 461), Rect::new(8, 30, 398, 423));
        assert_eq!(close_button(414, false), Rect::new(359, 0, 49, 21));
        assert_eq!(close_button(414, true), Rect::new(373, 10, 31, 17));
    }
}
