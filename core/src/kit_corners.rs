//! The round corners of Bevel95's windows in Windows 7's and Vista's frame above size 1 drawn sharp
//! (2026-12-17, the person's enlarged top-right corner under Vista and 7 Basic: "a staircase", a light
//! blue frame whose dark outline turned the corner in hard steps). Until then the corner's pixels were
//! the caption's master laid over the glass colour (Basic, Vista) or the 1x frame enlarged (Aero), and
//! the window was cut by a hard region that followed the 1x cut rows (`kit::smooth_cuts`), so the
//! outline and the cut disagreed and nothing behind the window showed through the edge.
//!
//! Now each corner pixel is the frame's master sampled at the final size (`aero_controls::
//! sharp_corners`): its colour over black and its own share, the soft edge partly see-through. The
//! host lays them into the enlarged picture before the parts are laid again from their masters (so the
//! caption's X and its glow are laid over the master's corner, not over its 1x pixels enlarged:
//! `luna::lay_masters_over`), and shows the window as a layered window with each pixel's share
//! (`UpdateLayeredWindow`): what is behind the window shows through outside the round, blended on its
//! edge. Size 1 and `seven_drawn` / `vista_drawn = exact` keep the region as before.

use crate::aero_controls::{self, Glass};
use crate::fb::{Framebuffer, Rect};
use crate::scale::Scale;

/// One corner pixel: (x, y) in the picture's final pixels, what lies there under the parts laid again
/// from their masters, over black (0xFF alpha byte; black under Basic's caption, which is itself such
/// a part), and the pixel's share of 255.
pub type Pixel = (i32, i32, u32, u8);

/// The corners of a window `w` x `h` (1x) in `glass`'s frame at `scale`, its top-left at `origin` (1x)
/// in the picture (lower and further in while an open list reaches past it); `window` its 1x painting
/// (what lies over Aero's frame there: the title's glow). None at size 1.
pub fn of(glass: &Glass, w: i32, h: i32, scale: Scale, origin: (i32, i32), window: &Framebuffer) -> Vec<Pixel> {
    aero_controls::sharp_corners(glass, w, h, scale, origin, Some(window))
}

/// Lays `corners` into `big` (what lies under the parts there) and gives them as the pixels known
/// under the parts laid after (`luna::lay_masters_over`).
pub fn lay(big: &mut Framebuffer, corners: &[Pixel]) -> crate::luna::Known {
    let mut known = crate::luna::Known::with_capacity(corners.len());
    for &(x, y, c, _) in corners {
        if x >= 0 && y >= 0 && x < big.width && y < big.height {
            big.set(x, y, c);
            known.insert((x, y), c);
        }
    }
    known
}

/// Each pixel's share of a picture `width` x `height` shown as a layered window: opaque within the
/// rectangles `shown` (the window, an open list reaching past it), see-through everywhere else, the
/// corners' own shares where they are.
pub fn shares(width: i32, height: i32, shown: &[Rect], corners: &[Pixel]) -> Vec<u8> {
    let mut out = vec![0u8; (width.max(0) * height.max(0)) as usize];
    for r in shown {
        for y in r.y.max(0)..r.bottom().min(height) {
            let row = (y * width) as usize;
            out[row + r.x.max(0) as usize..row + r.right().min(width).max(r.x.max(0)) as usize].fill(255);
        }
    }
    for &(x, y, _, share) in corners {
        if x >= 0 && y >= 0 && x < width && y < height {
            out[(y * width + x) as usize] = share;
        }
    }
    out
}

/// The picture over black (`big`, its colours already times their share) with its shares, laid over
/// one colour `behind`: what the screen shows over a plain backdrop (the golden pictures).
pub fn over(big: &Framebuffer, shares: &[u8], behind: u32) -> Framebuffer {
    let mut out = big.clone();
    for (p, &a) in out.pixels.iter_mut().zip(shares) {
        let a = u32::from(a);
        let ch = |s: u32| (((*p >> s) & 255).min(a) + ((behind >> s) & 255) * (255 - a) / 255).min(255) << s;
        *p = 0xFF00_0000 | ch(16) | ch(8) | ch(0);
    }
    out
}

/// A kit window `size` (1x) in `glass`'s frame drawn at `scale` from the masters as the kit's host
/// draws it (`kit_letters::sharp`, and the corners from the frame's master): the picture over black
/// and each pixel's share. At size 1 the 1x picture, opaque. For the tests and golden pictures (the
/// host does the same in `bevel_winkit`'s `kit/paint.rs`).
pub fn sharp(size: (i32, i32), scale: Scale, letters: bool, glass: &Glass, paint: impl FnOnce(&mut Framebuffer)) -> (Framebuffer, Vec<u8>) {
    if scale.quarters() <= 4 {
        let one = crate::kit_letters::sharp(size, scale, letters, paint);
        let n = one.pixels.len();
        return (one, vec![255; n]);
    }
    let mut one = Framebuffer::new(size.0, size.1, 0xFF00_0000);
    let (((), ops), lines) = crate::kit_letters::record(letters, || crate::luna_masters::parts(true, || paint(&mut one)));
    let mut big = scale.enlarge(&one);
    let corners = of(glass, size.0, size.1, scale, (0, 0), &one);
    let known = lay(&mut big, &corners);
    crate::luna_masters::lay_masters_over(&mut big, &one, &ops, scale, false, Some(&known));
    crate::kit_letters::lay(&mut big, &lines, scale);
    let shares = shares(big.width, big.height, &[Rect::new(0, 0, big.width, big.height)], &corners);
    (big, shares)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::kit::Form;
    use crate::text::Fonts;

    const SIZES: [i32; 5] = [5, 6, 7, 8, 12];

    fn fonts() -> Fonts<'static> {
        Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) }
    }

    /// The three dresses: (name, Basic, Vista).
    const DRESSES: [(&str, bool, bool); 3] = [("7 Aero", false, false), ("7 Basic", true, false), ("Vista", true, true)];

    /// Run in the dress's frame (one of Bevel95's kit windows, `seven::framed`), drawn as the host
    /// draws it at `quarters`: the picture over black, its shares, its 1x size, its glass, its 1x
    /// painting (its letters noted, as the host paints it).
    fn run_window(basic: bool, vista: bool, active: bool, quarters: i32) -> (Framebuffer, Vec<u8>, (i32, i32), Glass, Framebuffer) {
        use crate::dialog::{Dialog, DialogWindow};
        use crate::seven::framed::SevenFramed;
        aero_controls::set_upscaled(true);
        aero_controls::set_vista_upscaled(true);
        let f = fonts();
        let glass = |w: i32, h: i32| Glass { glass: Framebuffer::new(w, h, 0xFF6F_8DB4), at: (100, 100), screen: (1920, 1080), basic, active, vista };
        let mut w = SevenFramed::new(DialogWindow::new(Dialog::new_seven_run(), vec!["notepad".into()]), Some(glass(1, 1)));
        w.layout(&f);
        w.set_active(active);
        let size = w.size();
        let g = w.frame_glass().cloned().expect("the frame's glass");
        let theme = if vista { &crate::theme::VISTA_DIALOGS } else { &crate::theme::WIN7_DIALOGS };
        let (big, shares) = sharp(size, Scale::from_quarters(quarters), true, &g, |one| aero_controls::dressed(vista, || w.paint(one, theme, &f)));
        let mut one = Framebuffer::new(size.0, size.1, 0xFF00_0000);
        crate::kit_letters::record(true, || aero_controls::dressed(vista, || w.paint(&mut one, theme, &f)));
        (big, shares, size, g, one)
    }

    /// The final pixels a part laid after the corners covers in a window `w` wide at `scale`: Aero's
    /// caption X (its button and the glow round it while hot), 1x rectangles times the size.
    fn under_a_part(basic: bool, w: i32, scale: Scale) -> Rect {
        if basic { Rect::new(0, 0, 0, 0) } else { scale.rect(Rect::new(w - 55 - 1, 0, 49 + 2, 22)) }
    }

    /// For each dress and each of the five sizes, every pixel of the window's corners is the frame's
    /// master sampled at that size, its share included: Basic's and Vista's caption master (sampled here
    /// on its own, straight from the master's bytes), Aero's DWM frame field (`seven4::frame::corners`);
    /// outside the round the window is see-through, on its edge partly.
    #[test]
    fn the_corners_are_the_master_s_at_every_size() {
        for (name, basic, vista) in DRESSES {
            for active in [true, false] {
                for q in SIZES {
                    let s = Scale::from_quarters(q);
                    let (big, shares, (w, h), glass, one) = run_window(basic, vista, active, q);
                    let mut want: Vec<Pixel> = Vec::new();
                    if basic {
                        // The caption master's rows above its top margin, sampled into the slices the caption is laid in.
                        let hd = aero_controls::HD.iter().find(|hd| hd.key == "seven4/basic/basic-caption").copied().unwrap();
                        let (ml, mr, mt, mb) = hd.margins;
                        let xs = crate::seven4::snapped_edges(s, 0, w, ml, mr);
                        let ys = crate::seven4::snapped_edges(s, 0, glass.top(), mt, mb);
                        let state = i32::from(!active);
                        let pm = crate::seven4::nine_slice_px(hd.pic.bytes(), hd.w, Rect::new(0, state * hd.h, hd.w, hd.h), (4 * ml, 4 * mr, 4 * mt, 4 * mb), xs, ys);
                        // (and the window's last screen column past the caption's last edge, between
                        // whole sizes: the caption's last column where it is opaque, else see-through)
                        for y in ys[0]..ys[1] {
                            for x in xs[0]..s.len(w).max(xs[3]) {
                                let p = pm.get(x.min(xs[3] - 1), y);
                                let p = if x < xs[3] || p >> 24 == 255 { p } else { 0 };
                                want.push((x, y, 0xFF00_0000 | p, (p >> 24) as u8));
                            }
                        }
                        assert!(want.iter().any(|p| p.3 == 0) && want.iter().any(|p| p.3 > 0 && p.3 < 255), "{name} q {q}: a round with a soft edge");
                    } else {
                        let behind = crate::seven4::frame::Behind { glass: &glass.glass, at: glass.at, screen: glass.screen };
                        want = crate::seven4::frame::corners(w, h, s, behind);
                        // The field's own shares; its colours as laid: made paler behind, the glass
                        // brought to the 1x frame's (a few units off the master's, outside the title's
                        // glow at the top-left), the title's glow over the top-left corner.
                        let laid = aero_controls::sharp_corners(&glass, w, h, s, (0, 0), Some(&one));
                        assert_eq!(laid.len(), want.len());
                        for (p, l) in want.iter_mut().zip(&laid) {
                            assert_eq!((p.0, p.1, p.3), (l.0, l.1, l.3));
                            let off = [16, 8, 0].iter().map(|sh| ((p.2 >> sh) & 255).abs_diff((l.2 >> sh) & 255)).max().unwrap();
                            let top_left = p.0 < s.len(w) / 2 && p.1 < s.len(h) / 2;
                            assert!(!active || top_left || off <= 16, "{name} q {q} ({}, {}): {:08X} against the master's {:08X}", p.0, p.1, l.2, p.2);
                            p.2 = l.2;
                        }
                    }
                    let skip = under_a_part(basic, w, s);
                    let mut checked = 0;
                    for &(x, y, c, share) in &want {
                        let i = (y * big.width + x) as usize;
                        assert_eq!(shares[i], share, "{name} active {active} q {q} ({x}, {y}): the share");
                        if skip.contains(x, y) {
                            continue;
                        }
                        let got = big.pixels[i] | 0xFF00_0000;
                        let off = [16, 8, 0].iter().map(|sh| ((got >> sh) & 255).abs_diff((c >> sh) & 255)).max().unwrap();
                        assert!(off <= if share == 0 { 255 } else { 0 }, "{name} active {active} q {q} ({x}, {y}): {got:08X}, the master's {c:08X}");
                        checked += 1;
                    }
                    assert!(checked > 100, "{name} q {q}: {checked} of {} pixels, {:?}", want.len(), &want[..want.len().min(20)]);
                    // The middle of the window is opaque and nothing else is see-through.
                    let see_through = shares.iter().filter(|&&a| a < 255).count();
                    assert_eq!(see_through, want.iter().filter(|p| p.3 < 255).count(), "{name} q {q}");
                }
            }
        }
    }

    /// The first column of each row (and the first row of each column) that is at least half covered,
    /// round each corner of a picture `w` x `h` with shares `shares`, in rows (columns) from the corner.
    fn outlines(shares: &[u8], w: i32, h: i32, reach: i32) -> Vec<Vec<i32>> {
        let covered = |x: i32, y: i32| shares[(y * w + x) as usize] >= 128;
        let mut out = Vec::new();
        for (fx, fy) in [(false, false), (true, false), (false, true), (true, true)] {
            let at = |u: i32, v: i32| covered(if fx { w - 1 - u } else { u }, if fy { h - 1 - v } else { v });
            out.push((0..reach).map(|v| (0..reach).find(|&u| at(u, v)).unwrap_or(reach)).collect());
            out.push((0..reach).map(|u| (0..reach).find(|&v| at(u, v)).unwrap_or(reach)).collect());
        }
        out
    }

    /// No staircase: round every corner, in every dress and size, the outline never stays on one
    /// column for two rows and then jumps two or more (the 1x steps enlarged), down the rows or
    /// across the columns; and it is round (it reaches into the window more than one pixel).
    #[test]
    fn the_outline_is_round_without_steps() {
        for (name, basic, vista) in DRESSES {
            for q in SIZES {
                let (big, shares, ..) = run_window(basic, vista, true, q);
                let reach = Scale::from_quarters(q).len(12);
                let lines = outlines(&shares, big.width, big.height, reach);
                // (Basic's caption is round at its top corners only; its bottom corners are square.)
                for (k, line) in lines.iter().enumerate().filter(|(k, _)| !basic || *k < 4) {
                    assert!(line[0] > 1, "{name} q {q} outline {k}: {line:?} is not round");
                    for y in 1..line.len() - 1 {
                        let (a, b, c) = (line[y - 1], line[y], line[y + 1]);
                        assert!(!(a == b && b - c >= 2), "{name} q {q} outline {k} at {y}: a step ({a}, {b}, {c}) in {line:?}");
                    }
                }
            }
        }
    }

    /// The old way, for comparison: the 1x cut rows times the size by blocks make exactly such steps
    /// (the test above would fail on them).
    #[test]
    fn blocks_of_the_one_x_cut_would_be_steps() {
        let glass = Glass { glass: Framebuffer::new(1, 1, 0), at: (0, 0), screen: (1, 1), basic: true, active: true, vista: true };
        let (w, h) = (427, 264);
        let cuts = aero_controls::corner_cuts(&glass, w, h);
        let s = Scale::from_quarters(8);
        let (fw, fh) = (s.len(w), s.len(h));
        let mut shares = vec![255u8; (fw * fh) as usize];
        for &(v, x0, x1) in &cuts {
            for y in s.at(v)..s.at(v + 1) {
                for x in (0..s.at(x0)).chain(s.at(x1)..fw) {
                    shares[(y * fw + x) as usize] = 0;
                }
            }
        }
        let line = &outlines(&shares, fw, fh, s.len(12))[0];
        assert!((1..line.len() - 1).any(|y| line[y - 1] == line[y] && line[y] - line[y + 1] >= 2), "{line:?}");
    }

    /// Nothing at size 1: the host keeps its region there.
    #[test]
    fn nothing_at_size_one() {
        for (_, basic, vista) in DRESSES {
            let glass = Glass { glass: Framebuffer::new(400, 300, 0xFF6F_8DB4), at: (0, 0), screen: (1920, 1080), basic, active: true, vista };
            assert!(of(&glass, 400, 300, Scale::ONE, (0, 0), &Framebuffer::new(400, 300, 0)).is_empty());
        }
    }

    /// The shares: opaque inside what is shown, see-through elsewhere, the corners' own.
    #[test]
    fn shares_are_the_window_its_list_and_its_corners() {
        let s = shares(10, 6, &[Rect::new(0, 0, 6, 6), Rect::new(6, 4, 4, 2)], &[(0, 0, 0xFF00_0000, 0), (1, 0, 0xFF10_1010, 77)]);
        assert_eq!(&s[0..10], &[0, 77, 255, 255, 255, 255, 0, 0, 0, 0]);
        assert_eq!(&s[40..50], &[255; 10]);
        let over_white = over(&Framebuffer::new(10, 6, 0xFF10_1010), &s, 0xFFFF_FFFF);
        assert_eq!(over_white.get(0, 0), 0xFFFF_FFFF);
        assert_eq!(over_white.get(9, 0), 0xFFFF_FFFF);
        assert_eq!(over_white.get(3, 3), 0xFF10_1010);
    }
}
