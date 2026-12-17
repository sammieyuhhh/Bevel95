//! The box of hidden notification icons and the Jump List above size 1, drawn sharp (stage 5,
//! 2026-12-15): their 100% layouts times the size (`seven::overflow::layout`, `seven::jump::layout_with`
//! at 100%), every part from its master or drawn at the final size, inside DWM's frame from the new
//! material under Aero (`frame`).
//!
//! - **The box**: the white face, the Customize band (its five fading rows and its colour, each 1x row
//!   a row times the size), the link's letters by `seven_letters`, a cell under the pointer from the
//!   bar's box master (1061, fading as on the bar), each icon at its final size; under Basic its
//!   one-pixel frame (646464) a pixel times the size, no glass.
//! - **The Jump List**: its face (779), the tasks' band, the entry under the pointer (795, as the Start
//!   menu's program row), a place's name and pin boxes, the categories' titles and their lines, the
//!   pin and unpin glyphs and the close glyph (`jump-*-16` masters), the entries' pictures at their
//!   final size, the letters by `seven_letters` smoothed in grey as Windows 7 smooths a layered
//!   window's.
//!
//! Size 1, `seven_drawn = exact` and Vista never come here (the platform's gate).

use super::bar::Letters;
use super::frame::{self, Behind};
use super::menu::{Master, fill, framed, letters, master, picture, put};
use super::{Margins, Pm};
use crate::art::Look;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::scale::Scale;
use crate::seven::jump::{self as sj, JumpLayout};
use crate::seven::overflow::{self as so, BoxLayout};
use crate::seven::{Dpi, Press};

const ZERO: Margins = (0, 0, 0, 0);

const TRAY_BOX: Master = master!("seven4/tray-box-1061", 124, 116, 3);
const JUMP_FACE: Master = master!("seven4/jump-face-779", 4, 596, 1);
const ROW_HOT: Master = master!("seven4/menu-row-hot-795", 28, 296, 4);
const JUMP_GLYPHS: [Master; 3] = [
    master!("seven4/jump-unpin-16", 64, 64, 1),
    master!("seven4/jump-pin-16", 64, 64, 1),
    master!("seven4/jump-close-16", 64, 64, 1),
];

/// Frame `frame` of `m` (stacked down) at `w` x `h` as a straight-alpha picture: a glyph or icon
/// drawn from its master at its final size (area on shrinking, bilinear on growing).
pub(super) fn master_icon(m: Master, frame: i32, w: i32, h: i32) -> Icon {
    let pm = super::sample(m.pic.bytes(), m.w, Rect::new(0, frame * m.h, m.w, m.h), w, h);
    straight(&pm)
}

/// A premultiplied picture as a straight-alpha icon.
pub(crate) fn straight(pm: &Pm) -> Icon {
    let pixels = pm
        .px
        .iter()
        .map(|&p| {
            let a = p >> 24;
            if a == 0 {
                return 0;
            }
            let c = |s: u32| ((((p >> s) & 255) * 255 + a / 2) / a).min(255);
            a << 24 | c(16) << 16 | c(8) << 8 | c(0)
        })
        .collect();
    Icon { width: pm.w, height: pm.h, pixels }
}

/// Windows 7's Jump List glyph `which` (0 unpin, 1 pin, 2 close: `style_pictures::seven_jump`'s
/// order) at `n` square from its master.
pub fn jump_glyph(which: usize, n: i32) -> Icon {
    master_icon(JUMP_GLYPHS[which.min(2)], 0, n, n)
}

/// A 1x rectangle laid over the canvas in one premultiplied colour (a title's line, at its alpha).
fn fill_over(fb: &mut Framebuffer, r: Rect, scale: Scale, color: u32) {
    if r.w <= 0 || r.h <= 0 {
        return;
    }
    let (xs, ys) = (super::snapped_edges(scale, r.x, r.w, 0, 0), super::snapped_edges(scale, r.y, r.h, 0, 0));
    for y in ys[0].max(0)..ys[3].min(fb.height) {
        for x in xs[0].max(0)..xs[3].min(fb.width) {
            fb.over_premultiplied(x, y, color);
        }
    }
}

/// A flyout's link band (the box's, a Jump List's tasks') over the 1x rectangle `band`: its five
/// fading first rows, then its colour.
pub(super) fn paint_band(fb: &mut Framebuffer, band: Rect, scale: Scale) {
    let clip = Rect::new(0, 0, fb.width, fb.height);
    fill(fb, band, scale, so::BAND, clip);
    for (k, &c) in so::BAND_FADE.iter().enumerate() {
        fill(fb, Rect::new(band.x, band.y + k as i32, band.w, 1), scale, c, clip);
    }
}

/// A one-coloured 1x frame a pixel wide round the whole window `r` (its 1x rectangle from 0, 0),
/// each line a pixel times the size, the right and bottom ones on the canvas's last pixels
/// (`menu::fill_to`: an outside review of 2026-12-16 found Basic's box ending in white at 1.5 and
/// 1.75).
pub(super) fn frame_line(fb: &mut Framebuffer, r: Rect, scale: Scale, color: u32) {
    let clip = Rect::new(0, 0, fb.width, fb.height);
    let whole1 = (r.right(), r.bottom());
    for e in [Rect::new(r.x, r.y, r.w, 1), Rect::new(r.x, r.bottom() - 1, r.w, 1), Rect::new(r.x, r.y, 1, r.h), Rect::new(r.right() - 1, r.y, 1, r.h)] {
        super::menu::fill_to(fb, e, scale, color, clip, whole1);
    }
}

/// `icon` drawn at its final size centred in the 1x box `r` at `scale` (from whatever size it comes).
fn icon_in(fb: &mut Framebuffer, icon: &Icon, r: Rect, scale: Scale) {
    let at = scale.rect(r);
    let side = at.w.min(at.h);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    if icon.width == side && icon.height == side {
        super::menu::fb_icon(fb, icon, at.x + (at.w - side) / 2, at.y + (at.h - side) / 2);
    } else if icon.width > side && icon.height > side {
        let small = icon.downscaled(side);
        super::menu::fb_icon(fb, &small, at.x + (at.w - small.width) / 2, at.y + (at.h - small.height) / 2);
    } else {
        picture(fb, icon, Rect::new(at.x + (at.w - side) / 2, at.y + (at.h - side) / 2, side, side), clip);
    }
}

/// The face, or the whole window under Basic, laid in its picture: with `behind`, DWM's frame and
/// shadow round it (`frame::paint`); without, the picture as it is, wholly the window's.
pub(super) fn framed_window(w1: i32, h1: i32, scale: Scale, face: Framebuffer, behind: Option<Behind<'_>>) -> (Framebuffer, Vec<u8>) {
    match behind {
        Some(b) => frame::paint(w1, h1, scale, &face, b),
        None => {
            let shares = vec![255; (face.width * face.height).max(0) as usize];
            (face, shares)
        }
    }
}

/// The box of hidden icons at `scale` (above 1) for its 100% layout `l` (Aero's inside DWM's frame
/// when `behind` is given, else Basic's one-pixel frame): `icons` in the cells' order (any size: drawn
/// at their final size), `boxes` the cells' states. The picture over black and its shares, as large
/// as the window (with its shadow under Aero).
#[allow(clippy::too_many_arguments)]
pub fn tray_box(l: &BoxLayout, scale: Scale, how: Letters, icons: &[Option<Icon>], boxes: &[(Press, u8)], behind: Option<Behind<'_>>) -> (Framebuffer, Vec<u8>) {
    let mut face = Framebuffer::new(scale.len(l.width), scale.len(l.height), so::FACE);
    let clip = Rect::new(0, 0, face.width, face.height);
    paint_band(&mut face, l.band, scale);
    let font = crate::text::segoe(l.letters_px, false);
    letters(&mut face, scale, how, font, l.letters_px, false, l.customize_at, so::CUSTOMIZE, so::LINK, false, clip);
    if behind.is_none() {
        frame_line(&mut face, Rect::new(0, 0, l.width, l.height), scale, so::FRAME);
    }
    for (&(press, lit), &cell) in boxes.iter().zip(&l.cells) {
        if press == Press::Normal || lit == 0 {
            continue;
        }
        let (x, y, pic) = framed(TRAY_BOX, press.index(), (2, 2, 14, 14), cell, scale);
        super::lay(&mut face, &pic, x, y, lit, clip);
    }
    for (icon, &r) in icons.iter().zip(&l.icons) {
        if let Some(icon) = icon {
            icon_in(&mut face, icon, r, scale);
        }
    }
    framed_window(l.width, l.height, scale, face, behind)
}

/// The Jump List at `scale` (above 1) for its 100% layout `l` (Aero's inside DWM's frame when
/// `behind` is given, else the Basic list's one-pixel frame): `entries` the pictures (any size: drawn
/// at their final size) and words of its rows, `hot` the one under the pointer (`pin_hot`: on its
/// pin). The picture over black and its shares, as large as the window (with its shadow under Aero).
pub fn jump(l: &JumpLayout, scale: Scale, how: Letters, entries: &[(Option<Icon>, String)], hot: Option<usize>, pin_hot: bool, behind: Option<Behind<'_>>) -> (Framebuffer, Vec<u8>) {
    let dpi = l.dpi;
    let e = l.edge;
    let mut fb = Framebuffer::new(scale.len(l.width), scale.len(l.height), 0xFFFF_FFFF);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    let face = Rect::new(e, e, l.width - 2 * e, l.height - 2 * e);
    put(&mut fb, JUMP_FACE, 0, (0, 0, 9, 9), face, scale, clip);
    if behind.is_none() {
        frame_line(&mut fb, Rect::new(0, 0, l.width, l.height), scale, so::FRAME);
    }
    if let Some(top) = l.tasks_top {
        paint_band(&mut fb, Rect::new(face.x, top, face.w, face.bottom() - top), scale);
    }
    match hot.and_then(|i| l.rows.get(i).map(|&r| (i, r))) {
        // A place: its name's box and its pin's, sharing a column; the pointer on the pin dims the
        // name's.
        Some((i, r)) if let Some(pin) = l.pins.get(i).copied().flatten() => {
            put(&mut fb, ROW_HOT, if pin_hot { 0 } else { 2 }, (3, 3, 3, 3), Rect::new(r.x, r.y, pin.x - r.x + 1, r.h), scale, clip);
            let from = Rect::new(scale.at(pin.x + 1), 0, fb.width, fb.height);
            put(&mut fb, ROW_HOT, 2, (3, 3, 3, 3), pin, scale, from);
        }
        Some((_, r)) => put(&mut fb, ROW_HOT, 2, (3, 3, 3, 3), r, scale, clip),
        None => {}
    }
    let font = dpi.letters(false);
    let px1 = dpi.segoe_px();
    for (title, x, y) in &l.titles {
        letters(&mut fb, scale, how, font, px1, false, (*x, *y), title, sj::TITLE_INK, true, clip);
        let (from, line_y) = (x + font.measure(title) + 6, y - sj::TITLE_CELL + 11);
        fill_over(&mut fb, Rect::new(from, line_y, face.right() - 5 - from, 1), scale, sj::LINE);
    }
    for r in l.rows[..l.places].iter().filter(|r| r.h == 0) {
        fill_over(&mut fb, Rect::new(r.x + 2, r.y, r.w - 4, 1), scale, sj::LINE);
    }
    if let Some((i, pin)) = hot.and_then(|i| Some((i, l.pins.get(i).copied().flatten()?))) {
        let n = dpi.tray_icon();
        let glyph = JUMP_GLYPHS[if l.pinned[i] { 0 } else { 1 }];
        put(&mut fb, glyph, 0, ZERO, Rect::new(pin.x + (pin.w - n + 1) / 2, pin.y + (pin.h - n) / 2, n, n), scale, clip);
    }
    for (k, ((icon, words), (row, at))) in entries.iter().zip(l.rows.iter().zip(&l.icons)).enumerate() {
        if let Some(icon) = icon {
            icon_in(&mut fb, icon, *at, scale);
        }
        let (mut words, mut cut) = sj::kept(words);
        let whole = if cut { format!("{words}...") } else { words.to_string() };
        // A place's name ends before its pin's box (as the 1x list measures it); a task's within
        // its row.
        let right = if k < l.places { l.pins[k].map_or(row.right() - 4, |pin| pin.x - 2) } else { row.right() - 4 };
        if k < l.places {
            let room = right - l.text_x;
            while font.measure(&format!("{words}{}", if cut { "..." } else { "" })) > room && !words.is_empty() {
                words = &words[..words.char_indices().last().map_or(0, |(i, _)| i)];
                cut = true;
            }
        }
        let line = if cut { format!("{words}...") } else { words.to_string() };
        // (at the final size within the same limit, cut again from the whole line where it still
        // passes: the review of 2026-12-16)
        let whole = whole.strip_suffix("...").unwrap_or(&whole);
        let limit = super::menu::Limit { right, whole: Some(whole), from_start: false };
        super::menu::letters_within(&mut fb, scale, how, font, px1, false, (l.text_x, row.y + 2), &line, sj::TEXT, true, clip, limit);
    }
    framed_window(l.width, l.height, scale, fb, behind)
}

/// The size of a Jump List's or the box's glyphs and pictures at `scale`: their 1x box times it.
pub fn final_side(dpi: Dpi, scale: Scale) -> i32 {
    scale.len(dpi.tray_icon())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_master_has_its_frames() {
        for (m, frames) in [(TRAY_BOX, 3), (JUMP_FACE, 1), (ROW_HOT, 4), (JUMP_GLYPHS[0], 1), (JUMP_GLYPHS[1], 1), (JUMP_GLYPHS[2], 1)] {
            assert_eq!(m.pic.bytes().len() as i32, m.w * m.h * 4 * frames, "{}", m.key);
        }
    }

    /// The box at every quarter size is its 100% layout times the size, under Basic wholly the
    /// window's, with its frame a pixel times the size; an icon drawn at its final size.
    #[test]
    fn the_box_is_its_layout_times_the_size() {
        let l = so::layout(Dpi::P100, 2, false);
        let red = Icon { width: 64, height: 64, pixels: vec![0xFFFF_0000; 64 * 64] };
        for q in 5..=16 {
            let s = Scale::from_quarters(q);
            let (pic, shares) = tray_box(&l, s, Letters::Smooth, &[Some(red.clone()), None], &[], None);
            assert_eq!((pic.width, pic.height), (s.len(l.width), s.len(l.height)));
            assert!(shares.iter().all(|&a| a == 255));
            assert_eq!(pic.get(0, 0) & 0xFF_FFFF, so::FRAME & 0xFF_FFFF);
            assert_eq!(pic.get(s.len(1), s.len(1) + 1), so::FACE, "q {q}: inside the frame");
            let r = s.rect(l.icons[0]);
            assert_eq!(pic.get(r.x + r.w / 2, r.y + r.h / 2), 0xFFFF_0000);
        }
    }

    /// A glyph from its master is the size asked, see-through at its corner.
    #[test]
    fn glyphs_come_at_their_size() {
        for n in [20, 24, 32, 40, 64] {
            for which in 0..3 {
                let g = jump_glyph(which, n);
                assert_eq!((g.width, g.height), (n, n));
                assert!(g.pixels.iter().any(|p| p >> 24 == 255));
            }
        }
    }
}
