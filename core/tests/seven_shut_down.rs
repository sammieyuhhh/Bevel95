//! The 7 Start menu's Shut down button: its letters' and its arrow glyph's colour while the menu
//! searches and while it does not, under Windows 7 Basic and under Aero, at size 1 (`seven::menu`)
//! and at size 2 (drawn from the masters, `seven4::menu`). Windows 7 draws them white over the right
//! column (the theme's StartPanelPriv parts 37 and 23) and dark over the light band of the search
//! view (parts 38 and 24: black letters, the glyph 792 in 404040), under both themes (2026-12-16:
//! the Basic Reference PC's capture; Aero from the theme's data).

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::scale::Scale;
use bevel_core::seven::menu::{self as sm, SevenMenu};
use bevel_core::seven::search::Search;
use bevel_core::seven4;

/// What the menu is drawn over (the glass's stand-in under Aero): a mid blue.
const BACKDROP: u32 = 0xFF3A_6EA5;

fn menu(aero: bool, searching: bool) -> SevenMenu {
    SevenMenu {
        user: "User".into(),
        aero,
        search: searching.then(|| Search { text: "p".into(), ..Search::default() }),
        ..SevenMenu::default()
    }
}

/// The menu at `quarters` (4: size 1, drawn by `seven::menu`; above: from the masters) over the
/// backdrop, and its layout at 1x.
fn drawn(menu: &SevenMenu, quarters: i32) -> (Framebuffer, sm::MenuLayout) {
    let l = sm::layout(menu, 2000);
    let (w, h) = (l.geo.width, menu.height + l.geo.top);
    let mut fb = Framebuffer::new(w, h, BACKDROP);
    if quarters == 4 {
        sm::paint(&mut fb, menu, &l);
        return (fb, l);
    }
    let ((), rec) = seven4::menu::record(|| sm::paint(&mut fb, menu, &l));
    let rec = rec.expect("the menu was recorded");
    let scale = Scale::from_quarters(quarters);
    let (pic, cover) = seven4::menu::upscale(&rec, scale, seven4::bar::Letters::Smooth, (w, h), &[], None);
    let mut out = Framebuffer::new(pic.width, pic.height, 0);
    for (i, (p, a)) in pic.pixels.iter().zip(&cover).enumerate() {
        let a = u32::from(*a);
        let ch = |s: u32| (((p >> s) & 255) + ((BACKDROP >> s) & 255) * (255 - a) / 255).min(255);
        out.pixels[i] = 0xFF00_0000 | ch(16) << 16 | ch(8) << 8 | ch(0);
    }
    (out, l)
}

fn pixels(fb: &Framebuffer, r: Rect) -> Vec<u32> {
    (r.y..r.bottom()).flat_map(|y| (r.x..r.right()).map(move |x| (x, y))).map(|(x, y)| fb.get(x, y)).collect()
}

fn channels(p: u32) -> [u32; 3] {
    [(p >> 16) & 255, (p >> 8) & 255, p & 255]
}

fn white(p: u32) -> bool {
    channels(p).iter().all(|&c| c >= 0xFC)
}

fn black(p: u32) -> bool {
    channels(p).iter().all(|&c| c <= 0x20)
}

/// The glyph's dark core (404040, a few levels either way after resampling).
fn glyph_dark(p: u32) -> bool {
    channels(p).iter().all(|&c| (0x38..=0x48).contains(&c))
}

/// The letters' place (the button's face) and the arrow part's, at the size.
fn places(l: &sm::MenuLayout, quarters: i32) -> (Rect, Rect) {
    let s = Scale::from_quarters(quarters);
    (s.rect(l.shut_down.inset(1, 2, 1, 1)), s.rect(l.shut_down_arrow))
}

#[test]
fn shut_down_is_white_over_the_right_column_and_dark_while_searching() {
    for quarters in [4, 8] {
        for aero in [false, true] {
            let theme = if aero { "Aero" } else { "Basic" };
            for searching in [false, true] {
                let m = menu(aero, searching);
                let (fb, l) = drawn(&m, quarters);
                let (face, arrow) = places(&l, quarters);
                let (label, glyph) = (pixels(&fb, face), pixels(&fb, arrow));
                let what = format!("{theme} at {quarters} quarters, searching {searching}");
                if searching {
                    assert!(label.iter().any(|&p| black(p)), "{what}: black letters");
                    assert!(!label.iter().any(|&p| white(p)), "{what}: no white letters");
                    assert!(glyph.iter().any(|&p| glyph_dark(p)), "{what}: the dark glyph");
                    assert!(!glyph.iter().any(|&p| white(p)), "{what}: no white glyph");
                } else {
                    assert!(label.iter().any(|&p| white(p)), "{what}: white letters");
                    assert!(!label.iter().any(|&p| black(p)), "{what}: no black letters");
                    assert!(glyph.iter().any(|&p| white(p)), "{what}: the white glyph");
                    assert!(!glyph.iter().any(|&p| glyph_dark(p)), "{what}: no dark glyph");
                }
            }
        }
    }
}

/// At size 1 the dark glyph is the theme's 792 laid exactly: its core 404040, a column right of
/// where the white glyph stands (the Basic capture), on the same rows.
#[test]
fn the_dark_glyph_at_size_1_is_the_themes() {
    for aero in [false, true] {
        let (fb, l) = drawn(&menu(aero, true), 4);
        let a = l.shut_down_arrow;
        let (x0, y0) = (a.x + (a.w - 3 - 6) / 2 + 1, a.y + (a.h - 9) / 2);
        // 792's core: one pixel in rows 1 and 7, two in 2 and 6, three in 3 and 5, four in 4.
        for (dy, n) in [(1, 1), (2, 2), (3, 3), (4, 4), (5, 3), (6, 2), (7, 1)] {
            for dx in 1..=n {
                assert_eq!(fb.get(x0 + dx, y0 + dy) & 0xFF_FFFF, 0x40_4040, "aero {aero}: ({dx}, {dy})");
            }
        }
    }
}
