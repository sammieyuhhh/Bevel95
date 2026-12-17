//! The 7 style above size 1 drawn sharp from its masters (2026-12-15, the person's decision: "at
//! every size the 7 style keeps the 100% layout and proportions, scaled, and is drawn sharp from the
//! HD masters, as XP is from its 4x masters"): the masters are Bevel95's own, drawn new for Bevel95
//! from Windows 7's 100% pictures (`art` keys `seven4/...`, four times their 1x picture, the orb eight
//! times), kept in the shared art file.
//!
//! This module holds the tools every surface shares:
//! - [`sample`]: a premultiplied picture resampled to a size, axis by axis: by area on an axis that
//!   shrinks, bilinear with the pixels' centres aligned on one that grows, an exact copy on one that
//!   keeps its size; never a colour above its alpha.
//! - [`nine_slice`]: a frame laid into a rectangle given in 1x pixels at a size: BOTH edges of every
//!   slice are put on the screen's pixels first (`Scale::at`), then each slice is sampled straight
//!   from its part of the master into its own rectangle, so no slice leaves a gap or repeats a
//!   column at any quarter size and any place.
//! - [`orb`]: the Start orb from its 8x strip (limited Lanczos 3).
//! - [`bar`]: the taskbar and the orb, Aero and Basic (stage 2).
//! - [`menu`]: the Start menu (stage 3).
//! - [`popup`]: popup menus, a stack's list and tooltips (stage 4).
//! - [`frame`]: DWM's glass frame from the new 8-coefficient material; [`flyout`]: the box of hidden
//!   icons and the Jump List; [`peek`]: Aero Peek's sheets (stage 5).
//! - [`volume`], [`network`], [`icons`]: the flyouts and the bar's notification pictures (stage 6).
//! - [`preview`]: the previews of a button's windows (stage 7).

pub mod bar;
pub mod flyout;
pub mod frame;
pub mod icons;
pub mod menu;
pub mod network;
pub mod orb;
pub mod peek;
pub mod popup;
pub mod preview;
pub mod volume;

use crate::fb::Rect;
use crate::scale::Scale;

/// A premultiplied picture in the framebuffer's form (0xAARRGGBB, colour already times alpha).
#[derive(Clone, Debug, PartialEq, Eq, Default)]
pub struct Pm {
    pub w: i32,
    pub h: i32,
    pub px: Vec<u32>,
}

impl Pm {
    /// A see-through picture `w` x `h`.
    pub fn clear(w: i32, h: i32) -> Pm {
        Pm { w: w.max(0), h: h.max(0), px: vec![0; (w.max(0) * h.max(0)) as usize] }
    }

    /// The pixel at (x, y), see-through outside.
    pub fn get(&self, x: i32, y: i32) -> u32 {
        if x < 0 || y < 0 || x >= self.w || y >= self.h { 0 } else { self.px[(y * self.w + x) as usize] }
    }

    /// The bytes it takes (for a cache's bound).
    pub fn bytes(&self) -> usize {
        self.px.len() * 4
    }
}

/// A rectangle of a master: `bytes` premultiplied RGBA8, `w` wide; the part (x, y, w, h).
#[derive(Clone, Copy, Debug)]
pub struct Source<'a> {
    pub bytes: &'a [u8],
    pub stride: i32,
    pub part: Rect,
}

impl Source<'_> {
    fn rgba(&self, x: i32, y: i32) -> [f64; 4] {
        let i = (((self.part.y + y) * self.stride + self.part.x + x) * 4) as usize;
        let b = &self.bytes[i..i + 4];
        [f64::from(b[0]), f64::from(b[1]), f64::from(b[2]), f64::from(b[3])]
    }
}

/// One output pixel's taps on an axis: (source index, weight).
type Taps = Vec<(i32, f64)>;

/// The taps of an axis of `src` source pixels drawn into `dst` (both at least 1): an exact copy at
/// equal sizes, the area each source pixel covers when it shrinks, bilinear with the pixels'
/// centres aligned when it grows (`(i + 0.5) * src / dst - 0.5`, the edges repeated).
pub fn axis(src: i32, dst: i32) -> Vec<Taps> {
    if src <= 0 || dst <= 0 {
        return vec![Vec::new(); dst.max(0) as usize];
    }
    if src == dst {
        return (0..dst).map(|i| vec![(i, 1.0)]).collect();
    }
    if dst < src {
        // Output pixel i covers source [i * src / dst, (i + 1) * src / dst); in units of 1/dst a
        // source pixel j spans [j * dst, (j + 1) * dst) and the output pixel [i * src, (i + 1) * src).
        let (s, d) = (i64::from(src), i64::from(dst));
        return (0..d)
            .map(|i| {
                let (a, b) = (i * s, (i + 1) * s);
                (a / d..(b + d - 1) / d)
                    .filter_map(|j| {
                        let o = (b.min((j + 1) * d) - a.max(j * d)) as f64;
                        (o > 0.0).then_some((j as i32, o / s as f64))
                    })
                    .collect()
            })
            .collect();
    }
    (0..dst)
        .map(|i| {
            let f = ((f64::from(i) + 0.5) * f64::from(src) / f64::from(dst) - 0.5).clamp(0.0, f64::from(src - 1));
            let j = f.floor() as i32;
            let t = f - f64::from(j);
            if t <= 0.0 || j + 1 >= src { vec![(j, 1.0)] } else { vec![(j, 1.0 - t), (j + 1, t)] }
        })
        .collect()
}

/// The taps of an axis cut into slices: source slice k is `[src[k], src[k + 1])` and goes to
/// destination `[dst[k], dst[k + 1])`, each sampled within itself (`axis`), the destination's
/// slices side by side from `dst[0]`. A slice with no source pixels stays see-through.
pub fn sliced_axis(src: &[i32], dst: &[i32]) -> Vec<Taps> {
    let mut out = Vec::new();
    for k in 0..src.len().min(dst.len()).saturating_sub(1) {
        let (s0, s1, d0, d1) = (src[k], src[k + 1], dst[k], dst[k + 1]);
        if d1 <= d0 {
            continue;
        }
        if s1 <= s0 {
            out.extend(std::iter::repeat_with(Vec::new).take((d1 - d0) as usize));
            continue;
        }
        out.extend(axis(s1 - s0, d1 - d0).into_iter().map(|taps| taps.into_iter().map(|(j, w)| (j + s0, w)).collect::<Taps>()));
    }
    out
}

/// `source` drawn with the taps `cols` (one entry per output column) and `rows`: two passes, the
/// sums kept in f64, rounded once, each colour no more than its alpha.
pub fn resample_with(source: &Source<'_>, cols: &[Taps], rows: &[Taps]) -> Pm {
    let (w, h) = (cols.len(), rows.len());
    // Only the source rows some output row takes.
    let mut used = vec![false; source.part.h.max(0) as usize];
    for taps in rows {
        for &(j, _) in taps {
            if let Some(u) = used.get_mut(j as usize) {
                *u = true;
            }
        }
    }
    let mut tmp = vec![[0.0f64; 4]; source.part.h.max(0) as usize * w];
    for (y, _) in used.iter().enumerate().filter(|(_, u)| **u) {
        for (x, taps) in cols.iter().enumerate() {
            let mut p = [0.0; 4];
            for &(j, f) in taps {
                let c = source.rgba(j, y as i32);
                for k in 0..4 {
                    p[k] += c[k] * f;
                }
            }
            tmp[y * w + x] = p;
        }
    }
    let mut px = Vec::with_capacity(w * h);
    for taps in rows {
        for x in 0..w {
            let mut p = [0.0; 4];
            for &(j, f) in taps {
                let c = tmp[j as usize * w + x];
                for k in 0..4 {
                    p[k] += c[k] * f;
                }
            }
            px.push(pack(p));
        }
    }
    Pm { w: w as i32, h: h as i32, px }
}

/// Four premultiplied channels (r, g, b, a; 0..=255 as f64) rounded once into 0xAARRGGBB, each
/// colour no more than the alpha.
fn pack(p: [f64; 4]) -> u32 {
    let a = p[3].round().clamp(0.0, 255.0) as u32;
    let c = |v: f64| (v.round().clamp(0.0, 255.0) as u32).min(a);
    a << 24 | c(p[0]) << 16 | c(p[1]) << 8 | c(p[2])
}

/// The part `part` of a premultiplied RGBA8 master `stride` pixels wide, drawn `w` x `h`
/// (`axis` on each axis).
pub fn sample(bytes: &[u8], stride: i32, part: Rect, w: i32, h: i32) -> Pm {
    let source = Source { bytes, stride, part };
    resample_with(&source, &axis(part.w, w.max(0)), &axis(part.h, h.max(0)))
}

/// A frame's margins: left, right, top, bottom.
pub type Margins = (i32, i32, i32, i32);

/// The four edges of an axis's three slices in a destination laid at `scale` from the 1x span
/// `x .. x + w` with margins `a` and `b` (1x): each edge put on the screen's pixels first; margins
/// wider than the span squeezed in proportion.
pub fn snapped_edges(scale: Scale, x: i32, w: i32, a: i32, b: i32) -> [i32; 4] {
    let (a, b) = if a + b > w && a + b > 0 { (a * w / (a + b), w - a * w / (a + b)) } else { (a, b) };
    [scale.at(x), scale.at(x + a), scale.at(x + w - b), scale.at(x + w)]
}

/// The frame `part` of a master (premultiplied RGBA8, `stride` wide), its slice margins `m4` in the
/// master's pixels, laid into the 1x rectangle `r` (its margins `m1` in 1x pixels) at `scale`: where
/// it goes on the screen and the picture. Every slice edge is put on the screen's pixels first, then
/// each slice sampled straight into its own rectangle: corners keep their shape, the middles
/// stretch, nothing is doubled or left out.
pub fn nine_slice(bytes: &[u8], stride: i32, part: Rect, m4: Margins, r: Rect, m1: Margins, scale: Scale) -> (Rect, Pm) {
    let xs = snapped_edges(scale, r.x, r.w, m1.0, m1.1);
    let ys = snapped_edges(scale, r.y, r.h, m1.2, m1.3);
    (Rect::new(xs[0], ys[0], xs[3] - xs[0], ys[3] - ys[0]), nine_slice_px(bytes, stride, part, m4, xs, ys))
}

/// `nine_slice` into slices already on the screen's pixels: `xs` and `ys` the four edges across and
/// down (each slice from one edge to the next; the picture starts at the first).
pub fn nine_slice_px(bytes: &[u8], stride: i32, part: Rect, m4: Margins, xs: [i32; 4], ys: [i32; 4]) -> Pm {
    let sx = [0, m4.0, part.w - m4.1, part.w];
    let sy = [0, m4.2, part.h - m4.3, part.h];
    let rel = |e: [i32; 4]| e.map(|v| v - e[0]);
    resample_with(&Source { bytes, stride, part }, &sliced_axis(&sx, &rel(xs)), &sliced_axis(&sy, &rel(ys)))
}

/// `pic` laid at (x, y) over `fb` (premultiplied over), `share` of 255 of it, clipped to `clip`.
pub fn lay(fb: &mut crate::fb::Framebuffer, pic: &Pm, x: i32, y: i32, share: u8, clip: Rect) {
    let x0 = x.max(clip.x).max(0);
    let y0 = y.max(clip.y).max(0);
    let x1 = (x + pic.w).min(clip.right()).min(fb.width);
    let y1 = (y + pic.h).min(clip.bottom()).min(fb.height);
    let s = u32::from(share);
    for yy in y0..y1 {
        for xx in x0..x1 {
            let mut c = pic.px[((yy - y) * pic.w + (xx - x)) as usize];
            if c == 0 {
                continue;
            }
            if s < 255 {
                c = [24, 16, 8, 0].iter().fold(0, |acc, &sh| acc | ((((c >> sh) & 255) * s + 127) / 255) << sh);
            }
            fb.over_premultiplied(xx, yy, c);
        }
    }
}

/// A bounded store of pictures made from the masters, by what they are (`K`): emptied whole when
/// it would hold more than `limit` bytes.
pub struct Store<K> {
    map: std::collections::HashMap<K, std::rc::Rc<Pm>>,
    bytes: usize,
    limit: usize,
}

impl<K: std::hash::Hash + Eq> Store<K> {
    pub fn new(limit: usize) -> Store<K> {
        Store { map: std::collections::HashMap::new(), bytes: 0, limit }
    }

    /// The picture for `key`, made by `make` the first time.
    pub fn get(&mut self, key: K, make: impl FnOnce() -> Pm) -> std::rc::Rc<Pm> {
        if let Some(p) = self.map.get(&key) {
            return p.clone();
        }
        let p = std::rc::Rc::new(make());
        if self.bytes + p.bytes() > self.limit {
            self.map.clear();
            self.bytes = 0;
        }
        self.bytes += p.bytes();
        self.map.insert(key, p.clone());
        p
    }

    /// The bytes held now.
    pub fn held(&self) -> usize {
        self.bytes
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn rgba(px: &[[u8; 4]]) -> Vec<u8> {
        px.iter().flatten().copied().collect()
    }

    #[test]
    fn an_equal_size_is_an_exact_copy() {
        let src = rgba(&[[10, 20, 30, 40], [1, 2, 3, 4], [50, 60, 70, 80], [0, 0, 0, 0]]);
        let p = sample(&src, 2, Rect::new(0, 0, 2, 2), 2, 2);
        assert_eq!(p.px, vec![0x280A_141E, 0x0401_0203, 0x5032_3C46, 0]);
    }

    /// Shrinking by area: 4x4 to 1x1 is the mean of the sixteen, 4 to 3 by each pixel's share.
    #[test]
    fn shrinking_averages_by_area() {
        let src: Vec<u8> = (0..16u8).flat_map(|i| [i * 4, 0, 0, 255]).collect();
        // mean of 0, 4, ..., 60 = 30
        assert_eq!(sample(&src, 4, Rect::new(0, 0, 4, 4), 1, 1).px, vec![0xFF1E_0000]);
        // One row 0, 30, 60, 90 into 3: [0 + 30/3, 30*2/3 + 60*2/3... ] by thirds of 4/3 each.
        let row = rgba(&[[0, 0, 0, 255], [30, 0, 0, 255], [60, 0, 0, 255], [90, 0, 0, 255]]);
        let p = sample(&row, 4, Rect::new(0, 0, 4, 1), 3, 1);
        // pixel 0: (1 * 0 + 1/3 * 30) / (4/3) = 7.5 -> 8; pixel 1: (2/3 * 30 + 2/3 * 60) / (4/3) = 45;
        // pixel 2: (1/3 * 60 + 1 * 90) / (4/3) = 82.5 -> 83 (halves away from zero).
        assert_eq!(p.px.iter().map(|c| (c >> 16) & 255).collect::<Vec<_>>(), vec![8, 45, 83]);
    }

    /// Growing bilinear with the centres aligned: 2 to 4 gives a, 3a/4 + b/4, a/4 + 3b/4, b.
    #[test]
    fn growing_is_bilinear_with_centres_aligned() {
        let row = rgba(&[[0, 0, 0, 0], [100, 100, 100, 100]]);
        let p = sample(&row, 2, Rect::new(0, 0, 2, 1), 4, 1);
        assert_eq!(p.px.iter().map(|c| c >> 24).collect::<Vec<_>>(), vec![0, 25, 75, 100]);
        // Shrinking on one axis and growing on the other at once.
        let block = rgba(&[[0, 0, 0, 0], [200, 0, 0, 200], [0, 0, 0, 0], [200, 0, 0, 200]]);
        let q = sample(&block, 2, Rect::new(0, 0, 2, 2), 1, 4);
        assert_eq!(q.px, vec![0x6464_0000; 4]);
    }

    /// A colour never comes out above its alpha (rounding cannot lift it past).
    #[test]
    fn colour_never_above_alpha() {
        let row = rgba(&[[3, 3, 3, 3], [2, 2, 2, 2], [2, 2, 2, 2]]);
        for w in 1..6 {
            for c in sample(&row, 3, Rect::new(0, 0, 3, 1), w, 1).px {
                let a = c >> 24;
                assert!((c >> 16) & 255 <= a && (c >> 8) & 255 <= a && c & 255 <= a, "{c:08X}");
            }
        }
        assert_eq!(pack([10.6, 0.0, 0.0, 10.4]), 0x0A0A_0000);
    }

    /// A frame of a master whose columns count up (red = 4 x column) laid at every quarter size and
    /// at four places: the slices meet without a gap or a column twice (red strictly rises along
    /// the row) and cover exactly the rectangle `Scale::rect` gives.
    #[test]
    fn nine_slices_meet_without_a_gap_or_a_doubled_column() {
        let (w4, h4) = (60, 8);
        let src: Vec<u8> = (0..h4).flat_map(|_| (0..w4).flat_map(|x| [(4 * x) as u8, 0, 0, 255])).collect();
        for q in 4..=32 {
            let scale = Scale::from_quarters(q);
            for x in [59, 60, 61, 62, 121] {
                for w1 in [15, 13, 12] {
                    let r = Rect::new(x, 0, w1, 2);
                    let (at, pic) = nine_slice(&src, w4, Rect::new(0, 0, w4, h4), (12, 12, 0, 0), r, (3, 3, 0, 0), scale);
                    assert_eq!(at, scale.rect(r), "q {q} x {x} w {w1}");
                    let reds: Vec<u32> = (0..pic.w).map(|i| (pic.get(i, 0) >> 16) & 255).collect();
                    assert!(reds.windows(2).all(|p| p[0] < p[1]), "q {q} x {x} w {w1}: {reds:?}");
                    assert!(pic.px.iter().all(|c| c >> 24 == 255), "every pixel opaque");
                }
            }
        }
    }

    /// At size 1 a frame laid at its own size is the master's pixels exactly.
    #[test]
    fn a_frame_at_its_own_size_is_copied() {
        let src: Vec<u8> = (0..4 * 3).flat_map(|i| [i as u8, i as u8, i as u8, 255]).collect();
        let (at, pic) = nine_slice(&src, 4, Rect::new(0, 0, 4, 3), (1, 1, 1, 1), Rect::new(5, 2, 4, 3), (1, 1, 1, 1), Scale::ONE);
        assert_eq!(at, Rect::new(5, 2, 4, 3));
        assert_eq!(pic.px, (0..12u32).map(|i| 0xFF00_0000 | i << 16 | i << 8 | i).collect::<Vec<_>>());
    }

    #[test]
    fn a_store_forgets_everything_past_its_bound() {
        let mut s: Store<i32> = Store::new(100);
        let made = std::cell::Cell::new(0);
        let make = || {
            made.set(made.get() + 1);
            Pm::clear(4, 4)
        };
        s.get(1, make);
        s.get(1, || unreachable!());
        assert_eq!(s.held(), 64);
        s.get(2, || Pm::clear(4, 4));
        assert_eq!(s.held(), 64, "the second did not fit: the store started again");
        assert_eq!(made.get(), 1);
    }
}
