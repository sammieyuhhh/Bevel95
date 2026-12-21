//! Windows 7's popup menus, a stack's list of windows and its tooltips above size 1, drawn sharp from
//! the masters (stage 4, 2026-12-15).
//!
//! As the bar and the Start menu: the 1x painting runs as always (`seven::popup::paint`,
//! `list_paint`, `tooltip_paint`), what it was given is recorded (`record`, `note`), and the picture
//! is drawn anew at the size from that record (`upscale`, `tip`), its 100% layout times the size;
//! nothing of it is the 1x picture enlarged:
//! - a popup menu (the bar's right-click menu and its submenus, Bevel95's own submenu among them, a
//!   slot's window menu, the notification icons' menus): the border (975), the face (974), the
//!   gutter (979), the entry under the pointer (980), the separator (981), the check's background
//!   (978) and the check or bullet (the 96 DPI design at every size, as the hand-off asks), the
//!   submenu arrow (982), the window menu's four pictures (983 to 986), the letters by
//!   `seven_letters`, the access key's line one pixel times the size;
//! - a stack's list: its face (1045), the entry under the pointer (1034, its fourth state), the
//!   windows' pictures at their final size (their large picture where the bar has it), white letters;
//! - a tooltip (881): its rounded corners' fractional coverage given to the layered window as each
//!   pixel's share (the hand-off: "composite the edge coverage over the actual background").
//!
//! Size 1, `seven_drawn = exact` and Vista never come here (the platform's gate; Vista's menus are
//! never recorded).

use std::cell::RefCell;

use super::bar::Letters;
use super::menu::{Limit, Master, fill, letters_fit, letters_within, master, picture, put, put_to};
use crate::art::Look;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::paint::{EntryKind, Mark, Menu, MenuGlyph, MenuLayout};
use crate::scale::Scale;
use crate::seven::Dpi;
use crate::seven::popup::{self as sp, Geo, ListGeo};
use crate::text::split_access_key;

/// What a 1x painting of one of Windows 7's popup surfaces was given.
#[derive(Clone, Debug)]
pub enum Recorded {
    /// A popup menu and its layout (`seven::popup::paint`).
    Popup { menu: Menu, layout: MenuLayout, dpi: Dpi },
    /// A stack's list of windows (`seven::popup::list_paint`).
    List { menu: Menu, layout: MenuLayout, dpi: Dpi },
    /// A tooltip: its text and its 1x size (`seven::popup::tooltip_paint`).
    Tip { text: String, size: (i32, i32), dpi: Dpi },
    /// Vista's tooltip (`seven::popup::tooltip_paint_vista`), 2026-12-15. (Vista's menus and its
    /// group list are `Popup` and `List` with `menu.vista`.)
    VistaTip { text: String, size: (i32, i32) },
}

thread_local! {
    static RECORD: RefCell<Option<Option<Recorded>>> = const { RefCell::new(None) };
}

/// Runs `f` (a 1x painting) and gives back what the last popup surface painted in it was given.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Option<Recorded>) {
    RECORD.with(|r| *r.borrow_mut() = Some(None));
    let out = f();
    let rec = RECORD.with(|r| r.borrow_mut().take()).flatten();
    (out, rec)
}

/// Called by the 1x painters: what they were given, made (`make`) and kept only while a recording
/// runs.
pub(crate) fn note(make: impl FnOnce() -> Recorded) {
    RECORD.with(|r| {
        if let Some(slot) = r.borrow_mut().as_mut() {
            *slot = Some(make());
        }
    });
}

// The masters (the hand-off's `menus-popup` and, for the list, `preview`).
const BORDER: Master = master!("seven4/popup-border-975", 12, 12, 1);
const FACE: Master = master!("seven4/popup-background-974", 4, 4, 1);
const GUTTER: Master = master!("seven4/popup-gutter-979", 12, 4, 1);
const ITEM: Master = master!("seven4/popup-item-980", 28, 84, 4);
const SEPARATOR: Master = master!("seven4/popup-separator-981", 4, 24, 1);
const CHECK_BACK: Master = master!("seven4/popup-check-back-978", 28, 28, 3);
const CHECK: Master = master!("seven4/popup-check-96", 64, 64, 4);
const ARROW: Master = master!("seven4/popup-arrow-982", 36, 36, 2);
const CLOSE: Master = master!("seven4/popup-close-983", 44, 40, 2);
const MAXIMIZE: Master = master!("seven4/popup-maximize-984", 44, 40, 2);
const MINIMIZE: Master = master!("seven4/popup-minimize-985", 44, 40, 2);
const RESTORE: Master = master!("seven4/popup-restore-986", 44, 40, 2);
const TIP: Master = master!("seven4/tooltip-881", 36, 88, 1);
const LIST_FACE: Master = master!("seven4/stack-list-1045", 20, 20, 1);
const LIST_HOT: Master = master!("seven4/stack-list-hot-1034", 28, 56, 5);
// Vista's own (2026-12-15, the delivery's `popup`): the entry under the pointer, the check's
// background, the group's dark list and its entry, the tooltip. The border, face, gutter, check,
// arrow, window commands and separator are 7's above: Vista's 100% pictures of them are Windows 7's
// byte for byte (the separator's every row 981's).
const V_ITEM: Master = master!(Vista, "vista4/menu-hot", 52, 84, 4);
const V_CHECK_BACK: Master = master!(Vista, "vista4/menu-check-back", 28, 28, 3);
const V_LIST_FACE: Master = master!(Vista, "vista4/group-list", 212, 196, 1);
const V_LIST_HOT: Master = master!(Vista, "vista4/group-list-hot", 424, 108, 3);
const V_TIP: Master = master!(Vista, "vista4/tooltip", 40, 88, 1);

const ZERO: super::Margins = (0, 0, 0, 0);

/// A label with its access key ("&") at the 1x cell (x, y), the key's line under it when `keys`;
/// its letters within the 1x column `right` (`letters_within`: the shortcut, the arrow or the close
/// button's room beyond; the review of 2026-12-16). A label cut there shows no key's line.
#[allow(clippy::too_many_arguments)]
fn label(fb: &mut Framebuffer, scale: Scale, how: Letters, dpi: Dpi, (x, y): (i32, i32), text: &str, color: u32, keys: bool, clip: Rect, right: i32) {
    let font = dpi.letters(false);
    let (plain, key) = split_access_key(text);
    let cut = letters_within(fb, scale, how, font, dpi.segoe_px(), false, (x, y), &plain, color, false, clip, Limit::at(right));
    if let Some(k) = key.filter(|_| keys && !cut) {
        if crate::language::current() != crate::language::Language::En {
            if let Some(line) = super::menu::key_line(scale, how, dpi, (x, y), &plain, k) {
                fb.fill(line, color);
            }
            return;
        }
        let before: String = plain.chars().take(k).collect();
        let ch: String = plain.chars().skip(k).take(1).collect();
        let (x0, w) = (x + font.measure(&before), font.measure(&ch).max(1));
        fill(fb, Rect::new(x0, y + font.ascent + 1, w, 1), scale, color, clip);
    }
}

/// The popup menu drawn at `scale` (above 1) from what its 1x painting was given: the picture, as
/// large as the 1x one enlarged (`Scale::len` of its width and height), opaque.
pub fn upscale_popup(menu: &Menu, l: &MenuLayout, dpi: Dpi, scale: Scale, how: Letters) -> Framebuffer {
    let g = Geo::of(dpi);
    let font = dpi.letters(false);
    let (w, h) = (l.width, l.height);
    let mut fb = Framebuffer::new(scale.len(w), scale.len(h), 0);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    // (the border over the whole window, to the canvas's last pixel: `put_to`; an outside review of
    // 2026-12-16 found it ending a pixel short in black at 1.25 and 1.75)
    put_to(&mut fb, BORDER, 0, (1, 1, 1, 1), Rect::new(0, 0, w, h), scale, clip, (w, h));
    let inner = Rect::new(g.border, g.border, w - 2 * g.border, h - 2 * g.border);
    put(&mut fb, FACE, 0, ZERO, inner, scale, clip);
    put(&mut fb, GUTTER, 0, (0, 2, 0, 0), Rect::new(g.border, g.border, g.gutter, inner.h), scale, clip);
    for (i, (e, r)) in menu.entries.iter().zip(&l.rects).enumerate() {
        if e.kind == EntryKind::Separator {
            put(&mut fb, SEPARATOR, 0, ZERO, Rect::new(g.border + g.gutter, r.y + 1, w - 2 * g.border - g.gutter, 6), scale, clip);
            continue;
        }
        if menu.hover == Some(i) {
            if menu.vista {
                put(&mut fb, V_ITEM, if e.disabled { 3 } else { 1 }, (6, 6, 4, 4), *r, scale, clip);
            } else {
                put(&mut fb, ITEM, if e.disabled { 3 } else { 1 }, (3, 3, 3, 3), *r, scale, clip);
            }
        }
        let off = i32::from(e.disabled);
        if let Some(mark) = e.mark {
            // (the 1x painting's square of the check and 6, centred in the entry; the check the 96
            // DPI design's 16 centred in it)
            let side = g.check + 6;
            let back = Rect::new(g.border, r.y + (r.h - side) / 2, side, side);
            put(&mut fb, if menu.vista { V_CHECK_BACK } else { CHECK_BACK }, 1 - off, (3, 3, 3, 3), back, scale, clip);
            let state = match mark {
                Mark::Check => off,
                Mark::Bullet => 2 + off,
            };
            let c = g.check;
            put(&mut fb, CHECK, state, ZERO, Rect::new(back.x + (back.w - c) / 2, back.y + (back.h - c) / 2, c, c), scale, clip);
        }
        if let Some(glyph) = e.glyph {
            let pic = match glyph {
                MenuGlyph::Restore => RESTORE,
                MenuGlyph::Minimize => MINIMIZE,
                MenuGlyph::Maximize => MAXIMIZE,
                MenuGlyph::Close => CLOSE,
            };
            put(&mut fb, pic, off, ZERO, Rect::new(g.border + (g.gutter - 11) / 2, r.y + (r.h - 10) / 2, 11, 10), scale, clip);
        }
        // An entry's program picture (Quick Launch's "»" list under Vista): resampled to its box
        // times the size, never in blocks; the platform lays one read at the final size over it.
        if let (Some(icon), None, None) = (&e.icon, e.mark, e.glyph) {
            let b = crate::seven::popup::icon_box(dpi, *r);
            // Explorer supplies 4x sources. Their size describes the image,
            // never a request to paint outside the entry's 16-pixel gutter.
            let (w, h) = (icon.width.min(b.w), icon.height.min(b.h));
            let at = Rect::new(b.x + (b.w - w) / 2, b.y + (b.h - h) / 2, w, h);
            picture(&mut fb, icon, scale.rect(at), clip);
        }
        let color = match (e.disabled, menu.vista) {
            (true, true) => sp::VISTA_DISABLED,
            (true, false) => sp::DISABLED,
            _ => sp::TEXT,
        };
        let (text, shortcut) = e.parts();
        let y = sp::text_top(font, r.y, r.h, sp::TEXT_DY);
        let shortcut_right = if menu.vista { sp::VISTA_SHORTCUT_RIGHT } else { g.border + 22 };
        // (the label before its shortcut, else before the submenu's arrow, else within the face)
        let right = match shortcut {
            Some(s) => w - shortcut_right - font.measure(s) - 4,
            None if e.kind == EntryKind::Submenu => w - 19 - 2,
            None => w - g.border - 2,
        };
        if e.bold && menu.explorer_bold && !menu.vista {
            let bold = crate::text::segoe_bold(dpi.segoe_px());
            let y = sp::text_top(bold, r.y, r.h, sp::TEXT_DY);
            let (plain, key) = split_access_key(text);
            super::menu::letters_bold(&mut fb, scale, how, bold, dpi.segoe_px(), (g.text_x, y), &plain, color, clip);
            if let Some(k) = key.filter(|_| menu.show_keys)
                && let Some(line) = super::menu::bold_key_line(scale, how, dpi, (g.text_x, y), &plain, k)
            {
                fb.fill(line, color);
            }
        } else {
            label(&mut fb, scale, how, dpi, (g.text_x, y), text, color, menu.show_keys, clip, right);
        }
        if let Some(s) = shortcut {
            letters_within(&mut fb, scale, how, font, dpi.segoe_px(), false, (w - shortcut_right - font.measure(s), y), s, color, false, clip, Limit::at(w - g.border));
        }
        if e.kind == EntryKind::Submenu {
            put(&mut fb, ARROW, off, ZERO, Rect::new(w - 19, r.y + (r.h - 9) / 2, 9, 9), scale, clip);
        }
    }
    opaque(fb)
}

/// The colours over black made opaque (a plain window shows them so; the 1x painting is laid over
/// black the same way).
fn opaque(mut fb: Framebuffer) -> Framebuffer {
    for p in &mut fb.pixels {
        *p |= 0xFF00_0000;
    }
    fb
}

/// A stack's list drawn at `scale` (above 1) from what its 1x painting was given; `bigs`: each
/// window's large picture where the bar has one (drawn at the final size instead of the entry's
/// small one).
pub fn upscale_list(menu: &Menu, l: &MenuLayout, dpi: Dpi, scale: Scale, how: Letters, bigs: &[Option<Icon>]) -> Framebuffer {
    if menu.vista {
        return upscale_vista_list(menu, l, scale, how, bigs);
    }
    let g = ListGeo::of(dpi);
    let font = dpi.letters(false);
    let mut fb = Framebuffer::new(scale.len(l.width), scale.len(l.height), 0);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    put_to(&mut fb, LIST_FACE, 0, (2, 2, 2, 2), Rect::new(0, 0, l.width, l.height), scale, clip, (l.width, l.height));
    for (i, (e, r)) in menu.entries.iter().zip(&l.rects).enumerate() {
        if menu.hover == Some(i) {
            put(&mut fb, LIST_HOT, 3, (3, 3, 3, 6), *r, scale, clip);
        }
        let row = Rect::new(r.x, r.y, r.w, g.pitch);
        let place = Rect::new(r.x + g.icon_x, row.y + (row.h - g.icon) / 2, g.icon, g.icon);
        match (bigs.get(i).cloned().flatten(), &e.icon) {
            (Some(big), _) => picture(&mut fb, &big, scale.rect(place), clip),
            (None, Some(icon)) => {
                let at = Rect::new(place.x + (g.icon - icon.width) / 2, place.y + (g.icon - icon.height) / 2, icon.width, icon.height);
                picture(&mut fb, icon, scale.rect(at), clip);
            }
            (None, None) => {}
        }
        let y = sp::text_top(font, row.y, row.h, 1);
        // (before the room the list keeps for Windows' close button: 7, 14, 7)
        label(&mut fb, scale, how, dpi, (r.x + g.icon_x + g.icon + g.gap, y), &e.label, sp::LIST_TEXT, false, clip, r.right() - 21);
    }
    opaque(fb)
}

/// Vista's group list (`seven::popup::vista_list_paint`) at `scale` from its masters: the dark face
/// (margins 2, 3, 2, 3), the entry under the pointer (its second state, at 2, 1 in, 4 narrower and a
/// row shorter: margins 1, 2, 1, 1), the windows' pictures at their final size where the bar has
/// them large (`bigs`), else resampled, the white names.
fn upscale_vista_list(menu: &Menu, l: &MenuLayout, scale: Scale, how: Letters, bigs: &[Option<Icon>]) -> Framebuffer {
    let dpi = Dpi::P100;
    let font = dpi.letters(false);
    let mut fb = Framebuffer::new(scale.len(l.width), scale.len(l.height), 0);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    put_to(&mut fb, V_LIST_FACE, 0, (2, 3, 2, 3), Rect::new(0, 0, l.width, l.height), scale, clip, (l.width, l.height));
    for (i, (e, r)) in menu.entries.iter().zip(&l.rects).enumerate() {
        if menu.hover == Some(i) {
            put(&mut fb, V_LIST_HOT, 1, (1, 2, 1, 1), Rect::new(r.x + 2, r.y + 1, r.w - 4, r.h - 1), scale, clip);
        }
        let place = Rect::new(r.x + sp::VISTA_LIST_ICON_X, r.y + (r.h - 16) / 2, 16, 16);
        match (bigs.get(i).cloned().flatten(), &e.icon) {
            (Some(big), _) => picture(&mut fb, &big, scale.rect(place), clip),
            (None, Some(icon)) => {
                let at = Rect::new(place.x + (16 - icon.width) / 2, r.y + (r.h - icon.height) / 2, icon.width, icon.height);
                picture(&mut fb, icon, scale.rect(at), clip);
            }
            (None, None) => {}
        }
        let y = sp::text_top(font, r.y, r.h, 0);
        label(&mut fb, scale, how, dpi, (r.x + sp::VISTA_LIST_ICON_X + 16 + sp::VISTA_LIST_TEXT_GAP, y), &e.label, sp::LIST_TEXT, false, clip, r.right() - 4);
    }
    opaque(fb)
}

/// A tooltip for `text`, 1x size `size`, drawn at `scale` (above 1) from its master: the picture
/// over black and each pixel's share (its rounded corners fractional), as a layered window takes
/// them.
pub fn tip(text: &str, size: (i32, i32), dpi: Dpi, scale: Scale, how: Letters) -> (Framebuffer, Vec<u8>) {
    tip_of(TIP, text, size, dpi, scale, how)
}

/// Vista's tooltip (its own master, 771's) at `scale`, as `tip`.
pub fn vista_tip(text: &str, size: (i32, i32), scale: Scale, how: Letters) -> (Framebuffer, Vec<u8>) {
    tip_of(V_TIP, text, size, Dpi::P100, scale, how)
}

fn tip_of(master: Master, text: &str, size: (i32, i32), dpi: Dpi, scale: Scale, how: Letters) -> (Framebuffer, Vec<u8>) {
    let (w, h) = size;
    let font = dpi.letters(false);
    let mut fb = Framebuffer::new(scale.len(w), scale.len(h), 0);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    put_to(&mut fb, master, 0, (4, 4, 4, 4), Rect::new(0, 0, w, h), scale, clip, (w, h));
    let x = 6;
    // (the box hugs its text: Windows 7's own letters kept within the 1x line times the size)
    for (y, line) in sp::tip_rows(font, text, h) {
        letters_fit(&mut fb, scale, how, font, dpi.segoe_px(), false, (x, y), line, sp::TIP_TEXT, false, clip, true);
    }
    let shares = fb.pixels.iter().map(|p| (p >> 24) as u8).collect();
    (opaque(fb), shares)
}

/// What was recorded drawn at `scale`: a menu's or list's opaque picture (`bigs` the list's large
/// pictures), or a tooltip's picture and shares.
pub fn upscale(rec: &Recorded, scale: Scale, how: Letters, bigs: &[Option<Icon>]) -> (Framebuffer, Option<Vec<u8>>) {
    match rec {
        Recorded::Popup { menu, layout, dpi } => (upscale_popup(menu, layout, *dpi, scale, how), None),
        Recorded::List { menu, layout, dpi } => (upscale_list(menu, layout, *dpi, scale, how, bigs), None),
        Recorded::Tip { text, size, dpi } => {
            let (pic, shares) = tip(text, *size, *dpi, scale, how);
            (pic, Some(shares))
        }
        Recorded::VistaTip { text, size } => {
            let (pic, shares) = vista_tip(text, *size, scale, how);
            (pic, Some(shares))
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Every master is as large as its frames.
    #[test]
    fn every_master_has_its_frames() {
        for (m, frames) in [
            (BORDER, 1),
            (FACE, 1),
            (GUTTER, 1),
            (ITEM, 4),
            (SEPARATOR, 1),
            (CHECK_BACK, 3),
            (CHECK, 4),
            (ARROW, 2),
            (CLOSE, 2),
            (MAXIMIZE, 2),
            (MINIMIZE, 2),
            (RESTORE, 2),
            (TIP, 1),
            (LIST_FACE, 1),
            (LIST_HOT, 5),
        ] {
            assert_eq!(m.pic.bytes().len() as i32, m.w * m.h * 4 * frames, "{}", m.key);
        }
    }

    /// The tooltip's corners are see-through and its middle opaque, at every quarter size.
    #[test]
    fn a_tooltip_has_soft_corners_and_an_opaque_middle() {
        for q in 5..=16 {
            let s = Scale::from_quarters(q);
            let (pic, shares) = tip("Start", (37, 20), Dpi::P100, s, Letters::Smooth);
            assert_eq!((pic.width, pic.height), (s.len(37), s.len(20)));
            assert_eq!(shares[0], 0, "q {q}");
            assert_eq!(shares[(pic.height / 2 * pic.width + pic.width / 2) as usize], 255, "q {q}");
            assert!(shares.iter().any(|&a| a > 0 && a < 255), "q {q}: a fractional edge");
        }
    }
}
