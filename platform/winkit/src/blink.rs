//! What a layered kit window's caret blink changes (2026-12-20: a still Quick Search under 7 Aero
//! at size 2 cost the bar about 516 ms of processor time in 10 s). A window in Windows 7's or Vista's
//! frame above size 1 is shown as a layered window (`kit::present`): Windows keeps no part of its
//! picture to paint again, so every blink of the caret painted the whole window at the final size
//! (the frame from its masters, every line of letters laid again, the corners' shares) and handed
//! Windows the whole picture. Now the first blink after any other change is still painted whole
//! and compared with the picture before it; what differs (one narrow column: the caret) is kept,
//! with the caret shown and hidden, and every later blink gives Windows only that rectangle
//! (`UpdateLayeredWindowIndirect` with a dirty rectangle). Any other change (a key, a click, the
//! glass, a picture read, the window's size) makes the next presentation whole again and forgets
//! what was kept. Plain Rust: the decisions are tested here; the Windows side is in `kit.rs` (every
//! kit window: Quick Search, Run, the folder window's fields and rename box) and in the bar's
//! `popup.rs` (the 7 and Vista Start menu's search box).

/// A rectangle of the window's pixels (screen pixels from its top left).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Area {
    pub x: i32,
    pub y: i32,
    pub w: i32,
    pub h: i32,
}

/// A whole picture presented, kept until the next blink compares with it.
struct Shown {
    pixels: Vec<u32>,
    size: (i32, i32),
    caret: bool,
}

/// What a blink changes in a window of `size`: the pixels of `area` with the caret shown and
/// hidden (row by row, `area.w` each). An empty area: a blink changes nothing that shows.
struct Known {
    area: Area,
    size: (i32, i32),
    on: Vec<u32>,
    off: Vec<u32>,
}

/// One layered window's state for its caret's blinks.
#[derive(Default)]
pub struct Blinks {
    /// A change other than a blink waits: the next presentation is whole and forgets `known`.
    pub whole: bool,
    last: Option<Shown>,
    known: Option<Known>,
}

/// The widest change still taken for a caret's column at a size of `quarters` (a caret is one 1x
/// pixel times the size, rounded down, at least one: `kit_letters::lay_field`; two columns of
/// leeway for a caret laid between whole pixels).
fn widest(quarters: i32) -> i32 {
    (quarters / 4).max(1) + 2
}

/// The smallest rectangle holding every pixel that differs between `a` and `b` (both `w` wide and
/// as long), or None when they are equal.
pub fn differing(a: &[u32], b: &[u32], w: i32) -> Option<Area> {
    if w <= 0 || a.len() != b.len() {
        return None;
    }
    let w = w as usize;
    let (mut x0, mut y0, mut x1, mut y1) = (usize::MAX, usize::MAX, 0, 0);
    for (y, (ra, rb)) in a.chunks_exact(w).zip(b.chunks_exact(w)).enumerate() {
        if ra == rb {
            continue;
        }
        let first = ra.iter().zip(rb).position(|(p, q)| p != q).unwrap_or(0);
        let last = w - 1 - ra.iter().rev().zip(rb.iter().rev()).position(|(p, q)| p != q).unwrap_or(0);
        x0 = x0.min(first);
        x1 = x1.max(last);
        y0 = y0.min(y);
        y1 = y1.max(y);
    }
    (x0 != usize::MAX).then(|| Area { x: x0 as i32, y: y0 as i32, w: (x1 - x0 + 1) as i32, h: (y1 - y0 + 1) as i32 })
}

/// The pixels of `area` out of a picture `w` wide, row by row.
fn cut(pixels: &[u32], w: i32, area: Area) -> Vec<u32> {
    let mut out = Vec::with_capacity((area.w * area.h) as usize);
    for y in area.y..area.y + area.h {
        let start = (y * w + area.x) as usize;
        out.extend_from_slice(&pixels[start..start + area.w as usize]);
    }
    out
}

impl Blinks {
    /// A blink of a window of `size`, its caret now `caret` (shown or hidden), with nothing else
    /// changed since the last presentation: the rectangle to give Windows and its pixels, if what a
    /// blink changes is known for this size. An empty rectangle: nothing to give.
    pub fn quick(&self, size: (i32, i32), caret: bool) -> Option<(Area, &[u32])> {
        let k = self.known.as_ref().filter(|k| k.size == size)?;
        Some((k.area, if caret { &k.on } else { &k.off }))
    }

    /// A whole picture of `size` was presented with the caret `caret`; `blink_only`: nothing but
    /// the caret changed since the picture before it; `keep`: the window has a caret that blinks
    /// (and holds no secret), so this picture is kept to be compared at the next blink. `quarters`:
    /// the window's size (`Scale::quarters`).
    pub fn presented(&mut self, pixels: Vec<u32>, size: (i32, i32), caret: bool, blink_only: bool, keep: bool, quarters: i32) {
        if !blink_only {
            self.known = None;
        }
        if blink_only
            && self.known.is_none()
            && let Some(last) = self.last.take()
            && last.size == size
            && last.caret != caret
        {
            let (on, off) = if caret { (&pixels, &last.pixels) } else { (&last.pixels, &pixels) };
            self.known = match differing(on, off, size.0) {
                // (only a caret's narrow column: anything wider is not a blink alone, and every
                // blink then stays whole, as before)
                Some(area) if area.w <= widest(quarters) => {
                    Some(Known { area, size, on: cut(on, size.0, area), off: cut(off, size.0, area) })
                }
                Some(_) => None,
                None => Some(Known { area: Area { x: 0, y: 0, w: 0, h: 0 }, size, on: Vec::new(), off: Vec::new() }),
            };
        }
        self.last = (keep && self.known.is_none()).then_some(Shown { pixels, size, caret });
    }

    /// Forgets everything kept (the window is no longer layered, or gone).
    pub fn forget(&mut self) {
        *self = Blinks::default();
    }

    #[cfg(test)]
    fn keeps_a_picture(&self) -> bool {
        self.last.is_some()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const W: i32 = 40;
    const H: i32 = 20;

    /// A made-up window: a field, and the caret's column at `x` (2 pixels wide, size 2) when shown.
    fn window(caret: bool, x: i32, extra: bool) -> Vec<u32> {
        let mut p = vec![0xff20_4060u32; (W * H) as usize];
        for y in 5..15 {
            for xx in 3..37 {
                p[(y * W + xx) as usize] = 0xffff_ffff;
            }
        }
        if caret {
            for y in 6..14 {
                for xx in x..x + 2 {
                    p[(y * W + xx) as usize] = 0xff00_0000;
                }
            }
        }
        if extra {
            // (a pixel of the first row, far from the caret)
            p[(W + 30) as usize] = 0xff12_3456;
        }
        p
    }

    #[test]
    fn differing_finds_the_smallest_rectangle() {
        let a = window(false, 10, false);
        assert_eq!(differing(&a, &a, W), None);
        let b = window(true, 10, false);
        assert_eq!(differing(&a, &b, W), Some(Area { x: 10, y: 6, w: 2, h: 8 }));
        assert_eq!(differing(&a, &b[1..], W), None, "pictures of other sizes are never compared");
    }

    /// The decision: after a whole presentation the first blink is whole and learns the caret's
    /// column; every later blink gives Windows only that column, its pixels as the caret shows or
    /// not; any other change forgets it.
    #[test]
    fn a_blink_gives_only_the_carets_column_after_one_whole_blink() {
        let size = (W, H);
        let mut b = Blinks::default();
        // Typed: whole, caret shown. Nothing known yet: the next blink is whole.
        b.presented(window(true, 10, false), size, true, false, true, 8);
        assert!(b.quick(size, false).is_none());
        // The first blink (hidden), whole, compared with the picture before it.
        b.presented(window(false, 10, false), size, false, true, true, 8);
        let (area, off) = b.quick(size, false).expect("the caret's column known");
        assert_eq!(area, Area { x: 10, y: 6, w: 2, h: 8 });
        assert!(off.iter().all(|&p| p == 0xffff_ffff), "hidden: the field's white");
        let (_, on) = b.quick(size, true).unwrap();
        assert!(on.iter().all(|&p| p == 0xff00_0000), "shown: the caret's black");
        assert!(!b.keeps_a_picture(), "no whole picture is kept once the column is known");
        // Another size: not known (whole again).
        assert!(b.quick((W + 1, H), true).is_none());
        // Any other change (a key, the glass): forgotten; the next blink is whole again.
        b.presented(window(true, 14, false), size, true, false, true, 8);
        assert!(b.quick(size, false).is_none());
        b.presented(window(false, 14, false), size, false, true, true, 8);
        assert_eq!(b.quick(size, true).unwrap().0, Area { x: 14, y: 6, w: 2, h: 8 });
    }

    /// Something else changed with the blink (wider than a caret's column, or in another place
    /// making the rectangle wide): nothing is learnt, every blink stays whole (as before 2026-12-20).
    #[test]
    fn a_change_wider_than_a_caret_is_never_taken_for_a_blink() {
        let size = (W, H);
        let mut b = Blinks::default();
        b.presented(window(true, 10, false), size, true, false, true, 8);
        b.presented(window(false, 10, true), size, false, true, true, 8);
        assert!(b.quick(size, true).is_none());
        assert!(b.quick(size, false).is_none());
    }

    /// Two whole pictures with the caret in the same state, or a window without a caret: nothing
    /// compared, nothing kept.
    #[test]
    fn only_a_shown_and_a_hidden_caret_are_compared() {
        let size = (W, H);
        let mut b = Blinks::default();
        b.presented(window(true, 10, false), size, true, false, true, 8);
        b.presented(window(true, 10, false), size, true, true, true, 8);
        assert!(b.quick(size, false).is_none());
        let mut none = Blinks::default();
        none.presented(window(true, 10, false), size, true, false, false, 8);
        assert!(!none.keeps_a_picture());
    }

    /// A blink that changes nothing that shows (the caret scrolled out of its field): known as an
    /// empty rectangle, so nothing is painted or given to Windows.
    #[test]
    fn a_blink_that_changes_nothing_gives_nothing() {
        let size = (W, H);
        let mut b = Blinks::default();
        b.presented(window(false, 10, false), size, true, false, true, 8);
        b.presented(window(false, 10, false), size, false, true, true, 8);
        assert_eq!(b.quick(size, true).map(|(a, p)| (a.w * a.h, p.len())), Some((0, 0)));
    }

    #[test]
    fn the_widest_column_grows_with_the_size() {
        assert_eq!(widest(5), 3);
        assert_eq!(widest(8), 4);
        assert_eq!(widest(12), 5);
    }
}
