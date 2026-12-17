//! The 7 bar above size 1, drawn sharp from the masters (stage 2, 2026-12-15).
//!
//! The 1x painting runs as always (`seven::paint`); what it was given (the bar and its layout) is
//! recorded (`record`, `note`), and the final picture is drawn anew from that record at the size:
//! - the glass: the 1x glass (the screen behind the bar reduced to the bar's 1x pixels, blurred and
//!   tinted there: `glass::glass_enlarged`) enlarged smoothly (bilinear), so the blur's cost never
//!   grows with the size and a blurred picture loses nothing by it;
//! - over it the bar's parts from their masters at the final size, each rectangle the 1x one times
//!   the size, both edges of every slice put on the screen's pixels first (`nine_slice`): the zones,
//!   the band and its two fades (one 4x band: fade, middle, the fade mirrored), Show desktop, the orb
//!   (`orb`, all three states sampled once per size and kept; its glow a blend of two of them), each
//!   slot's frame, a stack's edge, the page arrows, the hidden-icons arrow, the boxes under the
//!   pointer (notification icons, clock, language button);
//! - live at the final size: the coloured light under the pointer, progress, flashing, the launch
//!   feedback;
//! - the notification icons at their final size from the program's own picture, and the letters
//!   (`Letters`): Windows 7's own Segoe UI at the final pixel size where a sheet is stored (15, 18,
//!   21, 24 px for sizes 1.25 to 2), above that the 24 px sheet enlarged smoothly by what is left, or
//!   the 100% letters enlarged.
//!
//! Windows 7 Basic (2026-12-15, its delivery's composition) is drawn the same way without glass: its
//! opaque body A7C0DC under the same masters, Show desktop over the end zone, the hidden-icons arrow
//! pointing up while its box is open, the same orb; no light, progress or flashing light (Basic has
//! none: the 1x painting's record carries none).
//!
//! Nothing here runs at size 1 or with `seven_drawn = exact`: the platform enlarges the 1x picture
//! then, as before.

use std::cell::RefCell;
use std::rc::Rc;

use super::{Pm, Store, lay, nine_slice_px, sample, snapped_edges};
use crate::art::{Look, Pic};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::scale::Scale;
use crate::seven::{self, Layout, Light, Orb, Press, Progress, SevenBar, SlotKind};
use crate::text::Font;

/// How the bar's letters are drawn above size 1 when it is drawn from the masters
/// (`seven_letters`).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Letters {
    /// Windows 7's own letters at the final pixel size (the default).
    #[default]
    Smooth,
    /// The 100% letters enlarged.
    Original,
}

/// What the 1x painting of the 7 bar was given.
#[derive(Clone, Debug)]
pub struct Recorded {
    pub bar: SevenBar,
    pub layout: Layout,
}

thread_local! {
    static RECORD: RefCell<Option<Option<Recorded>>> = const { RefCell::new(None) };
    static STORE: RefCell<Store<Key>> = RefCell::new(Store::new(STORE_BYTES));
    static ORB: RefCell<Option<OrbKept>> = const { RefCell::new(None) };
    static BAND: std::cell::OnceCell<Vec<u8>> = const { std::cell::OnceCell::new() };
}

/// The orb's three states as last sampled: for a picture w x h centred at cx (in quarter pixels).
type OrbKept = ((i32, i32, i32), Rc<[Pm; 3]>);

/// The pictures made from the masters are kept up to this many bytes (then made again).
const STORE_BYTES: usize = 32 << 20;

/// Runs `f` (a 1x painting) and gives back what the last 7 bar painted in it was given.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Option<Recorded>) {
    RECORD.with(|r| *r.borrow_mut() = Some(None));
    let out = f();
    let rec = RECORD.with(|r| r.borrow_mut().take()).flatten();
    (out, rec)
}

/// Called by `seven::paint`: the bar and its layout kept while a recording runs (nothing else).
pub(crate) fn note(bar: &SevenBar, l: &Layout) {
    RECORD.with(|r| {
        if let Some(slot) = r.borrow_mut().as_mut() {
            *slot = Some(Recorded { bar: bar.clone(), layout: l.clone() });
        }
    });
}

// The masters, looked up while the program is built (they live in the art file).
const ZONE: Pic = crate::art::pic_exactly::<{ 160 * 4 }>("seven4/bar-zone", Look::Win7);
const CENTER: Pic = crate::art::pic_exactly::<{ 160 * 4 }>("seven4/bar-center", Look::Win7);
const FADE: Pic = crate::art::pic_exactly::<{ 157 * 160 * 4 }>("seven4/bar-fade", Look::Win7);
const BUTTON: Pic = crate::art::pic_exactly::<{ 240 * 1600 * 4 }>("seven4/task-button", Look::Win7);
const EDGE: Pic = crate::art::pic_exactly::<{ 32 * 480 * 4 }>("seven4/stack-edge", Look::Win7);
const EDGE_FRONT: Pic = crate::art::pic_exactly::<{ 32 * 480 * 4 }>("seven4/stack-edge-front", Look::Win7);
const PROGRESS_GREEN: Pic = crate::art::pic_exactly::<{ 168 * 20 * 4 }>("seven4/task-progress-green", Look::Win7);
const PROGRESS_YELLOW: Pic = crate::art::pic_exactly::<{ 168 * 20 * 4 }>("seven4/task-progress-yellow", Look::Win7);
const PROGRESS_RED: Pic = crate::art::pic_exactly::<{ 168 * 20 * 4 }>("seven4/task-progress-red", Look::Win7);
const PROGRESS_MARQUEE: Pic = crate::art::pic_exactly::<{ 168 * 20 * 4 }>("seven4/task-progress-marquee", Look::Win7);
const SHOW: Pic = crate::art::pic_exactly::<{ 60 * 480 * 4 }>("seven4/aero-show-desktop", Look::Win7);
const ARROW: Pic = crate::art::pic_exactly::<{ 84 * 240 * 4 }>("seven4/tray-arrow-96", Look::Win7);
const ARROW_OPEN: Pic = crate::art::pic_exactly::<{ 84 * 240 * 4 }>("seven4/tray-arrow-open-96", Look::Win7);
const PAGES: Pic = crate::art::pic_exactly::<{ 68 * 320 * 4 }>("seven4/page-arrows", Look::Win7);
const TRAY_BOX: Pic = crate::art::pic_exactly::<{ 124 * 348 * 4 }>("seven4/tray-box-1061", Look::Win7);
const CLOCK_BOX: Pic = crate::art::pic_exactly::<{ 220 * 348 * 4 }>("seven4/clock-box-1060", Look::Win7);
const LANGUAGE_BOX: Pic = crate::art::pic_exactly::<{ 52 * 348 * 4 }>("seven4/lang-button-1046", Look::Win7);

/// Windows 7 Basic's opaque body, under the same masters as Aero's glass.
const BASIC_BODY: u32 = 0xFFA7_C0DC;

/// The fade's columns in its master (the 157th is a guard, as the middle).
const FADE_W4: i32 = 156;
/// The band made of the fade, the middle column and the fade mirrored (4x, 313 x 160).
const BAND_W4: i32 = 2 * FADE_W4 + 1;

/// Which master a kept picture is made from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum M {
    Zone,
    Band,
    Button,
    Edge,
    EdgeFront,
    Green,
    Yellow,
    Red,
    Marquee,
    Show,
    Arrow,
    ArrowOpen,
    Pages,
    TrayBox,
    ClockBox,
    LanguageBox,
}

/// A kept picture: its master, the part's first row, its slices' widths across and down.
type Key = (M, i32, [i32; 3], [i32; 3]);

fn widths(e: [i32; 4]) -> [i32; 3] {
    [e[1] - e[0], e[2] - e[1], e[3] - e[2]]
}

/// The part `part` of master `m` (`bytes`, `stride` wide), slice margins `m4`, laid into the
/// screen's slices `xs` x `ys`, made once and kept.
fn framed(m: M, bytes: &[u8], stride: i32, part: Rect, m4: super::Margins, xs: [i32; 4], ys: [i32; 4]) -> Rc<Pm> {
    STORE.with(|s| s.borrow_mut().get((m, part.y, widths(xs), widths(ys)), || nine_slice_px(bytes, stride, part, m4, xs, ys)))
}

/// The band's 4x picture: the fade, the middle column, the fade mirrored.
fn band_master() -> Vec<u8> {
    let (fade, center) = (FADE.bytes(), CENTER.bytes());
    let mut out = Vec::with_capacity((BAND_W4 * 160 * 4) as usize);
    for y in 0..160 {
        let px = |x: i32| {
            let i = ((y * 157 + x) * 4) as usize;
            [fade[i], fade[i + 1], fade[i + 2], fade[i + 3]]
        };
        for x in 0..FADE_W4 {
            out.extend_from_slice(&px(x));
        }
        let i = (y * 4) as usize;
        out.extend_from_slice(&center[i..i + 4]);
        for x in (0..FADE_W4).rev() {
            out.extend_from_slice(&px(x));
        }
    }
    out
}

/// For each of `n` screen pixels the two 1x pixels (of `len`) it lies between and the second's
/// share of 256: bilinear, the centres aligned, the edges repeated.
pub(super) fn bilinear_taps(n: i32, len: i32, scale: Scale) -> Vec<(usize, usize, u32)> {
    let q = f64::from(scale.quarters());
    (0..n)
        .map(|i| {
            let f = ((f64::from(i) + 0.5) * 4.0 / q - 0.5).clamp(0.0, f64::from((len - 1).max(0)));
            let j = f.floor() as i32;
            let t = ((f - f64::from(j)) * 256.0).round() as u32;
            (j as usize, (j + 1).min(len - 1).max(0) as usize, t.min(256))
        })
        .collect()
}

/// Two opaque pixels mixed, `t` of 256 of the way to `b` (red and blue in one word, then green).
#[inline]
pub(super) fn lerp(a: u32, b: u32, t: u32) -> u32 {
    let u = 256 - t;
    let rb = (((a & 0x00FF_00FF) * u + (b & 0x00FF_00FF) * t + 0x0080_0080) >> 8) & 0x00FF_00FF;
    let g = (((a & 0x0000_FF00) * u + (b & 0x0000_FF00) * t + 0x0000_8000) >> 8) & 0x0000_FF00;
    0xFF00_0000 | rb | g
}

/// A premultiplied pixel over an opaque one (each channel `s + d (255 - a) / 255`, the division
/// rounded to the nearest), red and blue at once.
#[inline]
fn over_fast(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    if a == 0 {
        return dst;
    }
    if a == 255 {
        return src;
    }
    let k = 255 - a;
    let div = |v: u32| ((v + 0x0080_0080) + (((v + 0x0080_0080) >> 8) & 0x00FF_00FF)) >> 8 & 0x00FF_00FF;
    let rb = div((dst & 0x00FF_00FF) * k);
    let g = div(((dst >> 8) & 0xFF) * k) << 8;
    let add = |s: u32, d: u32, shift: u32| (((s >> shift) & 0xFF) + ((d >> shift) & 0xFF)).min(255) << shift;
    let sum = rb | g;
    0xFF00_0000 | add(src, sum, 16) | add(src, sum, 8) | add(src, sum, 0)
}

thread_local! {
    /// The zones, the band and Show desktop over a see-through ground, as last laid (by what they
    /// depend on): the same until the layout, the size or Show desktop's state changes.
    static PLANE: RefCell<Option<(PlaneKey, Rc<Vec<u32>>)>> = const { RefCell::new(None) };
}

/// What the plane depends on: width, height, the band's ends, Show desktop's left and state, Basic.
type PlaneKey = (i32, i32, i32, i32, i32, i32, bool);

/// The glass (the 1x glass enlarged smoothly) and over it the zones, the band with its fades and
/// Show desktop, from their masters, into `fb` (the final picture), in its columns `cx0..cx1`.
fn glass_and_band(fb: &mut Framebuffer, bar: &SevenBar, l: &Layout, scale: Scale, (cx0, cx1): (usize, usize)) {
    let (w, h) = (fb.width, fb.height);
    let glass = bar.glass.as_ref().filter(|g| g.width > 0 && g.height > 0);
    let basic = glass.is_none();
    let left_end = l.dpi.left_zone_end();
    let key = (w, h, scale.at(left_end + 1), scale.at(l.language.x), scale.at(l.show_desktop.x), bar.show_desktop.index(), basic);
    let plane = PLANE.with(|p| {
        let mut p = p.borrow_mut();
        if let Some((k, plane)) = p.as_ref()
            && *k == key
        {
            return plane.clone();
        }
        let plane = Rc::new(lay_plane(bar, l, scale, w, h, basic));
        *p = Some((key, plane.clone()));
        plane
    });
    let (wu, hu) = (w as usize, h as usize);
    match glass {
        // Basic: the plane over the opaque body.
        None => {
            for y in 0..hu {
                let (out, ov) = (&mut fb.pixels[y * wu + cx0..y * wu + cx1], &plane[y * wu + cx0..y * wu + cx1]);
                for (o, &ov) in out.iter_mut().zip(ov) {
                    *o = over_fast(BASIC_BODY, ov);
                }
            }
        }
        Some(g) => {
            let (xt, yt) = (bilinear_taps(w, g.width, scale), bilinear_taps(h, g.height, scale));
            // Each glass row enlarged across once (the columns drawn), then the rows mixed down.
            let gw = g.width as usize;
            let rows: Vec<Vec<u32>> = (0..g.height as usize)
                .map(|j| {
                    let r = &g.pixels[j * gw..(j + 1) * gw];
                    xt[cx0..cx1].iter().map(|&(x0, x1, tx)| lerp(r[x0], r[x1], tx)).collect()
                })
                .collect();
            for y in 0..hu {
                let (y0, y1, ty) = yt[y];
                let (r0, r1) = (&rows[y0], &rows[y1]);
                let out = &mut fb.pixels[y * wu + cx0..y * wu + cx1];
                let ov = &plane[y * wu + cx0..y * wu + cx1];
                for x in 0..cx1 - cx0 {
                    out[x] = over_fast(lerp(r0[x], r1[x], ty), ov[x]);
                }
            }
        }
    }
}

/// The zones, the band and Show desktop laid over a see-through ground (premultiplied): what lies
/// over the glass (Basic: Show desktop over its zone).
fn lay_plane(bar: &SevenBar, l: &Layout, scale: Scale, w: i32, h: i32, basic: bool) -> Vec<u32> {
    let zone = STORE.with(|s| s.borrow_mut().get((M::Zone, 0, [0, 1, 0], [0, h, 0]), || sample(ZONE.bytes(), 1, Rect::new(0, 0, 1, 160), 1, h)));
    let left_end = l.dpi.left_zone_end();
    let (band_x, band_w) = (left_end + 1, l.language.x - left_end - 1);
    let band = (band_w > 0).then(|| {
        let master = BAND.with(|b| b.get_or_init(band_master).clone());
        let xs = snapped_edges(scale, band_x, band_w, seven::FADE, seven::FADE);
        (xs[0], xs[3], framed(M::Band, &master, BAND_W4, Rect::new(0, 0, BAND_W4, 160), (FADE_W4, FADE_W4, 0, 0), xs, [0, 0, h, h]))
    });
    let show = l.show_desktop;
    let show_r = scale.rect(show);
    let state = bar.show_desktop.index();
    let show_pic = (show_r.w > 0).then(|| {
        let xs = snapped_edges(scale, show.x, show.w, 0, 0);
        framed(M::Show, SHOW.bytes(), 60, Rect::new(0, state * 160, 60, 160), (0, 0, 0, 0), xs, [0, 0, h, h])
    });
    // Windows 7 Basic (no glass): the opaque body A7C0DC under the same masters, Show desktop over
    // the end zone (the Basic delivery's composition: the zones, fades and Show desktop of Basic's
    // 100% bar come back exactly at 96 DPI).
    let mut plane = vec![0u32; (w * h).max(0) as usize];
    for y in 0..h {
        let zc = zone.get(0, y);
        for x in 0..w {
            let ov = if x >= show_r.x {
                let show = show_pic.as_ref().map_or(0, |p| p.get(x - show_r.x, y));
                // (Basic: Show desktop over the zone, premultiplied over premultiplied)
                if basic { over_pm(zc, show) } else { show }
            } else if let Some((b0, _, p)) = band.as_ref().filter(|(b0, b1, _)| x >= *b0 && x < *b1) {
                p.get(x - b0, y)
            } else {
                zc
            };
            plane[(y * w + x) as usize] = ov;
        }
    }
    plane
}

/// A premultiplied pixel over another premultiplied one (alpha too).
fn over_pm(dst: u32, src: u32) -> u32 {
    let a = src >> 24;
    [24, 16, 8, 0].iter().fold(0, |acc, &s| acc | ((((src >> s) & 255) + (((dst >> s) & 255) * (255 - a) + 127) / 255).min(255)) << s)
}

/// The orb's three states for a picture `w` x `h` centred at `cx` (in quarter pixels: kept).
fn orb_states(w: i32, h: i32, cx4: i32) -> Rc<[Pm; 3]> {
    ORB.with(|o| {
        let mut o = o.borrow_mut();
        if let Some((key, states)) = o.as_ref()
            && *key == (w, h, cx4)
        {
            return states.clone();
        }
        let states = Rc::new(super::orb::states(w, h, f64::from(cx4) / 4.0));
        *o = Some(((w, h, cx4), states.clone()));
        states
    })
}

/// Each channel (alpha too) `n` of 255 of the way from `a` to `b`.
fn mix(a: u32, b: u32, n: u8) -> u32 {
    let n = u32::from(n);
    [24, 16, 8, 0].iter().fold(0, |acc, &s| acc | ((((a >> s) & 255) * (255 - n) + ((b >> s) & 255) * n + 127) / 255) << s)
}

fn paint_orb(fb: &mut Framebuffer, orb: Orb, l: &Layout, scale: Scale, clip: Rect) {
    // The 100% orb is 54 wide at the bar's left, its centre on column 27; its box the left zone.
    let w = scale.at(l.dpi.left_zone_end() + 1);
    if clip.x >= w {
        return;
    }
    let states = orb_states(w, fb.height, 27 * scale.quarters());
    let (state, glow) = match orb {
        Orb::Normal => (0, None),
        Orb::Hot => (1, None),
        Orb::Pressed | Orb::MenuOpen => (2, None),
        Orb::Glowing(n) => (0, Some(n)),
    };
    let pic = &states[state];
    for y in 0..pic.h.min(fb.height) {
        for x in clip.x.max(0)..pic.w.min(fb.width).min(clip.right()) {
            let c = pic.get(x, y);
            let c = glow.map_or(c, |n| mix(c, states[1].get(x, y), n));
            if c != 0 {
                fb.over_premultiplied(x, y, c);
            }
        }
    }
}

/// The task button's frame `index` (0..9: running, under the pointer, pressed, in front, ..., the
/// pinned program's two) laid into the 1x frame `r` (margins 3, its 4x 12), `share` of it.
fn lay_button(fb: &mut Framebuffer, index: i32, r: Rect, scale: Scale, share: u8, clip: Rect) {
    let xs = snapped_edges(scale, r.x, r.w, 3, 3);
    if xs[3] <= clip.x || xs[0] >= clip.right() {
        return;
    }
    let ys = snapped_edges(scale, r.y, r.h, 3, 3);
    let pic = framed(M::Button, BUTTON.bytes(), 240, Rect::new(0, index * 160, 240, 160), (12, 12, 12, 12), xs, ys);
    lay(fb, &pic, xs[0], ys[0], share, clip);
}

/// The columns `x0..x1` of the screen that `clip` lets through, as a rectangle as tall as `fb`.
fn columns(clip: Rect, r: Rect) -> Rect {
    let (x0, x1) = (clip.x.max(r.x), clip.right().min(r.right()));
    Rect::new(x0, r.y, (x1 - x0).max(0), r.h)
}

/// A program's progress over its frame (1x `x0`, `w` wide), at the final size: the fill's width
/// rounded at the screen's pixels, at least 4 1x pixels; a fill narrower than the picture's two
/// side margins is them, its right end at the fill's end, cut at the frame's left; the marquee as
/// wide as the frame, crossing it every 1500 ms.
fn paint_progress(fb: &mut Framebuffer, progress: Progress, x0: i32, w: i32, scale: Scale, clip: Rect) {
    let (m, pic, left, right) = progress_picture(progress);
    let (fx0, fw) = (scale.at(x0), scale.at(x0 + w) - scale.at(x0));
    let Some(xs) = progress_edges(progress, fx0, fw, scale) else {
        return;
    };
    let ys = snapped_edges(scale, 0, seven::HEIGHT, 2, 2);
    let p = framed(m, pic.bytes(), 168, Rect::new(0, 0, 168, 20), (4 * left, 4 * right, 8, 8), xs, ys);
    lay(fb, &p, xs[0], 0, 255, columns(clip, Rect::new(fx0, 0, fw, fb.height)));
}

/// A progress's master, picture and its 1x side margins (left, right).
fn progress_picture(progress: Progress) -> (M, Pic, i32, i32) {
    match progress {
        Progress::Normal(_) => (M::Green, PROGRESS_GREEN, 2, 3),
        Progress::Error(_) => (M::Red, PROGRESS_RED, 2, 3),
        Progress::Paused(_) => (M::Yellow, PROGRESS_YELLOW, 2, 2),
        Progress::Indeterminate(_) => (M::Marquee, PROGRESS_MARQUEE, 0, 0),
    }
}

/// The fill's four slice edges on the screen (its left, the left margin's end, the right margin's
/// start, its right) over a frame `fw` screen pixels wide from `fx0`; None: nothing to fill. The
/// fill's width is the done share of the frame rounded, at least 4 1x pixels and at least its two
/// margins; the margins are rounded TOGETHER and the left one taken out of them (the review of
/// 2026-12-16: rounded each by itself, at 1.25, 2.25, 3.25 ... the two came to one column more than
/// the minimum fill, and the slices ran backwards).
fn progress_edges(progress: Progress, fx0: i32, fw: i32, scale: Scale) -> Option<[i32; 4]> {
    let (_, _, left, right) = progress_picture(progress);
    let s = f64::from(scale.quarters()) / 4.0;
    let margins = (f64::from(left + right) * s).round() as i32;
    let (x, fill) = match progress {
        Progress::Indeterminate(ms) => (((i64::from(ms % 1500) * 2 * i64::from(fw)) / 1500) as i32 - fw, fw),
        Progress::Normal(done) | Progress::Error(done) | Progress::Paused(done) => {
            let fill = ((f64::from(fw) * f64::from(done) / 65534.0).round() as i32).max((4.0 * s).round() as i32);
            (fill - fill.max(margins), fill.max(margins))
        }
    };
    if fill <= 0 {
        return None;
    }
    let l = (f64::from(left) * s).round() as i32;
    let r = margins - l;
    let at = fx0 + x;
    Some([at, at + l, at + fill - r, at + fill])
}

/// Windows 7's coloured light under the pointer over a frame (1x `x0`, `w` wide), at the final size:
/// the light measured at 100% (`seven::LIGHT_PIC`), looked up by each screen pixel's place in 1x
/// pixels, interpolated across.
fn paint_light(fb: &mut Framebuffer, light: Light, x0: i32, w: i32, scale: Scale, clip: Rect) {
    let table = seven::LIGHT_PIC.bytes();
    let s = f64::from(scale.quarters()) / 4.0;
    let h = seven::HEIGHT;
    let middle = f64::from(light.x - x0) + 2.0;
    let lit = i32::from(light.lit);
    let colour = [(light.colour >> 16) & 0xFF, (light.colour >> 8) & 0xFF, light.colour & 0xFF].map(|c| c as i32);
    let at = |row: i32, k: i32, i: usize| f64::from(table[((row * 121 + 60 + k.clamp(-60, 60)) * 2) as usize + i]);
    for fy in 0..fb.height {
        let y = ((f64::from(fy) + 0.5) / s).floor() as i32;
        if y < 1 || y >= h - 1 {
            continue;
        }
        let sy = if y < 3 {
            y
        } else if y >= h - 3 {
            40 - (h - y)
        } else {
            3 + (y - 3) * 33 / (h - 7).max(1)
        };
        for fx in scale.at(x0).max(clip.x)..scale.at(x0 + w).min(clip.right()) {
            let u = (f64::from(fx) + 0.5) / s - f64::from(x0);
            let x = u.floor() as i32;
            if x < 1 || x >= w - 1 || ((x == 1 || x == w - 2) && (y == 1 || y == h - 2)) {
                continue;
            }
            let rim = x < 3 || x >= w - 3 || y < 3 || y >= h - 3;
            let row = if rim { 40 + sy } else { sy };
            let k = (u - 0.5 - middle).clamp(-60.0, 60.0);
            let (k0, t) = (k.floor() as i32, k - k.floor());
            let cell = |i: usize| at(row, k0, i) * (1.0 - t) + at(row, k0 + 1, i) * t;
            let tint = ((cell(0) * f64::from(lit) + 127.0) / 255.0).floor() as i32;
            let white = (((cell(1) - 64.0) * f64::from(lit) + 127.0) / 255.0).floor() as i32;
            let dst = fb.get(fx, fy);
            let channel = |c: i32, shift: u32| {
                let d = ((dst >> shift) & 0xFF) as i32;
                ((d * (255 - tint - white) + c * tint + 255 * white + 127) / 255).clamp(0, 255) as u32
            };
            fb.set(fx, fy, 0xFF00_0000 | channel(colour[0], 16) << 16 | channel(colour[1], 8) << 8 | channel(colour[2], 0));
        }
    }
}

/// A box under the pointer (a notification icon's, the clock's, the language button's), state
/// `press`, `lit` of it, laid into the 1x rectangle `r`.
#[allow(clippy::too_many_arguments)]
fn lay_box(fb: &mut Framebuffer, m: M, pic: Pic, stride: i32, m1: super::Margins, press: Press, lit: u8, r: Rect, scale: Scale, clip: Rect) {
    if press == Press::Normal || r.w <= 0 || r.h <= 0 {
        return;
    }
    let xs = snapped_edges(scale, r.x, r.w, m1.0, m1.1);
    if xs[3] <= clip.x || xs[0] >= clip.right() {
        return;
    }
    let ys = snapped_edges(scale, r.y, r.h, m1.2, m1.3);
    let p = framed(m, pic.bytes(), stride, Rect::new(0, press.index() * 116, stride, 116), (4 * m1.0, 4 * m1.1, 4 * m1.2, 4 * m1.3), xs, ys);
    lay(fb, &p, xs[0], ys[0], lit, clip);
}

/// The letters for the bar at `scale`: the font their coverage comes from and how much it is
/// enlarged (`Letters`).
pub fn letters_for(scale: Scale, letters: Letters) -> (&'static Font, f64) {
    let q = scale.quarters();
    match letters {
        Letters::Original => (crate::text::segoe(12, false), f64::from(q) / 4.0),
        // Segoe UI 9 pt is 3 px a quarter: 15, 18, 21, 24 at 1.25..2 are stored; above 2 the 24 px
        // sheet, enlarged by what is left (PROVISIONAL until those sizes are captured).
        Letters::Smooth if 3 * q <= 24 => (crate::text::segoe(3 * q, false), 1.0),
        Letters::Smooth => (crate::text::segoe(24, false), f64::from(3 * q) / 24.0),
    }
}

/// `text` in `font`'s coverage enlarged `f` times (1: as it is), the pen at (x, y) on the screen,
/// in `color` over what is there, channel by channel (ClearType's own blend at whole levels, between
/// two levels by share). Enlarged: bilinear in the levels, but nearest at a whole factor of the 100%
/// letters (`nearest`), exactly as the 1x picture enlarged.
#[allow(clippy::too_many_arguments)]
fn draw_letters(fb: &mut Framebuffer, font: &Font, f: f64, nearest: bool, text: &str, (x, y): (i32, i32), color: u32, clip: Rect) {
    draw_letters_as(fb, font, f, nearest, text, (x, y), color, clip, false);
}

/// `draw_letters`, or with `composited` as Windows 7 draws letters onto glass (one share of the
/// colour a pixel, `Font::draw_composited`'s table read between its steps).
#[allow(clippy::too_many_arguments)]
pub(crate) fn draw_letters_as(fb: &mut Framebuffer, font: &Font, f: f64, nearest: bool, text: &str, (x, y): (i32, i32), color: u32, clip: Rect, composited: bool) {
    let cover = font.coverage(text);
    if cover.is_empty() {
        return;
    }
    // (on glass: one share of the colour a pixel, the alpha kept)
    let lay = |fb: &mut Framebuffer, px: i32, py: i32, k: [f64; 3]| {
        let back = fb.get(px, py);
        let a = crate::text::composited_share(k[0] + 2.0 * k[1] + k[2]);
        let mix = |s: u32| ((f64::from((back >> s) & 255) * (255.0 - a) + f64::from((color >> s) & 255) * a) / 255.0).round() as u32;
        fb.set(px, py, (back & 0xFF00_0000) | mix(16) << 16 | mix(8) << 8 | mix(0));
    };
    if f == 1.0 && !composited {
        for ((cx, cy), k) in cover {
            let (px, py) = (x + cx, y + cy);
            if px >= clip.x.max(0) && py >= clip.y.max(0) && px < fb.width.min(clip.right()) && py < fb.height.min(clip.bottom()) {
                let back = fb.get(px, py);
                fb.set(px, py, crate::cleartype::blend(back, color, k));
            }
        }
        return;
    }
    if f == 1.0 {
        for ((cx, cy), k) in cover {
            let (px, py) = (x + cx, y + cy);
            if px >= clip.x.max(0) && py >= clip.y.max(0) && px < fb.width.min(clip.right()) && py < fb.height.min(clip.bottom()) {
                lay(fb, px, py, k.map(f64::from));
            }
        }
        return;
    }
    let (x0, x1) = (cover.iter().map(|c| c.0.0).min().unwrap_or(0), cover.iter().map(|c| c.0.0).max().unwrap_or(0));
    let (y0, y1) = (cover.iter().map(|c| c.0.1).min().unwrap_or(0), cover.iter().map(|c| c.0.1).max().unwrap_or(0));
    let (gw, gh) = (x1 - x0 + 1, y1 - y0 + 1);
    let mut grid = vec![[0.0f64; 3]; (gw * gh) as usize];
    for ((cx, cy), k) in &cover {
        grid[((cy - y0) * gw + (cx - x0)) as usize] = k.map(f64::from);
    }
    let level = |sx: i32, sy: i32| -> [f64; 3] {
        if sx < 0 || sy < 0 || sx >= gw || sy >= gh { [0.0; 3] } else { grid[(sy * gw + sx) as usize] }
    };
    let fx0 = x + (f64::from(x0) * f).floor() as i32 - 1;
    let fx1 = x + (f64::from(x1 + 1) * f).ceil() as i32 + 1;
    let fy0 = y + (f64::from(y0) * f).floor() as i32 - 1;
    let fy1 = y + (f64::from(y1 + 1) * f).ceil() as i32 + 1;
    let ink = |shift: u32| ((color >> shift) & 0xFF) as u8;
    for py in fy0.max(0).max(clip.y)..fy1.min(fb.height).min(clip.bottom()) {
        for px in fx0.max(0).max(clip.x)..fx1.min(fb.width).min(clip.right()) {
            let (u, v) = ((f64::from(px - x) + 0.5) / f - 0.5 - f64::from(x0), (f64::from(py - y) + 0.5) / f - 0.5 - f64::from(y0));
            let k = if nearest {
                level((u + 0.5).floor() as i32, (v + 0.5).floor() as i32)
            } else {
                let (u0, v0) = (u.floor(), v.floor());
                let (tu, tv) = (u - u0, v - v0);
                let (a, b, c, d) = (level(u0 as i32, v0 as i32), level(u0 as i32 + 1, v0 as i32), level(u0 as i32, v0 as i32 + 1), level(u0 as i32 + 1, v0 as i32 + 1));
                [0, 1, 2].map(|i| (a[i] * (1.0 - tu) + b[i] * tu) * (1.0 - tv) + (c[i] * (1.0 - tu) + d[i] * tu) * tv)
            };
            if k.iter().all(|&l| l < 0.02) {
                continue;
            }
            if composited {
                lay(fb, px, py, k);
                continue;
            }
            let back = fb.get(px, py);
            let channel = |shift: u32, l: f64| -> u32 {
                let l = l.clamp(0.0, 6.0);
                let (lo, t) = (l.floor() as u8, l - l.floor());
                let b = ((back >> shift) & 0xFF) as u8;
                let a = f64::from(crate::cleartype::channel(ink(shift), b, lo));
                let c = f64::from(crate::cleartype::channel(ink(shift), b, (lo + 1).min(6)));
                ((a * (1.0 - t) + c * t).round() as u32) << shift
            };
            fb.set(px, py, 0xFF00_0000 | channel(16, k[0]) | channel(8, k[1]) | channel(0, k[2]));
        }
    }
}

/// The bar drawn at `scale` (above 1) from what its 1x painting was given (`record`): the final
/// picture, as large as the 1x picture enlarged (`Scale::len` of its width and height). A copy of
/// the picture `upscale_shown` keeps (the tests and the goldens); the bar's paint uses that.
pub fn upscale(rec: &Recorded, scale: Scale, letters: Letters) -> Framebuffer {
    upscale_shown(rec.clone(), scale, letters, |shown| shown.picture().clone())
}

/// The bar drawn as `upscale` draws it, handed to `show` WITHOUT a copy (the review of 2026-12-16:
/// two whole-bar copies a paint, about 5 MB at size 4 on a screen 3840 wide, at frame rate while a
/// window moved behind the glass): the picture stays kept here for the next paint, and so does the
/// record (taken, not copied). What `show` lays over it (the final-size pictures) goes through
/// `Shown::over`, which keeps what lay there: it is put back before the next paint draws again, so
/// the next drawing starts from the bar's own picture.
pub fn upscale_shown<R>(rec: Recorded, scale: Scale, letters: Letters, show: impl FnOnce(&mut Shown) -> R) -> R {
    let (w, h) = (scale.len(rec.layout.width), scale.len(rec.layout.height));
    // A bar that differs from the last one drawn only in its glass (a window moved behind it) is
    // drawn again only in the columns the glass changed under, over the last picture: every step
    // below is pixel by pixel, so those columns come out as a whole drawing would make them
    // (`drawing_again_where_the_glass_changed_is_the_whole_drawing`).
    let again = LAST.with(|last| last.borrow_mut().take()).and_then(|(r, s, lt, mut shown)| {
        shown.put_back();
        let pic = shown.pic;
        let fits = s == scale && lt == letters && (pic.width, pic.height) == (w, h) && r.layout == rec.layout && same_but_glass(&r.bar, &rec.bar);
        if !fits {
            return None;
        }
        let (Some(g0), Some(g1)) = (r.bar.glass.as_ref(), rec.bar.glass.as_ref()) else {
            return Some((pic, None));
        };
        let cols = crate::seven::glass::changed_columns(g0, g1);
        // (bilinear: a screen column mixes two 1x columns; a column more on each side)
        Some((pic, cols.map(|(c0, c1)| (scale.at((c0 - 2).max(0)).max(0), scale.at(c1 + 2).min(w)))))
    });
    let pic = match again {
        Some((pic, None)) => pic,
        Some((mut pic, Some((x0, x1)))) => {
            draw(&mut pic, &rec, scale, letters, Rect::new(x0, 0, x1 - x0, h));
            pic
        }
        None => {
            WHOLE_PICTURES.with(|n| n.set(n.get() + 1));
            let mut fb = Framebuffer::new(w, h, 0xFF00_0000);
            draw(&mut fb, &rec, scale, letters, Rect::new(0, 0, w, h));
            fb
        }
    };
    let mut shown = Shown { pic, under: Vec::new() };
    let out = show(&mut shown);
    LAST.with(|last| *last.borrow_mut() = Some((rec, scale, letters, shown)));
    out
}

/// The bar's picture as `upscale_shown` hands it out: read it, or lay something over a part of it
/// (`over`).
pub struct Shown {
    pic: Framebuffer,
    /// What lay under each part `over` handed out, in order (put back in reverse).
    under: Vec<(Rect, Vec<u32>)>,
}

impl Shown {
    /// The picture.
    pub fn picture(&self) -> &Framebuffer {
        &self.pic
    }

    /// The picture to draw over within `area` (its own pixels): what lies there now is kept and
    /// put back before the next paint (nothing outside `area` may be changed).
    pub fn over(&mut self, area: Rect) -> &mut Framebuffer {
        let (x0, y0) = (area.x.max(0), area.y.max(0));
        let (x1, y1) = (area.right().min(self.pic.width), area.bottom().min(self.pic.height));
        if x1 > x0 && y1 > y0 {
            let w = self.pic.width as usize;
            let mut kept = Vec::with_capacity(((x1 - x0) * (y1 - y0)) as usize);
            for y in y0..y1 {
                let row = y as usize * w;
                kept.extend_from_slice(&self.pic.pixels[row + x0 as usize..row + x1 as usize]);
            }
            self.under.push((Rect::new(x0, y0, x1 - x0, y1 - y0), kept));
        }
        &mut self.pic
    }

    /// Every part laid over put back as it was (the last first).
    fn put_back(&mut self) {
        let w = self.pic.width as usize;
        for (r, kept) in self.under.drain(..).rev() {
            for (k, y) in (r.y..r.bottom()).enumerate() {
                let row = y as usize * w + r.x as usize;
                let n = r.w as usize;
                self.pic.pixels[row..row + n].copy_from_slice(&kept[k * n..(k + 1) * n]);
            }
        }
    }
}

thread_local! {
    /// The last bar drawn from the masters: what it was drawn from and the picture.
    static LAST: RefCell<Option<(Recorded, Scale, Letters, Shown)>> = const { RefCell::new(None) };
    /// How many times a whole new bar picture was made (the tests' seam: a paint with only the
    /// glass changed makes none).
    static WHOLE_PICTURES: std::cell::Cell<u64> = const { std::cell::Cell::new(0) };
}

/// How many whole bar pictures this thread has made (`upscale_shown`; for the tests).
pub fn whole_pictures_made() -> u64 {
    WHOLE_PICTURES.with(std::cell::Cell::get)
}

/// Whether two bars differ at most in their glass's pixels (Aero or Basic alike, the glass as large).
fn same_but_glass(a: &SevenBar, b: &SevenBar) -> bool {
    let SevenBar { orb, slots, tray_icons, arrow, arrow_open, show_desktop, pages, tray_boxes, clock_box, time, date, clock_space, glass, language, language_box } = a;
    let size = |g: &Option<Framebuffer>| g.as_ref().map(|g| (g.width, g.height));
    *orb == b.orb
        && *slots == b.slots
        && *tray_icons == b.tray_icons
        && *arrow == b.arrow
        && *arrow_open == b.arrow_open
        && *show_desktop == b.show_desktop
        && *pages == b.pages
        && *tray_boxes == b.tray_boxes
        && *clock_box == b.clock_box
        && *time == b.time
        && *date == b.date
        && *clock_space == b.clock_space
        && size(glass) == size(&b.glass)
        && *language == b.language
        && *language_box == b.language_box
}

/// The bar drawn from `rec` into `fb` (the final picture), in the columns of `clip` only.
fn draw(fb: &mut Framebuffer, rec: &Recorded, scale: Scale, letters: Letters, clip: Rect) {
    let (bar, l) = (&rec.bar, &rec.layout);
    glass_and_band(fb, bar, l, scale, (clip.x.max(0) as usize, clip.right().min(fb.width).max(clip.x.max(0)) as usize));
    paint_orb(fb, bar.orb, l, scale, clip);
    for (slot, r) in bar.slots.iter().zip(&l.slots) {
        let fw = seven::frame_w(r.w, slot.windows);
        let frame = Rect::new(r.x, 0, fw, l.height);
        if let Some(progress) = slot.progress {
            paint_progress(fb, progress, r.x, fw, scale, clip);
        }
        if let Some((orange, lit)) = slot.flash.map(seven::flash_look) {
            lay_button(fb, 6, frame, scale, orange, clip);
            paint_light(fb, Light { x: r.x + fw / 2 - 1, colour: seven::FLASH_LIGHT, lit }, r.x, fw, scale, clip);
        } else if let Some(light) = slot.light {
            paint_light(fb, light, r.x, fw, scale, clip);
        }
        if let Some(state) = slot.frame_state() {
            lay_button(fb, state - 1, frame, scale, 255, clip);
        } else if slot.launch > 0 {
            lay_button(fb, 3, frame, scale, slot.launch, clip);
        }
        if slot.windows >= 2 {
            let edge = if slot.windows == 2 { 1 } else { 2 };
            let (m, pic) = if slot.kind == SlotKind::Front || slot.hot { (M::EdgeFront, EDGE_FRONT) } else { (M::Edge, EDGE) };
            let xs = snapped_edges(scale, r.x + fw, seven::STACK_EDGE_W, 0, 0);
            if xs[3] > clip.x && xs[0] < clip.right() {
                let p = framed(m, pic.bytes(), 32, Rect::new(0, edge * 160, 32, 160), (0, 0, 0, 0), xs, [0, 0, fb.height, fb.height]);
                lay(fb, &p, xs[0], 0, 255, clip);
            }
        }
        if let Some(icon) = &slot.icon {
            let side = l.dpi.icon();
            let b = scale.rect(Rect::new(r.x + seven::icon_x(l.dpi, r.w, slot.windows), (l.height - side) / 2, side, side));
            draw_final(fb, icon, b, clip);
        }
    }
    if let Some(p) = l.pages {
        let frame = if bar.pages == Press::Normal { 0 } else { 1 };
        let xs = snapped_edges(scale, p.x, p.w, 0, 0);
        let pic = framed(M::Pages, PAGES.bytes(), 68, Rect::new(0, frame * 160, 68, 160), (0, 0, 0, 0), xs, [0, 0, fb.height, fb.height]);
        lay(fb, &pic, xs[0], 0, 255, clip);
    }
    if l.arrow_shown {
        // Aero: the open box's own picture (the arrow down). Basic keeps the arrow up while the box is
        // open, pressed (its 100% button's fourth state is that picture: the Basic delivery).
        let basic = bar.glass.is_none();
        let (m, pic) = if bar.arrow_open && !basic { (M::ArrowOpen, ARROW_OPEN) } else { (M::Arrow, ARROW) };
        let state = if bar.arrow_open && basic { Press::Pressed.index() } else { bar.arrow.index() };
        // (the theme picture's place at 100%: 6 columns left of the 9x7 arrow, 7 rows above it: the
        // zone's first column, row 11)
        let r = Rect::new(l.arrow.x - 6, l.arrow.y - 7, 21, 20);
        let (xs, ys) = (snapped_edges(scale, r.x, r.w, 0, 0), snapped_edges(scale, r.y, r.h, 0, 0));
        let p = framed(m, pic.bytes(), 84, Rect::new(0, state * 80, 84, 80), (0, 0, 0, 0), xs, ys);
        lay(fb, &p, xs[0], ys[0], 255, clip);
    }
    let top = seven::BOX_TOP;
    for (&(press, lit), r) in bar.tray_boxes.iter().zip(&l.tray_icons) {
        lay_box(fb, M::TrayBox, TRAY_BOX, 124, (2, 2, 14, 14), press, lit, Rect::new(r.x - r.w / 4, top, r.w * 3 / 2, l.height - top), scale, clip);
    }
    lay_box(fb, M::ClockBox, CLOCK_BOX, 220, (2, 2, 14, 14), bar.clock_box, 255, Rect::new(l.clock.0, top, l.clock.1 - l.clock.0 + 1, l.height - top), scale, clip);
    let font1 = l.dpi.letters(false);
    let (font, f) = letters_for(scale, letters);
    let nearest = letters == Letters::Original && scale.is_whole();
    let s = f64::from(scale.quarters()) / 4.0;
    if l.language.w > 0 {
        let b = l.language;
        lay_box(fb, M::LanguageBox, LANGUAGE_BOX, 52, (6, 6, 15, 13), bar.language_box, 255, seven::language_box(l.dpi, font1, &bar.language, b), scale, clip);
        let (ink_x, ink_top) = seven::language_ink_place(l.dpi);
        // (within the button: made smaller, then cut at the final size, where it would pass its
        // right edge; the review of 2026-12-16)
        let pen = f64::from(scale.at(b.x)) + f64::from(ink_x) * s;
        let right = scale.at(b.right());
        let w1 = f64::from(font1.measure(&bar.language)) * s;
        // (the line's pen begins its ink's width left of the ink's place)
        let room = (f64::from(right) - pen + f64::from(seven::ink(font, &bar.language).0) * f).floor() as i32;
        let (f, line) = super::menu::line_within(font, f, letters == Letters::Smooth, &bar.language, w1, room);
        let x = pen - f64::from(seven::ink(font, &line).0) * f;
        let y = f64::from(ink_top) * s - f64::from(seven::ink_top(font, &line)) * f;
        let within = Rect::new(clip.x, clip.y, (clip.right().min(right) - clip.x).max(0), clip.h);
        draw_letters(fb, font, f, nearest, &line, (x.round() as i32, y.round() as i32), seven::CLOCK_COLOR, within);
    }
    for (icon, r) in bar.tray_icons.iter().zip(&l.tray_icons) {
        draw_final(fb, icon, scale.rect(*r), clip);
    }
    // The clock's two lines: their digits' tops on the 1x rows times the size, each line centred in
    // the clock's space on the screen, and kept within it (made smaller where wider, then cut at the
    // final size; nothing drawn outside it: the review of 2026-12-16).
    let (x0, x1) = (scale.at(l.clock.0), scale.at(l.clock.1 + 1));
    let (time_top, date_top) = l.dpi.clock_rows();
    let within = Rect::new(clip.x.max(x0), clip.y, (clip.right().min(x1) - clip.x.max(x0)).max(0), clip.h);
    for (text, row) in [(&bar.time, time_top), (&bar.date, date_top)] {
        let w1 = f64::from(font1.measure(text)) * s;
        let (f, line) = super::menu::line_within(font, f, letters == Letters::Smooth, text, w1, x1 - x0);
        let w = f64::from(font.measure(&line)) * f;
        let x = (f64::from(x0) + (f64::from(x1 - x0) - w) / 2.0).floor() as i32;
        // (the digits' top kept on the 1x row at the factor drawn)
        let y = (f64::from(row) * s - f64::from(seven::digit_top(font)) * f).round() as i32;
        draw_letters(fb, font, f, nearest, &line, (x, y), seven::CLOCK_COLOR, within);
    }
}

/// `icon` drawn at its final size in the screen rectangle `r` (square): shrunk (or grown) by area
/// to the box, centred; only its columns within `clip`.
fn draw_final(fb: &mut Framebuffer, icon: &Icon, r: Rect, clip: Rect) {
    let side = r.w.min(r.h);
    if side <= 0 || icon.width <= 0 || r.x >= clip.right() || r.right() <= clip.x {
        return;
    }
    let pic = if icon.width == side && icon.height == side {
        icon.clone()
    } else if icon.width < side || icon.height < side {
        // A smaller picture (another program's 16 x 16 with no larger one proven its own,
        // `crate::larger`) enlarged smoothly, never in blocks (2026-12-15).
        let mut fb = Framebuffer::new(side, side, 0);
        super::menu::picture(&mut fb, icon, Rect::new(0, 0, side, side), Rect::new(0, 0, side, side));
        crate::vista4::straight(&Pm { w: side, h: side, px: fb.pixels })
    } else {
        icon.downscaled(side)
    };
    let (x, y) = (r.x + (r.w - pic.width) / 2, r.y + (r.h - pic.height) / 2);
    let (c0, c1) = ((clip.x - x).clamp(0, pic.width), (clip.right() - x).clamp(0, pic.width));
    if (c0, c1) == (0, pic.width) {
        fb.draw_icon(&pic, x, y);
    } else if c1 > c0 {
        // The columns let through, drawn as the whole picture draws them (pixel by pixel).
        let pixels = pic.pixels.chunks_exact(pic.width as usize).flat_map(|row| row[c0 as usize..c1 as usize].iter().copied()).collect();
        fb.draw_icon(&Icon { width: c1 - c0, height: pic.height, pixels }, x + c0, y);
    }
}

/// The bytes the kept pictures take now (for the cost's report).
pub fn kept_bytes() -> usize {
    STORE.with(|s| s.borrow().held())
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The band's master: the fade's 156 columns, the middle, the fade mirrored.
    #[test]
    fn the_band_is_the_fade_the_middle_and_the_fade_mirrored() {
        let band = band_master();
        assert_eq!(band.len(), (BAND_W4 * 160 * 4) as usize);
        let px = |x: i32, y: i32| &band[((y * BAND_W4 + x) * 4) as usize..((y * BAND_W4 + x) * 4 + 4) as usize];
        let fade = FADE.bytes();
        for y in [0, 5, 80, 159] {
            assert_eq!(px(0, y), &fade[(y * 157 * 4) as usize..(y * 157 * 4 + 4) as usize]);
            assert_eq!(px(BAND_W4 - 1, y), px(0, y), "mirrored");
            assert_eq!(px(FADE_W4, y), &CENTER.bytes()[(y * 4) as usize..(y * 4 + 4) as usize]);
        }
    }

    /// The quick blends agree with the plain ones: `over_fast` with the framebuffer's own premultiplied
    /// over within a level, `lerp` at its ends.
    #[test]
    fn the_quick_blends_agree() {
        let mut fb = Framebuffer::new(1, 1, 0);
        let mut seed = 0x1234_5678u32;
        for _ in 0..20_000 {
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let dst = 0xFF00_0000 | (seed & 0xFF_FFFF);
            seed = seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let a = seed >> 24;
            let c = |v: u32| (v & 255) * a / 255;
            let src = a << 24 | c(seed >> 16) << 16 | c(seed >> 8) << 8 | c(seed);
            fb.set(0, 0, dst);
            fb.over_premultiplied(0, 0, src);
            let (p, q) = (fb.get(0, 0), over_fast(dst, src));
            for s in [16, 8, 0] {
                assert!((((p >> s) & 255) as i32 - ((q >> s) & 255) as i32).abs() <= 1, "{dst:08X} {src:08X}: {p:08X} {q:08X}");
            }
        }
        assert_eq!(lerp(0xFF10_2030, 0xFF90_A0B0, 0), 0xFF10_2030);
        assert_eq!(lerp(0xFF10_2030, 0xFF90_A0B0, 256), 0xFF90_A0B0);
        assert_eq!(lerp(0xFF00_0000, 0xFFFF_FFFF, 128), 0xFF80_8080);
    }

    /// A bar whose glass changed in a few columns (a window moving behind it) drawn again over the
    /// last picture is the whole drawing of the new bar, pixel for pixel, at quarter and whole
    /// sizes, with pictures, a stack, a light and the clock over the columns that change; an equal
    /// bar is the last picture.
    #[test]
    fn drawing_again_where_the_glass_changed_is_the_whole_drawing() {
        use crate::paint::{self, Bar, Pinned, Task, TaskState};
        let font = crate::text::stored("Tahoma", 11, false).unwrap();
        let fonts = crate::text::Fonts { regular: &font, bold: &font };
        let icon = |side: i32, seed: u32| Icon { width: side, height: side, pixels: (0..side * side).map(|k| 0xFF00_0000 | ((k as u32 ^ seed).wrapping_mul(2_654_435_761) & 0x00FF_FFFF)).collect() };
        let glass = |seed: u32, w: i32| {
            let mut g = Framebuffer::new(w, 40, 0);
            for (k, p) in g.pixels.iter_mut().enumerate() {
                *p = 0xFF00_0000 | ((k as u32 ^ seed).wrapping_mul(2_654_435_761) & 0x00FF_FFFF);
            }
            g
        };
        for q in [6, 8, 13] {
            let s = Scale::from_quarters(q);
            let w1 = 900;
            let mut bar = Bar {
                clock: "3:45 PM".into(),
                date: "12/15/2026".into(),
                tray: (0..3).map(|k| Some(icon(s.len(16), k))).collect(),
                tasks: (0..4).map(|k| Task { title: format!("Task {k}"), icon: Some(icon(16, k)), state: TaskState::Normal }).collect(),
                pinned: (0..3).map(|k| Pinned { icon: Some(icon(32, 10 + k)), task: (k < 2).then_some(k as usize) }).collect(),
                big_icons: (0..4).map(|k| Some(icon(32, 30 + k))).collect(),
                task_windows: vec![1, 3, 1, 2],
                seven_glass: Some(glass(1, w1)),
                ..Bar::default()
            };
            let record = |bar: &Bar| {
                let mut fb = Framebuffer::new(w1, 40, 0);
                crate::seven4::bar::record(|| paint::paint_bar(&mut fb, &crate::theme::WIN7, &fonts, bar)).1.unwrap()
            };
            LAST.with(|l| *l.borrow_mut() = None);
            let first = upscale(&record(&bar), s, Letters::Smooth);
            // The same bar again: the last picture.
            assert_eq!(upscale(&record(&bar), s, Letters::Smooth), first);
            // A window's width of glass changed across the slots, then at the bar's right (the clock).
            for (x0, x1) in [(60, 180), (820, 900), (0, 3)] {
                let mut g = bar.seven_glass.clone().unwrap();
                for y in 0..40 {
                    for x in x0..x1 {
                        g.set(x, y, g.get(x, y) ^ 0x0033_CC77);
                    }
                }
                bar.seven_glass = Some(g);
                let rec = record(&bar);
                let again = upscale(&rec, s, Letters::Smooth);
                LAST.with(|l| *l.borrow_mut() = None);
                let whole = upscale(&rec, s, Letters::Smooth);
                assert!(again == whole, "size {s}, columns {x0}..{x1}: drawn again differs from the whole drawing");
            }
        }
    }

    /// The bar's paint as the platform makes it (`upscale_shown`, final-size pictures laid over
    /// through `over`): two paints in a row with only the glass changed make no new whole picture
    /// (the kept one is drawn again where the glass changed, not copied), the second hands out
    /// exactly the whole drawing of the new bar with the pictures over it, and what was laid over the
    /// first never stays under the second.
    #[test]
    fn a_paint_with_only_the_glass_changed_makes_no_new_picture() {
        use crate::paint::{self, Bar};
        let font = crate::text::stored("Tahoma", 11, false).unwrap();
        let fonts = crate::text::Fonts { regular: &font, bold: &font };
        let glass = |seed: u32| {
            let mut g = Framebuffer::new(400, 40, 0);
            for (k, p) in g.pixels.iter_mut().enumerate() {
                *p = 0xFF00_0000 | ((k as u32 ^ seed).wrapping_mul(2_654_435_761) & 0x00FF_FFFF);
            }
            g
        };
        let record = |g: Framebuffer| {
            let bar = Bar { clock: "3:45 PM".into(), date: "12/15/2026".into(), seven_glass: Some(g), ..Bar::default() };
            let mut fb = Framebuffer::new(400, 40, 0);
            crate::seven4::bar::record(|| paint::paint_bar(&mut fb, &crate::theme::WIN7, &fonts, &bar)).1.unwrap()
        };
        for q in [6, 8, 16] {
            let s = Scale::from_quarters(q);
            // A picture laid over each paint (as the platform lays the program pictures), half see-through.
            let area = Rect::new(s.at(100), s.at(4), s.len(32), s.len(32));
            let lay_over = |shown: &mut Shown| {
                let fb = shown.over(area);
                for y in area.y..area.bottom() {
                    for x in area.x..area.right() {
                        fb.over_premultiplied(x, y, 0x8040_2010);
                    }
                }
                shown.picture().clone()
            };
            LAST.with(|l| *l.borrow_mut() = None);
            let first_glass = glass(1);
            let mut second_glass = first_glass.clone();
            for y in 0..40 {
                for x in 150..190 {
                    second_glass.set(x, y, second_glass.get(x, y) ^ 0x0033_CC77);
                }
            }
            let made = whole_pictures_made();
            upscale_shown(record(first_glass), s, Letters::Smooth, lay_over);
            assert_eq!(whole_pictures_made(), made + 1, "the first paint makes the picture");
            let second = upscale_shown(record(second_glass.clone()), s, Letters::Smooth, lay_over);
            assert_eq!(whole_pictures_made(), made + 1, "size {s}: the second paint makes no new picture");
            // The same paint from nothing: the whole drawing, the picture over it once.
            LAST.with(|l| *l.borrow_mut() = None);
            let whole = upscale_shown(record(second_glass), s, Letters::Smooth, lay_over);
            assert!(second == whole, "size {s}: the paint drawn again differs from the whole drawing");
        }
    }

    /// A program's progress at every quarter size from 1.25 to 8, in each colour, from nothing done
    /// to all: the fill is exactly the wanted width (the done share rounded, at least 4 1x pixels and
    /// its two margins), the margins together their 1x sum times the size rounded, and the slices'
    /// edges in order (the review of 2026-12-16: at 1.25, 2.25 ... the smallest fill was a column
    /// too wide and its slices ran backwards).
    #[test]
    fn the_progress_fill_is_its_width_with_its_slices_in_order() {
        for q in 5..=32 {
            let scale = Scale::from_quarters(q);
            let s = f64::from(q) / 4.0;
            for x0 in [0, 59, 117] {
                let (fx0, fw) = (scale.at(x0), scale.at(x0 + 58) - scale.at(x0));
                for (k, make) in [Progress::Normal as fn(u16) -> Progress, Progress::Error, Progress::Paused].into_iter().enumerate() {
                    let (left, right) = if k == 2 { (2, 2) } else { (2, 3) };
                    let margins = (f64::from(left + right) * s).round() as i32;
                    for done in [0u16, 1, 100, 1000, 20000, 32767, 65000, 65534] {
                        let p = make(done);
                        let xs = progress_edges(p, fx0, fw, scale).expect("a fill");
                        let wanted = ((f64::from(fw) * f64::from(done) / 65534.0).round() as i32).max((4.0 * s).round() as i32);
                        // (a fill narrower than its two margins is them, its right end at the
                        // fill's end, cut at the frame's left)
                        assert_eq!(xs[3] - fx0, wanted, "size {scale}, {p:?}: the fill's width on the frame");
                        assert_eq!(xs[3] - xs[0], wanted.max(margins), "size {scale}, {p:?}: the picture's width");
                        assert!(xs[0] <= xs[1] && xs[1] <= xs[2] && xs[2] <= xs[3], "size {scale}, {p:?}: slices in order {xs:?}");
                        assert_eq!((xs[1] - xs[0]) + (xs[3] - xs[2]), margins, "size {scale}, {p:?}: the margins");
                    }
                }
            }
        }
    }

    #[test]
    fn bilinear_taps_align_centres() {
        let t = bilinear_taps(8, 4, Scale::whole(2));
        assert_eq!(t[0], (0, 1, 0), "clamped at the edge");
        assert_eq!(t[1], (0, 1, 64), "a quarter of the way");
        assert_eq!(t[7], (3, 3, 0));
        let one = bilinear_taps(4, 4, Scale::ONE);
        assert!(one.iter().enumerate().all(|(i, &(a, _, t))| a == i && t == 0), "size 1: each pixel itself");
    }

    #[test]
    fn letters_follow_the_choice() {
        let (f15, k) = letters_for(Scale::from_quarters(5), Letters::Smooth);
        assert_eq!((f15.height, k), (crate::text::segoe(15, false).height, 1.0));
        assert_eq!(letters_for(Scale::from_quarters(16), Letters::Smooth).1, 2.0, "48 px: the 24 px sheet doubled");
        assert_eq!(letters_for(Scale::from_quarters(9), Letters::Smooth).1, 27.0 / 24.0);
        assert_eq!(letters_for(Scale::from_quarters(8), Letters::Original).1, 2.0);
    }
}
