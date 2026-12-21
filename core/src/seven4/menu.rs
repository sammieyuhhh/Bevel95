//! Windows 7's Start menu above size 1, drawn sharp from the masters (stage 3, 2026-12-15).
//!
//! As the bar (stage 2): the 1x painting runs as always (`seven::menu::paint`), what it was given
//! is recorded (`record`, `note`), and the menu is drawn anew at the size from that record
//! (`upscale`), its 100% layout times the size; nothing of it is the 1x picture enlarged:
//! - the body from its masters (the hand-off's pieces and slice margins, `body`): Aero's 811, 806,
//!   813, 808 and 804 (searching: 812, 814 and the band's right return); Basic's own (searching:
//!   782, its 29-row continuation, 784 and its return); every slice edge put on the screen's pixels
//!   first (`nine_slice_px`);
//! - Aero's body laid on its glass with the masks' fractional coverage (`compose`): RGB = F + G (M -
//!   A), alpha M, F and A the material premultiplied and its alpha, M the coverage (the masks of
//!   811, 808 and 812; elsewhere wherever the material is), G the glass (the 1x glass enlarged
//!   smoothly, DWM's window reflection laid at the screen's own pixels); Basic's body as it is, its
//!   curved top corners keeping their fractional alpha;
//! - over it every part the 1x painting lays, each from its master at the final size: the line and
//!   the separators, the user tile (the frame's 256-pixel master over the account's picture
//!   resampled), the parts under the pointer (795, 756, the right column's glass highlight), the
//!   arrows, the search box (864 laid twice: the bands' masters have no inset of their own), the
//!   magnifier or the clear button, Shut down and its arrow with the glyph, All Programs opened in
//!   place with its scroll bar, the search's results;
//! - the letters by `seven_letters` at the final size (the right column's and Shut down's on glass
//!   as Windows 7 draws letters there), the program pictures at their final size.
//!
//! Size 1 and `seven_drawn = exact` never come here, nor Vista (its own painting).

use std::cell::RefCell;
use std::rc::Rc;

use super::bar::{Letters, bilinear_taps, draw_letters_as, lerp};
use super::{Margins, Pm, Store, nine_slice_px, snapped_edges};
use crate::art::{Look, Pic};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::scale::Scale;
use crate::seven::menu::{self as sm, Hot, Line, MenuLayout, RightEntry, SevenMenu};
use crate::seven::search as ss;
use crate::text::Font;

/// What the 1x painting of the 7 Start menu was given.
#[derive(Clone, Debug)]
pub struct Recorded {
    pub menu: SevenMenu,
    pub layout: MenuLayout,
}

thread_local! {
    static RECORD: RefCell<Option<Option<Recorded>>> = const { RefCell::new(None) };
    static STORE: RefCell<Store<Key>> = RefCell::new(Store::new(STORE_BYTES));
    static BASE: RefCell<Option<(BaseKey, Rc<Framebuffer>)>> = const { RefCell::new(None) };
}

/// The pictures made from the masters are kept up to this many bytes (then made again).
const STORE_BYTES: usize = 48 << 20;

/// Runs `f` (a 1x painting) and gives back what the last 7 Start menu painted in it was given.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Option<Recorded>) {
    RECORD.with(|r| *r.borrow_mut() = Some(None));
    let out = f();
    let rec = RECORD.with(|r| r.borrow_mut().take()).flatten();
    (out, rec)
}

/// Called by `seven::menu::paint`: the menu and its layout kept while a recording runs (nothing
/// else).
pub(crate) fn note(menu: &SevenMenu, l: &MenuLayout) {
    RECORD.with(|r| {
        if let Some(slot) = r.borrow_mut().as_mut() {
            *slot = Some(Recorded { menu: menu.clone(), layout: l.clone() });
        }
    });
}

/// A master: its key, its bytes (premultiplied RGBA8), its width and one frame's height (frames
/// stacked down).
#[derive(Clone, Copy)]
pub(crate) struct Master {
    pub(crate) key: &'static str,
    pub(crate) pic: Pic,
    pub(crate) w: i32,
    pub(crate) h: i32,
}

/// A master of the 7 style (`seven4/...`), or of another look's (`vista4/...`: `master!(Vista, ...)`).
macro_rules! master {
    ($key:literal, $w:literal, $h:literal, $frames:literal) => {
        Master { key: $key, pic: crate::art::pic_exactly::<{ $w * $h * $frames * 4 }>($key, Look::Win7), w: $w, h: $h }
    };
    ($look:ident, $key:literal, $w:literal, $h:literal, $frames:literal) => {
        crate::seven4::menu::Master { key: $key, pic: crate::art::pic_exactly::<{ $w * $h * $frames * 4 }>($key, crate::art::Look::$look), w: $w, h: $h }
    };
}
pub(crate) use master;

// Aero's body (the hand-off's `menu`), its masks, and the search view's.
const LEFT: Master = master!("seven4/menu-left-811", 80, 1368, 1);
const LEFT_MASK: Master = master!("seven4/menu-left-811-mask", 80, 1368, 1);
const RIGHT: Master = master!("seven4/menu-right-808", 36, 1492, 1);
const RIGHT_MASK: Master = master!("seven4/menu-right-808-mask", 36, 1492, 1);
const ALL: Master = master!("seven4/menu-all-programs-806", 48, 124, 1);
const BAND: Master = master!("seven4/menu-band-813", 176, 216, 1);
const BAND_RIGHT: Master = master!("seven4/menu-band-right-804", 12, 216, 1);
const S_PANE: Master = master!("seven4/menu-search-pane-812", 108, 1368, 1);
const S_PANE_MASK: Master = master!("seven4/menu-search-pane-812-mask", 108, 1368, 1);
const S_BAND: Master = master!("seven4/menu-search-band-814", 184, 216, 1);
const S_BAND_RIGHT: Master = master!("seven4/menu-search-band-right", 84, 216, 1);
// Basic's (its own delivery).
const B_LEFT: Master = master!("seven4/basic/menu-left", 80, 1368, 1);
const B_RIGHT: Master = master!("seven4/basic/menu-right", 36, 1492, 1);
const B_ALL: Master = master!("seven4/basic/menu-all-programs-771", 48, 124, 1);
const B_BAND: Master = master!("seven4/basic/menu-band-783", 176, 216, 1);
const B_BAND_RIGHT: Master = master!("seven4/basic/menu-band-right-769", 12, 216, 1);
const B_S_PANE: Master = master!("seven4/basic/menu-search-pane-782", 108, 1368, 1);
const B_S_CONT: Master = master!("seven4/basic/menu-search-continuation", 108, 124, 1);
const B_S_BAND: Master = master!("seven4/basic/menu-search-band-784", 184, 216, 1);
const B_S_BAND_RIGHT: Master = master!("seven4/basic/menu-search-band-right-basic", 84, 216, 1);
// The line and the separators (Basic's 766 and 762 are these, byte for byte).
const LINE: Master = master!("seven4/menu-line-816", 928, 4, 1);
const SEPARATOR: Master = master!("seven4/menu-separator-810", 532, 8, 1);
// The controls (`menu-controls`).
const ROW_HOT: Master = master!("seven4/menu-row-hot-795", 28, 296, 4);
const ALL_HOT: Master = master!("seven4/menu-all-programs-hot-756", 20, 92, 5);
const RIGHT_HOT: Master = master!("seven4/menu-right-hot", 292, 120, 1);
const SHUT: Master = master!("seven4/menu-shutdown-787", 96, 96, 3);
const SHUT_ARROW: Master = master!("seven4/menu-shutdown-arrow-767", 92, 96, 3);
const LIST_HOT: Master = master!("seven4/menu-list-hot-603", 28, 296, 1);
const SELECTED: Master = master!("seven4/menu-search-selected-601", 28, 296, 1);
pub(crate) const SEARCH_BOX: Master = master!("seven4/menu-search-box-864", 36, 92, 4);
const MORE: Master = master!("seven4/menu-search-more", 64, 72, 1);
// The glyphs (`menu-glyphs`).
pub(crate) const ALL_ARROW: Master = master!("seven4/menu-all-programs-arrow-96", 72, 72, 1);
pub(crate) const BACK_ARROW: Master = master!("seven4/menu-back-arrow-96", 72, 72, 1);
const SUBMENU: Master = master!("seven4/menu-submenu-arrow-96", 16, 28, 1);
const SHUT_GLYPH: Master = master!("seven4/menu-shutdown-glyph-96", 24, 36, 3);
const GLASS: Master = master!("seven4/menu-search-glass-4", 60, 60, 1);
const CLEAR: Master = master!("seven4/menu-search-clear-4", 60, 60, 1);
/// Shut down's arrow glyph over the light search band (the Basic delivery's `search`; one frame): the
/// theme's 792 (part 24), which Basic and Aero share.
const DARK_GLYPH: Master = master!("seven4/basic/menu-search-shutdown-glyph", 24, 36, 1);
// The user tile's frame.
const TILE: Master = master!("seven4/menu-tile-64", 256, 256, 1);
// All Programs' scroll bar (`scroll`).
const SCROLL_BUTTON: Master = master!("seven4/scroll-button-717", 68, 68, 20);
const SCROLL_GLYPH: Master = master!("seven4/scroll-glyph-13", 52, 52, 20);
const GRIPPER: Master = master!("seven4/scroll-gripper-96", 36, 40, 5);
const THUMB: Master = master!("seven4/scroll-thumb-733", 68, 88, 5);
const TRACK: Master = master!("seven4/scroll-track-728", 56, 4, 5);
/// The stock user picture at its largest (Windows 7's 96 pixels; straight and opaque).
const USER_PICTURE: Pic = crate::art::pic_exactly::<{ 96 * 96 * 4 }>("seven/menu-user-picture-96", Look::Win7);

/// A kept picture: its master, frame, and its slices' widths across and down.
type Key = (&'static str, i32, [i32; 3], [i32; 3]);

fn widths(e: [i32; 4]) -> [i32; 3] {
    [e[1] - e[0], e[2] - e[1], e[3] - e[2]]
}

/// Frame `frame` of `m` laid into the 1x rectangle `r` (its slice margins `m1` in 1x pixels; the
/// master's are four times them) at `scale`: where it goes on the screen, and the picture, made
/// once and kept.
pub(crate) fn framed(m: Master, frame: i32, m1: Margins, r: Rect, scale: Scale) -> (i32, i32, Rc<Pm>) {
    let xs = snapped_edges(scale, r.x, r.w, m1.0, m1.1);
    let ys = snapped_edges(scale, r.y, r.h, m1.2, m1.3);
    let pic = STORE.with(|s| {
        s.borrow_mut().get((m.key, frame, widths(xs), widths(ys)), || {
            nine_slice_px(m.pic.bytes(), m.w, Rect::new(0, frame * m.h, m.w, m.h), (4 * m1.0, 4 * m1.1, 4 * m1.2, 4 * m1.3), xs, ys)
        })
    });
    (xs[0], ys[0], pic)
}

/// A premultiplied pixel over another (its alpha too), each channel `s + d (255 - a) / 255`.
#[inline]
pub(crate) fn over_pm(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    if a == 255 || dst == 0 {
        return src;
    }
    if a == 0 {
        return dst;
    }
    let k = 255 - a;
    [24, 16, 8, 0].iter().fold(0, |acc, &s| acc | ((((src >> s) & 255) + (((dst >> s) & 255) * k + 127) / 255).min(255)) << s)
}

/// `pic` laid at (x, y) over the canvas (premultiplied, its alpha kept), within `clip`.
pub(crate) fn lay(fb: &mut Framebuffer, pic: &Pm, x: i32, y: i32, clip: Rect) {
    let (x0, y0) = (x.max(clip.x).max(0), y.max(clip.y).max(0));
    let (x1, y1) = ((x + pic.w).min(clip.right()).min(fb.width), (y + pic.h).min(clip.bottom()).min(fb.height));
    for yy in y0..y1 {
        let row = &pic.px[((yy - y) * pic.w) as usize..((yy - y + 1) * pic.w) as usize];
        let out = &mut fb.pixels[(yy * fb.width) as usize..((yy + 1) * fb.width) as usize];
        for xx in x0..x1 {
            let c = row[(xx - x) as usize];
            if c != 0 {
                out[xx as usize] = over_pm(out[xx as usize], c);
            }
        }
    }
}

/// Frame `frame` of `m` into the 1x rectangle `r` (margins `m1`), laid over the canvas within `clip`.
#[allow(clippy::too_many_arguments)]
pub(crate) fn put(fb: &mut Framebuffer, m: Master, frame: i32, m1: Margins, r: Rect, scale: Scale, clip: Rect) {
    if r.w <= 0 || r.h <= 0 {
        return;
    }
    let (x, y, pic) = framed(m, frame, m1, r, scale);
    lay(fb, &pic, x, y, clip);
}

/// The edges of a span of a window's picture (`snapped_edges`'s) that ends at the window's own 1x
/// edge (`end1 == whole1`) moved to end on the canvas's last pixel (`canvas`: the window as large as
/// `Scale::len` makes it): `Scale::at` of the 1x width can be a pixel short of it between whole
/// numbers (137 at 1.25: 171 against 172), and that last column or row was left as the canvas began
/// (black, white or see-through: an outside review of 2026-12-16). The last slice keeps its width,
/// the middle takes the pixel.
pub(crate) fn reach(mut e: [i32; 4], end1: i32, whole1: i32, canvas: i32) -> [i32; 4] {
    let d = canvas - e[3];
    if end1 == whole1 && d > 0 {
        e[2] += d;
        e[3] += d;
    }
    e
}

/// `put` for a part of a window's picture whose window is `whole1` (1x width and height) and as
/// large as the canvas: a part reaching the window's right or bottom edge reaches the canvas's
/// (`reach`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn put_to(fb: &mut Framebuffer, m: Master, frame: i32, m1: Margins, r: Rect, scale: Scale, clip: Rect, whole1: (i32, i32)) {
    if r.w <= 0 || r.h <= 0 {
        return;
    }
    let (x, y, pic) = framed_to(m, frame, m1, r, scale, whole1, (fb.width, fb.height));
    lay(fb, &pic, x, y, clip);
}

/// `framed` with its right and bottom edges `reach`ing a canvas `canvas` for a window `whole1`.
pub(crate) fn framed_to(m: Master, frame: i32, m1: Margins, r: Rect, scale: Scale, whole1: (i32, i32), canvas: (i32, i32)) -> (i32, i32, Rc<Pm>) {
    let xs = reach(snapped_edges(scale, r.x, r.w, m1.0, m1.1), r.right(), whole1.0, canvas.0);
    let ys = reach(snapped_edges(scale, r.y, r.h, m1.2, m1.3), r.bottom(), whole1.1, canvas.1);
    let pic = STORE.with(|s| {
        s.borrow_mut().get((m.key, frame, widths(xs), widths(ys)), || {
            nine_slice_px(m.pic.bytes(), m.w, Rect::new(0, frame * m.h, m.w, m.h), (4 * m1.0, 4 * m1.1, 4 * m1.2, 4 * m1.3), xs, ys)
        })
    });
    (xs[0], ys[0], pic)
}

/// `fill` for a part of a window's picture (`put_to`'s rule: reaching the window's right or bottom
/// edge, it reaches the canvas's).
pub(crate) fn fill_to(fb: &mut Framebuffer, r: Rect, scale: Scale, color: u32, clip: Rect, whole1: (i32, i32)) {
    if r.w <= 0 || r.h <= 0 {
        return;
    }
    let xs = reach(snapped_edges(scale, r.x, r.w, 0, 0), r.right(), whole1.0, fb.width);
    let ys = reach(snapped_edges(scale, r.y, r.h, 0, 0), r.bottom(), whole1.1, fb.height);
    for y in ys[0].max(clip.y).max(0)..ys[3].min(clip.bottom()).min(fb.height) {
        for x in xs[0].max(clip.x).max(0)..xs[3].min(clip.right()).min(fb.width) {
            fb.pixels[(y * fb.width + x) as usize] = color;
        }
    }
}

/// A one-coloured 1x rectangle `r` (a line of the search's headers, the caret) at the size.
pub(crate) fn fill(fb: &mut Framebuffer, r: Rect, scale: Scale, color: u32, clip: Rect) {
    if r.w <= 0 || r.h <= 0 {
        return;
    }
    let (xs, ys) = (snapped_edges(scale, r.x, r.w, 0, 0), snapped_edges(scale, r.y, r.h, 0, 0));
    for y in ys[0].max(clip.y).max(0)..ys[3].min(clip.bottom()).min(fb.height) {
        for x in xs[0].max(clip.x).max(0)..xs[3].min(clip.right()).min(fb.width) {
            fb.pixels[(y * fb.width + x) as usize] = color;
        }
    }
}

/// A straight-alpha picture resampled into the screen rectangle `r` (premultiplied first: no dark
/// fringe), laid over the canvas within `clip`.
pub(crate) fn picture(fb: &mut Framebuffer, icon: &Icon, r: Rect, clip: Rect) {
    if icon.width <= 0 || icon.height <= 0 || r.w <= 0 || r.h <= 0 {
        return;
    }
    let bytes: Vec<u8> = icon
        .pixels
        .iter()
        .flat_map(|&p| {
            let a = p >> 24;
            let c = |s: u32| (((p >> s) & 255) * a + 127) / 255;
            [c(16) as u8, c(8) as u8, c(0) as u8, a as u8]
        })
        .collect();
    let pic = super::sample(&bytes, icon.width, Rect::new(0, 0, icon.width, icon.height), r.w, r.h);
    lay(fb, &pic, r.x, r.y, clip);
}

/// The menu's body: each piece's material, its coverage mask (None: the material's own extent), its
/// slice margins (1x) and its 1x rectangle; the hand-off's table (`menu/README.md` of both
/// deliveries).
fn body(menu: &SevenMenu, l: &MenuLayout) -> Vec<(Master, Option<Master>, Margins, Rect)> {
    let g = &l.geo;
    let h = menu.height + g.top;
    let band_top = h - g.band_h;
    let all_top = band_top - g.all_h;
    let (lw, rw, w) = (g.left_w, g.right_w, g.width);
    let below = |b: Master, br: Master, m: Margins, mr: Margins| [(b, None, m, Rect::new(0, band_top, lw, g.band_h)), (br, None, mr, Rect::new(lw, band_top, rw, g.band_h))];
    match (menu.search.is_some(), g.aero) {
        (true, true) => {
            let mut v = vec![(S_PANE, Some(S_PANE_MASK), (13, 13, 14, 0), Rect::new(0, g.top, w, band_top - g.top))];
            v.extend(below(S_BAND, S_BAND_RIGHT, (24, 21, 23, 29), (0, 14, 23, 29)));
            v
        }
        (true, false) => {
            // Basic: the pane down to 29 rows above the band, then the continuation (the VM).
            let cont = 29.min(band_top - g.top).max(0);
            let mut v = vec![
                (B_S_PANE, None, (13, 13, 14, 0), Rect::new(0, g.top, w, band_top - cont - g.top)),
                (B_S_CONT, None, (13, 13, 0, 0), Rect::new(0, band_top - cont, w, cont)),
            ];
            v.extend(below(B_S_BAND, B_S_BAND_RIGHT, (24, 21, 23, 29), (0, 14, 23, 29)));
            v
        }
        (false, aero) => {
            let (left, right, all, band, band_right, mask_l, mask_r, mr) = if aero {
                (LEFT, RIGHT, ALL, BAND, BAND_RIGHT, Some(LEFT_MASK), Some(RIGHT_MASK), (0, 2, 10, 43))
            } else {
                (B_LEFT, B_RIGHT, B_ALL, B_BAND, B_BAND_RIGHT, None, None, (0, 2, 0, 2))
            };
            let mut v = vec![
                (left, mask_l, (13, 6, 14, 0), Rect::new(0, g.top, lw, all_top - g.top)),
                (all, None, (9, 2, 30, 0), Rect::new(0, all_top, lw, g.all_h)),
                (right, mask_r, (0, 8, 8, 0), Rect::new(lw, g.top, rw, band_top - g.top)),
            ];
            v.extend(below(band, band_right, (24, 19, 23, 29), mr));
            v
        }
    }
}

/// The glass behind the menu, as the platform read it for the 1x picture (`seven_start::on_glass`):
/// the bare glass behind the menu's rows from `geo.top` down at the 1x pixels, and where the
/// window stands on its screen (its top-left and the screen's size, the screen's own pixels).
#[derive(Clone, Copy)]
pub struct OnGlass<'a> {
    pub glass: &'a Framebuffer,
    pub at: (i32, i32),
    pub screen: (i32, i32),
}

/// What the body depends on.
type BaseKey = (i32, i32, i32, bool, bool, i32, i32, (i32, i32), (i32, i32), Framebuffer);

/// The body at the size: the pieces laid, and under Aero laid on the glass (`compose`). Kept while
/// nothing it depends on changes (a part lit under the pointer changes only what lies over it).
fn base(menu: &SevenMenu, l: &MenuLayout, scale: Scale, (w, h): (i32, i32), glass: Option<OnGlass<'_>>) -> Rc<Framebuffer> {
    let g = &l.geo;
    let key: BaseKey = (
        w,
        h,
        scale.quarters(),
        menu.search.is_some(),
        g.aero,
        g.top,
        menu.height,
        glass.map_or((0, 0), |o| o.at),
        glass.map_or((0, 0), |o| o.screen),
        glass.map_or_else(Framebuffer::default, |o| o.glass.clone()),
    );
    if let Some(b) = BASE.with(|b| b.borrow().as_ref().filter(|(k, _)| *k == key).map(|(_, p)| p.clone())) {
        return b;
    }
    let mut fb = Framebuffer::new(w, h, 0);
    let mut cover = vec![0u8; (w * h).max(0) as usize];
    let full = Rect::new(0, 0, w, h);
    // (the window's 1x size: the body's pieces at its right and bottom edges reach the canvas's)
    let whole1 = (scale.old_fit(w), scale.old_fit(h));
    for (mat, mask, m1, r) in body(menu, l) {
        if r.w <= 0 || r.h <= 0 {
            continue;
        }
        let (x, y, pic) = framed_to(mat, 0, m1, r, scale, whole1, (w, h));
        lay(&mut fb, &pic, x, y, full);
        // The coverage: the mask's alpha, else wherever the material is.
        let (mx, my, m) = match mask {
            Some(mm) => framed_to(mm, 0, m1, r, scale, whole1, (w, h)),
            None => (x, y, pic),
        };
        for yy in my.max(0)..(my + m.h).min(h) {
            for xx in mx.max(0)..(mx + m.w).min(w) {
                let a = m.px[((yy - my) * m.w + (xx - mx)) as usize] >> 24;
                let c = if mask.is_some() { a } else if a > 0 { 255 } else { 0 };
                let i = (yy * w + xx) as usize;
                cover[i] = cover[i].max(c as u8);
            }
        }
    }
    if let Some(o) = glass.filter(|_| g.aero) {
        compose(&mut fb, &cover, l, scale, o);
    }
    let b = Rc::new(fb);
    BASE.with(|s| *s.borrow_mut() = Some((key, b.clone())));
    b
}

/// The body laid on Aero's glass with fractional coverage (the hand-off's `Interpolation.md`, "Start
/// and thumbnail glass"): each pixel RGB = F + G (M - A), alpha M, where F and A are the body's
/// premultiplied colour and alpha, M its coverage (`cover`), G the glass: the 1x glass enlarged
/// smoothly with DWM's window reflection over it at the screen's own pixels (at 0.75, centred on
/// DWM's window, 20 columns a quarter wider than the picture: `sm::on_glass`'s rule at the size).
fn compose(fb: &mut Framebuffer, cover: &[u8], l: &MenuLayout, scale: Scale, o: OnGlass<'_>) {
    let g = &l.geo;
    let (w, h) = (fb.width, fb.height);
    let (gw, gh) = (o.glass.width, o.glass.height);
    if gw <= 0 || gh <= 0 {
        return;
    }
    let s = f64::from(scale.quarters()) / 4.0;
    let centre = o.at.0 as f32 + (w as f32 + (scale.len(sm::DWM_WIDER)) as f32) / 2.0;
    let reflection = crate::seven::glass::window_reflection(centre, 0.75, o.screen.0, o.screen.1);
    let xt = bilinear_taps(w, gw, scale);
    // (rows from the menu's top: the glass's row 0 is the 1x row `geo.top`)
    let top = scale.at(g.top);
    let yt: Vec<(usize, usize, u32)> = (0..h)
        .map(|y| {
            let f = ((f64::from(y - top) + 0.5) / s - 0.5).clamp(0.0, f64::from(gh - 1));
            let j = f.floor() as i32;
            let t = ((f - f64::from(j)) * 256.0).round() as u32;
            (j as usize, (j + 1).min(gh - 1) as usize, t.min(256))
        })
        .collect();
    let gwu = gw as usize;
    let row_of = |j: usize| &o.glass.pixels[j * gwu..(j + 1) * gwu];
    for y in 0..h {
        let (j0, j1, ty) = yt[y as usize];
        let (r0, r1) = (row_of(j0), row_of(j1));
        for x in 0..w {
            let i = (y * w + x) as usize;
            let p = fb.pixels[i];
            let (a, m) = (p >> 24, u32::from(cover[i]));
            let m = m.max(a);
            if m == a {
                continue;
            }
            let (x0, x1, tx) = xt[x as usize];
            let gl = lerp(lerp(r0[x0], r0[x1], tx), lerp(r1[x0], r1[x1], tx), ty);
            let (grey, alpha) = reflection(o.at.0 + x, o.at.1 + y);
            let share = (m - a) as f32 / 255.0;
            let ch = |sh: u32| {
                let lit = ((gl >> sh) & 255) as f32 * (1.0 - alpha) + grey;
                ((((p >> sh) & 255) as f32 + lit * share + 0.5) as u32).min(m)
            };
            fb.pixels[i] = m << 24 | ch(16) << 16 | ch(8) << 8 | ch(0);
        }
    }
}

/// The letters for a line the 1x painting drew in `font1` (`px1` pixels; `italic` its face) with
/// its cell at (`x1`, `y1`): Windows 7's own at the final size where stored (`Letters::Smooth`; the
/// largest stored not above it, enlarged by what is left) or the 1x letters enlarged
/// (`Letters::Original`), their ink's left and capitals' top on the 1x ones times the size; on
/// glass as Windows 7 draws letters there.
#[allow(clippy::too_many_arguments)]
pub(crate) fn letters(fb: &mut Framebuffer, scale: Scale, how: Letters, font1: &Font, px1: i32, italic: bool, cell: (i32, i32), text: &str, color: u32, on_glass: bool, clip: Rect) {
    letters_fit(fb, scale, how, font1, px1, italic, cell, text, color, on_glass, clip, false);
}

/// `letters`, and with `fit` Windows 7's own letters made a little smaller where they would be wider
/// than the 1x line times the size (a box that hugs its text, as a tooltip: its margin kept).
#[allow(clippy::too_many_arguments)]
pub(crate) fn letters_fit(fb: &mut Framebuffer, scale: Scale, how: Letters, font1: &Font, px1: i32, italic: bool, cell: (i32, i32), text: &str, color: u32, on_glass: bool, clip: Rect, fit: bool) {
    letters_in(fb, scale, how, font1, px1, |p| crate::text::segoe(p, italic), cell, text, color, on_glass, clip, fit, None);
}

/// What `letters_in` drew: whether the line was cut, and the screen column after its last letter's
/// advance (rounded up: the pen's end, where a caret after the text stands).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) struct Drawn {
    pub cut: bool,
    pub end: i32,
}

/// A line's right limit (`letters_within`): the 1x column its letters may not reach, and how a line
/// that still would is cut at the final size.
#[derive(Clone, Copy)]
pub(crate) struct Limit<'a> {
    /// The first 1x column the letters may not reach.
    pub right: i32,
    /// The whole text to cut with "..." (None: the line itself, a "..." it ends with taken off).
    pub whole: Option<&'a str>,
    /// Cut at its start instead, its end kept in sight (the typed search text).
    pub from_start: bool,
}

impl Limit<'_> {
    /// A right limit at 1x column `right`, the line cut at its end.
    pub(crate) fn at(right: i32) -> Limit<'static> {
        Limit { right, whole: None, from_start: false }
    }
}

/// `letters` on a line whose 1x room ends at `limit` (the review of 2026-12-16: a stored sheet a
/// few per cent wider than the 1x letters times the size ran into its neighbour). Windows 7's own
/// letters are drawn at their size; a line that would pass the room is cut with "..." measured at
/// the FINAL size, never made smaller (since the person's report of 2026-12-16: every line of a
/// surface the same kind of letters, none resampled softer than its neighbours). Nothing is drawn at
/// or past the limit's place on the screen. Whether the line was cut.
#[allow(clippy::too_many_arguments)]
pub(crate) fn letters_within(fb: &mut Framebuffer, scale: Scale, how: Letters, font1: &Font, px1: i32, italic: bool, cell: (i32, i32), text: &str, color: u32, on_glass: bool, clip: Rect, limit: Limit) -> bool {
    letters_within_at(fb, scale, how, font1, px1, italic, cell, text, color, on_glass, clip, limit).cut
}

/// `letters_within`, and where the drawn line ends on the screen (`Drawn`).
#[allow(clippy::too_many_arguments)]
pub(crate) fn letters_within_at(fb: &mut Framebuffer, scale: Scale, how: Letters, font1: &Font, px1: i32, italic: bool, cell: (i32, i32), text: &str, color: u32, on_glass: bool, clip: Rect, limit: Limit) -> Drawn {
    letters_drawn(fb, scale, how, font1, px1, |p| crate::text::segoe(p, italic), cell, text, color, on_glass, clip, false, Some(limit))
}

/// `letters` in Segoe UI Bold (a network's name in the network flyout).
#[allow(clippy::too_many_arguments)]
pub(crate) fn letters_bold(fb: &mut Framebuffer, scale: Scale, how: Letters, font1: &Font, px1: i32, cell: (i32, i32), text: &str, color: u32, clip: Rect) {
    letters_in(fb, scale, how, font1, px1, crate::text::segoe_bold, cell, text, color, false, clip, false, None);
}

/// `letters_bold` within a right limit (`letters_within`: a connected network's name before its
/// "Connected"; an outside review of 2026-12-16).
#[allow(clippy::too_many_arguments)]
pub(super) fn letters_bold_within(fb: &mut Framebuffer, scale: Scale, how: Letters, font1: &Font, px1: i32, cell: (i32, i32), text: &str, color: u32, clip: Rect, limit: Limit) -> bool {
    letters_in(fb, scale, how, font1, px1, crate::text::segoe_bold, cell, text, color, false, clip, false, Some(limit))
}

#[allow(clippy::too_many_arguments)]
fn letters_in(
    fb: &mut Framebuffer,
    scale: Scale,
    how: Letters,
    font1: &Font,
    px1: i32,
    stored: impl Fn(i32) -> &'static Font,
    cell: (i32, i32),
    text: &str,
    color: u32,
    on_glass: bool,
    clip: Rect,
    fit: bool,
    limit: Option<Limit>,
) -> bool {
    letters_drawn(fb, scale, how, font1, px1, stored, cell, text, color, on_glass, clip, fit, limit).cut
}

#[allow(clippy::too_many_arguments)]
fn letters_drawn(
    fb: &mut Framebuffer,
    scale: Scale,
    how: Letters,
    font1: &Font,
    px1: i32,
    stored: impl Fn(i32) -> &'static Font,
    (x1, y1): (i32, i32),
    text: &str,
    color: u32,
    on_glass: bool,
    clip: Rect,
    fit: bool,
    limit: Option<Limit>,
) -> Drawn {
    if text.is_empty() {
        return Drawn { cut: false, end: scale.at(x1) };
    }
    let run = lay_line(scale, how, font1, px1, stored, (x1, y1), text, clip, fit, limit);
    draw_letters_as(fb, run.font, run.f, run.nearest, &run.shown, (run.x, run.y), color, run.clip, on_glass);
    Drawn { cut: run.cut, end: run.pen(run.shown.len()) }
}

/// A line of letters as `letters_drawn` lays it at the final size: the stored letters and their
/// factor, the pen's start and the cell's top on the screen, what of the text is drawn (cut where it
/// passes its limit; `skipped`: the bytes cut off at its start), whether it was cut, the clip.
pub(crate) struct Run<'a> {
    font: &'a Font,
    f: f64,
    nearest: bool,
    x: i32,
    y: i32,
    shown: std::borrow::Cow<'a, str>,
    skipped: usize,
    cut: bool,
    clip: Rect,
}

impl Run<'_> {
    /// The screen column after the first `bytes` of the drawn text (the pen there, rounded up: where
    /// a caret after them stands).
    fn pen(&self, bytes: usize) -> i32 {
        self.x + (f64::from(self.font.measure(&self.shown[..bytes])) * self.f).ceil() as i32
    }
}

#[allow(clippy::too_many_arguments)]
fn lay_line<'a>(
    scale: Scale,
    how: Letters,
    font1: &'a Font,
    px1: i32,
    stored: impl Fn(i32) -> &'static Font,
    (x1, y1): (i32, i32),
    text: &'a str,
    clip: Rect,
    fit: bool,
    limit: Option<Limit>,
) -> Run<'a> {
    let s = f64::from(scale.quarters()) / 4.0;
    let (font, f): (&'a Font, f64) = match how {
        Letters::Original => (font1, s),
        Letters::Smooth => {
            let (font, mut f) = crate::text::segoe_at(scale, px1, stored);
            let (wide, room) = (f64::from(font.measure(text)) * f, f64::from(font1.measure(text)) * s);
            // The fitting form (`fit`): the factor at which the line is as wide as the 1x line times
            // the size (written as the fitting always wrote it: the same factor to the last bit).
            if fit && wide > room && wide > 0.0 {
                f *= room / wide;
            }
            (font, f)
        }
    };
    let nearest = how == Letters::Original && scale.is_whole();
    let ink1 = crate::seven::ink(font1, text).0;
    let x_of = |f: f64, t: &str| (s * f64::from(x1 + ink1) - f64::from(crate::seven::ink(font, t).0) * f).round() as i32;
    let mut shown = std::borrow::Cow::Borrowed(text);
    let mut clip = clip;
    let mut cut = false;
    let mut skipped = 0;
    if let Some(lim) = limit {
        let right = scale.at(lim.right);
        clip = Rect::new(clip.x, clip.y, (clip.right().min(right) - clip.x).max(0), clip.h);
        let end = |f: f64, t: &str| f64::from(x_of(f, t)) + f64::from(font.measure(t)) * f;
        // A line that would pass its limit keeps its letters' size and is cut with "..." at the final
        // size (the person's report of 2026-12-16: a task button's label made smaller to fit looked
        // softer than its neighbours'; until then such a line was resampled smaller first).
        if end(f, text) > f64::from(right) {
            cut = true;
            shown = if lim.from_start {
                let mut t = text;
                while !t.is_empty() && end(f, t) > f64::from(right) {
                    t = &t[t.chars().next().map_or(0, char::len_utf8)..];
                }
                skipped = text.len() - t.len();
                std::borrow::Cow::Borrowed(t)
            } else {
                let whole = lim.whole.unwrap_or_else(|| text.strip_suffix("...").unwrap_or(text));
                let room = (f64::from(right - x_of(f, whole)) / f).floor() as i32;
                std::borrow::Cow::Owned(font.elide(whole, room.max(0)))
            };
        }
    }
    let (top1, top) = (sm::capitals(font1).0, sm::capitals(font).0);
    let x = x_of(f, &shown);
    let y = (s * f64::from(y1 + top1) - f64::from(top) * f).round() as i32;
    Run { font, f, nearest, x, y, shown, skipped, cut, clip }
}

/// The underline of a complete popup label, in screen pixels. A key at the
/// end of a translation can be well past the 1x advances times the scale.
pub(super) fn key_line(scale: Scale, how: Letters, dpi: crate::seven::Dpi, cell: (i32, i32), text: &str, key: usize) -> Option<Rect> {
    access_line(scale, how, dpi, cell, text, key, |p| crate::text::segoe(p, false))
}

pub(super) fn bold_key_line(scale: Scale, how: Letters, dpi: crate::seven::Dpi, cell: (i32, i32), text: &str, key: usize) -> Option<Rect> {
    access_line(scale, how, dpi, cell, text, key, crate::text::segoe_bold)
}

fn access_line(scale: Scale, how: Letters, dpi: crate::seven::Dpi, cell: (i32, i32), text: &str, key: usize, stored: fn(i32) -> &'static Font) -> Option<Rect> {
    let (i, ch) = text.char_indices().nth(key)?;
    let run = lay_line(scale, how, stored(dpi.segoe_px()), dpi.segoe_px(), stored, cell, text, Rect::default(), false, None);
    let x = run.pen(i);
    let y = run.y + (f64::from(run.font.ascent) * run.f).round() as i32 + scale.at(1);
    Some(Rect::new(x, y, (run.pen(i + ch.len_utf8()) - x).max(1), scale.at(1)))
}

/// A line of letters drawn whole on the bar, `font` enlarged `f` times (`bar::letters_for`), within
/// `room` screen pixels: made smaller where it is wider (Windows 7's own letters only, `smooth`), but
/// never smaller than the 1x line `w1` (its 1x width times the size) gives; a line still wider cut
/// with "..." measured at the final size. The factor and the line.
pub(crate) fn line_within<'a>(font: &Font, f: f64, smooth: bool, text: &'a str, w1: f64, room: i32) -> (f64, std::borrow::Cow<'a, str>) {
    let wide = f64::from(font.measure(text)) * f;
    let mut f = f;
    if wide > f64::from(room) && wide > 0.0 {
        if smooth {
            let least = if wide > w1 { f * w1 / wide } else { f };
            f = (f * f64::from(room) / wide).clamp(least.min(f), f);
        }
        if f64::from(font.measure(text)) * f > f64::from(room) {
            let whole = text.strip_suffix("...").unwrap_or(text);
            return (f, std::borrow::Cow::Owned(font.elide(whole, (f64::from(room) / f).floor().max(0.0) as i32)));
        }
    }
    (f, std::borrow::Cow::Borrowed(text))
}

/// Where `sm::line_in` puts a line's cell for `line` in the rows of `r` from column `x`.
fn line_cell(font1: &Font, line: Line, x: i32, r: Rect) -> (i32, i32) {
    let (dx, dy) = sm::shift(line);
    let (top, cap) = sm::capitals(font1);
    (x + dx, r.y + dy + (r.h - cap - 1) / 2 - top)
}

/// The menu drawn at `scale` (above 1) from what its 1x painting was given (`record`), as large as
/// the 1x window `size` enlarged: the picture over black (its colours already times their share)
/// and each pixel's share, as a layered window takes them. `finals`: the program rows' pictures
/// at their final size (by their 1x boxes); `glass`: Aero's glass behind it (None: Basic, or
/// Enable transparency cleared, where the body is what the theme paints).
pub fn upscale(rec: &Recorded, scale: Scale, how: Letters, size: (i32, i32), finals: &[(Rect, Icon)], glass: Option<OnGlass<'_>>) -> (Framebuffer, Vec<u8>) {
    let (menu, l) = (&rec.menu, &rec.layout);
    let (w, h) = (scale.len(size.0), scale.len(size.1));
    let mut fb = (*base(menu, l, scale, (w, h), glass)).clone();
    let full = Rect::new(0, 0, w, h);
    match &menu.search {
        Some(search) => searching(&mut fb, menu, search, l, scale, how, full),
        None => normal(&mut fb, menu, l, scale, how, finals, full),
    }
    shut_down(&mut fb, menu, l, scale, how, full);
    search_focus(&mut fb, menu, l, scale, full);
    let coverage = fb.pixels.iter().map(|p| (p >> 24) as u8).collect();
    for p in &mut fb.pixels {
        *p |= 0xFF00_0000;
    }
    (fb, coverage)
}

/// The search box chosen by the keys (`Hot::Search`): the 1x painting's one-pixel frame
/// (`seven_start::HOT_FRAME`, drawn there after the recording), a pixel times the size, in the final
/// picture too (an outside review of 2026-12-16: above size 1 the keyboard's place did not show).
/// 7's and Vista's menus alike.
pub(crate) fn search_focus(fb: &mut Framebuffer, menu: &SevenMenu, l: &MenuLayout, scale: Scale, clip: Rect) {
    let r = l.search_box;
    if menu.hot != Some(Hot::Search) || r.w <= 0 || r.h <= 0 {
        return;
    }
    let c = crate::seven_start::HOT_FRAME;
    for e in [Rect::new(r.x, r.y, r.w, 1), Rect::new(r.x, r.bottom() - 1, r.w, 1), Rect::new(r.x, r.y, 1, r.h), Rect::new(r.right() - 1, r.y, 1, r.h)] {
        fill(fb, e, scale, c, clip);
    }
}

fn normal(fb: &mut Framebuffer, menu: &SevenMenu, l: &MenuLayout, scale: Scale, how: Letters, finals: &[(Rect, Icon)], full: Rect) {
    let g = &l.geo;
    let (font, italic) = (menu.dpi.letters(false), menu.dpi.letters(true));
    let px1 = menu.dpi.segoe_px();
    if let Some(list) = &menu.list {
        paint_list(fb, menu, list, l, scale, how, LIST_HOT, false);
    }
    let zero = (0, 0, 0, 0);
    put(fb, LINE, 0, zero, Rect::new(sm::PANE_X + 2 + (g.pane_w - 232) / 2, l.line_row, 232, 1), scale, full);
    for &row in &l.separators {
        put(fb, SEPARATOR, 0, zero, Rect::new(g.left_w + (g.right_w - 128) / 2, row, 133, 2), scale, full);
    }
    // The user tile: the account's picture (else the stock one) under the frame's glass (3/4 of
    // the frame, an eighth in), both at the size.
    if l.tile.w > 0 {
        let t = l.tile;
        let inner = Rect::new(t.x + t.w / 8, t.y + t.w / 8, t.w * 3 / 4, t.w * 3 / 4);
        let (xs, ys) = (snapped_edges(scale, inner.x, inner.w, 0, 0), snapped_edges(scale, inner.y, inner.h, 0, 0));
        let at = Rect::new(xs[0], ys[0], xs[3] - xs[0], ys[3] - ys[0]);
        match &menu.user_picture {
            Some(own) => {
                let side = own.width.min(own.height);
                picture(fb, &own.square(side), at, full);
            }
            None => {
                let pic = super::sample(USER_PICTURE.bytes(), 96, Rect::new(0, 0, 96, 96), at.w, at.h);
                lay(fb, &pic, at.x, at.y, full);
            }
        }
        put(fb, TILE, 0, zero, t, scale, full);
    }
    // The part under the pointer: a program row (795, hot), All Programs' row (756, hot), a
    // right-column entry (the right column's glass highlight; margins of 6, the hand-off's).
    match menu.hot {
        Some(Hot::Program(i)) if i < l.program_rows.len() => put(fb, ROW_HOT, 2, (3, 3, 3, 3), l.program_rows[i], scale, full),
        Some(Hot::AllPrograms) => put(fb, ALL_HOT, 1, (2, 2, 11, 6), l.all_programs, scale, full),
        Some(Hot::Right(k)) => {
            let items_before = std::iter::once(true)
                .chain(menu.right.iter().map(|e| matches!(e, RightEntry::Item(_))))
                .take(k + 1)
                .filter(|&item| item)
                .count();
            if let Some(&r) = items_before.checked_sub(1).and_then(|i| l.entry_rows.get(i)) {
                put(fb, RIGHT_HOT, 0, (6, 6, 6, 6), r, scale, full);
            }
        }
        _ => {}
    }
    let name_x = sm::PANE_X + 2 + sm::ROW_ICON_IN + g.icon + 6;
    for (row, r) in menu.programs.iter().zip(&l.program_rows) {
        if let Some(icon) = &row.icon {
            let (ix, iy) = (r.x + sm::ROW_ICON_IN + (g.icon - icon.width) / 2, r.y + sm::ROW_ICON_IN + (g.icon - icon.height) / 2);
            picture(fb, icon, scale.rect(Rect::new(ix, iy, icon.width, icon.height)), full);
        }
        // (within the row, before a submenu's arrow)
        let right = if row.submenu { g.pane_last() - 16 - 2 } else { r.right() - 3 };
        letters_within(fb, scale, how, font, px1, false, line_cell(font, Line::Program, name_x, *r), &row.name, sm::PANE_TEXT, false, full, Limit::at(right));
        if row.submenu {
            put(fb, SUBMENU, 0, zero, Rect::new(g.pane_last() - 16, r.y + (r.h - 7) / 2, 4, 7), scale, full);
        }
    }
    for (r, icon) in finals {
        let place = scale.rect(*r);
        if icon.width == place.w && icon.height == place.h {
            fb_icon(fb, icon, place.x, place.y);
        } else {
            picture(fb, icon, place, full);
        }
    }
    let (arrow, line, label) = match menu.list {
        Some(_) => (BACK_ARROW, Line::Back, &menu.back),
        None => (ALL_ARROW, Line::AllPrograms, &menu.all_programs),
    };
    put(fb, arrow, 0, zero, Rect::new(13, l.all_rows.y + (g.all_h - 18 - 1) / 2, 18, 18), scale, full);
    letters(fb, scale, how, font, px1, false, line_cell(font, line, name_x - 2, Rect::new(0, l.all_rows.y, 0, g.all_h - 1)), label, sm::ALL_TEXT, false, full);
    search_box(fb, menu, l, scale, true, full);
    letters(fb, scale, how, italic, px1, true, line_cell(italic, Line::Hint, l.search_box.x + 9, l.search_box), &menu.search_hint, sm::HINT_TEXT, false, full);
    // The caret at the box's start, before the hint, while it shows (`sm::paint`).
    if menu.caret.shown {
        let x1 = l.search_box.x + ss::TEXT_IN;
        caret(fb, l.search_box, scale.at(x1), x1, scale, full);
    }
    let names = std::iter::once(menu.user.as_str()).chain(menu.right.iter().filter_map(|e| match e {
        RightEntry::Item(s) => Some(s.as_str()),
        RightEntry::Separator => None,
    }));
    for (name, r) in names.zip(&l.entry_rows) {
        letters_within(fb, scale, how, font, px1, false, line_cell(font, Line::Entry, g.left_w + 15, *r), name, sm::RIGHT_TEXT, g.aero, full, Limit::at(r.right() - 3));
    }
}

/// A row's picture (All Programs', a search result's) in its 1x box `b` at `scale`: one larger than
/// the box (the shell asked for the final size where the menu is drawn sharp, 2026-12-15) fills the
/// box on the screen; a smaller one is centred in the box's 1x place and resampled, as before.
fn row_picture(fb: &mut Framebuffer, icon: &Icon, b: Rect, scale: Scale, clip: Rect) {
    if icon.width > b.w || icon.height > b.h {
        picture(fb, icon, scale.rect(b), clip);
    } else {
        picture(fb, icon, scale.rect(Rect::new(b.x + (b.w - icon.width) / 2, b.y + (b.h - icon.height) / 2, icon.width, icon.height)), clip);
    }
}

/// A straight-alpha picture at its own size with its top-left at (x, y) (premultiplied over).
pub(crate) fn fb_icon(fb: &mut Framebuffer, icon: &Icon, x: i32, y: i32) {
    for iy in 0..icon.height {
        for ix in 0..icon.width {
            let (px, py) = (x + ix, y + iy);
            if px < 0 || py < 0 || px >= fb.width || py >= fb.height {
                continue;
            }
            let p = icon.pixels[(iy * icon.width + ix) as usize];
            let a = p >> 24;
            if a == 0 {
                continue;
            }
            let c = |s: u32| (((p >> s) & 255) * a + 127) / 255;
            let i = (py * fb.width + px) as usize;
            fb.pixels[i] = over_pm(fb.pixels[i], a << 24 | c(16) << 16 | c(8) << 8 | c(0));
        }
    }
}

/// The search box with its light ring (864, frame 3 laid first: the bands' masters have no inset of
/// their own; then the state's: 3 with the focus, 0 while a button is held), and the magnifier
/// (`magnifier`) or not (searching: the clear button stands there).
fn search_box(fb: &mut Framebuffer, menu: &SevenMenu, l: &MenuLayout, scale: Scale, magnifier: bool, clip: Rect) {
    let r = l.search_box;
    let ring = Rect::new(r.x - 1, r.y - 1, r.w + 2, r.h + 2);
    put(fb, SEARCH_BOX, 3, (3, 5, 5, 5), ring, scale, clip);
    put(fb, SEARCH_BOX, if menu.pressed { 0 } else { 3 }, (3, 5, 5, 5), ring, scale, clip);
    if magnifier {
        // (Windows' place for it at 100%: 20 columns in from the ring's right edge, 5 rows down)
        put(fb, GLASS, 0, (0, 0, 0, 0), Rect::new(ring.x + ring.w - 1 - 20, ring.y + 5, 15, 15), scale, clip);
    }
}

/// Shut down in its state, its arrow part, the glyph and its name (on glass under Aero).
fn shut_down(fb: &mut Framebuffer, menu: &SevenMenu, l: &MenuLayout, scale: Scale, how: Letters, clip: Rect) {
    let g = &l.geo;
    let (button, arrow_state) = match menu.hot {
        Some(Hot::ShutDown) if menu.pressed => (2, 2),
        Some(Hot::ShutDown) => (1, 1),
        Some(Hot::ShutDownArrow) if menu.pressed => (1, 2),
        Some(Hot::ShutDownArrow) => (1, 1),
        _ => (0, 0),
    };
    put(fb, SHUT, button, (4, 3, 4, 4), l.shut_down, scale, clip);
    // (the arrow half's left margin 2, the hand-off's: its innermost highlight kept)
    put(fb, SHUT_ARROW, arrow_state, (2, 4, 4, 4), l.shut_down_arrow, scale, clip);
    let a = l.shut_down_arrow;
    // Searching, the band is light under Shut down: the theme's other Shut down (parts 38 and 24),
    // the dark glyph and a black name, under Basic and Aero alike, as at size 1
    // (`sm::dark_shut_down`); else the white glyph and name.
    let searching = sm::dark_shut_down(menu);
    if searching {
        put(fb, DARK_GLYPH, 0, (0, 0, 0, 0), Rect::new(a.x + 8, a.y + 7, 6, 9), scale, clip);
    } else {
        put(fb, SHUT_GLYPH, 0, (0, 0, 0, 0), Rect::new(a.x + (a.w - 3 - 6) / 2, a.y + (a.h - 9) / 2, 6, 9), scale, clip);
    }
    let font = menu.dpi.letters(false);
    let face = l.shut_down.inset(1, 2, 1, 1);
    let cell = line_cell(font, Line::ShutDown, sm::shut_text_x(menu, l.shut_down), face);
    let (color, on_glass) = if searching { (sm::SHUT_SEARCH_TEXT, false) } else { (sm::SHUT_TEXT, g.aero) };
    letters(fb, scale, how, font, menu.dpi.segoe_px(), false, cell, &menu.shut_down, color, on_glass, clip);
}

/// All Programs opened in place (`sm::paint_list` at the size): white over its rows' area, a row
/// under the pointer (`hot`: 7's 603; Vista's 567, `vista4::menu`), the rows' pictures and names
/// (`vista`: Vista's cell, 2 below the row's top), the scroll bar from its masters (the track, the
/// thumb with its gripper, the arrow buttons and their glyphs: Vista's are 7's, byte for byte);
/// within the area only.
#[allow(clippy::too_many_arguments)]
pub(crate) fn paint_list(fb: &mut Framebuffer, menu: &SevenMenu, list: &sm::List, l: &MenuLayout, scale: Scale, how: Letters, hot: Master, vista: bool) {
    let g = &l.geo;
    let a = l.list_area;
    if a.w <= 0 || a.h <= 0 {
        return;
    }
    let (xs, ys) = (snapped_edges(scale, a.x, a.w, 0, 0), snapped_edges(scale, a.y, a.h, 0, 0));
    let clip = Rect::new(xs[0], ys[0], xs[3] - xs[0], ys[3] - ys[0]);
    fill(fb, a, scale, 0xFFFF_FFFF, clip);
    let font = menu.dpi.letters(false);
    for ((i, r), icon_box) in l.list_rows.iter().zip(&l.list_icons) {
        let row = &list.rows[*i];
        if menu.hot == Some(Hot::ListRow(*i)) {
            put(fb, hot, 0, (3, 3, 3, 3), Rect::new(r.x + 2, r.y, r.w - 4, g.list_pitch), scale, clip);
        }
        let b = *icon_box;
        if let Some(icon) = &row.icon {
            row_picture(fb, icon, b, scale, clip);
        }
        let cell = if vista { (b.right() + 5, r.y + 2) } else { line_cell(font, Line::List, b.right() + 5, Rect::new(r.x, r.y, r.w, g.list_pitch)) };
        letters(fb, scale, how, font, menu.dpi.segoe_px(), false, cell, &row.name, sm::LIST_TEXT, false, clip);
    }
    if let Some(s) = l.scroll {
        put(fb, TRACK, 0, (10, 3, 0, 0), s.bar, scale, clip);
        let t = s.thumb;
        put(fb, THUMB, 0, (8, 8, 5, 5), t, scale, clip);
        // (the gripper where the thumb has room for it and ten more: the 1x rule)
        if t.h >= 10 + 10 {
            put(fb, GRIPPER, 0, (0, 0, 0, 0), Rect::new(t.x + (t.w - 9) / 2, t.y + (t.h - 10) / 2, 9, 10), scale, clip);
        }
        for (button, state) in [(s.up, 0), (s.down, 4)] {
            put(fb, SCROLL_BUTTON, state, (8, 8, 8, 8), button, scale, clip);
            put(fb, SCROLL_GLYPH, state, (0, 0, 0, 0), Rect::new(button.x + (button.w - 13) / 2, button.y + (button.h - 13) / 2, 13, 13), scale, clip);
        }
    }
}

/// The menu searching (`sm::paint_searching` at the size): the results, the search box with the
/// text, its caret and the clear button.
fn searching(fb: &mut Framebuffer, menu: &SevenMenu, search: &ss::Search, l: &MenuLayout, scale: Scale, how: Letters, clip: Rect) {
    use ss::at100::*;
    let g = &l.geo;
    let h = menu.height + g.top;
    let results = ss::layout(g, h, search);
    let hot = match menu.hot {
        Some(Hot::Result(i)) => Some(i),
        _ => None,
    };
    let font = g.dpi.letters(false);
    let px1 = g.dpi.segoe_px();
    let head = ss::header_font(g);
    // (the header's stored letters: 15 px standing in for Windows' 16)
    let head_px = 15;
    if let Some((spot, r)) = hot.and_then(|i| results.spots.get(i)) {
        let pic = match spot {
            ss::Spot::Header(_) if search.pointer => None,
            ss::Spot::Row(..) | ss::Spot::More if !search.pointer => Some(SELECTED),
            _ => Some(LIST_HOT),
        };
        if let Some(pic) = pic {
            put(fb, pic, 0, (3, 3, 3, 3), *r, scale, clip);
        }
    }
    let mut icons = results.icons.iter();
    for (k, (spot, r)) in results.spots.iter().enumerate() {
        match *spot {
            ss::Spot::Header(i) => {
                let gr = &search.groups[i];
                let x = HEADER_TEXT_X;
                let caps = r.y + HEADER_CAPS;
                let name = gr.kind.title();
                let title = format!("{} ({})", name, gr.total);
                let (top, cap) = sm::capitals(head);
                let cell = (x, caps - top);
                let run = lay_line(scale, how, head, head_px, crate::text::segoe_search_heading, cell, &title, clip, false, None);
                draw_letters_as(fb, run.font, run.f, run.nearest, &title, (run.x, run.y), ss::HEADER_TEXT, clip, false);
                let translated = crate::language::current() != crate::language::Language::En;
                let advance = |s: &str| {
                    if translated { scale.old_cover(run.pen(s.len())) - x } else { head.measure(s) }
                };
                if hot == Some(k) && search.pointer {
                    fill(fb, Rect::new(x - 1, caps + cap + 1, advance(name), 1), scale, ss::HEADER_TEXT, clip);
                }
                let line_x = x + advance(&title) + LINE_GAP;
                fill(fb, Rect::new(line_x, r.y + HEADER_LINE, g.width - LINE_END - line_x + 1, 1), scale, ss::LINE, clip);
            }
            ss::Spot::Row(i, j) => {
                let hit = &search.groups[i].hits[j];
                if let (Some(b), Some(icon)) = (icons.next(), &hit.icon) {
                    row_picture(fb, icon, *b, scale, clip);
                }
                let x = r.x + ROW_TEXT_X;
                let name = ss::ellipsized(font, &hit.name, r.right() - 6 - x);
                let top = sm::capitals(font).0;
                // (cut again at the final size from the whole name, where it still passes)
                let limit = Limit { right: r.right() - 6, whole: Some(&hit.name), from_start: false };
                letters_within(fb, scale, how, font, px1, false, (x, r.y + ROW_CAPS - top), &name, ss::ROW_TEXT, false, clip, limit);
            }
            ss::Spot::More => {
                put(fb, MORE, 0, (0, 0, 0, 0), Rect::new(r.x + MORE_ICON_AT.0, r.y + MORE_ICON_AT.1, 16, 18), scale, clip);
                let top = sm::capitals(font).0;
                letters(fb, scale, how, font, px1, false, (r.x + MORE_TEXT_X, r.y + MORE_CAPS - top), crate::language::tr(ss::MORE), ss::MORE_TEXT, false, clip);
            }
            // (Vista's only: never laid out for 7)
            ss::Spot::Internet => {}
        }
    }
    search_box(fb, menu, l, scale, false, clip);
    // The typed text on the hint's row, its caret in sight; the caret where it stands; the clear
    // button.
    let b = l.search_box;
    let line = box_text_line(menu, l, search, &results);
    if let Some(run) = box_run(&line, scale, how, clip) {
        draw_letters_as(fb, run.font, run.f, run.nearest, &run.shown, (run.x, run.y), ss::BOX_TEXT, run.clip, false);
    }
    if menu.caret.shown {
        let (first, places, places1) = places_of(&line, scale, how, clip);
        let k = menu.caret.at.min(search.text.chars().count()).saturating_sub(first).min(places.len() - 1);
        caret(fb, b, places[k], places1[k.min(places1.len() - 1)], scale, clip);
    }
    put(fb, CLEAR, 0, (0, 0, 0, 0), results.clear, scale, clip);
}

/// The typed text's line in the search box at 1x: the first character shown, the part shown, its
/// cell (the pen's start, the hint's row) and the 1x column it may not reach (before the clear
/// button).
struct BoxLine<'a> {
    font: &'a Font,
    px1: i32,
    first: usize,
    shown: &'a str,
    cell: (i32, i32),
    right: i32,
}

fn box_text_line<'a>(menu: &SevenMenu, l: &MenuLayout, search: &'a ss::Search, results: &ss::Layout) -> BoxLine<'a> {
    let g = &l.geo;
    let font = g.dpi.letters(false);
    let italic = g.dpi.letters(true);
    let (_, dy) = sm::shift(Line::Hint);
    let ((it_top, it_cap), (top, _)) = (sm::capitals(italic), sm::capitals(font));
    let b = l.search_box;
    let base_y = b.y + dy + (b.h - it_cap - 1) / 2 - it_top + it_top - top;
    let (first, shown, x) = ss::box_line(g, b, &search.text, menu.caret.at, results);
    BoxLine { font, px1: g.dpi.segoe_px(), first, shown, cell: (x, base_y), right: results.clear.x - 2 }
}

/// The line at the final size (`letters_within`'s: within the room before the clear button, cut at
/// its start where Windows 7's wider letters would pass it). None for an empty line.
fn box_run<'a>(line: &BoxLine<'a>, scale: Scale, how: Letters, clip: Rect) -> Option<Run<'a>> {
    let limit = Limit { right: line.right, whole: None, from_start: true };
    (!line.shown.is_empty()).then(|| lay_line(scale, how, line.font, line.px1, |p| crate::text::segoe(p, false), line.cell, line.shown, clip, false, Some(limit)))
}

/// The caret's places on the screen among the shown text as DRAWN at the size (an outside review of
/// 2026-12-16: placed by the 1x line times the size, the caret stood before the last digit of
/// Windows 7's wider letters): the first character they count from, each place's screen column from
/// the final run, and each place's 1x column (for the caret's width).
fn places_of(line: &BoxLine, scale: Scale, how: Letters, clip: Rect) -> (usize, Vec<i32>, Vec<i32>) {
    let ones = ss::stops(line.font, line.cell.0, line.shown);
    let Some(run) = box_run(line, scale, how, clip) else {
        return (line.first, vec![scale.at(line.cell.0)], ones);
    };
    // (characters cut off at its start at the final size are not drawn: the places start after them)
    let cut = line.shown[..run.skipped].chars().count();
    let places = std::iter::once(0).chain(run.shown.char_indices().map(|(i, c)| i + c.len_utf8())).map(|b| run.pen(b)).collect();
    (line.first + cut, places, ones.into_iter().skip(cut).collect())
}

/// The caret at screen column `x` (1x column `x1`, for its width: a pixel times the size), on the 1x
/// caret's rows of the box `b`.
fn caret(fb: &mut Framebuffer, b: Rect, x: i32, x1: i32, scale: Scale, clip: Rect) {
    let r = ss::caret_rect(b, x1);
    let width = (scale.at(x1 + 1) - scale.at(x1)).max(1);
    let ys = snapped_edges(scale, r.y, r.h, 0, 0);
    for yy in ys[0].max(clip.y).max(0)..ys[3].min(clip.bottom()).min(fb.height) {
        for xx in x.max(clip.x).max(0)..(x + width).min(clip.right()).min(fb.width) {
            fb.pixels[(yy * fb.width + xx) as usize] = ss::BOX_TEXT;
        }
    }
}

/// The search box's caret places in the window drawn from the masters at `scale` with `how` letters
/// (`seven_start::caret_at`): the first character they count from and each place's screen column,
/// as the painting draws them. At rest: the box's start.
pub(crate) fn box_places(menu: &SevenMenu, l: &MenuLayout, scale: Scale, how: Letters) -> (usize, Vec<i32>) {
    let b = l.search_box;
    let Some(search) = &menu.search else {
        return (0, vec![scale.at(b.x + ss::TEXT_IN)]);
    };
    let g = &l.geo;
    let results = ss::layout(g, menu.height + g.top, search);
    let line = box_text_line(menu, l, search, &results);
    let full = Rect::new(0, 0, scale.len(l.geo.width), scale.len(menu.height + g.top));
    let (first, places, _) = places_of(&line, scale, how, full);
    (first, places)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Verify the actual pen and ink at 1x and every stored letter size. The
    /// exact way is the 1x image enlarged. The smooth way lays out each run anew.
    fn fits(text: &str, x: i32, right: i32, px: i32, stored: fn(i32) -> &'static Font) {
        for q in 4..=16 {
            let scale = Scale::from_quarters(q);
            let clip = Rect::new(0, 0, scale.len(right), scale.len(36));
            let run = lay_line(scale, Letters::Smooth, stored(px), px, stored, (x, 0), text, clip, false, Some(Limit::at(right)));
            assert_eq!((run.font.em_pixels(), run.f), ((px * q + 2) / 4, 1.0));
            let (left, ink) = crate::seven::ink(run.font, text);
            let end = run.x + (f64::from(left + ink) * run.f).ceil() as i32;
            assert!(!run.cut && ink > 0 && end <= scale.at(right), "{text:?}, size {scale}, ends at {end}, limit {}", scale.at(right));
        }
    }

    #[test]
    fn connected_network_has_native_bold_text() {
        fits("Network", 2, 130, 12, crate::text::segoe_bold);
        for q in 4..=16 {
            let scale = Scale::from_quarters(q);
            let stored = crate::text::segoe_bold;
            let run = lay_line(scale, Letters::Original, stored(12), 12, stored, (0, 0), "Network", Rect::default(), false, None);
            assert_eq!((run.font.em_pixels(), run.f), (12, f64::from(q) / 4.0));
        }
    }

    #[test]
    fn translated_start_menus_fit_with_their_search_and_power_options() {
        use crate::language::{Language, tr};
        use crate::seven::Dpi;
        use crate::seven::search::Kind;
        use crate::seven_start as start;
        use crate::vista_start as vs;
        let regular = |p| crate::text::segoe(p, false);
        let italic = |p| crate::text::segoe(p, true);
        let kinds = [Kind::Programs, Kind::ControlPanel, Kind::Documents, Kind::Music, Kind::Pictures, Kind::Videos, Kind::Files];
        for lang in Language::TRANSLATED {
            crate::text::extra::with_metrics(lang, || {
                for mut root in [start::menu("User", &[], 900, Dpi::P100), start::vista_menu("User", &[], 900, true)] {
                    let menu = start::seven_of(&root);
                    let l = sm::layout(&menu, menu.height);
                    let g = &l.geo;
                    let mut rows = l.entry_rows.iter().skip(1);
                    for (i, item) in menu.right.iter().enumerate() {
                        if let RightEntry::Item(label) = item {
                            let gap = if menu.arrow_entry == Some(i + 1) { 14 } else { 3 };
                            fits(label, g.left_w + 15, rows.next().unwrap().right() - gap, 12, regular);
                        }
                    }
                    let b = l.search_box;
                    if menu.vista {
                        use vs::found::*;
                        for word in [&menu.all_programs, &menu.back] {
                            fits(word, vs::WORD_X, l.all_programs.right(), 12, crate::text::segoe_bold);
                        }
                        fits(&menu.search_hint, b.x + 9, b.x + 233, 12, italic);
                        for link in [tr(vs::ALL_RESULTS), tr(vs::INTERNET)] {
                            fits(link, FOOT_TEXT_X, ROW_X + ROW_W, 12, regular);
                        }
                        for kind in kinds {
                            fits(kind.title(), HEADER_TEXT_X, LINE_END - LINE_GAP, 12, regular);
                        }
                    } else {
                        use ss::at100::*;
                        for word in [&menu.all_programs, &menu.back] {
                            fits(word, sm::PANE_X + sm::ROW_ICON_IN + g.icon + 6, l.all_programs.right(), 12, regular);
                        }
                        fits(&menu.search_hint, b.x + 9, b.right() - 20, 12, italic);
                        fits(&menu.shut_down, sm::shut_text_x(&menu, l.shut_down), l.shut_down.right() - 3, 12, regular);
                        fits(tr(ss::MORE), MORE_X + MORE_TEXT_X, g.width - MORE_X, 12, regular);
                        for kind in kinds {
                            fits(&format!("{} (9999)", kind.title()), HEADER_TEXT_X, g.width - LINE_END - LINE_GAP, 15, crate::text::segoe_search_heading);
                        }
                    }
                    assert_eq!(l.shut_down.right(), if menu.vista { l.lock.x } else { l.shut_down_arrow.x });
                    assert!(l.shut_down_arrow.right() <= g.width - 6);
                    start::open_list(&mut root, sm::List::default());
                    assert_eq!(start::layout(&root).width, g.width);
                    start::set_search(&mut root, Some(ss::Search::default()));
                    let search = start::layout(&root);
                    assert_eq!(search.width, g.width);
                    assert!(search.rects.last().unwrap().contains(l.shut_down_arrow.x + 2, l.shut_down_arrow.y + 2));
                }
                let geo = crate::seven::popup::Geo::of(Dpi::P100);
                for power in [start::seven_power_menu(true), start::vista_power_menu(true)] {
                    let popup = crate::seven::popup::layout(&power, Dpi::P100);
                    let mut keys = std::collections::BTreeSet::new();
                    let mut commands = std::collections::BTreeSet::new();
                    for entry in power.entries.iter().filter(|e| !e.label.is_empty()) {
                        let plain = crate::text::split_access_key(&entry.label).0;
                        let key = crate::text::access_letter(&entry.label).unwrap();
                        assert!(commands.insert(plain.clone()), "duplicate power command {plain}");
                        assert!(keys.insert(key), "{plain} repeats the access key {key}");
                        fits(&plain, geo.text_x, popup.width - geo.border - 2, 12, regular);
                    }
                }
            });
        }
    }

    /// The rightmost column `fb` differs from `blank` in (None: none).
    fn last_inked(fb: &Framebuffer, blank: &Framebuffer) -> Option<i32> {
        (0..fb.width).rev().find(|&x| (0..fb.height).any(|y| fb.get(x, y) != blank.get(x, y)))
    }

    /// Long names at 1.25, 1.5 and 2 with each way of the letters: nothing is drawn at or past the
    /// limit's place on the screen; a line that had room at 1x but not at the final size is cut
    /// (ends in "..."), and one with room draws exactly as `letters` does (the review of 2026-12-16).
    #[test]
    fn a_line_within_its_limit_never_passes_it() {
        let dpi = crate::seven::Dpi::P100;
        let font1 = dpi.letters(false);
        let px1 = dpi.segoe_px();
        let long = "Windows Media Player Network Sharing Service Configuration Wizard";
        for q in [5, 6, 8] {
            let scale = Scale::from_quarters(q);
            for how in [Letters::Smooth, Letters::Original] {
                let blank = Framebuffer::new(scale.len(400), scale.len(30), 0xFFFF_FFFF);
                let clip = Rect::new(0, 0, blank.width, blank.height);
                // Its 1x width exactly to the limit (as the 1x painters cut to their room), and far past it.
                let w1 = font1.measure("Windows Media Player");
                for (text, right) in [("Windows Media Player", 10 + w1), (long, 150), ("Windows Media Player", 10 + w1 - 1)] {
                    let mut fb = blank.clone();
                    letters_within(&mut fb, scale, how, font1, px1, false, (10, 5), text, 0xFF00_0000, false, clip, Limit::at(right));
                    let edge = scale.at(right);
                    let last = last_inked(&fb, &blank).expect("something drawn");
                    assert!(last < edge, "size {scale} {how:?} {text:?}: ink at {last}, limit {edge}");
                }
                // A short line with room to spare: exactly as `letters` draws it.
                let (mut a, mut b) = (blank.clone(), blank.clone());
                assert!(!letters_within(&mut a, scale, how, font1, px1, false, (10, 5), "Notepad", 0xFF00_0000, false, clip, Limit::at(300)));
                letters(&mut b, scale, how, font1, px1, false, (10, 5), "Notepad", 0xFF00_0000, false, clip);
                assert!(a == b, "size {scale} {how:?}: a line with room unchanged");
            }
            // Far past the limit: cut at the final size, the cut measured there.
            let mut fb = Framebuffer::new(scale.len(400), scale.len(30), 0xFFFF_FFFF);
            let clip = Rect::new(0, 0, fb.width, fb.height);
            assert!(letters_within(&mut fb, scale, Letters::Smooth, font1, px1, false, (10, 5), long, 0xFF00_0000, false, clip, Limit::at(150)));
        }
        // Cut at its start (the typed search text): the end kept, the start dropped.
        let scale = Scale::from_quarters(8);
        let blank = Framebuffer::new(scale.len(200), scale.len(30), 0xFFFF_FFFF);
        let mut fb = blank.clone();
        let limit = Limit { right: 60, whole: None, from_start: true };
        let clip = Rect::new(0, 0, fb.width, fb.height);
        letters_within(&mut fb, scale, Letters::Smooth, font1, px1, false, (5, 5), "a long typed search", 0xFF00_0000, false, clip, limit);
        assert!(last_inked(&fb, &blank).unwrap() < scale.at(60));
    }

    /// Every label the same kind of letters (the person's report of 2026-12-16, Vista's task buttons at
    /// 2: one label with an em dash, cut with "...", looked softer than the plain label beside it): a label
    /// with an em dash, with a character the stored sheet lacks, cut with "...", or ending in "...",
    /// draws its shared first word pixel for pixel as a plain label does, at 1.5, 2 and 3.
    #[test]
    fn every_label_draws_its_letters_at_the_same_size() {
        let dpi = crate::seven::Dpi::P100;
        let font1 = dpi.letters(false);
        let px1 = dpi.segoe_px();
        for q in [6, 8, 12] {
            let scale = Scale::from_quarters(q);
            let blank = Framebuffer::new(scale.len(300), scale.len(24), 0xFF20_3040);
            let clip = Rect::new(0, 0, blank.width, blank.height);
            let drawn = |text: &str, right: i32| {
                let mut fb = blank.clone();
                let limit = Limit { right, whole: Some(text), from_start: false };
                letters_within(&mut fb, scale, Letters::Smooth, font1, px1, false, (4, 4), text, 0xFFFF_FFFF, false, clip, limit);
                fb
            };
            let plain = drawn("Test", 290);
            // The first word's columns (before the space's pen: no later letter reaches into them).
            let (font, _) = super::super::bar::letters_for(scale, Letters::Smooth);
            let word = scale.at(4) + font.measure("Tes");
            for (text, right) in [
                ("Test \u{2014} one two three four five six", 290),
                ("Test \u{2014} one two three four five six", 90),
                ("Test \u{4E2D}\u{6587}", 290),
                ("Test...", 290),
                ("Test one two three four five six seven eight", 120),
            ] {
                let fb = drawn(text, right);
                for y in 0..fb.height {
                    for x in 0..word {
                        assert_eq!(fb.get(x, y), plain.get(x, y), "size {scale} {text:?} at {x}, {y}");
                    }
                }
                assert!(last_inked(&fb, &blank).unwrap() < scale.at(right), "{text:?} within its room");
            }
        }
    }

    /// `line_within` (the bar's clock and language letters): a line with room keeps its factor and
    /// text; a wider one is made smaller down to the 1x line's proportions, then cut at the final
    /// size; the result's width never passes the room.
    #[test]
    fn a_bar_line_within_its_room() {
        let font = crate::text::segoe(24, false);
        let text = "12/16/2026";
        let wide = f64::from(font.measure(text));
        let (f, line) = line_within(font, 1.0, true, text, wide, wide as i32 + 5);
        assert_eq!((f, line.as_ref()), (1.0, text), "room to spare");
        let (f, line) = line_within(font, 1.0, true, text, wide * 0.95, (wide * 0.97) as i32);
        assert!((0.95 - 1e-9..1.0).contains(&f) && line == text, "made a little smaller ({f})");
        for smooth in [true, false] {
            let room = (wide * 0.6) as i32;
            let (f, line) = line_within(font, 1.0, smooth, text, wide * 0.95, room);
            assert!(line.ends_with("...") && f64::from(font.measure(&line)) * f <= f64::from(room), "{smooth}: cut to {line:?}");
        }
    }

    /// Every master is as large as its frames (the art file's sizes are checked while building; this
    /// reads each once).
    #[test]
    fn every_master_has_its_frames() {
        for m in [LEFT, LEFT_MASK, RIGHT, RIGHT_MASK, ALL, BAND, BAND_RIGHT, S_PANE, S_PANE_MASK, S_BAND, S_BAND_RIGHT, B_LEFT, B_RIGHT, B_ALL, B_BAND, B_BAND_RIGHT, B_S_PANE, B_S_CONT, B_S_BAND, B_S_BAND_RIGHT, LINE, SEPARATOR, RIGHT_HOT, LIST_HOT, SELECTED, MORE, ALL_ARROW, BACK_ARROW, SUBMENU, GLASS, CLEAR, TILE] {
            assert_eq!(m.pic.bytes().len() as i32 % (m.w * m.h * 4), 0, "{}", m.key);
        }
    }
}
