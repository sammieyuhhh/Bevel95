//! The taskbar's Desktop toolbar: layout and painting. Measured from a Windows 2000 86Box VM at 1x with
//! the Windows Standard colors (2000 only). Windows 98 shares the measures as PROVISIONAL until a
//! 98 capture is compared. Not wired into the bar yet.
//!
//! Each look stays pure: Windows 95 had no taskbar toolbars (they came with the IE4 desktop
//! update), and the XP and 7 bands have their own pictures that have not been measured, so those
//! looks have no Desktop toolbar here yet (`available`).

use crate::colors16;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::quick_launch::BandLook;
use crate::theme::Era;
use crate::text::Fonts;
use crate::theme::Theme;

use std::sync::atomic::AtomicBool;

/// Whether the Desktop toolbar is switched on (Toolbars > Desktop). Not saved yet.
pub static ON: AtomicBool = AtomicBool::new(false);

const TITLE: &str = "Desktop";
const TITLE_X: i32 = 11;
const BUTTON_W: i32 = 23;
const CHEVRON_W: i32 = 12;

/// Whether this look has a Desktop toolbar to draw.
pub fn available(look: BandLook) -> bool {
    matches!(look, BandLook::Classic(Era::Win98 | Era::Win2000))
}

/// How wide the band is with `count` icons all showing (0 when this look has none).
pub fn natural_width(look: BandLook, fonts: &Fonts, count: usize, title: bool) -> i32 {
    if !available(look) {
        return 0;
    }
    let first = if title { TITLE_X + fonts.regular.measure(TITLE) + 7 } else { 9 };
    first + count as i32 * BUTTON_W + 3
}

pub struct Layout {
    /// Where each icon that fits is drawn.
    pub icons: Vec<Rect>,
    /// The overflow arrows, when some icons do not fit.
    pub chevron: Option<Rect>,
}

/// `x` is the band's left edge (its dividing line), `width` all the room it has.
pub fn layout(look: BandLook, fonts: &Fonts, x: i32, width: i32, count: usize, title: bool) -> Layout {
    if !available(look) {
        return Layout { icons: Vec::new(), chevron: None };
    }
    let first = x + if title { TITLE_X + fonts.regular.measure(TITLE) + 7 } else { 9 };
    let room = (x + width - first).max(0);
    let all = count as i32 * BUTTON_W <= room;
    let shown = if all { count } else { ((room - CHEVRON_W).max(0) / BUTTON_W) as usize };
    let icons = (0..shown as i32).map(|i| Rect::new(first + i * BUTTON_W, 7, 16, 16)).collect();
    let chevron = (!all).then(|| Rect::new(x + width - CHEVRON_W, 4, CHEVRON_W, 22));
    Layout { icons, chevron }
}

/// What is at a point of the band.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    /// The icon with this index.
    Icon(usize),
    /// The "»" that opens the icons left out.
    Chevron,
}

/// The part of the band at (`px`, `py`), bar pixels; `x`, `width`, `count`, `title` as in `layout`.
#[allow(clippy::too_many_arguments)]
pub fn hit(look: BandLook, fonts: &Fonts, x: i32, width: i32, count: usize, title: bool, px: i32, py: i32) -> Option<Hit> {
    let l = layout(look, fonts, x, width, count, title);
    if l.chevron.is_some_and(|c| px >= c.x && px < c.x + c.w && py >= c.y && py < c.y + c.h) {
        return Some(Hit::Chevron);
    }
    // An icon's button is 23 wide, 2 to 26 high, the icon in the middle of it.
    l.icons.iter().position(|r| px >= r.x - 3 && px < r.x + r.w + 4 && (2..26).contains(&py)).map(Hit::Icon)
}

/// Paints over a 28-high taskbar framebuffer.
#[allow(clippy::too_many_arguments)]
pub fn paint(fb: &mut Framebuffer, look: BandLook, theme: &Theme, fonts: &Fonts, x: i32, width: i32, items: &[Icon], title: bool) {
    if !available(look) {
        return;
    }
    let c = &theme.colors;
    fb.fill(Rect::new(x, 2, 1, 24), c.shadow);
    fb.fill(Rect::new(x + 1, 2, 1, 24), c.highlight);
    fb.fill(Rect::new(x + 4, 6, 3, 18), c.face);
    fb.fill(Rect::new(x + 4, 6, 1, 17), c.highlight);
    fb.fill(Rect::new(x + 4, 6, 2, 1), c.highlight);
    fb.fill(Rect::new(x + 6, 6, 1, 18), c.shadow);
    fb.fill(Rect::new(x + 4, 23, 3, 1), c.shadow);
    if title {
        fonts.regular.draw(fb, x + TITLE_X, 8, TITLE, c.text);
    }
    let l = layout(look, fonts, x, width, items.len(), title);
    for (icon, r) in items.iter().zip(&l.icons) {
        colors16::draw_picture(fb, theme, icon, r.x, r.y);
    }
    if let Some(r) = l.chevron {
        // Two small ">" marks, 5 rows high.
        for (row, dx) in [0, 1, 2, 1, 0].into_iter().enumerate() {
            for mark in [2, 6] {
                fb.fill(Rect::new(r.x + mark + dx, r.y + 3 + row as i32, 2, 1), c.text);
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Font;

    fn fonts() -> (Font, Font) {
        (
            Font::parse(include_str!("../tests/fixtures/ms-sans-serif-11px.font")).unwrap(),
            Font::parse(include_str!("../tests/fixtures/ms-sans-serif-11px-bold.font")).unwrap(),
        )
    }

    const LOOK: BandLook = BandLook::Classic(Era::Win2000);

    #[test]
    fn only_the_98_and_2000_looks_have_it() {
        assert!(available(BandLook::Classic(Era::Win98)));
        assert!(available(LOOK));
        assert!(!available(BandLook::Classic(Era::Win95)));
    }

    #[test]
    fn icons_that_fit_are_all_shown_and_the_rest_go_behind_the_chevron() {
        let (regular, bold) = fonts();
        let f = Fonts { regular: &regular, bold: &bold };
        let all = layout(LOOK, &f, 0, 200, 4, false);
        assert_eq!((all.icons.len(), all.chevron), (4, None));
        let some = layout(LOOK, &f, 0, 100, 9, false);
        assert!(some.icons.len() < 9, "not all of nine fit in 100 pixels");
        let chevron = some.chevron.expect("icons are left out");
        // The chevron sits at the band's end and no shown icon runs under it.
        assert_eq!(chevron.x + chevron.w, 100);
        assert!(some.icons.iter().all(|r| r.x + r.w <= chevron.x));
    }

    #[test]
    fn a_point_finds_its_icon_the_chevron_or_nothing() {
        let (regular, bold) = fonts();
        let f = Fonts { regular: &regular, bold: &bold };
        let l = layout(LOOK, &f, 50, 100, 9, false);
        let first = l.icons[0];
        assert_eq!(hit(LOOK, &f, 50, 100, 9, false, first.x + 5, first.y + 5), Some(Hit::Icon(0)));
        let last = l.icons[l.icons.len() - 1];
        assert_eq!(hit(LOOK, &f, 50, 100, 9, false, last.x + 2, 10), Some(Hit::Icon(l.icons.len() - 1)));
        let c = l.chevron.unwrap();
        assert_eq!(hit(LOOK, &f, 50, 100, 9, false, c.x + 3, c.y + 3), Some(Hit::Chevron));
        // Above the band's buttons, and left of the band: nothing.
        assert_eq!(hit(LOOK, &f, 50, 100, 9, false, first.x + 5, 0), None);
        assert_eq!(hit(LOOK, &f, 50, 100, 9, false, 20, 10), None);
    }

    #[test]
    fn other_looks_have_nothing_to_click() {
        let (regular, bold) = fonts();
        let f = Fonts { regular: &regular, bold: &bold };
        assert_eq!(hit(BandLook::Classic(Era::Win95), &f, 0, 100, 4, false, 20, 10), None);
    }
}
