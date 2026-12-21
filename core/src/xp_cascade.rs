//! Windows XP's Start menu fold-outs (Luna, blue): All Programs, every folder under it and My
//! Recent Documents, as `MenuStyle::XpCascade` (2026-12-09; measured on the XP Reference PC, the
//! captures `winxp-truecolor-allprograms*` and `winxp-truecolor-foldout-*`).
//!
//! XP draws them with its theme's StartMenu::Toolbar parts, laid by `xp::paint_part`:
//! - the background, StartGroupBackground (184x22, margins 6, 5, 3, 4): white with a blue frame and
//!   a 6-column blue band on the left; it is stretched over the whole menu, and the rows lie over it
//!   from the menu's first row to its last (the frame's top and bottom rows show only where a row
//!   leaves them, in the band and in the last column);
//! - a row under the pointer, StartMenu::Toolbar.Button (StartGroupToolbarButton, 8x6, three states
//!   of 2 rows, margins 6, 1, 0, 0, red see-through): state 1 is 1665CB from the row's 7th column to
//!   its last, the band left as it is;
//! - a separator, StartMenu::MenuBand.Seperator (StartGroupSeperator, 185x9, margins 6, 1, 3, 0,
//!   alpha): 8 rows, a fading grey line on its 5th row and a near-white one under it.
//!
//! Rows are 23 high, the 16x16 picture 12 columns in and 5 rows down, the label (Tahoma 8, black;
//! white under the pointer) 36 columns in with its capitals 9 rows down, a folder's arrow (the
//! classic 4x7 triangle) ending 6 columns before the row's end, 9 rows down. A menu is as wide as
//! its longest label plus 58 (All Programs and its folders; with or without arrows) or plus 48 (My
//! Recent Documents). A menu that does not fit the screen's height goes on in further columns as
//! wide as the first, 2 columns apart, a 1-pixel ACA899 line in the first of the two from the
//! menu's 3rd row to its 3rd last; the menu is the columns' widths together (so the last column
//! loses its last 2 columns, as on the PC). Windows' drop shadow lies 5 pixels right of and below
//! the menu (`SHADOW`, measured), inside Bevel95's window. An empty folder and an empty My Recent
//! Documents show one row "(Empty)" in black, which the pointer highlights and which does nothing.
//!
//! Not built (PROVISIONAL, decisions.md): XP's highlight of newly installed programs (light orange
//! FEEAB6, StartMenu::MenuBand.NewAppButton); the pressed state (Toolbar.Button state 2, 114D9D);
//! the menus' fade-in; infotips; right-click menus on rows; dragging rows.

use crate::art::{self, Look};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::paint::{EntryKind, Menu, MenuLayout};
use crate::text::Fonts;

const BACKGROUND_PIC: art::Pic = art::pic_exactly::<{ 184 * 22 * 4 }>("xp/menu-group", Look::WinXp);
const BUTTON_PIC: art::Pic = art::pic_exactly::<{ 8 * 6 * 4 }>("xp/menu-group-button", Look::WinXp);
const SEPARATOR_PIC: art::Pic = art::pic_exactly::<{ 185 * 9 * 4 }>("xp/menu-group-separator", Look::WinXp);
const SHADOW_PIC: art::Pic = art::pic_exactly::<{ 5 * 21 * 4 }>("xp/menu-cascade-shadow", Look::WinXp);
/// XP's folder picture (shell32 20 at 16) as XP lays it on a row: its premultiplied colour, cut
/// from the PC's capture, with the icon's own alpha (its file's colours are a level off what XP
/// draws, as for the Start menu's pictures).
const FOLDER_PIC: art::Pic = art::pic_exactly::<{ 16 * 16 * 4 }>("xp/menu-group-folder", Look::WinXp);

/// A row's height and a separator's.
pub const ROW_H: i32 = 23;
pub const SEP_H: i32 = 8;
/// A row's picture and label, from its top-left corner.
const ICON_X: i32 = 12;
const ICON_Y: i32 = 5;
const TEXT_X: i32 = 36;
const CAP_Y: i32 = 9;
/// What a row is wider than its label beyond `TEXT_X`: XP's programs menus (58 in all) and its My
/// Recent Documents (48).
const PAD_PROGRAMS: i32 = 22;
const PAD_DOCUMENTS: i32 = 12;
/// Between two columns (the line in the first of the two).
const COLUMN_GAP: i32 = 2;
const COLUMN_LINE: u32 = 0xFFAC_A899;
/// The drop shadow's width right of the menu and its height below it.
pub const SHADOW: i32 = 5;
const TEXT: u32 = 0xFF00_0000;
const TEXT_HOT: u32 = 0xFFFF_FFFF;

/// `xp::paint_part` with the middle columns sampled at `(d·sn + sn/2) / dn`: the same as XP's rule
/// there when the middle grows, and what the PC shows when it shrinks (My Recent Documents, 82 wide:
/// its frame's top row from the background's 173 middle columns into 71; `xp::theme_index`'s
/// `min(sn, dn)/2` puts 3 of its columns one column early, PROVISIONAL there).
fn lay(fb: &mut Framebuffer, pic: &Icon, states: i32, state: i32, margins: (i32, i32, i32, i32), r: Rect) {
    let sh = pic.height / states.max(1);
    let (l, rt, t, b) = margins;
    let column = |d: i32| {
        let (sm, dm) = (pic.width - l - rt, r.w - l - rt);
        if d < l || d >= r.w - rt || sm <= 0 || dm <= 0 {
            crate::xp::theme_index(d, r.w, pic.width, l, rt, false)
        } else {
            l + (((d - l) * sm + sm / 2) / dm).min(sm - 1)
        }
    };
    for y in 0..r.h {
        let sy = state * sh + crate::xp::theme_row(y, r.h, sh, t, b, false);
        for x in 0..r.w {
            let p = pic.pixels[(sy * pic.width + column(x)) as usize];
            let a = p >> 24;
            if a == 255 {
                fb.set(r.x + x, r.y + y, p);
            } else if a > 0 {
                // premultiplied with the floor, laid as AlphaBlend does (`xp::paint_part`)
                let pm = |s: u32| ((p >> s) & 255) * a / 255;
                fb.over_premultiplied(r.x + x, r.y + y, (a << 24) | (pm(16) << 16) | (pm(8) << 8) | pm(0));
            }
        }
    }
}

/// An RGBA picture `w` wide.
fn pic(bytes: impl AsRef<[u8]>, w: i32) -> Icon {
    let bytes = bytes.as_ref();
    let pixels: Vec<u32> = bytes.chunks(4).map(|p| u32::from(p[3]) << 24 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2])).collect();
    Icon { width: w, height: pixels.len() as i32 / w, pixels }
}

/// The width of one column of `menu`.
pub fn column_width(fonts: &Fonts, menu: &Menu) -> i32 {
    let widest = menu.entries.iter().filter(|e| e.kind != EntryKind::Separator).map(|e| fonts.regular.measure_label(&e.label)).max().unwrap_or(0);
    TEXT_X + widest + if menu.xp_documents { PAD_DOCUMENTS } else { PAD_PROGRAMS }
}

/// The tallest a menu may be on a screen `screen_h` rows high (1x): its rows go on in another
/// column past it. Measured once (40 rows at 600: 25 in the first column, 575 rows, top at 24):
/// the screen less one row and the row kept under the menu (PROVISIONAL: other heights not seen).
pub fn max_height(screen_h: i32) -> i32 {
    screen_h - 1 - ROW_H
}

/// Lays out `menu` for menus at most `max_h` high (`max_height`): rows down, then on in further
/// columns. The layout includes the drop shadow (`SHADOW` right and below); `menu_size` gives the
/// menu itself.
pub fn layout(fonts: &Fonts, menu: &Menu, max_h: i32) -> MenuLayout {
    let b = column_width(fonts, menu);
    let (mut x, mut y, mut bottom) = (0, 0, 0);
    let mut rects = Vec::with_capacity(menu.entries.len());
    let mut columns = vec![(0, b)];
    let mut lines = Vec::new();
    for e in &menu.entries {
        let h = if e.kind == EntryKind::Separator { SEP_H } else { ROW_H };
        if y + h > max_h && y > 0 {
            x += b + COLUMN_GAP;
            y = 0;
            columns.push((x, b));
            lines.push(x - COLUMN_GAP);
        }
        rects.push(Rect::new(x, y, b, h));
        y += h;
        bottom = bottom.max(y);
    }
    let w = b * columns.len() as i32;
    MenuLayout { width: w + SHADOW, height: bottom.max(ROW_H) + SHADOW, rects, shortcut_x: 0, frame: 0, columns, lines, scroll: None }
}

/// The menu's own width and height (without the shadow).
pub fn menu_size(layout: &MenuLayout) -> (i32, i32) {
    (layout.width - SHADOW, layout.height - SHADOW)
}

/// The box a row opens its fold-out beside (1x, from the menu's corner): the row, within the menu.
pub fn row_box(layout: &MenuLayout, index: usize) -> Option<Rect> {
    let r = *layout.rects.get(index)?;
    let (w, _) = menu_size(layout);
    Some(Rect::new(r.x, r.y, r.w.min(w - r.x), r.h))
}

/// Where a fold-out `w`x`h` (screen pixels, without its shadow) stands beside the box `from` it
/// opens from, on `screen`: its left edge on the box's right (left of the box when it does not
/// fit there: PROVISIONAL, not seen), its top on the box's top, or with `up` its bottom on the
/// box's bottom (All Programs); a menu that would run past the screen's last row but one moves up
/// until it ends there (the PC: Accessories at 254..598 of 600, the two-column Long at 24..598),
/// never above the screen's top. `one` is a 1x pixel at the size in force.
pub fn place(w: i32, h: i32, from: Rect, up: bool, screen: Rect, one: i32) -> (i32, i32) {
    let x = if from.right() + w <= screen.right() { from.right() } else { (from.x - w).max(screen.x) };
    let y = if up { from.bottom() - h } else { from.y };
    let y = y.min(screen.bottom() - one - h).max(screen.y);
    (x, y)
}

/// Paints `menu` laid out by `layout` (`fb` the layout's size: the menu and its shadow).
pub fn paint(fb: &mut Framebuffer, fonts: &Fonts, menu: &Menu, layout: &MenuLayout) {
    let (w, h) = menu_size(layout);
    shadow(fb, w, h);
    lay(fb, &pic(BACKGROUND_PIC, 184), 1, 0, (6, 5, 3, 4), Rect::new(0, 0, w, h));
    for &x in &layout.lines {
        fb.vline(x, 2, h - 4, COLUMN_LINE);
    }
    let button = pic(BUTTON_PIC, 8);
    let separator = pic(SEPARATOR_PIC, 185);
    let folder = pic(FOLDER_PIC, 16);
    for (i, (e, &r)) in menu.entries.iter().zip(&layout.rects).enumerate() {
        if e.kind == EntryKind::Separator {
            lay(fb, &separator, 1, 0, (6, 1, 3, 0), r);
            continue;
        }
        let hot = menu.hover == Some(i);
        if hot {
            // (the last column's rows end at the menu's edge, 2 short: the window clips them)
            lay(fb, &button, 3, 1, (6, 1, 0, 0), Rect { w: r.w.min(w - r.x), ..r });
        }
        if e.kind == EntryKind::Submenu {
            // A folder: XP's own folder picture as XP lays it (premultiplied, `FOLDER_PIC`).
            for (k, &p) in folder.pixels.iter().enumerate() {
                fb.over_premultiplied(r.x + ICON_X + k as i32 % 16, r.y + ICON_Y + k as i32 / 16, p);
            }
        } else if let Some(icon) = &e.icon {
            fb.draw_icon(icon, r.x + ICON_X, r.y + ICON_Y);
        }
        let color = if hot { TEXT_HOT } else { TEXT };
        let font = fonts.regular;
        let y = r.y + CAP_Y + 8 - font.ascent;
        font.draw_label(fb, (r.x + TEXT_X, y), &e.label, i32::MAX, color, menu.show_keys);
        if e.kind == EntryKind::Submenu {
            let (ax, ay) = (r.right() - 9, r.y + 9);
            for row in 0..7 {
                fb.hline(ax, ay + row, 4 - (row - 3).abs(), color);
            }
        }
    }
}

/// Windows' drop shadow right of and below a menu `w`x`h` at the corner: each pixel's share of
/// black (`xp/menu-cascade-shadow`, measured against the Start menu under it): rows 0..4 the right
/// shadow's first 5 rows (it starts 5 rows below the menu's top), row 5 the right shadow further
/// down, rows 6..10 the corner below and right, rows 11..15 the bottom shadow's first 5 columns (it
/// starts 5 columns right of the menu's left), rows 16..20 the bottom shadow further right (its
/// first column).
fn shadow(fb: &mut Framebuffer, w: i32, h: i32) {
    let s = pic(SHADOW_PIC, 5);
    let at = |x: i32, y: i32| s.pixels[(y * 5 + x) as usize];
    for dx in 0..SHADOW {
        for y in SHADOW..h + SHADOW {
            let share = if y < 2 * SHADOW { at(dx, y - SHADOW) } else if y < h { at(dx, 5) } else { at(dx, 6 + y - h) };
            fb.over_premultiplied(w + dx, y, share);
        }
    }
    for dy in 0..SHADOW {
        for x in SHADOW..w {
            let share = if x < 2 * SHADOW { at(x - SHADOW, 11 + dy) } else { at(0, 16 + dy) };
            fb.over_premultiplied(x, h + dy, share);
        }
    }
}

/// XP's My Recent Documents (the PC: only the documents, by name, no "My Documents" row; with none
/// one "(Empty)" row): its entries, each document's picture from `icon`.
pub fn documents_menu(docs: &[crate::programs::Item], mut icon: impl FnMut(&crate::programs::Item) -> Option<Icon>) -> Menu {
    let mut entries: Vec<crate::paint::MenuEntry> = docs.iter().map(|d| crate::paint::MenuEntry::item(&crate::text::escape_access_keys(&d.name), icon(d))).collect();
    if entries.is_empty() {
        let mut empty = crate::paint::MenuEntry::item(crate::language::tr("(Empty)"), None);
        empty.disabled = true;
        entries.push(empty);
    }
    Menu { xp_documents: true, ..Menu::new(entries) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::MenuEntry;
    use crate::text::Font;

    fn fonts_and<R>(f: impl FnOnce(&Fonts) -> R) -> R {
        let regular = Font::parse(include_str!("../tests/fixtures/tahoma-11px.font")).unwrap();
        let bold = Font::parse(include_str!("../tests/fixtures/tahoma-11px-bold.font")).unwrap();
        f(&Fonts { regular: &regular, bold: &bold })
    }

    fn entries(n: usize) -> Menu {
        Menu::new((10..10 + n).map(|i| MenuEntry::item(&format!("Entry {i}"), None)).collect())
    }

    /// The widths measured on the PC: the longest label plus 58 (All Programs 217 for "Set Program
    /// Access and Defaults", Games 163 without arrows, Accessories 198, System Tools 222, the
    /// "(Empty)" row 96, a column of "Entry NN" 99), plus 48 for My Recent Documents (82).
    #[test]
    fn widths_are_the_longest_label_and_xps_room() {
        fonts_and(|f| {
            let one = |label: &str, docs: bool| Menu { xp_documents: docs, ..Menu::new(vec![MenuEntry::item(label, None)]) };
            assert_eq!(column_width(f, &one("Set Program Access and Defaults", false)), 217);
            assert_eq!(column_width(f, &one("Internet Backgammon", false)), 163);
            assert_eq!(column_width(f, &one("Program Compatibility Wizard", false)), 198);
            assert_eq!(column_width(f, &one("Files and Settings Transfer Wizard", false)), 222);
            assert_eq!(column_width(f, &one("(Empty)", false)), 96);
            assert_eq!(column_width(f, &entries(40)), 99);
            assert_eq!(column_width(f, &one("Budget", true)), 82);
        });
    }

    /// Rows 23 high and separators 8 from the menu's first row; a long menu goes on in a second
    /// column (the PC: 40 rows at 600, 25 in the first, the second at the first's width plus 2, the
    /// line 2 before it, the menu 198 wide for two columns of 99); nothing overlaps; the layout
    /// carries the shadow.
    #[test]
    fn a_long_menu_goes_on_in_columns() {
        fonts_and(|f| {
            let mut m = entries(3);
            m.entries.insert(1, MenuEntry::separator());
            let l = layout(f, &m, max_height(600));
            assert_eq!(l.rects[0], Rect::new(0, 0, column_width(f, &m), 23));
            assert_eq!((l.rects[1].y, l.rects[1].h, l.rects[2].y), (23, 8, 31));
            assert_eq!(menu_size(&l), (column_width(f, &m), 23 * 3 + 8));
            let l = layout(f, &entries(40), max_height(600));
            assert_eq!(l.columns, vec![(0, 99), (101, 99)]);
            assert_eq!(l.lines, vec![99]);
            assert_eq!(menu_size(&l), (198, 575));
            assert_eq!(l.rects.iter().filter(|r| r.x == 0).count(), 25);
            assert_eq!(l.rects[25], Rect::new(101, 0, 99, 23), "the 26th row tops the second column");
            assert_eq!((l.width, l.height), (198 + SHADOW, 575 + SHADOW));
            // Three columns on a short screen; every row inside the menu but the last column's
            // clipped 2 pixels.
            let l = layout(f, &entries(40), max_height(400));
            assert_eq!(l.columns.len(), 3);
            assert_eq!(menu_size(&l).0, 3 * 99);
            for (i, a) in l.rects.iter().enumerate() {
                for b in l.rects.iter().skip(i + 1) {
                    assert!(!(a.x < b.right() && b.x < a.right() && a.y < b.bottom() && b.y < a.bottom()));
                }
            }
            // Every row is found by its place (the keys' Left and Right go to the column beside).
            for (i, r) in l.rects.iter().enumerate() {
                assert_eq!(l.hit(&entries(40), crate::paint::MenuStyle::XpCascade, r.x + 20, r.y + 5), Some(i));
            }
            let m = entries(40);
            assert_eq!(l.beside(&m, crate::paint::MenuStyle::XpCascade, 3, 1).map(|j| l.column_of(j)), Some(1));
        });
    }

    /// Where a fold-out stands (the PC at 800x600): All Programs from its box x 8..144, rows 500..523
    /// up to row 523 (217..523 for its 307 rows); Accessories beside its row at 362, its top on the
    /// row's; moved up to end on row 598 when it would run further (the old Accessories capture
    /// 254..598; the two-column Long 24..598).
    #[test]
    fn fold_outs_stand_where_xp_put_them() {
        let screen = Rect::new(0, 0, 800, 600);
        assert_eq!(place(217, 307, Rect::new(8, 500, 137, 24), true, screen, 1), (145, 217));
        assert_eq!(place(198, 345, Rect::new(145, 248, 217, 23), false, screen, 1), (362, 248));
        assert_eq!(place(198, 345, Rect::new(145, 294, 217, 23), false, screen, 1), (362, 254));
        assert_eq!(place(198, 575, Rect::new(145, 317, 217, 23), false, screen, 1), (362, 24));
        assert_eq!(place(198, 345, Rect::new(700, 100, 90, 23), false, screen, 1), (502, 100), "no room right: left of the box");
        assert_eq!(place(222, 207, Rect::new(362, 317, 198, 23), false, screen, 1), (560, 317), "a third level");
    }

    /// My Recent Documents under XP: the documents only; "(Empty)" with none.
    #[test]
    fn my_recent_documents_lists_the_documents_only() {
        let docs = [crate::programs::Item { name: "Budget".into(), target: "C:\\b.lnk".into() }];
        let m = documents_menu(&docs, |_| None);
        assert_eq!(m.entries.len(), 1);
        assert!(m.xp_documents);
        let m = documents_menu(&[], |_| None);
        assert_eq!(m.entries[0].label, "(Empty)");
        assert!(m.selectable(0, crate::paint::MenuStyle::XpCascade), "XP highlights its (Empty) row");
    }

    #[test]
    fn translated_empty_row_fits_the_recent_documents_foldout() {
        for lang in crate::language::Language::TRANSLATED {
            crate::text::extra::with_metrics(lang, || {
                let regular = crate::text::stored("Tahoma", 11, false).unwrap();
                let fonts = Fonts { regular: &regular, bold: &regular };
                let m = documents_menu(&[], |_| None);
                let label = &m.entries[0].label;
                assert_eq!(label, crate::language::tr("(Empty)"));
                let l = layout(&fonts, &m, 400);
                let row = row_box(&l, 0).unwrap();
                let text = Rect::new(TEXT_X, CAP_Y + 8 - regular.ascent, regular.measure_label(label), regular.height);
                for q in [4, 6, 8] {
                    let s = crate::scale::Scale::from_quarters(q);
                    let (cell, room) = (s.rect(text), s.rect(row));
                    assert!(cell.right() <= room.right() && cell.bottom() <= room.bottom(), "{lang:?} {s}");
                }
            });
        }
    }
}
