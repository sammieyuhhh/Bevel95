//! Windows 7's previews of a task button's windows above size 1, drawn sharp from the masters (stage
//! 7, 2026-12-15; the hand-off's `preview`). Aero only, as at 1x (Basic has no previews).
//!
//! The layout is the 100% one times the size (`seven::preview::layout_at`: every rectangle in final
//! pixels, each window's live picture its 1x rectangle times the size, which the platform gives DWM
//! as the thumbnail's place). Drawn here at the final pixels:
//! - the shadow (1033) round the whole window, nine-sliced;
//! - the frame (1032) and its mask over the glass with fractional coverage: each pixel `RGB = F + G
//!   (M - A)`, alpha `M + S`, F and A the frame's premultiplied colour and alpha, M the mask's alpha
//!   (the rounded glass silhouette), S the shadow's alpha, G the glass behind (the 1x glass enlarged
//!   smoothly, DWM's reflection laid at the screen's own pixels: the platform's `glass_enlarged` and
//!   `seven::glass::reflect`); outside the frame M = A = 0;
//! - each entry: the window in front lit (1034 state 0), the one under the pointer lit more (3) and
//!   pressed (2), the border (1035) round the live picture (1 left and above, 2 right and below, times
//!   the size), the small picture at its final size, the title white on the glass (`seven_letters`),
//!   on the entry under the pointer the close button (966) and its cross (the 96 DPI design's 8 x 8,
//!   centred), in the close button's state.
//!
//! Size 1 and `seven_drawn = exact` never come here: `seven::preview::paint` draws them as before.

use std::cell::RefCell;
use std::rc::Rc;

use super::bar::{Letters, bilinear_taps, draw_letters_as, lerp, letters_for};
use super::menu::{Master, master, picture};
use super::{Margins, Pm, Store, nine_slice_px};
use crate::art::Look;
use crate::fb::{Framebuffer, Rect};
use crate::scale::Scale;
use crate::seven::preview::{Layout, Pointer, Shown, TITLE};

const FRAME: Master = master!("seven4/preview-frame-1032", 52, 676, 1);
const MASK: Master = master!("seven4/preview-frame-mask", 52, 676, 1);
const SHADOW: Master = master!("seven4/preview-shadow-1033", 224, 260, 1);
const BORDER: Master = master!("seven4/preview-border-1035", 24, 24, 1);
const CLOSE: Master = master!("seven4/preview-close-966", 52, 52, 8);
const CROSS: Master = master!("seven4/preview-close-glyph-96", 32, 32, 8);
const ENTRY: Master = master!("seven4/stack-list-hot-1034", 28, 56, 5);

/// The slice margins of each part at 1x (the 4x masters' are four times them: the hand-off's
/// `frames.json`).
const FRAME_M: Margins = (6, 6, 39, 6);
const SHADOW_M: Margins = (20, 24, 20, 24);
const BORDER_M: Margins = (2, 3, 2, 3);
const CLOSE_M: Margins = (2, 2, 5, 7);
const ENTRY_M: Margins = (3, 3, 3, 6);

/// The entries' states in 1034 and the close button's: as at 1x.
const FRONT: i32 = 0;
const HOT: i32 = 3;
const PRESSED: i32 = 2;

/// The pictures made from the masters are kept up to this many bytes.
const STORE_BYTES: usize = 24 << 20;

type Key = (&'static str, i32, [i32; 3], [i32; 3]);

thread_local! {
    static STORE: RefCell<Store<Key>> = RefCell::new(Store::new(STORE_BYTES));
}

/// The four edges of an axis of the final rectangle `x .. x + w` with 1x margins `a` and `b` at
/// `scale` (margins wider than the span squeezed in proportion).
fn edges(scale: Scale, x: i32, w: i32, a: i32, b: i32) -> [i32; 4] {
    let (a, b) = (scale.len(a), scale.len(b));
    let (a, b) = if a + b > w && a + b > 0 { (a * w / (a + b), w - a * w / (a + b)) } else { (a, b) };
    [x, x + a, x + w - b, x + w]
}

/// Frame `frame` of `m` laid into the final rectangle `r`, its 1x margins `m1` at `scale`: made once
/// and kept.
fn framed(m: Master, frame: i32, m1: Margins, r: Rect, scale: Scale) -> Rc<Pm> {
    let xs = edges(scale, r.x, r.w, m1.0, m1.1);
    let ys = edges(scale, r.y, r.h, m1.2, m1.3);
    let widths = |e: [i32; 4]| [e[1] - e[0], e[2] - e[1], e[3] - e[2]];
    STORE.with(|s| {
        s.borrow_mut().get((m.key, frame, widths(xs), widths(ys)), || {
            nine_slice_px(m.pic.bytes(), m.w, Rect::new(0, frame * m.h, m.w, m.h), (4 * m1.0, 4 * m1.1, 4 * m1.2, 4 * m1.3), xs, ys)
        })
    })
}

/// `pic` laid at (x, y) over the premultiplied canvas `fb` (its alpha kept).
fn lay(fb: &mut Framebuffer, pic: &Pm, x: i32, y: i32) {
    super::menu::lay(fb, pic, x, y, Rect::new(0, 0, fb.width, fb.height));
}

/// Frame `frame` of `m` into the final rectangle `r` over the canvas.
fn put(fb: &mut Framebuffer, m: Master, frame: i32, m1: Margins, r: Rect, scale: Scale) {
    if r.w > 0 && r.h > 0 {
        let p = framed(m, frame, m1, r, scale);
        lay(fb, &p, r.x, r.y);
    }
}

/// The 1x glass `small` (as the glass's thread read it at the 1x pixels of a picture enlarged by
/// `scale`) enlarged smoothly to `w` x `h` final pixels: bilinear, the pixels' centres aligned.
pub fn glass_enlarged(small: &Framebuffer, w: i32, h: i32, scale: Scale) -> Framebuffer {
    let mut out = Framebuffer::new(w.max(0), h.max(0), 0xFF00_0000);
    let (gw, gh) = (small.width, small.height);
    if gw <= 0 || gh <= 0 || w <= 0 || h <= 0 {
        return out;
    }
    let (xt, yt) = (bilinear_taps(w, gw, scale), bilinear_taps(h, gh, scale));
    let gwu = gw as usize;
    let rows: Vec<Vec<u32>> = (0..gh as usize)
        .map(|j| {
            let r = &small.pixels[j * gwu..(j + 1) * gwu];
            xt.iter().map(|&(x0, x1, t)| lerp(r[x0], r[x1], t)).collect()
        })
        .collect();
    for (y, &(y0, y1, t)) in yt.iter().enumerate() {
        let out_row = &mut out.pixels[y * w as usize..(y + 1) * w as usize];
        for (x, o) in out_row.iter_mut().enumerate() {
            *o = lerp(rows[y0][x], rows[y1][x], t);
        }
    }
    out
}

/// The previews laid out by `l` (above size 1: `layout_at`) drawn from the masters over `glass` (the
/// frame's size, final pixels: the glass behind it with DWM's reflection), the windows `windows`, the
/// pointer `pointer`, the letters `how`: the picture over black (its colours already times their
/// share) and each pixel's share, as a layered window takes them.
pub fn paint(l: &Layout, glass: &Framebuffer, windows: &[Shown], pointer: Pointer, how: Letters) -> (Framebuffer, Vec<u8>) {
    let scale = l.scale;
    let (w, h) = (l.window.w, l.window.h);
    let f = l.frame;
    let mut fb = Framebuffer::new(w, h, 0);
    // The shadow, then the frame on the glass through its mask.
    let shadow = framed(SHADOW, 0, SHADOW_M, Rect::new(0, 0, w, h), scale);
    let (frame, mask) = (framed(FRAME, 0, FRAME_M, f, scale), framed(MASK, 0, FRAME_M, f, scale));
    for y in 0..h {
        for x in 0..w {
            let s = shadow.get(x, y) >> 24;
            let (u, v) = (x - f.x, y - f.y);
            let (fc, m) = (frame.get(u, v), mask.get(u, v) >> 24);
            let a = fc >> 24;
            let alpha = (m + s).min(255);
            if alpha == 0 {
                continue;
            }
            let g = if m > a { glass.get(u.clamp(0, glass.width - 1), v.clamp(0, glass.height - 1)) } else { 0 };
            let ch = |sh: u32| -> u32 {
                let v = ((fc >> sh) & 255) + (((g >> sh) & 255) * (m - a.min(m)) + 127) / 255;
                v.min(alpha)
            };
            fb.pixels[(y * w + x) as usize] = alpha << 24 | ch(16) << 16 | ch(8) << 8 | ch(0);
        }
    }
    let s = f64::from(scale.quarters()) / 4.0;
    let font1 = crate::text::segoe(l.geo.letters_px, false);
    let (font, letters_f) = letters_for(scale, how);
    let nearest = how == Letters::Original && scale.is_whole();
    let (top1, cap1) = crate::seven::menu::capitals(font1);
    let (top, cap) = crate::seven::menu::capitals(font);
    for (i, (e, win)) in l.entries.iter().zip(windows).enumerate() {
        let hot = pointer.entry == Some(i);
        if win.front {
            put(&mut fb, ENTRY, FRONT, ENTRY_M, e.entry, scale);
        }
        if hot {
            put(&mut fb, ENTRY, HOT, ENTRY_M, e.entry, scale);
            if pointer.down && !pointer.on_close {
                put(&mut fb, ENTRY, PRESSED, ENTRY_M, e.entry, scale);
            }
        }
        let p = e.picture;
        let (one, two) = (scale.len(1), scale.len(2));
        put(&mut fb, BORDER, 0, BORDER_M, Rect::new(p.x - one, p.y - one, p.w + one + two, p.h + one + two), scale);
        if let Some(icon) = win.icon {
            let b = e.icon;
            let r = if icon.width >= b.w || icon.height >= b.h {
                b
            } else {
                Rect::new(b.x + (b.w - icon.width) / 2, b.y + (b.h - icon.height) / 2, icon.width, icon.height)
            };
            picture(&mut fb, icon, r, Rect::new(0, 0, w, h));
        }
        // The title: cut as at 1x (the 100% letters in the 1x room), its ink's left on the pen and its
        // capitals centred where the 1x capitals are, times the size; Windows 7's own letters made a
        // little smaller where they would run past the room.
        let end = if hot { e.close.x - scale.len(5) } else { e.close.right() };
        let room1 = ((f64::from(end - e.title_x)) / s).floor() as i32;
        let title = font1.elide(win.title, room1);
        let mut lf = letters_f;
        let (wide, room) = (f64::from(font.measure(&title)) * lf, f64::from(end - e.title_x));
        if how == Letters::Smooth && wide > room && wide > 0.0 {
            lf *= room / wide;
        }
        let (ink1, ink) = (crate::seven::ink(font1, &title).0, crate::seven::ink(font, &title).0);
        let centre = f64::from(e.title_y) + s * (f64::from(top1) + f64::from(cap1) / 2.0);
        let x = (f64::from(e.title_x) + s * f64::from(ink1) - f64::from(ink) * lf).round() as i32;
        let y = (centre - (f64::from(top) + f64::from(cap) / 2.0) * lf).round() as i32;
        let clip = Rect::new(0, 0, end.min(w), h);
        draw_letters_as(&mut fb, font, lf, nearest, &title, (x, y), TITLE, clip, true);
        if hot {
            let state = match (pointer.on_close, pointer.down) {
                (true, true) => 2,
                (true, false) => 1,
                _ => 0,
            };
            put(&mut fb, CLOSE, state, CLOSE_M, e.close, scale);
            let side = scale.len(8);
            let c = Rect::new(e.close.x + (e.close.w - side) / 2, e.close.y + (e.close.h - side) / 2, side, side);
            put(&mut fb, CROSS, state, (0, 0, 0, 0), c, scale);
        }
    }
    let shares = fb.pixels.iter().map(|p| (p >> 24) as u8).collect();
    for p in &mut fb.pixels {
        *p |= 0xFF00_0000;
    }
    (fb, shares)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seven::preview::layout_at;

    /// Every master is as large as its frames (the hand-off's `frames.json`).
    #[test]
    fn every_master_has_its_frames() {
        for (m, frames) in [(FRAME, 1), (MASK, 1), (SHADOW, 1), (BORDER, 1), (CLOSE, 8), (CROSS, 8), (ENTRY, 5)] {
            assert_eq!(m.pic.bytes().len() as i32, m.w * m.h * 4 * frames, "{}", m.key);
        }
    }

    /// At every quarter size above 1 the picture is the window's size, its far corner see-through,
    /// the glass showing through the frame's middle, the mask's edge fractional, and the shadow's
    /// shares nowhere above the window's (alpha = M + S never past 255).
    #[test]
    fn the_frame_lies_on_its_glass_at_every_size() {
        let screen = Rect::new(0, 0, 8000, 4000);
        for q in 5..=16 {
            let s = Scale::from_quarters(q);
            let l = layout_at(s, &[(800, 600), (300, 500)], Rect::new(900, 3900, 60 * q / 4, 40 * q / 4), 3900, screen).expect("fits");
            assert_eq!(l.scale, s, "q {q}");
            let glass = Framebuffer::new(l.frame.w, l.frame.h, 0xFF20_4080);
            let shown = [Shown { title: "Notepad", icon: None, front: true }, Shown { title: "A long title that runs on", icon: None, front: false }];
            let (pic, shares) = paint(&l, &glass, &shown, Pointer { entry: Some(1), on_close: false, down: false }, Letters::Smooth);
            assert_eq!((pic.width, pic.height), (l.window.w, l.window.h), "q {q}");
            assert_eq!(shares[0], 0, "q {q}: the shadow's outer corner");
            let f = l.frame;
            // Between the entries' tops and the frame's top, at the frame's middle: glass through it.
            let (x, y) = (f.x + f.w / 2, f.y + s.len(3));
            assert_eq!(shares[(y * pic.width + x) as usize], 255, "q {q}");
            assert!(shares.iter().any(|&a| a > 0 && a < 255), "q {q}: a fractional edge");
            for (i, p) in pic.pixels.iter().enumerate() {
                let a = u32::from(shares[i]);
                assert!((p >> 16) & 255 <= a && (p >> 8) & 255 <= a && p & 255 <= a, "q {q}: colour above its share");
            }
        }
    }

    /// The glass enlarged is the 1x glass at equal sizes and its centres' colours at whole sizes.
    #[test]
    fn the_glass_enlarges_smoothly() {
        let mut g = Framebuffer::new(3, 2, 0);
        for (i, p) in g.pixels.iter_mut().enumerate() {
            *p = 0xFF00_0000 | (i as u32 * 40) << 16;
        }
        assert_eq!(glass_enlarged(&g, 3, 2, Scale::ONE).pixels, g.pixels);
        let big = glass_enlarged(&g, 12, 8, Scale::from_quarters(16));
        assert_eq!((big.width, big.height), (12, 8));
        assert_eq!(big.get(0, 0), g.get(0, 0));
        assert_eq!(big.get(11, 7), g.get(2, 1));
    }
}
