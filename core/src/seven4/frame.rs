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

/// The four round corners of a window `w1` x `h1` (1x, frame included) in this frame at `scale`, as
/// a kit window in Windows 7's Aero frame shows them above size 1 (2026-12-17, the person's enlarged
/// corner: "a staircase"): each pixel of an L round each corner (seven 1x pixels along the edge, six
/// across it: the whole round and its outer lines, none of the caption's glass or the inner lines a
/// caption window lays elsewhere), at (x, y) in the window's final pixels, its colour over black
/// (0xFF alpha byte) and its share: the master's own silhouette (byte C), so what lies outside the
/// round is what is behind the window, the edge blended with it. The shadow is left out (a kit window
/// has none); the colour is the field's at that pixel as `draw` gives it, no more than its share.
pub fn corners(w1: i32, h1: i32, scale: Scale, behind: Behind<'_>) -> Vec<(i32, i32, u32, u8)> {
    corners_with_glass(w1, h1, scale, behind).into_iter().map(|(x, y, c, cover, _)| (x, y, c, cover)).collect()
}

/// `corners`, each pixel with the glass's share of its colour as well (the field's G0 and G1 bytes
/// together: 0 on the frame's dark lines, near 255 in its glass).
pub fn corners_with_glass(w1: i32, h1: i32, scale: Scale, behind: Behind<'_>) -> Vec<(i32, i32, u32, u8, u8)> {
    let [l, t, r, b] = SHADOW;
    let xs = edges(w1, l, r, scale);
    let ys = edges(h1, t, b, scale);
    let cols = super::sliced_axis(&[0, 148, 152, FIELD_W], &xs);
    let rows = super::sliced_axis(&[0, 144, 148, FIELD_H], &ys);
    let [sl, st, ..] = shadow(scale);
    let (ww, wh) = (scale.len(w1), scale.len(h1));
    let s = f64::from(scale.quarters()) / 4.0;
    let (gw, gh) = (behind.glass.width, behind.glass.height);
    let xt = bilinear_taps(ww, gw.max(1), scale);
    let yt = bilinear_taps(wh, gh.max(1), scale);
    let reflection = crate::seven::glass::window_reflection(behind.at.0 as f32 + ww as f32 / 2.0, 0.9, behind.screen.0, behind.screen.1);
    let src = FIELD.bytes();
    // A final column or row's distance into its corner's L, in 1x pixels counted on the screen's
    // pixels as the enlarged picture lays them (`Scale::at`): under 6, 6, or more.
    let depth = |p: i32, n1: i32| -> i32 {
        let near = if p < scale.at(n1 / 2) { (0..7).find(|&k| p < scale.at(k + 1)) } else { (0..7).find(|&k| p >= scale.at(n1 - k - 1)) };
        near.unwrap_or(7)
    };
    let mut out = Vec::new();
    for v in 0..wh {
        let dv = depth(v, h1);
        if dv >= 7 {
            continue;
        }
        for u in 0..ww {
            let du = depth(u, w1);
            if du >= 7 || (du == 6 && dv == 6) {
                continue;
            }
            let (x, y) = ((u + sl) as usize, (v + st) as usize);
            let mut c = [0f32; 8];
            for &(j, fj) in &rows[y] {
                let line = &src[j as usize * FIELD_W as usize * 8..(j as usize + 1) * FIELD_W as usize * 8];
                let mut across = [0f32; 8];
                for &(i, fi) in &cols[x] {
                    for (k, a) in across.iter_mut().enumerate() {
                        *a += f32::from(line[i as usize * 8 + k]) * fi as f32;
                    }
                }
                for (k, a) in c.iter_mut().enumerate() {
                    *a += across[k] * fj as f32;
                }
            }
            let c = c.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8);
            let (g0, a0, g1, a1, lit, cover) = (c[1], c[2], c[3], c[4], c[5], c[6]);
            let gl = if gw <= 0 || gh <= 0 {
                0xFF00_0000
            } else {
                let ((x0, x1, tx), (y0, y1, ty)) = (xt[u as usize], yt[v as usize]);
                let row = |j: usize| &behind.glass.pixels[j * gw as usize..(j + 1) * gw as usize];
                lerp(lerp(row(y0)[x0], row(y0)[x1], tx), lerp(row(y1)[x0], row(y1)[x1], tx), ty)
            };
            let (grey, ra) = reflection(behind.at.0 + u, behind.at.1 + v);
            let side = if 2 * u < ww { u } else { ww - 1 - u };
            let white = 1.0 - (1.0 - 0.75 * glow(side, v, s)) * (1.0 - band(v, h1, s));
            let ch = |sh: u32| -> u32 {
                let g = ((gl >> sh) & 255) as f32;
                let r = g * (1.0 - ra) + grey;
                let v = f32::from(g0) * g / 255.0 + f32::from(a0) + (f32::from(g1) * r / 255.0 + f32::from(a1)) * (1.0 - white) + f32::from(lit) * white;
                ((v + 0.5) as u32).min(u32::from(cover))
            };
            out.push((u, v, 0xFF00_0000 | ch(16) << 16 | ch(8) << 8 | ch(0), cover, g0.saturating_add(g1)));
        }
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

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

    /// A kit window's corners are the field's own: the same coefficients as the whole field gives at
    /// those pixels (sampled the same way), see-through outside the round, opaque inside it, partly
    /// see-through on its edge; nothing outside the four corners.
    #[test]
    fn a_window_s_corners_are_the_field_s_own() {
        let (w1, h1) = (300, 200);
        let glass = Framebuffer::new(w1, h1, 0xFF6F_8DB4);
        for q in [5, 6, 7, 8, 12] {
            let s = Scale::from_quarters(q);
            let behind = Behind { glass: &glass, at: (100, 100), screen: (1920, 1080) };
            let corners = corners(w1, h1, s, behind);
            let f = field(w1, h1, s);
            let [sl, st, ..] = shadow(s);
            let (ww, wh) = (s.len(w1), s.len(h1));
            assert!(corners.iter().all(|c| (0..ww).contains(&c.0) && (0..wh).contains(&c.1)));
            for &(x, y, over_black, cover) in &corners {
                let i = (((y + st) * f.w + x + sl) * 8) as usize;
                assert_eq!(cover, f.data[i + 6], "q {q} ({x}, {y}): the silhouette's share");
                assert!(over_black >> 24 == 0xFF && [16, 8, 0].iter().all(|sh| (over_black >> sh) & 255 <= u32::from(cover)));
            }
            let at = |x: i32, y: i32| corners.iter().find(|c| (c.0, c.1) == (x, y)).map(|c| c.3);
            for (x, y) in [(0, 0), (ww - 1, 0), (0, wh - 1), (ww - 1, wh - 1)] {
                assert_eq!(at(x, y), Some(0), "q {q}: the outermost pixel ({x}, {y}) is see-through");
            }
            assert_eq!(at(s.at(5), s.at(5)), Some(255), "q {q}: inside the round");
            assert!(corners.iter().any(|c| c.3 > 0 && c.3 < 255), "q {q}: a soft edge");
            assert_eq!(at(ww / 2, 0), None, "q {q}: the top's middle is not a corner's");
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
