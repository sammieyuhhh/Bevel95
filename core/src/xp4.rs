//! Windows XP above size 1, upscaled (brief 121; the owner, 2026-11-27: "we can take on a
//! 'perceptually scaled' philosophy where we scale what people remember"): the bar and the Start
//! menu drawn at the final size from 4x masters, BEVEL95'S OWN ENLARGEMENTS of XP's pictures (not
//! Microsoft's; `art` keys `xp4/...`, brought in by `tools/dev/xp-kit.ps1`). The other way, EXACT
//! (the 1x picture enlarged as before), stays; at size 1 nothing changes.
//!
//! How: the 1x painting runs as always and every part drawn from a picture that has a master is
//! recorded (`paint_part_as`, `record`). The final picture is those parts laid again at the size,
//! each from its master shrunk by area to the part's size times the size (enlarged smoothly above
//! 4), through XP's theme rule with the margins times the size, so edges and bevels scale with
//! everything else; then every 1x pixel the recorded parts do not explain (the letters, Bevel95's
//! own pictures, the parts with no master, the menu's shadow) comes from the EXACT way's picture
//! at that size. So the letters stay XP's unsmoothed Tahoma as the EXACT way enlarges it (an open
//! point: a smooth enlargement of fitted letters is a possible later step), and so do the parts
//! with no master: the grouped button's count, the scroll arrows, Quick Launch's "»" glyph, the
//! separators of the Start menu (capture cuts) and the user picture. (The hide-icons arrow and
//! Quick Launch's button have masters since 2026-12-08.) Shrunk masters are made once per size and
//! kept. The masters are laid over what is beneath their parts enlarged, never over the 1x parts
//! themselves enlarged (2026-12-08: a see-through corner shows what is behind it).
//!
//! Under the pointer (brief 123, the owner: "Can we fix under the pointer?"): the columns' flat
//! fill is laid in its 1x box times the size (`MenuFill`) and the right column's icon is the same
//! icon over it (the owner's captures: XP lays the icon's own alpha over 316AC5); Log Off and Turn
//! Off show the theme's hot picture, which XP has only at 24, made at the final size from the icon
//! (`MenuIconHot`, `hot_from`); All Programs changes only its arrow (its hot master).
//!
//! The Start menu's fixed pictures in their plain state (the right column's ten, Log Off and Turn
//! Off; brief 122, the owner: "They should theoretically downsample to exactly that part of the
//! 1x start menu") are XP's own icons, every native size from the owner's files (`MenuIcon`,
//! `menu_icon`): at the final size N (the 1x size times the size) the native N untouched, else the
//! next larger shrunk by area, above 48 the 48 enlarged smoothly; laid in the 1x box times the
//! size. XP's small drawings are retouched by hand, so a 48 shrunk to 24 is not the 1x picture;
//! at exactly 1x XP's own pixels stay.

use std::cell::RefCell;
use std::collections::HashMap;

use crate::art::{Look, Pic};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::scale::Scale;

pub(crate) mod label;

/// A part that has a master.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Master {
    Taskbar,
    /// The Start button's state (0 normal, 1 under the pointer, 2 pressed).
    StartButton,
    /// The flag and the word on the Start button (the 1x picture is one cut per state; at the size
    /// the flag, the word's shadow and the word are laid at their places).
    StartWord,
    /// A translated Start button keeps the flag separate from the slanted letters and their shadow.
    StartFlag,
    StartLabel { text: &'static str, shadow: bool },
    /// A task button (TaskBand's six states).
    TaskButton,
    TaskFlash,
    Tray,
    /// The notification area's round arrow (2026-12-08; the state as `xp::paint_tray` lays it: 0..2
    /// closed normal, under the pointer, pressed; 3..5 open the same).
    TrayChevron,
    /// Quick Launch's button under an icon or the "»" (2026-12-08; TaskBar::Toolbar.Button's state:
    /// 1 under the pointer, 2 pressed; the normal state is see-through and never laid).
    QuickButton,
    MenuBand,
    /// The band's middle column (laid under its see-through corners until brief 125 made them
    /// truly see-through; no longer laid, kept for the kit's masters' test).
    MenuBandMiddle,
    MenuFrame,
    MenuLeft,
    MenuRight,
    MenuMore,
    /// All Programs' arrow (state 0 normal, 1 under the pointer).
    MenuMoreArrow,
    MenuLogoff,
    /// The Start menu's drop shadow on the bar's top rows while it is open (laid whole at the size,
    /// enlarged smoothly from its 1x share of black: no master needed for a shadow).
    MenuShadow,
    /// A fixed picture of the Start menu, drawn from XP's own icon at the final size (`ICONS`' row;
    /// brief 122): the right column's ten (under the pointer too: the same icon over the fill), Log
    /// Off (10) and Turn Off (11) in their plain state.
    MenuIcon(u8),
    /// Log Off (10) or Turn Off (11) under the pointer: the theme's hot picture (a lighter drawing
    /// of the same icon, no larger version in XP), made at the final size from XP's own icon by
    /// `hot_from` (brief 123).
    MenuIconHot(u8),
    /// The Start menu's flat fill under the pointer (its colour the recorded 1x1 picture), laid in
    /// its 1x box times the size.
    MenuFill,
}

/// The native sizes of every row of `ICONS`.
const ICON_SIZES: [i32; 4] = [16, 24, 32, 48];

/// The icon of `ICONS` row `k` at `n` square by the kit's rule: a native size untouched when `n` is
/// one, else the next larger shrunk by area, above the largest the largest enlarged smoothly.
pub fn menu_icon(k: u8, n: i32) -> Icon {
    let row = &ICONS[usize::from(k).min(ICONS.len() - 1)];
    let natives: Vec<(i32, &[u8])> = ICON_SIZES.iter().zip(row).map(|(&s, p)| (s, &**p)).collect();
    from_natives(&natives, n)
}

/// Which of a picture's native sizes the kit's rule takes for the final size `n` (`sizes` smallest
/// first): the native `n` itself, else the next larger, above the largest the largest.
pub fn native_for(sizes: &[i32], n: i32) -> usize {
    sizes.iter().position(|&s| s >= n).unwrap_or(sizes.len().saturating_sub(1))
}

/// A picture XP has in several native sizes (`natives`: square straight RGBA bytes with their sizes,
/// smallest first) at `n` square by the kit's rule (`native_for`): a native size untouched, else the
/// next larger shrunk by area, above the largest the largest enlarged smoothly.
pub fn from_natives(natives: &[(i32, &[u8])], n: i32) -> Icon {
    let sizes: Vec<i32> = natives.iter().map(|&(s, _)| s).collect();
    let (s, bytes) = natives[native_for(&sizes, n)];
    resample(&rgba(bytes, s), n, n)
}

/// Log Off or Turn Off under the pointer (`ICONS` row `k`, 10 or 11) at `n` square: the native
/// size the rule picks, each pixel lightened as the theme's hot 1x picture `hot` lightens the
/// normal one (`hot_from`), then shrunk by area to `n` (enlarged smoothly above 48).
pub fn menu_icon_hot(k: u8, n: i32, hot: &Icon) -> Icon {
    let row = &ICONS[usize::from(k).min(ICONS.len() - 1)];
    let i = ICON_SIZES.iter().position(|&s| s >= n).unwrap_or(ICON_SIZES.len() - 1);
    let normal = rgba(&row[1], 24);
    resample(&hot_from(&rgba(&row[i], ICON_SIZES[i]), &normal, hot), n, n)
}

/// `native` (an icon at any size) changed as `hot` changes `normal` (both 24, the same outline):
/// each pixel gets the change of the four opaque normal pixels nearest to it in colour, weighted
/// by nearness (a pixel whose colour the normal has exactly gets that pixel's change); its alpha
/// stays. XP's hot pictures for Log Off and Turn Off are hand-drawn lighter versions with no
/// larger size; this is Bevel95's own stand-in for one (a master for the owner to make).
pub fn hot_from(native: &Icon, normal: &Icon, hot: &Icon) -> Icon {
    let ch = |p: u32| [((p >> 16) & 255) as i32, ((p >> 8) & 255) as i32, (p & 255) as i32];
    let pairs: Vec<([i32; 3], [i32; 3])> = normal
        .pixels
        .iter()
        .zip(&hot.pixels)
        .filter(|(a, b)| **a >> 24 == 255 && **b >> 24 == 255)
        .map(|(&a, &b)| {
            let (a, b) = (ch(a), ch(b));
            (a, [b[0] - a[0], b[1] - a[1], b[2] - a[2]])
        })
        .collect();
    let pixels = native
        .pixels
        .iter()
        .map(|&p| {
            if p >> 24 == 0 || pairs.is_empty() {
                return p;
            }
            let c = ch(p);
            let mut near: Vec<(i32, [i32; 3])> = pairs.iter().map(|(a, d)| ((0..3).map(|i| (a[i] - c[i]).pow(2)).sum(), *d)).collect();
            let k = 3.min(near.len() - 1);
            near.select_nth_unstable_by_key(k, |e| e.0);
            near.truncate(k + 1);
            let change = match near.iter().find(|e| e.0 == 0) {
                Some(&(_, d)) => d.map(f64::from),
                None => {
                    let (mut s, mut total) = ([0.0f64; 3], 0.0);
                    for (dist, d) in &near {
                        let w = 1.0 / f64::from(*dist).sqrt();
                        for i in 0..3 {
                            s[i] += w * f64::from(d[i]);
                        }
                        total += w;
                    }
                    s.map(|v| v / total)
                }
            };
            let v = |i: usize| (f64::from(c[i]) + change[i]).round().clamp(0.0, 255.0) as u32;
            (p & 0xFF00_0000) | (v(0) << 16) | (v(1) << 8) | v(2)
        })
        .collect();
    Icon { width: native.width, height: native.height, pixels }
}

/// One recorded part: what `xp::paint_part` was asked to lay.
#[derive(Clone, Debug)]
pub struct Op {
    pub master: Master,
    pub pic: Icon,
    pub states: i32,
    pub state: i32,
    pub margins: (i32, i32, i32, i32),
    pub rect: Rect,
    pub tile: bool,
}

thread_local! {
    static RECORD: RefCell<Option<Vec<Op>>> = const { RefCell::new(None) };
    static SHRUNK: RefCell<HashMap<(Master, i32, i32, i32), Icon>> = RefCell::new(HashMap::new());
}

/// Runs `f` (a 1x painting) and gives back the parts with masters it laid, in order.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Vec<Op>) {
    RECORD.with(|r| *r.borrow_mut() = Some(Vec::new()));
    let out = f();
    let ops = RECORD.with(|r| r.borrow_mut().take()).unwrap_or_default();
    (out, ops)
}

/// `xp::paint_part`, recorded as `master` while a recording runs.
#[allow(clippy::too_many_arguments)]
pub fn paint_part_as(master: Master, fb: &mut Framebuffer, pic: &Icon, states: i32, state: i32, margins: (i32, i32, i32, i32), r: Rect, tile: bool) {
    RECORD.with(|rec| {
        if let Some(ops) = rec.borrow_mut().as_mut() {
            ops.push(Op { master, pic: pic.clone(), states, state, margins, rect: r, tile });
        }
    });
    crate::xp::paint_part(fb, pic, states, state, margins, r, tile);
}

// The masters, looked up while the program is built (never while it runs).
const TASKBAR: Pic = crate::art::pic_exactly::<{ 200 * 112 * 4 }>("xp4/taskbar", Look::WinXp);
const START_NORMAL: Pic = crate::art::pic_exactly::<{ 396 * 132 * 4 }>("xp4/start-button-normal", Look::WinXp);
const START_HOT: Pic = crate::art::pic_exactly::<{ 396 * 132 * 4 }>("xp4/start-button-hot", Look::WinXp);
const START_PRESSED: Pic = crate::art::pic_exactly::<{ 396 * 132 * 4 }>("xp4/start-button-pressed", Look::WinXp);
const WORD: Pic = crate::art::pic_exactly::<{ 164 * 64 * 4 }>("xp4/start-word", Look::WinXp);
const WORD_SHADOW: Pic = crate::art::pic_exactly::<{ 164 * 64 * 4 }>("xp4/start-word-shadow", Look::WinXp);
const FLAG: Pic = crate::art::pic_exactly::<{ 100 * 80 * 4 }>("xp4/start-flag", Look::WinXp);
const TASK_NORMAL: Pic = crate::art::pic_exactly::<{ 104 * 112 * 4 }>("xp4/task-button-normal", Look::WinXp);
const TASK_HOT: Pic = crate::art::pic_exactly::<{ 104 * 112 * 4 }>("xp4/task-button-hot", Look::WinXp);
const TASK_FRONT: Pic = crate::art::pic_exactly::<{ 104 * 112 * 4 }>("xp4/task-button-in-front", Look::WinXp);
const TASK_FRONT_HOT: Pic = crate::art::pic_exactly::<{ 104 * 112 * 4 }>("xp4/task-button-in-front-hot", Look::WinXp);
const TASK_FLASH: Pic = crate::art::pic_exactly::<{ 104 * 112 * 4 }>("xp4/task-button-flashing", Look::WinXp);
const TRAY: Pic = crate::art::pic_exactly::<{ 440 * 112 * 4 }>("xp4/tray", Look::WinXp);
const QUICK: Pic = crate::art::pic_exactly::<{ 52 * 672 * 4 }>("xp4/quick-button", Look::WinXp);
/// The round arrow by `Master::TrayChevron`'s state.
const CHEVRON: [Pic; 6] = [
    crate::art::pic_exactly::<{ 76 * 80 * 4 }>("xp4/tray-chevron-closed-normal", Look::WinXp),
    crate::art::pic_exactly::<{ 76 * 80 * 4 }>("xp4/tray-chevron-closed-hot", Look::WinXp),
    crate::art::pic_exactly::<{ 76 * 80 * 4 }>("xp4/tray-chevron-closed-pressed", Look::WinXp),
    crate::art::pic_exactly::<{ 76 * 80 * 4 }>("xp4/tray-chevron-open-normal", Look::WinXp),
    crate::art::pic_exactly::<{ 76 * 80 * 4 }>("xp4/tray-chevron-open-hot", Look::WinXp),
    crate::art::pic_exactly::<{ 76 * 80 * 4 }>("xp4/tray-chevron-open-pressed", Look::WinXp),
];
const MENU_BAND: Pic = crate::art::pic_exactly::<{ 480 * 252 * 4 }>("xp4/menu-band", Look::WinXp);
const MENU_FRAME: Pic = crate::art::pic_exactly::<{ 220 * 220 * 4 }>("xp4/menu-user-frame", Look::WinXp);
const MENU_LEFT: Pic = crate::art::pic_exactly::<{ 624 * 16 * 4 }>("xp4/menu-left", Look::WinXp);
const MENU_RIGHT: Pic = crate::art::pic_exactly::<{ 720 * 24 * 4 }>("xp4/menu-right", Look::WinXp);
const MENU_MORE: Pic = crate::art::pic_exactly::<{ 16 * 8 * 4 }>("xp4/menu-more", Look::WinXp);
const MENU_ARROW: Pic = crate::art::pic_exactly::<{ 64 * 96 * 4 }>("xp4/menu-more-arrow-normal", Look::WinXp);
const MENU_ARROW_HOT: Pic = crate::art::pic_exactly::<{ 64 * 96 * 4 }>("xp4/menu-more-arrow-hot", Look::WinXp);
const SHADOW: Pic = crate::art::pic_exactly::<{ 391 * 5 * 4 }>("xp/start-menu-shadow", Look::WinXp);
const MENU_LOGOFF: Pic = crate::art::pic_exactly::<{ 388 * 156 * 4 }>("xp4/menu-logoff", Look::WinXp);

/// The Start menu's fixed pictures that have XP's own icon in every native size (brief 122), by
/// `Master::MenuIcon`'s number: the right column's ten in `xp_start::RIGHT`'s order, then Log Off and
/// Turn Off. Each row the sizes 16, 24, 32 and 48.
#[rustfmt::skip]
const ICONS: [[Pic; 4]; 12] = [
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-documents-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-documents-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-documents-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-documents-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-recent-documents-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-recent-documents-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-recent-documents-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-recent-documents-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-pictures-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-pictures-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-pictures-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-pictures-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-music-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-music-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-music-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-music-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/my-computer-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/my-computer-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/my-computer-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/my-computer-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/control-panel-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/control-panel-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/control-panel-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/control-panel-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/printers-and-faxes-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/printers-and-faxes-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/printers-and-faxes-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/printers-and-faxes-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/help-and-support-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/help-and-support-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/help-and-support-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/help-and-support-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/search-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/search-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/search-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/search-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/run-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/run-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/run-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/run-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/log-off-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/log-off-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/log-off-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/log-off-48", Look::WinXp),
    ],
    [
        crate::art::pic_exactly::<{ 16 * 16 * 4 }>("xp4/icon/turn-off-16", Look::WinXp),
        crate::art::pic_exactly::<{ 24 * 24 * 4 }>("xp4/icon/turn-off-24", Look::WinXp),
        crate::art::pic_exactly::<{ 32 * 32 * 4 }>("xp4/icon/turn-off-32", Look::WinXp),
        crate::art::pic_exactly::<{ 48 * 48 * 4 }>("xp4/icon/turn-off-48", Look::WinXp),
    ],
];

/// The master's picture for `master` in `state`, at 4x.
fn master_pic(master: Master, state: i32) -> Icon {
    let (bytes, w): (Pic, i32) = match (master, state) {
        (Master::Taskbar, _) => (TASKBAR, 200),
        (Master::StartButton, 1) => (START_HOT, 396),
        (Master::StartButton, 2) => (START_PRESSED, 396),
        (Master::StartButton, _) => (START_NORMAL, 396),
        (Master::TaskButton, 1) => (TASK_HOT, 104),
        (Master::TaskButton, 2 | 4) => (TASK_FRONT, 104),
        (Master::TaskButton, 3 | 5) => (TASK_FRONT_HOT, 104),
        (Master::TaskButton, _) => (TASK_NORMAL, 104),
        (Master::TaskFlash, _) => (TASK_FLASH, 104),
        (Master::Tray, _) => (TRAY, 440),
        (Master::TrayChevron, s) => (CHEVRON[s.clamp(0, 5) as usize], 76),
        (Master::QuickButton, s) => {
            // One 52x112 frame of the strip, chosen before it is shrunk.
            let strip = rgba(&QUICK, 52);
            let at = (s.clamp(0, 5) * 112 * 52) as usize;
            return Icon { width: 52, height: 112, pixels: strip.pixels[at..at + 112 * 52].to_vec() };
        }
        (Master::MenuBand | Master::MenuBandMiddle, _) => (MENU_BAND, 480),
        (Master::MenuFrame, _) => (MENU_FRAME, 220),
        (Master::MenuLeft, _) => (MENU_LEFT, 624),
        (Master::MenuRight, _) => (MENU_RIGHT, 720),
        (Master::MenuMore, _) => (MENU_MORE, 16),
        (Master::MenuMoreArrow, 1) => (MENU_ARROW_HOT, 64),
        (Master::MenuMoreArrow, _) => (MENU_ARROW, 64),
        (Master::MenuLogoff, _) => (MENU_LOGOFF, 388),
        (Master::StartWord, _) => (WORD, 164),
        (Master::StartFlag, _) => (FLAG, 100),
        (Master::StartLabel { text, shadow }, _) => return label::master(text, shadow),
        (Master::MenuShadow, _) => (SHADOW, 391),
        // (not a master: laid by `menu_icon`; its 4x size for completeness)
        (Master::MenuIcon(k) | Master::MenuIconHot(k), _) => return menu_icon(k, 4 * 24),
        (Master::MenuFill, _) => return Icon { width: 1, height: 1, pixels: vec![0] },
    };
    let pic = rgba(&bytes, w);
    if master == Master::MenuBandMiddle {
        // The band's middle column, 4 master columns for its 1x one (column 60).
        let pixels = (0..pic.height).flat_map(|y| (0..4).map(move |x| (x, y))).map(|(x, y)| pic.pixels[(y * pic.width + 240 + x) as usize]).collect();
        return Icon { width: 4, height: pic.height, pixels };
    }
    pic
}

fn word_parts() -> [(Icon, Rect); 3] {
    let flag = rgba(&FLAG, 100);
    let shadow = rgba(&WORD_SHADOW, 164);
    let word = rgba(&WORD, 164);
    // On the button, at 1x (the kit's manifest): the flag at (10, 5), the shadow and the word at (34, 8).
    [(flag, Rect::new(10, 5, 25, 20)), (shadow, Rect::new(34, 8, 41, 16)), (word, Rect::new(34, 8, 41, 16))]
}

/// Straight RGBA bytes as an `Icon`.
fn rgba(bytes: &[u8], w: i32) -> Icon {
    let pixels: Vec<u32> = bytes.chunks(4).map(|p| u32::from(p[3]) << 24 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
    Icon { width: w, height: pixels.len() as i32 / w, pixels }
}

/// `src` resampled to `w` x `h`: by area (each new pixel the mean of the old ones it covers,
/// weighted by their see-through share) when it shrinks, bilinear in premultiplied colour when it
/// grows (sizes above 4). Straight alpha in and out.
pub fn resample(src: &Icon, w: i32, h: i32) -> Icon {
    let (sw, sh) = (src.width, src.height);
    if w <= 0 || h <= 0 || sw <= 0 || sh <= 0 {
        return Icon { width: w.max(0), height: h.max(0), pixels: vec![0; (w.max(0) * h.max(0)) as usize] };
    }
    if (w, h) == (sw, sh) {
        return src.clone();
    }
    let premul = |p: u32| {
        let a = f64::from(p >> 24);
        [a, f64::from((p >> 16) & 255) * a, f64::from((p >> 8) & 255) * a, f64::from(p & 255) * a]
    };
    let unpremul = |s: [f64; 4]| {
        let a = s[0];
        if a <= 0.0 {
            return 0;
        }
        let c = |v: f64| ((v / a).round().clamp(0.0, 255.0)) as u32;
        ((a.round().clamp(0.0, 255.0) as u32) << 24) | (c(s[1]) << 16) | (c(s[2]) << 8) | c(s[3])
    };
    let mut pixels = Vec::with_capacity((w * h) as usize);
    if w > sw || h > sh {
        // Bilinear (centres aligned).
        for y in 0..h {
            let fy = ((f64::from(y) + 0.5) * f64::from(sh) / f64::from(h) - 0.5).clamp(0.0, f64::from(sh - 1));
            let (y0, ty) = (fy.floor() as i32, fy - fy.floor());
            let y1 = (y0 + 1).min(sh - 1);
            for x in 0..w {
                let fx = ((f64::from(x) + 0.5) * f64::from(sw) / f64::from(w) - 0.5).clamp(0.0, f64::from(sw - 1));
                let (x0, tx) = (fx.floor() as i32, fx - fx.floor());
                let x1 = (x0 + 1).min(sw - 1);
                let at = |xx: i32, yy: i32| premul(src.pixels[(yy * sw + xx) as usize]);
                let (a, b, c, d) = (at(x0, y0), at(x1, y0), at(x0, y1), at(x1, y1));
                let mut s = [0.0; 4];
                for k in 0..4 {
                    s[k] = (a[k] * (1.0 - tx) + b[k] * tx) * (1.0 - ty) + (c[k] * (1.0 - tx) + d[k] * tx) * ty;
                }
                s[0] = s[0].max(0.0);
                pixels.push(unpremul(s));
            }
        }
        return Icon { width: w, height: h, pixels };
    }
    // By area: old pixel i spans [i*w, (i+1)*w) in units where a new pixel spans [o*sw, (o+1)*sw).
    let overlap = |a0: i64, a1: i64, b0: i64, b1: i64| (a1.min(b1) - a0.max(b0)).max(0) as f64;
    for oy in 0..h {
        let (y0, y1) = (i64::from(oy) * i64::from(sh), i64::from(oy + 1) * i64::from(sh));
        let (iy0, iy1) = (y0 / i64::from(h), (y1 + i64::from(h) - 1) / i64::from(h));
        for ox in 0..w {
            let (x0, x1) = (i64::from(ox) * i64::from(sw), i64::from(ox + 1) * i64::from(sw));
            let (ix0, ix1) = (x0 / i64::from(w), (x1 + i64::from(w) - 1) / i64::from(w));
            let mut s = [0.0; 4];
            let mut total = 0.0;
            for iy in iy0..iy1.min(i64::from(sh)) {
                let wy = overlap(iy * i64::from(h), (iy + 1) * i64::from(h), y0, y1);
                for ix in ix0..ix1.min(i64::from(sw)) {
                    let wt = wy * overlap(ix * i64::from(w), (ix + 1) * i64::from(w), x0, x1);
                    let p = premul(src.pixels[(iy * i64::from(sw) + ix) as usize]);
                    for k in 0..4 {
                        s[k] += p[k] * wt;
                    }
                    total += wt;
                }
            }
            if total > 0.0 {
                for v in &mut s {
                    *v /= total;
                }
            }
            pixels.push(unpremul(s));
        }
    }
    Icon { width: w, height: h, pixels }
}

/// The master for `master`/`state` shrunk to `w` x `h`, made once and kept.
fn shrunk(master: Master, state: i32, w: i32, h: i32) -> Icon {
    shrunk_with(master, state, w, h, || resample(&master_pic(master, state), w, h))
}

/// The picture `make` gives for `master`/`state` at `w` x `h`, made once and kept.
fn shrunk_with(master: Master, state: i32, w: i32, h: i32, make: impl FnOnce() -> Icon) -> Icon {
    let key = (master, state, w, h);
    if let Some(p) = SHRUNK.with(|s| s.borrow().get(&key).cloned()) {
        return p;
    }
    let p = make();
    SHRUNK.with(|s| {
        let mut s = s.borrow_mut();
        if s.len() > 256 {
            s.clear();
        }
        s.insert(key, p.clone());
    });
    p
}

/// `shrunk` for a part laid with margins (`m`: left, right, top, bottom at 1x, of a part
/// `one_w` x `one_h` at 1x) at a size between whole numbers: each of the nine pieces of the master
/// (cut at the margins times its own factor) made on its own to its place in the `w` x `h` picture,
/// whose margins are `times(scale, m)`. Shrunk whole, the master's edge (the Start menu's frame
/// column, the orange line under its band) was blended into the picture's middle column and row,
/// which the laying then stretches across the part: a lilac stripe down the left column and a
/// second blue under the right column's middle at 1.25, an orange glow over both at 1.5 (2026-12-18,
/// a report about XP at 1.25). At a whole size the pieces fall on whole pixels and this is the same
/// as shrinking the whole, so it is used only between them.
fn sliced(master: Master, state: i32, (w, h): (i32, i32), (one_w, one_h): (i32, i32), m: (i32, i32, i32, i32), scale: Scale) -> Icon {
    shrunk_with(master, state | 0x100, w, h, || {
        let full = master_pic(master, state);
        let (fw, fh) = (full.width, full.height);
        // The master's own margins (it is a whole multiple of the 1x part: `masters_are_four_times`).
        let (kx, ky) = (fw / one_w.max(1), fh / one_h.max(1));
        let xs = [0, m.0 * kx, fw - m.1 * kx, fw];
        let ys = [0, m.2 * ky, fh - m.3 * ky, fh];
        let xd = [0, times(scale, m.0), w - times(scale, m.1), w];
        let yd = [0, times(scale, m.2), h - times(scale, m.3), h];
        let ordered = |a: &[i32; 4]| a.windows(2).all(|p| p[0] <= p[1]);
        if !(ordered(&xs) && ordered(&ys) && ordered(&xd) && ordered(&yd)) || kx < 1 || ky < 1 {
            return resample(&full, w, h);
        }
        let mut out = Icon { width: w, height: h, pixels: vec![0; (w * h) as usize] };
        for j in 0..3 {
            for i in 0..3 {
                let (sw, sh, dw, dh) = (xs[i + 1] - xs[i], ys[j + 1] - ys[j], xd[i + 1] - xd[i], yd[j + 1] - yd[j]);
                if dw <= 0 || dh <= 0 {
                    continue;
                }
                if sw <= 0 || sh <= 0 {
                    // (a piece the master lacks while the picture has room for it: as before)
                    return resample(&full, w, h);
                }
                let piece = Icon {
                    width: sw,
                    height: sh,
                    pixels: (0..sh).flat_map(|y| (0..sw).map(move |x| (x, y))).map(|(x, y)| full.pixels[((ys[j] + y) * fw + xs[i] + x) as usize]).collect(),
                };
                let made = resample(&piece, dw, dh);
                for y in 0..dh {
                    for x in 0..dw {
                        out.pixels[((yd[j] + y) * w + xd[i] + x) as usize] = made.pixels[(y * dw + x) as usize];
                    }
                }
            }
        }
        out
    })
}

/// A 1x length times the size, rounded (the screen pixels a 1x length takes from 0).
fn times(scale: Scale, v: i32) -> i32 {
    scale.at(v)
}

/// The final picture at `scale` of a 1x painting `full` whose parts with masters were `ops`.
pub fn upscale(full: &Framebuffer, ops: &[Op], scale: Scale) -> Framebuffer {
    upscale_on(full, &Framebuffer::new(full.width, full.height, 0), ops, scale)
}

/// `upscale` of a 1x painting `full` that was made over `under` (the 1x picture its see-through
/// parts lie on: the Start menu's rounded corners over what is behind the menu, brief 125), so
/// that where a part lets `under` through at 1x its master's soft edge lies over `under` enlarged.
pub fn upscale_on(full: &Framebuffer, under: &Framebuffer, ops: &[Op], scale: Scale) -> Framebuffer {
    let exact = scale.enlarge(full);
    // The parts laid again at 1x: what they explain of the 1x picture.
    let mut bg = if (under.width, under.height) == (full.width, full.height) { under.clone() } else { Framebuffer::new(full.width, full.height, 0) };
    // The masters are laid over what is truly beneath them at the size, `under` enlarged, never
    // over the 1x picture of the parts themselves enlarged (2026-12-08: where a master's corner is
    // partly see-through and the 1x part's pixel there was not, that gave a fringe of the 1x
    // corner, the Start menu's top band's). Every pixel the parts do not explain still comes from
    // the EXACT way's picture below.
    let mut big = scale.enlarge(&bg);
    for op in ops {
        crate::xp::paint_part(&mut bg, &op.pic, op.states, op.state, op.margins, op.rect, op.tile);
    }
    for op in ops {
        let r = scale.rect(op.rect);
        if op.master == Master::StartWord {
            // The flag, the word's shadow, the word, at their places on the button.
            for (pic, at) in word_parts() {
                let place = scale.rect(at);
                let p = resample(&pic, place.w, place.h);
                crate::xp::paint_part(&mut big, &p, 1, 0, (0, 0, 0, 0), place, false);
            }
            continue;
        }
        if op.master == Master::MenuShadow {
            // The whole shadow (over the masters' word too), its 1x share enlarged smoothly.
            let p = shrunk(Master::MenuShadow, 0, times(scale, 391), times(scale, 5));
            let margins = (times(scale, op.margins.0), times(scale, op.margins.1), 0, 0);
            crate::xp::paint_part(&mut big, &p, 1, 0, margins, r, false);
            continue;
        }
        if let Master::MenuIcon(k) = op.master {
            // XP's own icon at the final size (the 1x size times the size), in the 1x box times the
            // size: width, height, margins and spacing as the 1x menu's.
            let n = times(scale, op.pic.width);
            let p = shrunk_with(op.master, 0, n, n, || menu_icon(k, n));
            crate::xp::paint_part(&mut big, &p, 1, 0, (0, 0, 0, 0), Rect::new(r.x, r.y, n, n), false);
            continue;
        }
        if let Master::MenuIconHot(k) = op.master {
            let n = times(scale, op.pic.width);
            let p = shrunk_with(op.master, 0, n, n, || menu_icon_hot(k, n, &op.pic));
            crate::xp::paint_part(&mut big, &p, 1, 0, (0, 0, 0, 0), Rect::new(r.x, r.y, n, n), false);
            continue;
        }
        if op.master == Master::MenuFill {
            big.fill(r, op.pic.pixels.first().copied().unwrap_or(0));
            continue;
        }
        let sh = op.pic.height / op.states.max(1);
        // The round arrow (no margins, not tiled) is made once at the rectangle it is laid in: 19
        // times the size can be a column more or less than that rectangle at a size between whole
        // numbers, and the stretch then doubled or dropped a column (an outside artist's review,
        // 2026-12-15). Size the translated flag and word once at their final places too.
        let (w, h) = match op.master {
            Master::TrayChevron | Master::StartFlag | Master::StartLabel { .. } => (r.w, r.h),
            _ => (times(scale, op.pic.width), times(scale, sh)),
        };
        let m = op.margins;
        let p = if !scale.is_whole() && m != (0, 0, 0, 0) && (w, h) == (times(scale, op.pic.width), times(scale, sh)) {
            sliced(op.master, op.state, (w, h), (op.pic.width, sh), m, scale)
        } else {
            shrunk(op.master, op.state, w, h)
        };
        let margins = (times(scale, m.0), times(scale, m.1), times(scale, m.2), times(scale, m.3));
        crate::xp::paint_part(&mut big, &p, 1, 0, margins, r, op.tile);
    }
    // Every 1x pixel the parts do not explain: the EXACT way's picture there.
    for y in 0..full.height {
        for x in 0..full.width {
            if full.get(x, y) == bg.get(x, y) {
                continue;
            }
            let r = scale.rect(Rect::new(x, y, 1, 1));
            for yy in r.y..r.bottom() {
                for xx in r.x..r.right() {
                    big.set(xx, yy, exact.get(xx, yy));
                }
            }
        }
    }
    big
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every master is exactly 4 times its 1x part (the kit's promise), and shrunk to 1x by area
    /// it is near that part (the kit's quality, in a loose bound: stand-ins differ more).
    #[test]
    fn masters_are_four_times_their_parts() {
        let one = |m: Master, s: i32| master_pic(m, s);
        assert_eq!((one(Master::StartButton, 0).width, one(Master::StartButton, 0).height), (396, 132));
        assert_eq!((one(Master::Taskbar, 0).width, one(Master::Taskbar, 0).height), (200, 112));
        assert_eq!((one(Master::TaskButton, 5).width, one(Master::TaskButton, 5).height), (104, 112));
        assert_eq!((one(Master::MenuBandMiddle, 0).width, one(Master::MenuBandMiddle, 0).height), (4, 252));
        for s in 0..6 {
            assert_eq!((one(Master::QuickButton, s).width, one(Master::QuickButton, s).height), (52, 112), "Quick Launch frame {s}");
            assert_eq!((one(Master::TrayChevron, s).width, one(Master::TrayChevron, s).height), (76, 80), "arrow {s}");
        }
        let small = resample(&one(Master::Taskbar, 0), 50, 28);
        assert_eq!((small.width, small.height), (50, 28));
        assert!(small.pixels.iter().all(|p| p >> 24 == 255), "the bar's band opaque");
    }

    /// 2026-12-08: the masters of Quick Launch's button (each frame of the strip) and of the round
    /// arrow (each of its six pictures), shrunk to 1x by area, lie near XP's own 1x picture in the
    /// same state: RMS of R, G, B where XP's is not see-through at most 10 levels, alpha off by more
    /// than 8 in at most 30 pixels (measured: Quick Launch 2.9 to 4.3 and 12; the arrow 5.5 to 8.3
    /// and 24). Quick Launch's normal frame is see-through, as XP's.
    #[test]
    fn the_new_masters_shrink_near_their_1x_pictures() {
        const QL1: Pic = crate::art::pic_exactly::<{ 13 * 168 * 4 }>("xp/quick-button", Look::WinXp);
        const ARROW1: Pic = crate::art::pic_exactly::<{ 19 * 120 * 4 }>("xp/tray-chevron", Look::WinXp);
        let frame = |all: &Icon, h: i32, s: i32| Icon { width: all.width, height: h, pixels: all.pixels[(s * h * all.width) as usize..((s + 1) * h * all.width) as usize].to_vec() };
        let near = |master: Master, one: &Icon, s: i32| {
            let small = resample(&master_pic(master, s), one.width, one.height);
            let (mut sum, mut n, mut alpha_off) = (0.0f64, 0, 0);
            for (a, b) in small.pixels.iter().zip(&one.pixels) {
                if (a >> 24).abs_diff(b >> 24) > 8 {
                    alpha_off += 1;
                }
                if b >> 24 > 0 {
                    for sh in [0, 8, 16] {
                        let d = f64::from((a >> sh) & 255) - f64::from((b >> sh) & 255);
                        sum += d * d;
                        n += 1;
                    }
                }
            }
            let rms = if n > 0 { (sum / f64::from(n)).sqrt() } else { 0.0 };
            assert!(rms <= 10.0 && alpha_off <= 30, "{master:?} {s}: RMS {rms:.2}, alpha off in {alpha_off}");
        };
        let ql = rgba(&QL1, 13);
        assert!(master_pic(Master::QuickButton, 0).pixels.iter().all(|p| p >> 24 == 0), "the normal frame see-through");
        for s in 1..6 {
            near(Master::QuickButton, &frame(&ql, 28, s), s);
        }
        let arrow = rgba(&ARROW1, 19);
        for s in 0..6 {
            near(Master::TrayChevron, &frame(&arrow, 20, s), s);
        }
    }

    /// Brief 122, the kit's rule: a native size untouched (the 24 at 1x, the 48 at 2x), between two
    /// the next larger shrunk by area (36 at 1.5, 30 at 1.25: from the 48 and the 32), above 48 the
    /// 48 enlarged smoothly (72 at 3).
    #[test]
    fn menu_icons_follow_the_kits_rule() {
        for k in 0..12u8 {
            let native = |i: usize| rgba(&ICONS[usize::from(k)][i], ICON_SIZES[i]);
            assert_eq!(menu_icon(k, 24).pixels, native(1).pixels, "{k}: the native 24 at 1x");
            assert_eq!(menu_icon(k, 48).pixels, native(3).pixels, "{k}: the native 48 at 2x");
            assert_eq!(menu_icon(k, 36).pixels, resample(&native(3), 36, 36).pixels, "{k}");
            assert_eq!(menu_icon(k, 30).pixels, resample(&native(2), 30, 30).pixels, "{k}");
            assert_eq!(menu_icon(k, 72).pixels, resample(&native(3), 72, 72).pixels, "{k}");
            assert!(native(3).pixels.iter().any(|p| p >> 24 == 0) && native(3).pixels.iter().any(|p| p >> 24 == 255), "{k}: its own alpha");
        }
    }

    /// The choosing rule alone: the native size itself, else the next larger, above the largest the
    /// largest; and what `from_natives` makes of each (a flat colour per size tells which was taken).
    #[test]
    fn the_choosing_rule() {
        let sizes = [16, 24, 32, 48];
        for (n, want) in [(16, 0), (20, 1), (24, 1), (30, 2), (32, 2), (36, 3), (40, 3), (48, 3), (60, 3), (72, 3), (96, 3), (1, 0)] {
            assert_eq!(native_for(&sizes, n), want, "{n}");
        }
        assert_eq!(native_for(&[32, 48], 30), 0);
        assert_eq!(native_for(&[32, 48], 36), 1);
        assert_eq!(native_for(&[32, 48], 72), 1);
        let flat = |s: i32, c: [u8; 4]| (0..s * s).flat_map(|_| c).collect::<Vec<u8>>();
        let (a, b) = (flat(32, [200, 0, 0, 255]), flat(48, [0, 0, 200, 255]));
        let natives: [(i32, &[u8]); 2] = [(32, &a), (48, &b)];
        for (n, color) in [(30, 0xFFC8_0000u32), (32, 0xFFC8_0000), (36, 0xFF00_00C8), (48, 0xFF00_00C8), (72, 0xFF00_00C8)] {
            let p = from_natives(&natives, n);
            assert_eq!((p.width, p.height), (n, n));
            assert!(p.pixels.iter().all(|&q| q == color), "{n}");
        }
        // A native size is laid untouched: every pixel of the 48 as it is.
        let ramp: Vec<u8> = (0..48 * 48).flat_map(|i| [(i % 251) as u8, (i % 7) as u8, 9, (i % 256) as u8]).collect();
        let natives: [(i32, &[u8]); 2] = [(32, &a), (48, &ramp)];
        assert_eq!(from_natives(&natives, 48).pixels, rgba(&ramp, 48).pixels);
    }

    /// Brief 123: Log Off and Turn Off under the pointer. The theme's normal pictures are XP's icons
    /// at 24 pixel for pixel; the hot ones keep their outline (alpha) and lighten. Made from the
    /// native 24 the stand-in gives back nearly the theme's hot picture; from the 48 it keeps the
    /// 48's alpha and is lighter than the plain 48 wherever the icon is opaque and not white.
    #[test]
    fn hot_log_off_and_turn_off_are_made_from_the_icons() {
        const BUTTONS: Pic = crate::art::pic_exactly::<{ 72 * 48 * 4 }>("xp/menu-logoff-buttons", Look::WinXp);
        let all = rgba(&BUTTONS, 72);
        let cell = |state: i32, k: i32| Icon { width: 24, height: 24, pixels: (0..24 * 24).map(|i| all.pixels[((state * 24 + i / 24) * 72 + k * 24 + i % 24) as usize]).collect() };
        for (k, row) in [(1, 10u8), (2, 11)] {
            let (normal, hot) = (cell(0, k), cell(1, k));
            assert_eq!(normal.pixels, rgba(&ICONS[usize::from(row)][1], 24).pixels, "{row}: the theme's normal picture is the icon");
            let made = menu_icon_hot(row, 24, &hot);
            let close = made.pixels.iter().zip(&hot.pixels).filter(|(a, b)| **a >> 24 == **b >> 24 && (0..3).all(|s| ((*a >> (8 * s)) & 255).abs_diff((*b >> (8 * s)) & 255) <= 8)).count();
            assert!(close >= 560, "{row}: {close} of 576 within 8 of the theme's hot picture");
            let plain = menu_icon(row, 48);
            let big = menu_icon_hot(row, 48, &hot);
            assert!(big.pixels.iter().zip(&plain.pixels).all(|(a, b)| a >> 24 == b >> 24), "{row}: the 48's outline");
            let sum = |p: u32| (p & 255) + ((p >> 8) & 255) + ((p >> 16) & 255);
            let lighter = big.pixels.iter().zip(&plain.pixels).filter(|(a, b)| *b >> 24 == 255 && sum(**b) < 600 && sum(**a) > sum(**b)).count();
            let darker = big.pixels.iter().zip(&plain.pixels).filter(|(a, b)| *b >> 24 == 255 && sum(**a) < sum(**b)).count();
            assert!(lighter > 1000 && darker < 50, "{row}: {lighter} lighter, {darker} darker");
        }
    }

    /// 2026-12-08: the Start menu's top band (rounded corners, see-through at 1x by Luna's key
    /// colour, soft in the master) laid over a backdrop is, at every size, exactly its master laid
    /// over the backdrop enlarged: where the master's corner is partly see-through, what shows is the
    /// backdrop, never the 1x band's own enlarged corner pixel (a fringe the upscaled way had until
    /// then: it started from the 1x picture enlarged and laid the master over it).
    #[test]
    fn a_see_through_corner_lies_over_what_is_behind() {
        const BAND1: Pic = crate::art::pic_exactly::<{ 120 * 63 * 4 }>("xp/menu-band", Look::WinXp);
        let band = rgba(&BAND1, 120);
        let at = Rect::new(0, 0, 380, 64);
        let mut wrong = Vec::new();
        for back in [0xFF00_0000u32, 0xFFFF_FFFF, 0xFFF0_F0F0, 0xFF20_2020] {
            for quarters in [5, 6, 8, 12] {
                let under = Framebuffer::new(380, 64, back);
                let mut fb = under.clone();
                let ((), ops) = record(|| paint_part_as(Master::MenuBand, &mut fb, &band, 1, 0, (59, 60, 62, 0), at, false));
                let s = Scale::from_quarters(quarters);
                let big = upscale_on(&fb, &under, &ops, s);
                let mut want = s.enlarge(&under);
                // (between whole sizes the band is made piece by piece: `sliced`)
                let (w, h) = (times(s, 120), times(s, 63));
                let p = if s.is_whole() { shrunk(Master::MenuBand, 0, w, h) } else { sliced(Master::MenuBand, 0, (w, h), (120, 63), (59, 60, 62, 0), s) };
                crate::xp::paint_part(&mut want, &p, 1, 0, (times(s, 59), times(s, 60), times(s, 62), 0), s.rect(at), false);
                let differ = big.pixels.iter().zip(&want.pixels).filter(|(a, b)| a != b).count();
                if differ > 0 {
                    wrong.push(format!("{back:08X} at {quarters} quarters: {differ} pixels differ"));
                }
            }
        }
        assert!(wrong.is_empty(), "{wrong:?}");
    }

    /// 2026-12-18 (a report about XP at 1.25): between whole sizes the Start menu's columns keep their
    /// own middle. The left column's stretched middle column is the master's white, as at 2 (it was a
    /// lilac mix of the frame at 1.25); the right column's stretched middle rows are one colour per
    /// column, as at 2 (they were two blues at 1.25, and the orange line's glow at 1.5).
    #[test]
    fn the_start_menus_columns_keep_their_middle_between_whole_sizes() {
        let near = |a: u32, b: u32| (0..4).all(|k| ((a >> (8 * k)) & 255).abs_diff((b >> (8 * k)) & 255) <= 2);
        for quarters in [5, 6, 7, 9, 10] {
            let s = Scale::from_quarters(quarters);
            // The left column: 156 x 4 at 1x, margins 2, 153, 3, 0 (`xp_start`).
            let (w, h) = (times(s, 156), times(s, 4));
            let left = sliced(Master::MenuLeft, 0, (w, h), (156, 4), (2, 153, 3, 0), s);
            let two = shrunk(Master::MenuLeft, 0, 312, 8);
            let (x, y) = (times(s, 2), h - 1);
            assert!(near(left.pixels[(y * w + x) as usize], two.pixels[(7 * 312 + 4) as usize]), "{quarters} quarters: the left column's middle {:08X}", left.pixels[(y * w + x) as usize]);
            // The right column: 180 x 6, margins 172, 7, 3, 1: every middle row the same.
            let (w, h) = (times(s, 180), times(s, 6));
            let right = sliced(Master::MenuRight, 0, (w, h), (180, 6), (172, 7, 3, 1), s);
            let (top, bottom) = (times(s, 3), h - times(s, 1));
            for x in [10, w / 2, w - times(s, 7) - 1] {
                let first = right.pixels[(top * w + x) as usize];
                assert!((top..bottom).all(|y| near(right.pixels[(y * w + x) as usize], first)), "{quarters} quarters: the right column's middle rows differ at {x}");
            }
        }
    }

    /// An outside artist's review (2026-12-15): the round notification arrow (19 x 20 at 1x, no
    /// margins, not tiled) is resampled from its master straight to the rectangle it is laid in at the
    /// size, never first to 19 times the size and then stretched to that rectangle by a column more
    /// or less. Six states, sizes 1.25 to 4 in quarters, four successive 1x places (the phases of every
    /// place; 0 to 3 are those of 696 to 699: at 1.5 and x = 699 the rectangle is 29 wide where 19
    /// times the size is 28, at 3.25 61 where it is 62), over an opaque underlay: byte for byte the
    /// master resampled once to the final rectangle and laid over the underlay enlarged.
    #[test]
    fn the_round_arrow_is_sized_once_to_its_final_rectangle() {
        const ARROW1: Pic = crate::art::pic_exactly::<{ 19 * 120 * 4 }>("xp/tray-chevron", Look::WinXp);
        let arrow = rgba(&ARROW1, 19);
        let mut wrong = Vec::new();
        for state in 0..6 {
            for quarters in 5..=16 {
                for x in 0..4 {
                    let under = Framebuffer::new(30, 30, 0xFF00_40C0);
                    let at = Rect::new(x, 5, 19, 20);
                    let mut fb = under.clone();
                    let ((), ops) = record(|| paint_part_as(Master::TrayChevron, &mut fb, &arrow, 6, state, (0, 0, 0, 0), at, false));
                    let s = Scale::from_quarters(quarters);
                    let big = upscale_on(&fb, &under, &ops, s);
                    let mut want = s.enlarge(&under);
                    let place = s.rect(at);
                    let p = resample(&master_pic(Master::TrayChevron, state), place.w, place.h);
                    crate::xp::paint_part(&mut want, &p, 1, 0, (0, 0, 0, 0), place, false);
                    let differ = big.pixels.iter().zip(&want.pixels).filter(|(a, b)| a != b).count();
                    if differ > 0 || (big.width, big.height) != (want.width, want.height) {
                        wrong.push(format!("state {state}, {quarters} quarters, x {x} ({} wide): {differ} pixels differ", place.w));
                    }
                }
            }
        }
        assert!(wrong.is_empty(), "{} cases: {wrong:?}", wrong.len());
    }

    /// Area shrinking keeps a flat colour flat and its see-through share; enlarging too.
    #[test]
    fn resampling_keeps_flat_colours() {
        let flat = Icon { width: 8, height: 8, pixels: vec![0x80C0_4020; 64] };
        for (w, h) in [(4, 4), (3, 5), (12, 12), (8, 8)] {
            let r = resample(&flat, w, h);
            assert!(r.pixels.iter().all(|&p| p == 0x80C0_4020), "{w}x{h}");
        }
    }
}
