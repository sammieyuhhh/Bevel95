//! A translated word on XP's Start button. Keep the native 1x flag, and use its separate master
//! above 1. The word is made once per size and kept in the same cache as Luna's other parts.

use std::sync::LazyLock;

use super::{Master, paint_part_as, resample, shrunk};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::language::tr;
use crate::text::{Font, stored};
use crate::xp::START_W;

static BOLD: LazyLock<Font> = LazyLock::new(|| stored("Tahoma", 17, true).expect("the stored bold Tahoma letters"));

/// Keep the original picture in full whenever the word is unchanged, as in Polish and Swedish.
pub(crate) fn translation() -> Option<&'static str> {
    let text = tr("start");
    (text != "start").then_some(text)
}

pub(crate) fn width() -> i32 {
    START_W + translation().map_or(0, |text| (BOLD.measure(text) - BOLD.measure("start")).max(0))
}

// The English word begins at x 34, baseline 21. Reserve three pixels around the line for
// overhang and the shadow, four on the right for the slant and one more at the far edges
// for the softened outline.
const PAD: i32 = 3;
const SLANT: i32 = 4;

fn place(text: &str) -> Rect {
    Rect::new(34 - PAD, 21 - BOLD.ascent - PAD, BOLD.measure(text) + 2 * PAD + SLANT + 1, BOLD.height + 2 * PAD + 1)
}

pub(crate) fn paint(fb: &mut Framebuffer, cut: &Icon, state: i32, text: &'static str) {
    // Only x 10..30 belongs to the flag in the 1x cut. Its master extends to x 35.
    let mut flag = Icon { width: 25, height: 20, pixels: vec![0; 25 * 20] };
    for (y, line) in flag.pixels.as_chunks_mut::<25>().0.iter_mut().enumerate() {
        let i = ((state * 30 + 5 + y as i32) * cut.width + 2) as usize;
        line[..20].copy_from_slice(&cut.pixels[i..i + 20]);
    }
    paint_part_as(Master::StartFlag, fb, &flag, 1, 0, (0, 0, 0, 0), Rect::new(10, 5, 25, 20), false);
    let r = place(text);
    for shadow in [true, false] {
        let part = Master::StartLabel { text, shadow };
        let pic = if !shadow && text.chars().any(crate::text::extra::east_asian) {
            super::shrunk_with(part, 0, r.w, r.h, || native_ink(text, r))
        } else {
            shrunk(part, 0, r.w, r.h)
        };
        paint_part_as(part, fb, &pic, 1, 0, (0, 0, 0, 0), r, false);
    }
}

/// One-pixel strokes in Han and kana lose contrast when slanted and filtered twice.
/// At 1x keep each stroke fully white and use the fractional part of its lean
/// only on the outside edge. The shadow and larger masters stay smooth.
fn native_ink(text: &str, r: Rect) -> Icon {
    let mut ink = Framebuffer::new(r.w, r.h, 0);
    BOLD.draw(&mut ink, PAD, PAD, text, u32::MAX);
    for (y, row) in ink.pixels.chunks_exact_mut(r.w as usize).enumerate() {
        let fifths = PAD + BOLD.ascent - y as i32;
        let shift = (fifths + 2).div_euclid(5);
        row.rotate_right(shift.rem_euclid(r.w) as usize);
        let rest = fifths - shift * 5;
        if rest != 0 {
            for x in 1..row.len() {
                let (from, to) = if rest > 0 { (x - 1, x) } else { (x, x - 1) };
                if row[from] == u32::MAX && row[to] == 0 {
                    row[to] = ((rest.unsigned_abs() * 51) << 24) | 0xFFFFFF;
                }
            }
        }
    }
    Icon { width: r.w, height: r.h, pixels: ink.pixels }
}

/// Like the English masters, white on a soft 454C10 shadow one pixel right and down. The slope
/// and the weight of the blur are estimates. Make the slant at 4x so a stem can lean a fraction
/// of a pixel per row even at size 1.
pub(super) fn master(text: &str, shadow: bool) -> Icon {
    let r = place(text);
    let mut ink = Framebuffer::new(r.w, r.h, 0);
    BOLD.draw(&mut ink, PAD, PAD, text, u32::MAX);
    let plain = Icon { width: r.w, height: r.h, pixels: ink.pixels };
    let mut pic = resample(&plain, r.w * 4, r.h * 4);
    let stride = pic.width as usize;
    for (y, line) in pic.pixels.chunks_exact_mut(stride).enumerate() {
        let shift = ((PAD + BOLD.ascent) * 4 - y as i32 + 2).div_euclid(5);
        if shift > 0 {
            line.rotate_right(shift as usize);
        } else {
            line.rotate_left((-shift) as usize);
        }
        // Tighten the bilinear edge back to the width of the 1x stroke.
        for p in line {
            let a = ((*p >> 24) * 2).saturating_sub(128).min(255);
            *p = (a << 24) | 0xFFFFFF;
        }
    }
    if shadow {
        // Sample one pixel each side of the offset letter. Work from the bottom right so
        // the old shares above and to the left are still available.
        for y in (0..pic.height as usize).rev() {
            for x in (0..stride).rev() {
                let mut sum = 0;
                for dy in [0, 4, 8] {
                    for dx in [0, 4, 8] {
                        if y >= dy && x >= dx {
                            sum += pic.pixels[(y - dy) * stride + x - dx] >> 24;
                        }
                    }
                }
                pic.pixels[y * stride + x] = ((sum / 7).min(255) << 24) | 0x454C10;
            }
        }
    }
    pic
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::language::Language;
    use crate::paint::{Bar, PointerPart, paint_bar};
    use crate::scale::Scale;
    use crate::text::{Fonts, extra::with_metrics};
    use crate::theme::WINXP;
    use crate::xp4::record;

    #[test]
    fn the_native_han_and_kana_strokes_keep_their_full_weight_on_xp() {
        for lang in [Language::Ja, Language::ZhCn, Language::ZhTw] {
            crate::text::extra::fixtures::language_fixture(lang, || {
                let text = translation().unwrap();
                let r = place(text);
                let mut fb = Framebuffer::new(width(), 30, 0);
                let cut = Icon { width: 22, height: 30, pixels: vec![0; 22 * 30] };
                let (_, ops) = record(|| paint(&mut fb, &cut, 0, text));
                let word = ops.iter().find(|op| op.master == Master::StartLabel { text, shadow: false }).unwrap();
                let mut plain = Framebuffer::new(r.w, r.h, 0);
                BOLD.draw(&mut plain, PAD, PAD, text, u32::MAX);
                let rows = |pixels: &[u32]| {
                    pixels.chunks_exact(r.w as usize).map(|row| row.iter().filter(|&&p| p == u32::MAX).count()).collect::<Vec<_>>()
                };
                assert!(rows(&plain.pixels).iter().sum::<usize>() > 0);
                assert_eq!(rows(&word.pic.pixels), rows(&plain.pixels), "{lang:?}");
            });
        }
    }

    #[test]
    fn the_translated_word_replaces_the_whole_english_cut_in_every_state() {
        let regular = stored("Tahoma", 11, false).unwrap();
        let bold = stored("Tahoma", 11, true).unwrap();
        let fonts = Fonts { regular: &regular, bold: &bold };
        for lang in Language::TRANSLATED {
            with_metrics(lang, || {
                for state in 0..3 {
                    let bar = Bar {
                        start_pressed: state == 2,
                        pointer: (state == 1).then_some(PointerPart::Start),
                        ..Bar::default()
                    };
                    let mut fb = Framebuffer::new(640, WINXP.bar.height, 0);
                    let (layout, ops) = record(|| paint_bar(&mut fb, &WINXP, &fonts, &bar));
                    let find = |master| ops.iter().find(|op| op.master == master);
                    let face = find(Master::StartButton).unwrap();
                    assert_eq!(face.state, state);
                    assert_eq!(face.rect.w, layout.start.w + 1);
                    if state == 2 {
                        let menu = crate::xp_start::width_for(fb.width);
                        assert_eq!(find(Master::MenuShadow).unwrap().rect.w, menu + 11);
                    }
                    let Some(text) = translation() else {
                        assert_eq!(find(Master::StartWord).unwrap().state, state);
                        assert_eq!(layout.start.w, START_W);
                        continue;
                    };
                    assert!(find(Master::StartWord).is_none());
                    assert!(find(Master::StartFlag).is_some());
                    for shadow in [true, false] {
                        let label = find(Master::StartLabel { text, shadow }).unwrap();
                        for q in [4, 6, 8] {
                            let s = Scale::from_quarters(q);
                            let r = s.rect(label.rect);
                            let button = s.rect(layout.start);
                            assert!(r.right() <= button.right() - s.at(16));
                            assert!(r.y > button.y && r.bottom() < button.bottom());
                            let p = shrunk(label.master, 0, r.w, r.h);
                            assert!(p.pixels.iter().any(|a| a >> 24 != 0));
                            for (i, &pixel) in p.pixels.iter().enumerate() {
                                if pixel >> 24 != 0 {
                                    let (x, y) = (i as i32 % r.w, i as i32 / r.w);
                                    assert!(x > 0 && x < r.w - 1 && y > 0 && y < r.h - 1, "{lang:?} {x},{y} in {r:?}");
                                }
                            }
                        }
                    }
                }
            });
        }
    }
}
