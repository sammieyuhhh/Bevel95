//! Vista's Start menu above size 1, drawn sharp from its masters (2026-12-15).
//!
//! As 7's (`seven4::menu`): the 1x painting runs as always (`vista_start::paint`), what it was given
//! is recorded, and the picture is drawn anew at the size, its 100% layout times the size (the
//! delivery's `menu`, `controls`, `labels`, `tile` and `power`):
//! - the body: the left pane (708, margins 13, 6, 13, 0) to All Programs' rows, those rows (696: 13,
//!   6, 4, 18), the search band (black inside its 737373 line, drawn by rule a 1x pixel times the
//!   size, as at 100%), the right column (706: 0, 7, 7, 2); the top corners' fractional coverage
//!   kept (the window's alpha, not the 1x picture's threshold of 10);
//! - over it: the line (711), the separators (707), the stock user tile, a row under the pointer
//!   (567, margins 3) in either column and in All Programs' tree, All Programs under the pointer
//!   (697, state 1), the arrows and the bold words (All Programs, Back: Vista's own outlines), the
//!   search box (Windows 7's 864: byte for byte Vista's 756 at 100%) with its magnifier and the hint,
//!   the fold-out arrow, the power and lock buttons and the arrow button with its glyph;
//! - the program pictures at their final size where the platform has them (`finals`), else
//!   resampled; the letters by `vista_letters`.

use std::cell::RefCell;

use crate::fb::{Framebuffer, Icon, Rect};
use crate::scale::Scale;
use crate::seven::menu::{self as sm, Hot, MenuLayout, RightEntry, SevenMenu};
use crate::seven4::Margins;
use crate::seven4::bar::Letters;
use crate::seven4::menu::{
    ALL_ARROW, BACK_ARROW, Limit, Master, SEARCH_BOX, fb_icon, fill, fill_to, letters, letters_bold, letters_within,
    master, paint_list, picture, put, put_to, search_focus,
};
use crate::vista_start as vs;

/// What the 1x painting of Vista's Start menu was given.
#[derive(Clone, Debug)]
pub struct Recorded {
    pub menu: SevenMenu,
    pub layout: MenuLayout,
}

thread_local! {
    static RECORD: RefCell<Option<Option<Recorded>>> = const { RefCell::new(None) };
}

/// Runs `f` (a 1x painting) and gives back what the last Vista Start menu painted in it was given.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Option<Recorded>) {
    RECORD.with(|r| *r.borrow_mut() = Some(None));
    let out = f();
    let rec = RECORD.with(|r| r.borrow_mut().take()).flatten();
    (out, rec)
}

/// Called by `vista_start::paint`: the menu and its layout kept while a recording runs.
pub(crate) fn note(menu: &SevenMenu, l: &MenuLayout) {
    RECORD.with(|r| {
        if let Some(slot) = r.borrow_mut().as_mut() {
            *slot = Some(Recorded { menu: menu.clone(), layout: l.clone() });
        }
    });
}

const LEFT: Master = master!(Vista, "vista4/sm-left-708", 80, 1440, 1);
const ALL: Master = master!(Vista, "vista4/sm-all-programs-696", 80, 92, 1);
const RIGHT: Master = master!(Vista, "vista4/sm-right-706", 32, 1708, 1);
const LINE: Master = master!(Vista, "vista4/sm-line-711", 928, 8, 1);
const SEPARATOR: Master = master!(Vista, "vista4/sm-separator-707", 532, 8, 1);
pub(crate) const HOT: Master = master!(Vista, "vista4/sm-hot-567", 28, 296, 1);
const ALL_HOT: Master = master!(Vista, "vista4/sm-all-programs-hot-697", 20, 92, 5);
const GLASS: Master = master!(Vista, "vista4/sm-search-glass", 68, 68, 1);
const HINT: Master = master!(Vista, "vista4/sm-search-hint", 244, 36, 1);
const WORD_ALL: Master = master!(Vista, "vista4/sm-word-all-programs", 284, 48, 1);
const WORD_BACK: Master = master!(Vista, "vista4/sm-word-back", 112, 36, 1);
const RECENT_ARROW: Master = master!(Vista, "vista4/sm-recent-arrow", 16, 28, 1);
const TILE: Master = master!(Vista, "vista4/sm-user-tile", 248, 248, 1);
const POWER: Master = master!(Vista, "vista4/sm-power", 212, 96, 3);
const LOCK: Master = master!(Vista, "vista4/sm-lock", 212, 96, 3);
const SPLIT: Master = master!(Vista, "vista4/sm-split-712", 92, 120, 3);
const SPLIT_GLYPH: Master = master!(Vista, "vista4/sm-split-glyph-713", 28, 36, 3);

const ZERO: Margins = (0, 0, 0, 0);

/// The right-column row of `Hot::Right(k)` (separators counted in `k`, the user's name first).
fn right_row(menu: &SevenMenu, l: &MenuLayout, k: usize) -> Option<Rect> {
    let items_before = std::iter::once(true)
        .chain(menu.right.iter().map(|e| matches!(e, RightEntry::Item(_))))
        .take(k + 1)
        .filter(|&item| item)
        .count();
    items_before.checked_sub(1).and_then(|i| l.entry_rows.get(i)).copied()
}

/// The menu drawn at `scale` (above 1) from what its 1x painting was given (`record`), as large as
/// the 1x window `size` enlarged: the picture over black and each pixel's share (the top corners'
/// fractional coverage), as a layered window takes them. `finals`: the program rows' pictures at
/// their final size (by their 1x boxes).
pub fn upscale(
    rec: &Recorded,
    scale: Scale,
    how: Letters,
    size: (i32, i32),
    finals: &[(Rect, Icon)],
) -> (Framebuffer, Vec<u8>) {
    let (menu, l) = (&rec.menu, &rec.layout);
    let (w, h) = (scale.len(size.0), scale.len(size.1));
    let mut fb = Framebuffer::new(w, h, 0);
    let full = Rect::new(0, 0, w, h);
    let mh = menu.height;
    let band_top = mh - vs::BAND_H;
    let all_top = band_top - vs::ALL_H;
    // The body (its pieces at the window's right and bottom edges reaching the canvas's: `put_to`).
    put_to(&mut fb, LEFT, 0, (13, 6, 13, 0), Rect::new(0, 0, vs::LEFT_W, all_top), scale, full, size);
    put_to(&mut fb, ALL, 0, (13, 6, 4, 18), Rect::new(0, all_top, vs::LEFT_W, vs::ALL_H), scale, full, size);
    fill_to(&mut fb, Rect::new(0, band_top, vs::LEFT_W, vs::BAND_H), scale, 0xFF00_0000, full, size);
    fill(&mut fb, Rect::new(1, band_top, 1, vs::BAND_H - 1), scale, vs::BAND_LINE, full);
    fill(&mut fb, Rect::new(1, mh - 2, vs::LEFT_W - 1, 1), scale, vs::BAND_LINE, full);
    put_to(&mut fb, RIGHT, 0, (0, 7, 7, 2), Rect::new(vs::LEFT_W, 0, l.geo.right_w, mh), scale, full, size);
    if let Some(list) = &menu.list {
        paint_list(&mut fb, menu, list, l, scale, how, HOT, true);
    }
    put(&mut fb, LINE, 0, ZERO, Rect::new(sm::PANE_X + 2 + (l.geo.pane_w - 232) / 2, l.line_row, 232, 2), scale, full);
    for &row in &l.separators {
        put(&mut fb, SEPARATOR, 0, ZERO, Rect::new(vs::LEFT_W + (l.geo.right_w - 128) / 2, row, 133, 2), scale, full);
    }
    if l.tile.w > 0 {
        put(&mut fb, TILE, 0, ZERO, l.tile, scale, full);
    }
    match menu.hot {
        Some(Hot::Program(i)) if i < l.program_rows.len() => {
            put(&mut fb, HOT, 0, (3, 3, 3, 3), l.program_rows[i], scale, full)
        }
        Some(Hot::AllPrograms) => put(&mut fb, ALL_HOT, vs::ALL_HOT_STATE, (2, 2, 11, 6), l.all_programs, scale, full),
        Some(Hot::Right(k)) => {
            if let Some(r) = right_row(menu, l, k) {
                put(&mut fb, HOT, 0, (3, 3, 3, 3), r, scale, full);
            }
        }
        _ => {}
    }
    let font = crate::text::segoe(12, false);
    let g = &l.geo;
    for (row, r) in menu.programs.iter().zip(&l.program_rows) {
        if let Some(icon) = &row.icon {
            let at = Rect::new(
                r.x + sm::ROW_ICON_IN + (g.icon - icon.width) / 2,
                r.y + sm::ROW_ICON_IN + (g.icon - icon.height) / 2,
                icon.width,
                icon.height,
            );
            picture(&mut fb, icon, scale.rect(at), full);
        }
        // (within the row: an outside review of 2026-12-16 found a name that fits at 1x running into
        // the right column at 1.5; fitted as 7's are, `letters_within`)
        letters_within(&mut fb, scale, how, font, 12, false, (vs::NAME_X, r.y + 10), &row.name, vs::PANE_TEXT, false, full, Limit::at(r.right() - 3));
    }
    for (r, icon) in finals {
        let place = scale.rect(*r);
        if icon.width == place.w && icon.height == place.h {
            fb_icon(&mut fb, icon, place.x, place.y);
        } else {
            picture(&mut fb, icon, place, full);
        }
    }
    // All Programs, or Back while All Programs is open: the arrow and the bold word.
    let a = l.all_rows;
    let (arrow, word, word_w) = match menu.list {
        Some(_) => (BACK_ARROW, WORD_BACK, (28, 9)),
        None => (ALL_ARROW, WORD_ALL, (71, 12)),
    };
    put(&mut fb, arrow, 0, ZERO, Rect::new(13, a.y + (a.h - 18 - 1) / 2, 18, 18), scale, full);
    if let Some(label) = vs::translated_word(menu, a) {
        letters_bold(&mut fb, scale, how, label.font, 12, label.cell, label.text, 0xFF00_0000, full);
    } else {
        put(&mut fb, word, 0, ZERO, Rect::new(vs::WORD_X, a.y + vs::WORD_DOWN, word_w.0, word_w.1), scale, full);
    }
    // The search box (its fourth state as the menu opens, its first while a button is held), the
    // magnifier and the hint.
    let s = l.search_box;
    put(&mut fb, SEARCH_BOX, if menu.pressed { 0 } else { 3 }, (3, 5, 5, 5), s, scale, full);
    put(&mut fb, GLASS, 0, ZERO, Rect::new(s.x + 233, s.y + 3, 17, 17), scale, full);
    if let Some(hint) = vs::translated_hint(s) {
        letters(&mut fb, scale, how, hint.font, 12, true, hint.cell, hint.text, vs::HINT_TEXT, false, full);
    } else {
        put(&mut fb, HINT, 0, ZERO, Rect::new(s.x + 9, s.y + 8, 61, 9), scale, full);
    }
    let names = std::iter::once(menu.user.as_str()).chain(menu.right.iter().filter_map(|e| match e {
        RightEntry::Item(s) => Some(s.as_str()),
        RightEntry::Separator => None,
    }));
    // The account's name and the right column's entries within their rows, before the fold-out
    // arrow where an entry has one.
    let arrow_row = menu.arrow_entry.and_then(|k| right_row(menu, l, k));
    for (name, r) in names.zip(&l.entry_rows) {
        let right = if Some(*r) == arrow_row { r.right() - 14 } else { r.right() - 3 };
        letters_within(&mut fb, scale, how, font, 12, false, (vs::ENTRY_X, r.y + 9), name, vs::RIGHT_TEXT, false, full, Limit::at(right));
    }
    if let Some(r) = menu.arrow_entry.and_then(|k| right_row(menu, l, k)) {
        put(&mut fb, RECENT_ARROW, 0, ZERO, Rect::new(r.right() - 12, r.y + 12, 4, 7), scale, full);
    }
    // The power and lock buttons and the arrow button, each in its state.
    let state = |part: Hot, hot_state: i32, pressed_state: i32| match menu.hot {
        Some(h) if h == part && menu.pressed => pressed_state,
        Some(h) if h == part => hot_state,
        _ => vs::NORMAL,
    };
    put(&mut fb, POWER, state(Hot::ShutDown, vs::BUTTON_HOT, vs::BUTTON_PRESSED), ZERO, l.shut_down, scale, full);
    put(&mut fb, LOCK, state(Hot::Lock, vs::BUTTON_HOT, vs::BUTTON_PRESSED), ZERO, l.lock, scale, full);
    let arrow_state = state(Hot::ShutDownArrow, vs::SPLIT_HOT, vs::SPLIT_PRESSED);
    let b = l.shut_down_arrow;
    put(&mut fb, SPLIT, arrow_state, (3, 3, 3, 3), b, scale, full);
    put(
        &mut fb,
        SPLIT_GLYPH,
        arrow_state,
        ZERO,
        Rect::new(b.x + (b.w - 7) / 2, b.y + (b.h - 9) / 2, 7, 9),
        scale,
        full,
    );
    search_focus(&mut fb, menu, l, scale, full);
    let coverage = fb.pixels.iter().map(|p| (p >> 24) as u8).collect();
    for p in &mut fb.pixels {
        *p |= 0xFF00_0000;
    }
    (fb, coverage)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every master is as large as its frames, and the menu's top corners are soft (a fractional
    /// share) while its middle is opaque, at every quarter size.
    #[test]
    fn the_menu_has_soft_top_corners_and_an_opaque_body() {
        for (m, frames) in [
            (LEFT, 1),
            (ALL, 1),
            (RIGHT, 1),
            (HOT, 1),
            (ALL_HOT, 5),
            (POWER, 3),
            (LOCK, 3),
            (SPLIT, 3),
            (SPLIT_GLYPH, 3),
            (TILE, 1),
        ] {
            assert_eq!(m.pic.bytes().len() as i32, m.w * m.h * 4 * frames, "{}", m.key);
        }
        let menu = SevenMenu { vista: true, height: vs::H, user: "User".into(), ..SevenMenu::default() };
        let l = vs::layout(&menu, 600);
        for q in [5, 6, 8, 12] {
            let s = Scale::from_quarters(q);
            let (pic, cover) =
                upscale(&Recorded { menu: menu.clone(), layout: l.clone() }, s, Letters::Smooth, (vs::W, vs::H), &[]);
            assert_eq!((pic.width, pic.height), (s.len(vs::W), s.len(vs::H)));
            assert_eq!(cover[0], 0, "q {q}: the top-left corner see-through");
            assert!(
                cover[..(2 * pic.width) as usize].iter().any(|&a| a > 0 && a < 255),
                "q {q}: a fractional edge on the top rows"
            );
            let mid = (pic.height / 2 * pic.width + pic.width / 2) as usize;
            assert_eq!(cover[mid], 255, "q {q}");
            // (the last column and row the 1x edge puts on the screen: `Scale::at`)
            let (rx, by) = (s.at(vs::W) - 1, s.at(vs::H) - 1);
            assert_eq!(cover[(by * pic.width + rx) as usize], 255, "q {q}: the lower corners square");
        }
    }
}
