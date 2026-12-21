//! DWM's glass frame round Windows 7's flyouts above size 1, from the hand-off's new layout (stage
//! 5, 2026-12-15): the box of hidden icons and the Jump List (the volume and network flyouts in
//! stage 6). The old readers (`seven::flyout`, the `dwm-frame-*.bin` of each DPI) stay for size 1
//! and the exact way.
//!
//! The material (`glass-frames/README.md` of the hand-off; `material.cjs`'s `fly`):
//! - `seven4/dwm-frame-96`: 316 x 320 pixels, four times the 1x nine-grid of 79 x 80 (the window's
//!   corner squares 96 from (52, 48), the shadow 52, 48, 68, 76 round it), eight bytes a pixel: B
//!   (the background's share, the shadow's included), G0 and A0 (the plain glass's share and the grey
//!   added in the dark lines), G1 and A1 (the reflected glass's share and its grey in the lit area), L
//!   (the lit area's coverage), C (the rounded silhouette: not needed to draw), K (the client's).
//!   Each byte resampled to the final size by itself, area on a shrinking axis, bilinear on a growing
//!   one (`super::sliced_axis`), the corners and the shadow kept, the middle stretched.
//! - `seven4/dwm-glow-34`: the top corners' white field, 912 x 700 shares, from the window's top-left,
//!   mirrored on its right half, at 0.75.
//! - `seven4/dwm-band-43`: the band of white down the frame, 472 shares (four a row of the 1x band),
//!   laid by the 1x rule: from row 7 to the profile's entry 115 at row (h + 11) / 4 of the 1x window,
//!   its last two entries under that. PROVISIONAL past about 250 rows, as at 1x (there Windows' band
//!   ended up to 10 units lighter on its last two rows).
//!
//! Each pixel, in 255ths: `white = 1 - (1 - 0.75 glow) (1 - band)`, the colour `G0 G + A0 + (G1 R +
//! A1) (1 - white) + L white + K face`, its share `255 - B` (the background's part left to the
//! screen: a layered window's alpha); G the glass behind the window (the 1x glass enlarged smoothly),
//! R that glass with DWM's window reflection at 0.9, laid at the screen's own pixels.

use std::cell::RefCell;
use std::rc::Rc;

use super::bar::{bilinear_taps, lerp};
use crate::art::{Look, Pic};
use crate::fb::Framebuffer;
use crate::scale::Scale;

const FIELD: Pic = crate::art::pic_exactly::<{ 316 * 320 * 8 }>("seven4/dwm-frame-96", Look::Win7);
const FIELD_W: i32 = 316;
const FIELD_H: i32 = 320;
const GLOW: Pic = crate::art::pic_exactly::<{ 912 * 700 }>("seven4/dwm-glow-34", Look::Win7);
const GLOW_W: i32 = 912;
const GLOW_H: i32 = 700;
const BAND: Pic = crate::art::pic_exactly::<472>("seven4/dwm-band-43", Look::Win7);

/// The shadow's reach past the window at 1x (left, top, right, bottom), and the window's corner
/// squares (both as `seven::flyout`'s).
pub const SHADOW: [i32; 4] = crate::seven::flyout::SHADOW;
const CORNER: i32 = 24;

/// The shadow's reach in final pixels: as `layered::shadowed` widens a window.
pub fn shadow(scale: Scale) -> [i32; 4] {
    SHADOW.map(|s| scale.len(s))
}

/// The coefficients at the final size of a window `w1` x `h1` (1x, frame included) with its shadow:
/// eight bytes a pixel, row by row.
struct Field {
    w: i32,
    h: i32,
    data: Vec<u8>,
}

type FieldKey = (i32, i32, i32);

thread_local! {
    /// The last few fields made (a box and a Jump List may be open one after the other).
    static FIELDS: RefCell<Vec<(FieldKey, Rc<Field>)>> = const { RefCell::new(Vec::new()) };
}

/// The four edges of one axis's slices in the final picture: the shadow and the corner, the middle,
/// the corner and the shadow; a window narrower than its two corners keeps them and squeezes them.
fn edges(n1: i32, before: i32, after: i32, scale: Scale) -> [i32; 4] {
    let (a, n, b) = (scale.len(before), scale.len(n1), scale.len(after));
    let c = scale.len(CORNER).min(n / 2);
    [0, a + c, a + n - c, a + n + b]
}

fn field(w1: i32, h1: i32, scale: Scale) -> Rc<Field> {
    let key = (w1, h1, scale.quarters());
    if let Some(f) = FIELDS.with(|c| c.borrow().iter().find(|(k, _)| *k == key).map(|(_, f)| f.clone())) {
        return f;
    }
    let [l, t, r, b] = SHADOW;
    let xs = edges(w1, l, r, scale);
    let ys = edges(h1, t, b, scale);
    // (the source: the shadow and corner 4 x (13 + 24) = 148 wide on the left, the middle 4, the
    // corner and shadow 4 x (24 + 17) = 164 on the right; down 144, 4, 172)
    let cols = super::sliced_axis(&[0, 148, 152, FIELD_W], &xs);
    let rows = super::sliced_axis(&[0, 144, 148, FIELD_H], &ys);
    let (w, h) = (xs[3], ys[3]);
    let src = FIELD.bytes();
    let row_len = (FIELD_W * 8) as usize;
    // Across first, for the source rows some output row takes; then down.
    let mut used = vec![false; FIELD_H as usize];
    for taps in &rows {
        for &(j, _) in taps {
            used[j as usize] = true;
        }
    }
    let mut across = vec![[0f32; 8]; FIELD_H as usize * w as usize];
    for (y, _) in used.iter().enumerate().filter(|(_, u)| **u) {
        let line = &src[y * row_len..(y + 1) * row_len];
        for (x, taps) in cols.iter().enumerate() {
            let mut p = [0f32; 8];
            for &(i, f) in taps {
                let at = i as usize * 8;
                for (k, v) in p.iter_mut().enumerate() {
                    *v += f32::from(line[at + k]) * f as f32;
                }
            }
            across[y * w as usize + x] = p;
        }
    }
    let mut data = Vec::with_capacity((w * h * 8) as usize);
    for taps in &rows {
        for x in 0..w as usize {
            let mut p = [0f32; 8];
            for &(j, f) in taps {
                let c = across[j as usize * w as usize + x];
                for (k, v) in p.iter_mut().enumerate() {
                    *v += c[k] * f as f32;
                }
            }
            data.extend(p.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8));
        }
    }
    let f = Rc::new(Field { w, h, data });
    FIELDS.with(|c| {
        let mut c = c.borrow_mut();
        c.retain(|(k, _)| *k != key);
        c.push((key, f.clone()));
        if c.len() > 3 {
            c.remove(0);
        }
    });
    f
}

/// The band's white (0..1) at the final row `y` of a window `h1` 1x rows high (the 1x rule, the
/// row's centre in 1x rows), read from the 4x strip.
fn band(y: i32, h1: i32, s: f64) -> f32 {
    let band = BAND.bytes();
    let v = (f64::from(y) + 0.5) / s - 0.5;
    let (start, end) = (7.0, f64::from((h1 + 11) / 4));
    if v < start - 0.5 || v > end + 2.5 {
        return 0.0;
    }
    // The 1x entry (continuous), then its place in the 4x strip (four samples an entry).
    let e = if v > end { 115.0 + v - end } else { ((v - start) * 115.0 / (end - start).max(1.0)).max(0.0) };
    let x = (4.0 * e + 1.5).clamp(0.0, 471.0);
    let i = x.floor() as usize;
    let t = (x - x.floor()) as f32;
    (f32::from(band[i]) * (1.0 - t) + f32::from(band[(i + 1).min(471)]) * t) / 255.0
}

/// The glow's share (0..1) at the window's final pixel (u, v) from its nearer top corner.
fn glow(u: i32, v: i32, s: f64) -> f32 {
    let g = GLOW.bytes();
    let (fx, fy) = ((f64::from(u) + 0.5) * 4.0 / s - 0.5, (f64::from(v) + 0.5) * 4.0 / s - 0.5);
    if fx > f64::from(GLOW_W) - 0.5 || fy > f64::from(GLOW_H) - 0.5 {
        return 0.0;
    }
    let (fx, fy) = (fx.max(0.0), fy.max(0.0));
    let (x0, y0) = (fx.floor() as i32, fy.floor() as i32);
    let (tx, ty) = ((fx - fx.floor()) as f32, (fy - fy.floor()) as f32);
    let at = |x: i32, y: i32| f32::from(g[(y.min(GLOW_H - 1) * GLOW_W + x.min(GLOW_W - 1)) as usize]);
    let top = at(x0, y0) * (1.0 - tx) + at(x0 + 1, y0) * tx;
    let bottom = at(x0, y0 + 1) * (1.0 - tx) + at(x0 + 1, y0 + 1) * tx;
    (top * (1.0 - ty) + bottom * ty) / 255.0
}

/// Where the window stands for its glass: the glass behind it at its 1x pixels (`w1` x `h1`, without
/// the reflection), its top-left on its screen and the screen's size (final pixels).
#[derive(Clone, Copy)]
pub struct Behind<'a> {
    pub glass: &'a Framebuffer,
    pub at: (i32, i32),
    pub screen: (i32, i32),
}

/// The flyout's window `w1` x `h1` (1x, frame included) at `scale` with DWM's frame and shadow round
/// `face` (the window's own picture at the final size, opaque: only its client shows), over the glass
/// `behind`: the picture over black (its colours already times their share) and each pixel's share,
/// as a layered window takes them, as large as `layered::shadowed` makes the window.
pub fn paint(w1: i32, h1: i32, scale: Scale, face: &Framebuffer, behind: Behind<'_>) -> (Framebuffer, Vec<u8>) {
    // The same window over the same glass as last time (only its face changed: a meter, a part under
    // the pointer): the last picture again, only the pixels the client reaches drawn anew (every
    // pixel's drawing is its own, so this equals the whole drawing: `drawing_only_the_client_again_
    // is_the_whole_drawing`).
    let key: LastKey = (w1, h1, scale.quarters(), behind.at, behind.screen, behind.glass.clone());
    let again = LAST.with(|l| l.borrow().as_ref().filter(|(k, ..)| *k == key).map(|(_, out, shares)| (out.clone(), shares.clone())));
    let (out, shares) = match again {
        Some((mut out, mut shares)) => {
            draw(w1, h1, scale, face, behind, &mut out, &mut shares, true);
            (out, shares)
        }
        None => {
            let f = field(w1, h1, scale);
            let mut out = Framebuffer::new(f.w, f.h, 0xFF00_0000);
            let mut shares = vec![0u8; (f.w * f.h) as usize];
            draw(w1, h1, scale, face, behind, &mut out, &mut shares, false);
            (out, shares)
        }
    };
    LAST.with(|l| *l.borrow_mut() = Some((key, out.clone(), shares.clone())));
    (out, shares)
}

/// What the last picture was drawn for: the window's size, the size, its place, its screen, its glass.
type LastKey = (i32, i32, i32, (i32, i32), (i32, i32), Framebuffer);

thread_local! {
    static LAST: RefCell<Option<(LastKey, Framebuffer, Vec<u8>)>> = const { RefCell::new(None) };
}

/// Forgets the last picture (the next one is drawn whole).
pub fn forget() {
    LAST.with(|l| *l.borrow_mut() = None);
}

/// Draws the picture into `out` and `shares` (`client_only`: only the pixels the client reaches).
#[allow(clippy::too_many_arguments)]
fn draw(w1: i32, h1: i32, scale: Scale, face: &Framebuffer, behind: Behind<'_>, out: &mut Framebuffer, shares: &mut [u8], client_only: bool) {
    let f = field(w1, h1, scale);
    let [sl, st, ..] = shadow(scale);
    let (ww, wh) = (scale.len(w1), scale.len(h1));
    let s = f64::from(scale.quarters()) / 4.0;
    let (gw, gh) = (behind.glass.width, behind.glass.height);
    let xt = bilinear_taps(ww, gw.max(1), scale);
    let yt = bilinear_taps(wh, gh.max(1), scale);
    let centre = behind.at.0 as f32 + ww as f32 / 2.0;
    let reflection = crate::seven::glass::window_reflection(centre, 0.9, behind.screen.0, behind.screen.1);
    let glass_at = |u: i32, v: i32| -> u32 {
        if gw <= 0 || gh <= 0 {
            return 0xFF00_0000;
        }
        let ((x0, x1, tx), (y0, y1, ty)) = (xt[u as usize], yt[v as usize]);
        let row = |j: usize| &behind.glass.pixels[j * gw as usize..(j + 1) * gw as usize];
        lerp(lerp(row(y0)[x0], row(y0)[x1], tx), lerp(row(y1)[x0], row(y1)[x1], tx), ty)
    };
    for y in 0..f.h {
        let v = y - st;
        let band = if (0..wh).contains(&v) { band(v, h1, s) } else { 0.0 };
        for x in 0..f.w {
            let i = (y * f.w + x) as usize;
            let c = &f.data[i * 8..i * 8 + 8];
            let (b, g0, a0, g1, a1, l, k) = (c[0], c[1], c[2], c[3], c[4], c[5], c[7]);
            if client_only && k == 0 {
                continue;
            }
            let u = x - sl;
            let inside = (0..ww).contains(&u) && (0..wh).contains(&v);
            if b == 255 && g0 == 0 && a0 == 0 && g1 == 0 && a1 == 0 && l == 0 && k == 0 {
                continue;
            }
            if inside && k == 255 && b == 0 && g0 == 0 && a0 == 0 && g1 == 0 && a1 == 0 && l == 0 {
                out.pixels[i] = face.get(u, v) | 0xFF00_0000;
                shares[i] = 255;
                continue;
            }
            let share = 255 - u32::from(b);
            let (gl, grey, ra, white, fc) = if inside {
                let gl = glass_at(u, v);
                let (grey, ra) = reflection(behind.at.0 + u, behind.at.1 + v);
                let side = if 2 * u < ww { u } else { ww - 1 - u };
                let white = 1.0 - (1.0 - 0.75 * glow(side, v, s)) * (1.0 - band);
                (gl, grey, ra, white, face.get(u, v))
            } else {
                (0, 0.0, 0.0, 0.0, 0)
            };
            let ch = |sh: u32| -> u32 {
                let g = ((gl >> sh) & 255) as f32;
                let r = g * (1.0 - ra) + grey;
                let fv = ((fc >> sh) & 255) as f32;
                let v = (f32::from(g0) * g + f32::from(k) * fv) / 255.0
                    + f32::from(a0)
                    + (f32::from(g1) * r / 255.0 + f32::from(a1)) * (1.0 - white)
                    + f32::from(l) * white;
                ((v + 0.5) as u32).min(share)
            };
            out.pixels[i] = 0xFF00_0000 | ch(16) << 16 | ch(8) << 8 | ch(0);
            shares[i] = share as u8;
        }
    }
}

/// Where a kit window lies in its picture, for its whole frame drawn from the field (`kit_frame`):
/// its size and client (1x, the client from the window's corner), its top-left in the picture (1x),
/// and its right and bottom ends in the picture's final pixels (the picture's own last pixel where
/// the window reaches it: between whole sizes one past `Scale::at` of its edge, partly covered).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct KitWindow {
    pub w: i32,
    pub h: i32,
    pub client: (i32, i32, i32, i32),
    pub origin: (i32, i32),
    pub ends: (i32, i32),
}

/// The field's source columns of one 1x pixel of the side's glass, where Windows 7 takes a caption's
/// glass from (`seven::flyout::paint_around`: the side's pixel 4 in, 10 down).
const CAPTION_GLASS: (usize, usize) = (4 * (13 + 4), 4 * (12 + 10));

/// One pixel of a kit window's frame as the field gives it, before the glass behind it: (x, y) in
/// the window's final pixels from its top-left, the eight coefficients, and the white over it.
type Coefficients = (i32, i32, [u8; 8], f32);

/// A kit window at a size (its quarters) and its frame's coefficients.
type KitKept = (KitWindow, i32, Rc<Vec<Coefficients>>);

thread_local! {
    /// The last few kit windows' coefficients (they change only with the window's size and place in
    /// its picture; its glass and reflection are laid at each painting).
    static KIT: RefCell<Vec<KitKept>> = const { RefCell::new(Vec::new()) };
}

/// The field's coefficients over the rectangle [x0, x1) x [y0, y1) of a window `w1` x `h1` (1x
/// pixels, fractional, from the window's corner), each of the master's pixels weighted by the part of
/// it the rectangle covers: the corner squares four source pixels a 1x pixel, the middle stretched,
/// the shadow's source past the window's edges.
fn field_area(x0: f64, x1: f64, y0: f64, y1: f64, w1: f64, h1: f64) -> [f64; 8] {
    let c = f64::from(CORNER);
    let map = |t: f64, n: f64, before: f64| -> f64 {
        if t < c {
            4.0 * (before + t)
        } else if t >= n - c {
            4.0 * (before + c) + 4.0 + 4.0 * (t - (n - c))
        } else {
            4.0 * (before + c) + 4.0 * (t - c) / (n - 2.0 * c).max(1.0)
        }
    };
    let [left, top, ..] = SHADOW;
    let (sx0, sx1) = (map(x0, w1, f64::from(left)).max(0.0), map(x1, w1, f64::from(left)).min(f64::from(FIELD_W)));
    let (sy0, sy1) = (map(y0, h1, f64::from(top)).max(0.0), map(y1, h1, f64::from(top)).min(f64::from(FIELD_H)));
    let src = FIELD.bytes();
    let mut sum = [0f64; 8];
    let mut weight = 0.0;
    for y in sy0.floor() as usize..(sy1.ceil() as usize).min(FIELD_H as usize) {
        let wy = (sy1.min(y as f64 + 1.0) - sy0.max(y as f64)).max(0.0);
        for x in sx0.floor() as usize..(sx1.ceil() as usize).min(FIELD_W as usize) {
            let wx = (sx1.min(x as f64 + 1.0) - sx0.max(x as f64)).max(0.0);
            let i = (y * FIELD_W as usize + x) * 8;
            for (k, s) in sum.iter_mut().enumerate() {
                *s += f64::from(src[i + k]) * wx * wy;
            }
            weight += wx * wy;
        }
    }
    if weight <= 0.0 { sum } else { sum.map(|s| s / weight) }
}

/// The coefficients of every frame pixel of `k` at `scale` (kept for the last three windows).
fn kit_coefficients(k: KitWindow, scale: Scale) -> Rc<Vec<Coefficients>> {
    if let Some(c) = KIT.with(|c| c.borrow().iter().find(|(w, q, _)| *w == k && *q == scale.quarters()).map(|(_, _, c)| c.clone())) {
        return c;
    }
    let (ox, oy) = k.origin;
    let (x0, y0) = (scale.at(ox), scale.at(oy));
    // The window's final edges from its own top-left: each corner square 24 1x pixels (on the screen's
    // pixels as the enlarged picture lays them), the middle stretched, the shadow's source beyond the
    // window's last 1x pixel for a last screen pixel only partly covered (its share the silhouette's).
    let axis_edges = |o: i32, n1: i32, after: i32| -> [i32; 5] {
        let full = scale.at(o + n1) - scale.at(o);
        let a = (scale.at(o + CORNER) - scale.at(o)).min(full / 2);
        let b = (scale.at(o + n1) - scale.at(o + n1 - CORNER)).min(full - a);
        [0, a, full - b, full, full + scale.len(after)]
    };
    let [_, _, sr, sb] = SHADOW;
    let cols = super::sliced_axis(&[52, 148, 152, 248, FIELD_W], &axis_edges(ox, k.w, sr));
    let rows = super::sliced_axis(&[48, 144, 148, 244, FIELD_H], &axis_edges(oy, k.h, sb));
    let (wr, hb) = (k.ends.0 - x0, k.ends.1 - y0);
    let (cx, cy, cw, ch) = k.client;
    let at_x = |v: i32| scale.at(ox + v) - x0;
    let at_y = |v: i32| scale.at(oy + v) - y0;
    let (cl, cr, ct, cb) = (at_x(cx), at_x(cx + cw), at_y(cy), at_y(cy + ch));
    // A window with a caption (Windows 7's Taskbar and Start Menu Properties, matched at 1x on the VM:
    // `seven::flyout::paint_around`): from the top's inner lines down to two rows above the client, the
    // caption's glass is the side's glass (one pixel's coefficients, taken whole from the master); the
    // top's two inner lines run just above the client.
    let caption = cy > 8;
    let (gx0, gx1) = (at_x(6), at_x(k.w - 6));
    let lines = at_y(8) - at_y(6);
    let (gy0, gy1) = (at_y(6), ct - lines);
    let src = FIELD.bytes();
    let at = |x: usize, y: usize| &src[(y * FIELD_W as usize + x) * 8..(y * FIELD_W as usize + x) * 8 + 8];
    let mut glass = [0f32; 8];
    for y in CAPTION_GLASS.1..CAPTION_GLASS.1 + 4 {
        for x in CAPTION_GLASS.0..CAPTION_GLASS.0 + 4 {
            for (g, &b) in glass.iter_mut().zip(at(x, y)) {
                *g += f32::from(b) / 16.0;
            }
        }
    }
    let glass = glass.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8);
    let s = f64::from(scale.quarters()) / 4.0;
    let ww = scale.len(k.w);
    // Between whole sizes a final pixel can lie partly in the caption's glass and partly in the field
    // beside it (its left, right and top edges: 6 1x pixels in, where the field without a caption has
    // its inner lines): each part of it from its own, by area (else a faint line of the inner lines
    // would show along the caption's glass). Its place in 1x pixels: from the window's nearer end.
    let (fw, fh) = (scale.at(ox + k.w) - x0, scale.at(oy + k.h) - y0);
    let (w1, cyf) = (f64::from(k.w), f64::from(cy));
    let span = |p: i32, full: i32, n: f64| -> (f64, f64) {
        if 2 * p < full { (f64::from(p) / s, f64::from(p + 1) / s) } else { (n - f64::from(full - p) / s, n - f64::from(full - p - 1) / s) }
    };
    let mixed = |(a0, a1): (f64, f64), (b0, b1): (f64, f64)| -> Option<[u8; 8]> {
        if !caption || b1 <= 6.0 || b0 >= cyf - 2.0 || a1 <= 6.0 || a0 >= w1 - 6.0 {
            return None;
        }
        let across = (a0 < 6.0 && a1 > 6.0) || (a0 < w1 - 6.0 && a1 > w1 - 6.0);
        let down = b0 < 6.0 && b1 > 6.0;
        if !across && !down {
            return None;
        }
        let cuts = |lo: f64, hi: f64, at: &[f64]| {
            let mut e = vec![lo];
            e.extend(at.iter().copied().filter(|&c| c > lo && c < hi));
            e.push(hi);
            e
        };
        let (xs, ys) = (cuts(a0, a1, &[6.0, w1 - 6.0]), cuts(b0, b1, &[6.0, cyf - 2.0]));
        let mut sum = [0f64; 8];
        for x in xs.windows(2) {
            for y in ys.windows(2) {
                let area = (x[1] - x[0]) * (y[1] - y[0]);
                let (mx, my) = ((x[0] + x[1]) / 2.0, (y[0] + y[1]) / 2.0);
                let part = if (6.0..w1 - 6.0).contains(&mx) && (6.0..cyf - 2.0).contains(&my) {
                    glass.map(f64::from)
                } else if (cyf - 2.0..cyf).contains(&my) {
                    // (the top's inner lines just above the client)
                    field_area(x[0], x[1], y[0] - cyf + 8.0, y[1] - cyf + 8.0, w1, f64::from(k.h))
                } else {
                    field_area(x[0], x[1], y[0], y[1], w1, f64::from(k.h))
                };
                for (s, p) in sum.iter_mut().zip(part) {
                    *s += p * area;
                }
            }
        }
        let total = (a1 - a0) * (b1 - b0);
        Some(sum.map(|v| (v / total + 0.5).clamp(0.0, 255.0) as u8))
    };
    let mut out = Vec::new();
    for v in 0..hb {
        let band = band(v, k.h, s);
        for u in 0..wr {
            if (cl..cr).contains(&u) && (ct..cb).contains(&v) {
                continue;
            }
            let in_caption = caption && (gx0..gx1).contains(&u);
            let c = if let Some(c) = mixed(span(u, fw, w1), span(v, fh, f64::from(k.h))) {
                c
            } else if in_caption && (gy0..gy1).contains(&v) {
                glass
            } else {
                // (the top's inner lines just above the client: the field's rows of the top's inner
                // lines, as far above its client)
                let row = if in_caption && (gy1..ct).contains(&v) { v - ct + at_y(8) } else { v };
                let mut c = [0f32; 8];
                for &(j, fj) in &rows[row.clamp(0, rows.len() as i32 - 1) as usize] {
                    let mut across = [0f32; 8];
                    for &(i, fi) in &cols[u.clamp(0, cols.len() as i32 - 1) as usize] {
                        for (a, &b) in across.iter_mut().zip(at(i as usize, j as usize)) {
                            *a += f32::from(b) * fi as f32;
                        }
                    }
                    for (a, b) in c.iter_mut().zip(across) {
                        *a += b * fj as f32;
                    }
                }
                c.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8)
            };
            let side = if 2 * u < ww { u } else { ww - 1 - u };
            let white = 1.0 - (1.0 - 0.75 * glow(side.max(0), v, s)) * (1.0 - band);
            out.push((u, v, c, white));
        }
    }
    let out = Rc::new(out);
    KIT.with(|c| {
        let mut c = c.borrow_mut();
        c.retain(|(w, q, _)| !(*w == k && *q == scale.quarters()));
        c.push((k, scale.quarters(), out.clone()));
        if c.len() > 3 {
            c.remove(0);
        }
    });
    out
}

/// A kit window's whole frame in Windows 7's Aero frame above size 1, drawn at the final size from
/// DWM's frame field (2026-12-17, the person: "Seems like a weird thing to mix after all of that
/// work"; until then only its corners were the field's and the rest its 1x frame enlarged): every
/// pixel of the window `k` outside its client at `scale`, at (x, y) in the picture's final pixels, its
/// straight colour (0xFF alpha byte) and its share. Its sides, bottom, round corners, outer and inner
/// lines are the field's slices (the corners kept, the middle stretched), sampled straight to the
/// final pixels; the caption's glass the side's glass as at 1x; the white glow from the top corners
/// and the band down the frame the 4x pictures at the final pixel; the glass behind it (the 1x glass
/// enlarged smoothly) and DWM's reflection at the screen's own pixels. The share is the field's
/// silhouette (byte C: the window's own round, no shadow: a kit window has none).
pub fn kit_frame(k: KitWindow, scale: Scale, behind: Behind<'_>) -> Vec<(i32, i32, u32, u8)> {
    kit_frame_where(k, scale, behind, None)
}

/// `kit_frame`'s pixels numbered `which` (their places in its list, in its order) alone, made by the
/// same rule from the glass `behind`: equal, byte for byte, to those of `kit_frame` over the same
/// glass (the glass of a moving window made again only where nothing else lies over the frame:
/// `kit_corners::Band`). A number past the list is left out.
pub fn kit_frame_some(k: KitWindow, scale: Scale, behind: Behind<'_>, which: &[u32]) -> Vec<(i32, i32, u32, u8)> {
    kit_frame_where(k, scale, behind, Some(which))
}

fn kit_frame_where(k: KitWindow, scale: Scale, behind: Behind<'_>, which: Option<&[u32]>) -> Vec<(i32, i32, u32, u8)> {
    let coefficients = kit_coefficients(k, scale);
    let (x0, y0) = (scale.at(k.origin.0), scale.at(k.origin.1));
    let (ww, wh) = (scale.len(k.w), scale.len(k.h));
    let (gw, gh) = (behind.glass.width, behind.glass.height);
    let xt = bilinear_taps(ww, gw.max(1), scale);
    let yt = bilinear_taps(wh, gh.max(1), scale);
    let (xs, ys) = (behind.at.0 - 1..behind.at.0 + ww + 2, behind.at.1 - 1..behind.at.1 + wh + 2);
    let reflection = crate::seven::glass::window_reflection_within(behind.at.0 as f32 + ww as f32 / 2.0, 0.9, behind.screen.0, behind.screen.1, xs, ys);
    let chosen: Box<dyn Iterator<Item = &Coefficients>> = match which {
        None => Box::new(coefficients.iter()),
        Some(which) => Box::new(which.iter().filter_map(|&i| coefficients.get(i as usize))),
    };
    chosen
        .map(|&(u, v, c, white)| {
            let (g0, a0, g1, a1, lit, cover) = (c[1], c[2], c[3], c[4], c[5], c[6]);
            let gl = if gw <= 0 || gh <= 0 {
                0xFF00_0000
            } else {
                let ((xa, xb, tx), (ya, yb, ty)) = (xt[u.clamp(0, ww - 1) as usize], yt[v.clamp(0, wh - 1) as usize]);
                let row = |j: usize| &behind.glass.pixels[j * gw as usize..(j + 1) * gw as usize];
                lerp(lerp(row(ya)[xa], row(ya)[xb], tx), lerp(row(yb)[xa], row(yb)[xb], tx), ty)
            };
            let (grey, ra) = reflection(behind.at.0 + u, behind.at.1 + v);
            // (over black, then straight: the share is the silhouette's)
            let ch = |sh: u32| -> u32 {
                let g = ((gl >> sh) & 255) as f32;
                let r = g * (1.0 - ra) + grey;
                let v = f32::from(g0) * g / 255.0 + f32::from(a0) + (f32::from(g1) * r / 255.0 + f32::from(a1)) * (1.0 - white) + f32::from(lit) * white;
                let v = (v + 0.5).min(f32::from(cover));
                if cover == 0 { 0 } else { ((v * 255.0 / f32::from(cover) + 0.5) as u32).min(255) }
            };
            (u + x0, v + y0, 0xFF00_0000 | ch(16) << 16 | ch(8) << 8 | ch(0), cover)
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fb::Rect;

    #[test]
    #[ignore = "timing probe"]
    fn kit_frame_parts_cost() {
        let s = Scale::whole(2);
        let k = KitWindow { w: 640, h: 400, client: (8, 90, 624, 302), origin: (0, 0), ends: (1280, 800) };
        let glass = Framebuffer::new(640, 400, 0xFF33_6699);
        let behind = Behind { glass: &glass, at: (300, 200), screen: (2560, 1440) };
        let t = std::time::Instant::now();
        let c = kit_coefficients(k, s);
        eprintln!("coefficients {:?} ({})", t.elapsed(), c.len());
        let t = std::time::Instant::now();
        let c = kit_coefficients(k, s);
        eprintln!("coefficients again {:?}", t.elapsed());
        let t = std::time::Instant::now();
        let _ = crate::seven::glass::window_reflection_within(1.0, 0.9, 2560, 1440, 0..1300, 0..900);
        eprintln!("reflection {:?}", t.elapsed());
        let t = std::time::Instant::now();
        let n = kit_frame(k, s, behind).len();
        eprintln!("kit_frame {:?} ({n})", t.elapsed());
        let which: Vec<u32> = (0..c.len() as u32).collect();
        let t = std::time::Instant::now();
        let n = kit_frame_some(k, s, behind, &which).len();
        eprintln!("kit_frame_some {:?} ({n})", t.elapsed());
    }

    /// The art's sizes; the field's corner is the shadow (all background), its middle the client.
    #[test]
    fn the_material_is_as_the_hand_off_says() {
        assert_eq!(FIELD.bytes().len(), 316 * 320 * 8);
        assert_eq!(GLOW.bytes().len(), 912 * 700);
        assert_eq!(BAND.bytes().len(), 472);
        let at = |x: i32, y: i32| &FIELD.bytes()[((y * FIELD_W + x) * 8) as usize..((y * FIELD_W + x) * 8 + 8) as usize];
        assert_eq!(at(0, 0)[0], 255, "the far corner lets the background through");
        assert_eq!(at(150, 146)[7], 255, "the middle is the client");
        assert_eq!(at(150, 146)[0], 0);
    }

    /// At every quarter size the picture is as large as the window with its shadow (`shadow`), the
    /// face shows in the client, the shadow's corner is see-through and the frame's lines are there.
    #[test]
    fn the_frame_lies_round_the_face_at_every_size() {
        let (w1, h1) = (113, 105);
        let glass = Framebuffer::new(w1, h1, 0xFF00_2761);
        for q in 5..=16 {
            let s = Scale::from_quarters(q);
            let face = Framebuffer::new(s.len(w1), s.len(h1), 0xFFFF_0000);
            let (pic, shares) = paint(w1, h1, s, &face, Behind { glass: &glass, at: (1000, 600), screen: (1920, 1080) });
            let [l, t, r, b] = shadow(s);
            assert_eq!((pic.width, pic.height), (l + s.len(w1) + r, t + s.len(h1) + b), "q {q}");
            assert_eq!(shares[0], 0, "q {q}: the shadow's outer corner");
            let (cx, cy) = (l + s.len(w1) / 2, t + s.len(h1) / 2);
            assert_eq!((pic.get(cx, cy), shares[(cy * pic.width + cx) as usize]), (0xFFFF_0000, 255), "q {q}: the client");
            // Across the frame at the middle row: opaque, and not the face (the frame's glass).
            let edge = pic.get(l + s.len(4), cy);
            assert_ne!(edge, 0xFFFF_0000, "q {q}");
            assert_eq!(shares[(cy * pic.width + l + s.len(4)) as usize], 255, "q {q}");
        }
    }

    /// The same window over the same glass with another face: the picture drawn again only where the
    /// client reaches equals the whole drawing.
    #[test]
    fn drawing_only_the_client_again_is_the_whole_drawing() {
        let (w1, h1) = (68 + 16, 289 + 16);
        let mut glass = Framebuffer::new(w1, h1, 0);
        for (i, p) in glass.pixels.iter_mut().enumerate() {
            *p = 0xFF00_0000 | ((i as u32).wrapping_mul(2_654_435_761) & 0x00FF_FFFF);
        }
        for q in [6, 8, 13] {
            let s = Scale::from_quarters(q);
            let behind = Behind { glass: &glass, at: (500, 300), screen: (1920, 1080) };
            let first = Framebuffer::new(s.len(w1), s.len(h1), 0xFF11_2233);
            let mut second = first.clone();
            for (i, p) in second.pixels.iter_mut().enumerate() {
                *p = 0xFF00_0000 | (i as u32 * 7919) & 0xFF_FFFF;
            }
            forget();
            paint(w1, h1, s, &first, behind);
            let again = paint(w1, h1, s, &second, behind);
            forget();
            let whole = paint(w1, h1, s, &second, behind);
            assert!(again == whole, "q {q}");
        }
    }

    /// A kit window `w1` x `h1` with Windows 7's caption client (8 in, 30 down) at `origin` in a picture
    /// that ends with it.
    fn kit_window(w1: i32, h1: i32, origin: (i32, i32), s: Scale) -> KitWindow {
        KitWindow { w: w1, h: h1, client: (8, 30, w1 - 16, h1 - 38), origin, ends: (s.len(origin.0 + w1), s.len(origin.1 + h1)) }
    }

    /// The field's coefficients over the source rectangle [x0, x1) x [y0, y1) (the master's pixels,
    /// fractional), each source pixel weighted by the part of it inside: an area sampler of its own,
    /// for comparison with the slices' taps.
    fn area(x0: f64, x1: f64, y0: f64, y1: f64) -> [f64; 8] {
        let src = FIELD.bytes();
        let mut sum = [0f64; 8];
        let mut weight = 0.0;
        for y in y0.floor() as usize..(y1.ceil() as usize).min(FIELD_H as usize) {
            let wy = (y1.min(y as f64 + 1.0) - y0.max(y as f64)).max(0.0);
            for x in x0.floor() as usize..(x1.ceil() as usize).min(FIELD_W as usize) {
                let wx = (x1.min(x as f64 + 1.0) - x0.max(x as f64)).max(0.0);
                let i = (y * FIELD_W as usize + x) * 8;
                for (k, s) in sum.iter_mut().enumerate() {
                    *s += f64::from(src[i + k]) * wx * wy;
                }
                weight += wx * wy;
            }
        }
        sum.map(|s| s / weight)
    }

    /// A kit window's whole frame is the field sampled at its final pixels: in each corner square
    /// (the round, the outer and inner lines) every pixel's coefficients are the area of the master
    /// its pixel covers (within one unit), along the sides between the corners the master's middle;
    /// the client is left out, every other pixel of the window is there once; outside the round it is
    /// see-through, inside it opaque, its edge partly; the caption's glass is one pixel of the side's
    /// glass; a last screen pixel partly past the window takes the silhouette's share there.
    #[test]
    fn a_kit_window_s_frame_is_the_field_sampled_at_its_pixels() {
        let (w1, h1) = (301, 203);
        let src = FIELD.bytes();
        // (the master's middle rows and columns are one row and one column repeated)
        for x in 0..FIELD_W as usize {
            for y in 144..148 {
                assert_eq!(src[(y * FIELD_W as usize + x) * 8..][..8], src[(144 * FIELD_W as usize + x) * 8..][..8]);
            }
        }
        for y in 0..FIELD_H as usize {
            for x in 148..152 {
                assert_eq!(src[(y * FIELD_W as usize + x) * 8..][..8], src[(y * FIELD_W as usize + 148) * 8..][..8]);
            }
        }
        for q in [5, 6, 7, 8, 12] {
            let s = Scale::from_quarters(q);
            let f = s.quarters() as f64 / 4.0;
            for origin in [(0, 0), (3, 1)] {
                let k = kit_window(w1, h1, origin, s);
                let c = kit_coefficients(k, s);
                let (x0, y0) = (s.at(origin.0), s.at(origin.1));
                let (wr, hb) = (k.ends.0 - x0, k.ends.1 - y0);
                let client = Rect::new(s.at(origin.0 + 8) - x0, s.at(origin.1 + 30) - y0, s.at(origin.0 + w1 - 8) - s.at(origin.0 + 8), s.at(origin.1 + h1 - 8) - s.at(origin.1 + 30));
                assert_eq!(c.len() as i32, wr * hb - client.w * client.h, "q {q}: every frame pixel once");
                let full = (s.at(origin.0 + w1) - x0, s.at(origin.1 + h1) - y0);
                let corner = s.at(origin.0 + 24) - x0;
                assert_eq!(corner, 6 * q, "q {q}: the corner square on whole pixels");
                let mut checked = 0;
                for &(u, v, coef, _) in c.iter() {
                    assert!(!client.contains(u, v));
                    // The source span of a final pixel along an axis: in the first corner square
                    // 4 / f source pixels from the window's edge (source 52 or 48), in the last from the
                    // last square's start; in the middle the master's middle row or column.
                    let span = |p: i32, n: i32, start: f64| -> Option<(f64, f64)> {
                        if p < corner {
                            Some((start + f64::from(p) * 4.0 / f, start + f64::from(p + 1) * 4.0 / f))
                        } else if p >= n - corner && p < n {
                            let e = f64::from(p - (n - corner));
                            Some((start + 100.0 + e * 4.0 / f, start + 100.0 + (e + 1.0) * 4.0 / f))
                        } else if p < n {
                            Some((start + 96.0, start + 100.0))
                        } else {
                            None
                        }
                    };
                    // (the caption's rows are laid from other rows, and a pixel partly in its glass
                    // partly from it: their own checks below and in `the_caption_s_glass_has_no_line_round_it`)
                    let caption = v >= s.at(origin.1 + 6) - y0 - 1 && v < client.y && u >= s.at(origin.0 + 6) - x0 - 1 && u <= s.at(origin.0 + w1 - 6) - x0;
                    if caption {
                        continue;
                    }
                    let (Some((sx0, sx1)), Some((sy0, sy1))) = (span(u, full.0, 52.0), span(v, full.1, 48.0)) else { continue };
                    let want = area(sx0, sx1, sy0, sy1);
                    for k in 0..8 {
                        assert!((f64::from(coef[k]) - want[k]).abs() <= 1.0, "q {q} {origin:?} ({u}, {v}) byte {k}: {} against the master's {:.2}", coef[k], want[k]);
                    }
                    checked += 1;
                }
                assert!(checked > 1000, "q {q}: {checked}");
                let share = |u: i32, v: i32| c.iter().find(|p| (p.0, p.1) == (u, v)).map(|p| p.2[6]);
                assert_eq!(share(0, 0), Some(0), "q {q}: outside the round");
                assert_eq!(share(s.len(5), s.len(5)), Some(255), "q {q}: inside the round");
                assert!(c.iter().any(|p| p.2[6] > 0 && p.2[6] < 255), "q {q}: a soft edge");
                // The caption's glass between the title's row and the client: the side's one pixel.
                let glass = area(68.0, 72.0, 88.0, 92.0).map(|v| (v + 0.5) as u8);
                assert_eq!(c.iter().find(|p| (p.0, p.1) == (full.0 / 2, s.len(15))).map(|p| p.2), Some(glass), "q {q}");
                // A last column past the window's edge (between whole sizes): the silhouette's share there.
                if wr > full.0 {
                    let edge = share(wr - 1, full.1 / 2).unwrap();
                    assert!(edge < 255, "q {q}: the last screen column partly covered, share {edge}");
                }
            }
        }
    }

    /// Between whole sizes the caption's glass meets the field beside it and above it with no line:
    /// a final pixel partly in the glass, partly beside it, is each part's by area, so across the
    /// caption's left and right edges (6 1x pixels in) and down across its top edge no coefficient
    /// rises above or falls below both its neighbours (a faint line of the inner lines the caption
    /// covers would).
    #[test]
    fn the_caption_s_glass_has_no_line_round_it() {
        let (w1, h1) = (301, 203);
        for q in [5, 6, 7, 8, 12] {
            let s = Scale::from_quarters(q);
            let k = kit_window(w1, h1, (0, 0), s);
            let c = kit_coefficients(k, s);
            let at = |u: i32, v: i32| c.iter().find(|p| (p.0, p.1) == (u, v)).map(|p| p.2).unwrap();
            let bump = |a: [u8; 8], b: [u8; 8], m: [u8; 8]| {
                (0..8).any(|i| u16::from(m[i]) > u16::from(a[i].max(b[i])) + 1 || u16::from(m[i]) + 1 < u16::from(a[i].min(b[i])))
            };
            for v in [s.at(12), s.at(18)] {
                for e in [s.at(6), s.at(w1 - 6)] {
                    for u in e - 2..e + 2 {
                        assert!(!bump(at(u - 1, v), at(u + 1, v), at(u, v)), "q {q} ({u}, {v}): {:?} between {:?} and {:?}", at(u, v), at(u - 1, v), at(u + 1, v));
                    }
                }
            }
            for u in [s.at(60), s.at(150)] {
                let e = s.at(6);
                for v in e - 1..e + 2 {
                    assert!(!bump(at(u, v - 1), at(u, v + 1), at(u, v)), "q {q} ({u}, {v}): {:?} between {:?} and {:?}", at(u, v), at(u, v - 1), at(u, v + 1));
                }
            }
        }
    }

    /// The band rises from row 7 to its end at (h + 11) / 4 and is gone two rows under it.
    #[test]
    fn the_band_follows_the_one_x_rule() {
        for (h1, s) in [(105, 2.0), (250, 1.5), (100, 4.0)] {
            let end = f64::from((h1 + 11) / 4);
            let at = |v1: f64| band(((v1 + 0.5) * s - 0.5).round() as i32, h1, s);
            assert_eq!(at(5.0), 0.0);
            assert!(at(end - 2.0) > 0.6, "{h1} {s}");
            assert_eq!(at(end + 4.0), 0.0);
        }
    }
}
