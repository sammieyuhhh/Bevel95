//! Aero Peek's sheets above size 1 from the hand-off's new material (stage 5, 2026-12-15): the
//! sheet's outline, shadow and fractional silhouette a pixel times the size, as Windows 7 drew them
//! at its larger DPIs, instead of the 96 DPI sheet at every size (`seven::peek`, which stays for
//! size 1 and the exact way).
//!
//! `seven4/peek-sheet`: 316 x 640 (the inactive sheet, then the active one), four times the 1x
//! nine-grid of 79 x 80, four bytes a pixel: P the premultiplied grey of the outline and shadow, A its
//! alpha, C the rounded window's coverage, L the coverage of the lit area just inside the dark rim.
//! Each byte resampled to the final size by itself (`super::sliced_axis`: the corners and shadow
//! kept, the middle one column wide, then repeated across the sheet as the 1x nine-grid does).
//!
//! Composed as the hand-off's `material.cjs` (`peek`): DWM's reflection once over the union of the
//! sheets, weighted by their coverage; then each sheet, the back one first: `out = P + T bg + (255 -
//! bg) g lit`, T = 1 - A, lit = L less the rim's own opacity where the window is wholly covered
//! (`exterior = A - opacity (C - L)`, the opacity 153 inactive, 204 active), at most T; g the nearer
//! top corner's glow (`seven4/dwm-glow-34`) at 0.375 inactive, 0.75 active, none maximized. As a
//! layered window takes it: the colour `P + 255 g lit` over black and the share `1 - (T - g lit)`.

use std::cell::RefCell;
use std::rc::Rc;

use crate::art::{Look, Pic};
use crate::fb::{Framebuffer, Rect};
use crate::scale::Scale;
use crate::seven::peek::Sheet;

const SHEETS: Pic = crate::art::pic_exactly::<{ 316 * 640 * 4 }>("seven4/peek-sheet", Look::Win7);
const W4: i32 = 316;
const H4: i32 = 320;
const MARGIN: [i32; 4] = [13, 12, 17, 19];
const CORNER: i32 = 24;
const OPACITY: [f32; 2] = [153.0, 204.0];
const GLOW: Pic = crate::art::pic_exactly::<{ 912 * 700 }>("seven4/dwm-glow-34", Look::Win7);
const GLOW_W: i32 = 912;
const GLOW_H: i32 = 700;

/// A sheet's field at the final size with its middle one pixel each way: `w` x `h`, four bytes a
/// pixel; `left` and `top` its fixed spans before the middle (shadow and corner).
struct Small {
    w: i32,
    h: i32,
    left: i32,
    top: i32,
    data: Vec<u8>,
}

/// A small field kept: for the active sheet or not, at a size in quarters.
type Kept = ((bool, i32), Rc<Small>);

thread_local! {
    static SMALL: RefCell<Vec<Kept>> = const { RefCell::new(Vec::new()) };
}

fn small(active: bool, scale: Scale) -> Rc<Small> {
    let key = (active, scale.quarters());
    if let Some(s) = SMALL.with(|c| c.borrow().iter().find(|(k, _)| *k == key).map(|(_, s)| s.clone())) {
        return s;
    }
    let [l, t, r, b] = MARGIN.map(|m| scale.len(m));
    let c = scale.len(CORNER);
    let xs = [0, l + c, l + c + 1, l + 2 * c + 1 + r];
    let ys = [0, t + c, t + c + 1, t + 2 * c + 1 + b];
    let cols = super::sliced_axis(&[0, 148, 152, W4], &xs);
    let rows = super::sliced_axis(&[0, 144, 148, H4], &ys);
    let src = &SHEETS.bytes()[if active { (W4 * H4 * 4) as usize } else { 0 }..];
    let (w, h) = (xs[3], ys[3]);
    let mut across = vec![[0f32; 4]; (H4 * w) as usize];
    for y in 0..H4 as usize {
        for (x, taps) in cols.iter().enumerate() {
            let mut p = [0f32; 4];
            for &(i, f) in taps {
                let at = (y * W4 as usize + i as usize) * 4;
                for (k, v) in p.iter_mut().enumerate() {
                    *v += f32::from(src[at + k]) * f as f32;
                }
            }
            across[y * w as usize + x] = p;
        }
    }
    let mut data = Vec::with_capacity((w * h * 4) as usize);
    for taps in &rows {
        for x in 0..w as usize {
            let mut p = [0f32; 4];
            for &(j, f) in taps {
                let c = across[j as usize * w as usize + x];
                for (k, v) in p.iter_mut().enumerate() {
                    *v += c[k] * f as f32;
                }
            }
            data.extend(p.map(|v| (v + 0.5).clamp(0.0, 255.0) as u8));
        }
    }
    let s = Rc::new(Small { w, h, left: l + c, top: t + c, data });
    SMALL.with(|cache| {
        let mut cache = cache.borrow_mut();
        cache.push((key, s.clone()));
        if cache.len() > 4 {
            cache.remove(0);
        }
    });
    s
}

/// Where a sheet's column or row `v` (from the shadow's outer edge, the sheet's own `n` long with its
/// shadow) is in the small field (`fixed` before the middle, `n_small` long): the fixed spans as
/// they are, the middle's one pixel for everything between (a sheet shorter than its corners keeps
/// the first one whole, as the 1x nine-grid does).
fn grid(v: i32, fixed: i32, n: i32, n_small: i32) -> i32 {
    if v < fixed {
        v
    } else if v >= n - (n_small - fixed - 1) {
        v - n + n_small
    } else {
        fixed
    }
}

fn glow(u: i32, v: i32, s: f64) -> f32 {
    let g = GLOW.bytes();
    let (fx, fy) = ((f64::from(u) + 0.5) * 4.0 / s - 0.5, (f64::from(v) + 0.5) * 4.0 / s - 0.5);
    if fx > f64::from(GLOW_W) - 0.5 || fy > f64::from(GLOW_H) - 0.5 || u < 0 || v < 0 {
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

/// The sheets of `sheets` (back to front, screen pixels) at `scale` over the region `at` of the
/// screen, the reflection stretched over the monitor `screen`: the picture over black and each
/// pixel's share, as a layered window takes them (as `seven::peek::paint`).
pub fn paint(at: Rect, screen: Rect, sheets: &[Sheet], scale: Scale) -> (Framebuffer, Vec<u8>) {
    let (w, h) = (at.w.max(0), at.h.max(0));
    let n = (w * h) as usize;
    let s = f64::from(scale.quarters()) / 4.0;
    let [ml, mt, mr, mb] = MARGIN.map(|m| scale.len(m));
    // Each sheet's region with its shadow on the screen, clipped to `at`, and its small field.
    let placed: Vec<(Sheet, Rect, Rc<Small>)> = sheets.iter().map(|sh| (*sh, Rect::new(sh.rect.x - ml, sh.rect.y - mt, sh.rect.w + ml + mr, sh.rect.h + mt + mb), small(sh.active, scale))).collect();
    let cell = |f: &Small, r: Rect, x: i32, y: i32| -> [u8; 4] {
        let (u, v) = (grid(x - r.x, f.left, r.w, f.w), grid(y - r.y, f.top, r.h, f.h));
        let i = ((v * f.w + u) * 4) as usize;
        [f.data[i], f.data[i + 1], f.data[i + 2], f.data[i + 3]]
    };
    let clip = |r: Rect| (r.x.max(at.x), r.y.max(at.y), r.right().min(at.right()), r.bottom().min(at.bottom()));
    // The reflection once, by the union's coverage.
    let mut cover = vec![0u8; n];
    for (_, r, f) in &placed {
        let (x0, y0, x1, y1) = clip(*r);
        for y in y0..y1 {
            for x in x0..x1 {
                let c = cell(f, *r, x, y)[2];
                let i = ((y - at.y) * w + (x - at.x)) as usize;
                cover[i] = cover[i].max(c);
            }
        }
    }
    let (mut p, mut a) = (vec![0f32; n], vec![0f32; n]);
    for (i, &c) in cover.iter().enumerate().filter(|&(_, &c)| c > 0) {
        let (x, y) = (at.x + i as i32 % w.max(1) - screen.x, at.y + i as i32 / w.max(1) - screen.y);
        let (grey, alpha) = crate::seven::glass::reflection_texel(x, y, screen.w, screen.h);
        a[i] = f32::from(alpha) / 255.0 * f32::from(c) / 255.0;
        p[i] = f32::from(grey) * a[i];
    }
    for (sh, r, f) in &placed {
        let share = if sh.maximized { 0.0 } else if sh.active { 0.75 } else { 0.375 };
        let opacity = OPACITY[usize::from(sh.active)] / 255.0;
        let (x0, y0, x1, y1) = clip(*r);
        for y in y0..y1 {
            let v = y - sh.rect.y;
            for x in x0..x1 {
                let [pg, al, co, li] = cell(f, *r, x, y);
                let (pa, cv, lv) = (f32::from(al) / 255.0, f32::from(co) / 255.0, f32::from(li) / 255.0);
                let t = (1.0 - pa).max(0.0);
                let exterior = (pa - opacity * (cv - lv)).clamp(0.0, 1.0);
                // (the rim's own opacity counted only where the window is wholly covered)
                let rim = if co == 255 { exterior } else { 0.0 };
                let lit = (lv - rim).max(0.0).min(t);
                let u = x - sh.rect.x;
                let g = if share > 0.0 && lit > 0.0 && (0..sh.rect.w).contains(&u) {
                    let side = if 2 * u < sh.rect.w { u } else { sh.rect.w - 1 - u };
                    share * glow(side, v, s)
                } else {
                    0.0
                };
                if pg == 0 && al == 0 && g == 0.0 {
                    continue;
                }
                let i = ((y - at.y) * w + (x - at.x)) as usize;
                let colour = f32::from(pg) + 255.0 * g * lit;
                let through = t - g * lit;
                p[i] = colour + through * p[i];
                a[i] = 1.0 - through * (1.0 - a[i]);
            }
        }
    }
    let over_black = Framebuffer { width: w, height: h, pixels: p.iter().map(|&g| 0xFF00_0000 | (0x01_0101 * ((g + 0.5) as u32).min(255))).collect() };
    let coverage = a.iter().map(|&a| ((a * 255.0 + 0.5) as u32).min(255) as u8).collect();
    (over_black, coverage)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_material_is_as_the_hand_off_says() {
        assert_eq!(SHEETS.bytes().len(), 316 * 640 * 4);
        // The middle of either sheet: no outline, the window wholly covered and lit.
        for state in 0..2 {
            let i = ((state * H4 * W4 + 146 * W4 + 150) * 4) as usize;
            assert_eq!(&SHEETS.bytes()[i..i + 4], &[0, 0, 255, 255]);
        }
    }

    /// A sheet at every quarter size: its outline as thick as the size, the corners of its shadow
    /// see-through far out, the inside only the reflection and the glow.
    #[test]
    fn a_sheet_is_drawn_at_every_size() {
        let screen = Rect::new(0, 0, 1600, 1000);
        let sheet = Sheet { rect: Rect::new(300, 200, 700, 500), active: true, maximized: false };
        for q in 5..=16 {
            let scale = Scale::from_quarters(q);
            let (pic, cov) = paint(screen, screen, &[sheet], scale);
            assert_eq!((pic.width, pic.height), (1600, 1000));
            assert_eq!(cov[(100 * 1600 + 100) as usize], 0, "far outside");
            // Across the left edge at the middle row: some opaque outline pixel.
            let row = 450;
            let outline = (300 - scale.len(2)..300 + scale.len(3)).any(|x| cov[(row * 1600 + x) as usize] > 150);
            assert!(outline, "q {q}");
        }
    }

    /// A sheet narrower than its two corners keeps them (no panic, the field read inside).
    #[test]
    fn a_small_sheet_keeps_its_corners() {
        let screen = Rect::new(0, 0, 400, 300);
        let sheet = Sheet { rect: Rect::new(100, 100, 30, 20), active: false, maximized: false };
        let (_, cov) = paint(screen, screen, &[sheet], Scale::from_quarters(8));
        assert!(cov.iter().any(|&c| c > 0));
    }
}
