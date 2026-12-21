//! Windows 7 Basic's own popup menus, its list of a stack's windows and its tooltips (brief 120,
//! step 3), laid out and drawn at the scale in the screen's own pixels as the Start menu is
//! (`seven::menu`): the letters Windows 7's own (`Dpi::letters`), every other part a theme picture
//! of the owner's Windows 7 as a nine-grid (margins 1:1, the middle stretched nearest).
//!
//! - **Popup menus** (`MenuStyle::SevenPopup`: the bar's right-click menu and its submenus, a
//!   slot's window menu, the notification icons' menus), the theme's Menu class: the border (975),
//!   the face (974), the gutter (979), an entry under the pointer (980), the separator (981), the
//!   check and its background (976/977, 978), the submenu arrow (982), the window menu's pictures
//!   (983..986). Measured on the owner's captures of the bar's menu at 100..200%: the border 3,
//!   the gutter 28 (30 from 125%), the entries 22, 24, 27, 32, 34 high, the separators 8, the
//!   letters 4 after the gutter, the arrow's right edge 13 in from the menu's, the width the
//!   longest line and 90, 94, 98, 102, 104.
//! - **A stack's list of windows** (`MenuStyle::SevenList`), Windows 7 Basic's dark list
//!   (BasicMenuMode::TaskbandExtendedUI): its face (1045), an entry under the pointer (1034), white
//!   letters. Measured at 100% (the only capture): 9 above and below the entries, 33 between them,
//!   an entry under the pointer 34 high, 13 in from the left and 12 from the right, the picture 7 in,
//!   the letters 5 after it. Other scales: these times the scale (PROVISIONAL).
//! - **Tooltips**: the theme's Tooltip face (881), letters in 575757.
//!
//! PROVISIONAL: past 200% every measured length goes on by its last step; the row under the
//! pointer across the whole entry (no capture shows one); the access keys' underline;
//! only Explorer has its bold default action; the menu's shadow (Windows draws it outside
//! the menu's window) is not drawn; the see-through corners of the list and the tooltip
//! stand over a fixed colour.

use super::Dpi;
use crate::art::Look;
use crate::fb::{Framebuffer, Rect};
use crate::paint::{EntryKind, Mark, Menu, MenuGlyph, MenuLayout};
use crate::text::{Font, split_access_key};

#[derive(Clone, Copy)]
struct Pic {
    w: i32,
    h: i32,
    bytes: crate::art::Pic,
}

impl Pic {
    const fn new(w: i32, h: i32, bytes: crate::art::Pic) -> Pic {
        Pic { w, h, bytes }
    }

    fn px(&self, x: i32, y: i32) -> u32 {
        let i = ((y * self.w + x) * 4) as usize;
        let b = self.bytes.bytes();
        u32::from_be_bytes([b[i + 3], b[i], b[i + 1], b[i + 2]])
    }
}

const BORDER: Pic = Pic::new(3, 3, crate::art::pic_exactly::<{ 3 * 3 * 4 }>("seven/popup-border-975-pm", Look::Win7));
const FACE: Pic = Pic::new(1, 1, crate::art::pic_exactly::<4>("seven/popup-background-974-pm", Look::Win7));
const GUTTER: Pic = Pic::new(3, 1, crate::art::pic_exactly::<{ 3 * 4 }>("seven/popup-gutter-979-pm", Look::Win7));
const ITEM: Pic = Pic::new(7, 21, crate::art::pic_exactly::<{ 7 * 84 * 4 }>("seven/popup-item-980-pm", Look::Win7));
const SEPARATOR: Pic = Pic::new(1, 6, crate::art::pic_exactly::<{ 6 * 4 }>("seven/popup-separator-981-pm", Look::Win7));
const CHECK_BACK: Pic = Pic::new(7, 7, crate::art::pic_exactly::<{ 7 * 21 * 4 }>("seven/popup-check-back-978-pm", Look::Win7));
const CHECK: Pic = Pic::new(16, 16, crate::art::pic_exactly::<{ 16 * 64 * 4 }>("seven/popup-check-96-pm", Look::Win7));
const ARROW: Pic = Pic::new(9, 9, crate::art::pic_exactly::<{ 9 * 18 * 4 }>("seven/popup-arrow-982-pm", Look::Win7));
const CLOSE: Pic = Pic::new(11, 10, crate::art::pic_exactly::<{ 11 * 20 * 4 }>("seven/popup-close-983-pm", Look::Win7));
const MAXIMIZE: Pic = Pic::new(11, 10, crate::art::pic_exactly::<{ 11 * 20 * 4 }>("seven/popup-maximize-984-pm", Look::Win7));
const MINIMIZE: Pic = Pic::new(11, 10, crate::art::pic_exactly::<{ 11 * 20 * 4 }>("seven/popup-minimize-985-pm", Look::Win7));
const RESTORE: Pic = Pic::new(11, 10, crate::art::pic_exactly::<{ 11 * 20 * 4 }>("seven/popup-restore-986-pm", Look::Win7));
const LIST_FACE: Pic = Pic::new(5, 5, crate::art::pic_exactly::<{ 5 * 5 * 4 }>("seven/stack-list-1045-pm", Look::Win7));
const LIST_HOT: Pic = Pic::new(7, 14, crate::art::pic_exactly::<{ 7 * 70 * 4 }>("seven/stack-list-hot-1034-pm", Look::Win7));
const TIP: Pic = Pic::new(9, 22, crate::art::pic_exactly::<{ 9 * 22 * 4 }>("seven/tooltip-881-pm", Look::Win7));
// Windows Vista's own where they differ (2026-12-09; the Reference PC's aero.msstyles): the entry
// under the pointer (859: 13 wide, 4 states of 21, margins 6, 6, 4, 4), the separator (860: 144x6,
// margins 0, 0, 3, 1), the check's background (857); the group's dark list (898: margins 2, 3, 2,
// 3) and its entry under the pointer (899: 3 states of 27, margins 1, 2, 1, 1); the tooltip (771:
// margins 4).
const VISTA_ITEM: Pic = Pic::new(13, 21, crate::art::pic_exactly::<{ 13 * 84 * 4 }>("vista/menu-hot-pm", Look::Vista));
const VISTA_SEPARATOR: Pic = Pic::new(144, 6, crate::art::pic_exactly::<{ 144 * 6 * 4 }>("vista/menu-separator-pm", Look::Vista));
const VISTA_CHECK_BACK: Pic = Pic::new(7, 7, crate::art::pic_exactly::<{ 7 * 21 * 4 }>("vista/menu-check-back-pm", Look::Vista));
const VISTA_LIST_FACE: Pic = Pic::new(53, 49, crate::art::pic_exactly::<{ 53 * 49 * 4 }>("vista/group-list-pm", Look::Vista));
const VISTA_LIST_HOT: Pic = Pic::new(106, 27, crate::art::pic_exactly::<{ 106 * 81 * 4 }>("vista/group-list-hot-pm", Look::Vista));
const VISTA_TIP: Pic = Pic::new(10, 22, crate::art::pic_exactly::<{ 10 * 22 * 4 }>("vista/tooltip-pm", Look::Vista));

/// The letters' colours: an entry, an unavailable one (Menu part 8's), the list's, a tooltip's.
pub const TEXT: u32 = 0xFF00_0000;
pub const DISABLED: u32 = 0xFF6D_6D6D;
pub const LIST_TEXT: u32 = 0xFFFF_FFFF;
pub const TIP_TEXT: u32 = 0xFF57_5757;
/// Vista's unavailable entries' letters (Menu part 8, states 4 to 6) and how far its shortcut
/// texts end before the menu's right edge (the window menu's "Alt+F4").
pub const VISTA_DISABLED: u32 = 0xFF80_8080;
pub(crate) const VISTA_SHORTCUT_RIGHT: i32 = 9;

/// Lays state `state` of `pic` as a nine-grid (margins left, right, top, bottom) over `r`.
fn nine(fb: &mut Framebuffer, pic: Pic, state: i32, r: Rect, m: (i32, i32, i32, i32)) {
    for y in 0..r.h {
        let sy = state * pic.h + super::menu::row_of(y, r.h, pic.h, m.2, m.3);
        for x in 0..r.w {
            let sx = super::menu::col_of(x, r.w, pic.w, m.0, m.1);
            fb.over_premultiplied(r.x + x, r.y + y, pic.px(sx, sy));
        }
    }
}

fn at_size(fb: &mut Framebuffer, pic: Pic, state: i32, x: i32, y: i32) {
    for sy in 0..pic.h {
        for sx in 0..pic.w {
            fb.over_premultiplied(x + sx, y + sy, pic.px(sx, state * pic.h + sy));
        }
    }
}

/// The row in a font's cell where capital letters start, and how tall they are.
pub(crate) fn capitals(font: &Font) -> (i32, i32) {
    let g = font.glyph('H');
    let rows: Vec<i32> = (0..font.height).filter(|&row| (0..g.ink_w).any(|c| g.ink[(row * g.ink_w + c) as usize])).collect();
    (rows.first().copied().unwrap_or(0), rows.len() as i32)
}

/// The top of a line of letters whose capitals are centred in `h` rows from `y` (the odd row
/// below), moved down by `dy`.
pub(crate) fn text_top(font: &Font, y: i32, h: i32, dy: i32) -> i32 {
    let (top, cap) = capitals(font);
    y + (h - cap - 1) / 2 - top + dy
}

/// Draws `label` (its "&" marking the access key) at (x, y), the key underlined when `keys`.
fn draw_label(fb: &mut Framebuffer, font: &Font, x: i32, y: i32, label: &str, color: u32, keys: bool) {
    let (text, key) = split_access_key(label);
    font.draw(fb, x, y, &text, color);
    if let Some(k) = key.filter(|_| keys) {
        let before: String = text.chars().take(k).collect();
        let ch: String = text.chars().skip(k).take(1).collect();
        let (x0, w) = (x + font.measure(&before), font.measure(&ch).max(1));
        let line = y + font.ascent + 1;
        for dx in 0..w {
            fb.set(x0 + dx, line, color);
        }
    }
}

// ---- popup menus ----

/// Every length of a popup menu at 96 DPI (measured).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Geo {
    pub dpi: Dpi,
    pub border: i32,
    pub gutter: i32,
    pub check: i32,
    pub item_h: i32,
    pub sep_h: i32,
    /// Where the letters start (from the menu's left), and what the width adds to the longest line.
    pub text_x: i32,
    pub extra_w: i32,
}

impl Geo {
    pub const fn of(dpi: Dpi) -> Geo {
        let check = 16;
        let gutter = check + 12;
        Geo { dpi, border: 3, gutter, check, item_h: 22, sep_h: 8, text_x: 3 + gutter + 4, extra_w: 90 }
    }
}

/// The letters' place in an entry, relative to capitals centred in it: measured on the Reference
/// PC's captures (`probe_popup_letters`).
pub(crate) const TEXT_DY: i32 = 0;

/// Where a popup menu's entries go at `dpi`: each entry across the menu inside its border.
pub fn layout(menu: &Menu, dpi: Dpi) -> MenuLayout {
    let g = Geo::of(dpi);
    let font = dpi.letters(false);
    // The 1x layout is also used above 1. Leave the translated line room for every
    // Segoe UI sheet, including where the shortcut starts close to it.
    let translated = crate::language::current() != crate::language::Language::En;
    let widest = menu
        .entries
        .iter()
        .map(|e| {
            let (text, shortcut) = e.parts();
            let (name, _) = split_access_key(text);
            let label = if e.bold && menu.explorer_bold && !menu.vista {
                crate::text::segoe_bold(dpi.segoe_px()).measure(&name)
            } else if translated { super::menu::label_width(&name) } else { font.measure(&name) };
            label + shortcut.map_or(0, |s| font.measure(s) + 16)
        })
        .max()
        .unwrap_or(0);
    let width = widest + g.extra_w;
    let mut y = g.border;
    let rects: Vec<Rect> = menu
        .entries
        .iter()
        .map(|e| {
            let h = if e.kind == EntryKind::Separator { g.sep_h } else { g.item_h };
            let r = Rect::new(g.border, y, width - 2 * g.border, h);
            y += h;
            r
        })
        .collect();
    MenuLayout { width, height: y + g.border, rects, shortcut_x: 0, frame: g.border, columns: vec![(0, width)], lines: Vec::new(), scroll: None }
}

/// The 16 x 16 box of an entry's program picture (an entry `r` of a menu at `dpi`): centred in the
/// gutter, as Windows' themed menus lay an item's bitmap where a check would go. Only Quick Launch's
/// "»" list under the Vista look has such entries (2026-12-17; PROVISIONAL: no capture of Vista's
/// chevron list).
pub fn icon_box(dpi: Dpi, r: Rect) -> Rect {
    let g = Geo::of(dpi);
    Rect::new(g.border + (g.gutter - 16) / 2, r.y + (r.h - 16) / 2, 16, 16)
}

/// The boxes of the program pictures of `menu`'s entries (`icon_box`), by entry.
pub fn icon_boxes(menu: &Menu, l: &MenuLayout, dpi: Dpi) -> Vec<(usize, Rect)> {
    menu.entries
        .iter()
        .zip(&l.rects)
        .enumerate()
        .filter(|(_, (e, _))| e.kind != EntryKind::Separator && e.mark.is_none() && e.glyph.is_none())
        .map(|(i, (_, r))| (i, icon_box(dpi, *r)))
        .collect()
}

/// Paints a popup menu (`fb` as `layout` makes it).
pub fn paint(fb: &mut Framebuffer, menu: &Menu, l: &MenuLayout, dpi: Dpi) {
    // (kept only while a recording runs: the menu drawn from its masters above size 1; Vista's from
    // its own, `menu.vista`, since 2026-12-15)
    crate::seven4::popup::note(|| crate::seven4::popup::Recorded::Popup { menu: menu.clone(), layout: l.clone(), dpi });
    let g = Geo::of(dpi);
    let font = dpi.letters(false);
    let (w, h) = (l.width, l.height);
    nine(fb, BORDER, 0, Rect::new(0, 0, w, h), (1, 1, 1, 1));
    let inner = Rect::new(g.border, g.border, w - 2 * g.border, h - 2 * g.border);
    nine(fb, FACE, 0, inner, (0, 0, 0, 0));
    nine(fb, GUTTER, 0, Rect::new(g.border, g.border, g.gutter, inner.h), (0, 2, 0, 0));
    let check = CHECK;
    for (i, (e, r)) in menu.entries.iter().zip(&l.rects).enumerate() {
        if e.kind == EntryKind::Separator && menu.vista {
            // Vista's separator picture stretched across from the gutter (its own height, 6).
            nine(fb, VISTA_SEPARATOR, 0, Rect::new(g.border + g.gutter, r.y + 1, w - 2 * g.border - g.gutter, VISTA_SEPARATOR.h), (0, 0, 3, 1));
            continue;
        }
        if e.kind == EntryKind::Separator {
            for x in g.border + g.gutter..w - g.border {
                for sy in 0..SEPARATOR.h {
                    fb.over_premultiplied(x, r.y + 1 + sy, SEPARATOR.px(0, sy));
                }
            }
            continue;
        }
        let hot = menu.hover == Some(i);
        if hot && menu.vista {
            nine(fb, VISTA_ITEM, if e.disabled { 3 } else { 1 }, *r, (6, 6, 4, 4));
        } else if hot {
            nine(fb, ITEM, if e.disabled { 3 } else { 1 }, *r, (3, 3, 3, 3));
        }
        let off = i32::from(e.disabled);
        if let Some(mark) = e.mark {
            // (a square of the check and 6, centred in the entry: the owner's captures)
            let side = g.check + 6;
            let back = Rect::new(g.border, r.y + (r.h - side) / 2, side, side);
            // (its states: unavailable, normal)
            nine(fb, if menu.vista { VISTA_CHECK_BACK } else { CHECK_BACK }, 1 - off, back, (3, 3, 3, 3));
            let state = match mark {
                Mark::Check => off,
                Mark::Bullet => 2 + off,
            };
            at_size(fb, check, state, back.x + (back.w - check.w) / 2, back.y + (back.h - check.h) / 2);
        }
        if let Some(glyph) = e.glyph {
            let pic = match glyph {
                MenuGlyph::Restore => RESTORE,
                MenuGlyph::Minimize => MINIMIZE,
                MenuGlyph::Maximize => MAXIMIZE,
                MenuGlyph::Close => CLOSE,
            };
            at_size(fb, pic, off, g.border + (g.gutter - pic.w) / 2, r.y + (r.h - pic.h) / 2);
        }
        if let (Some(icon), None, None) = (&e.icon, e.mark, e.glyph) {
            let b = icon_box(dpi, *r);
            fb.draw_icon(icon, b.x + (b.w - icon.width) / 2, b.y + (b.h - icon.height) / 2);
        }
        // (Vista's unavailable entries in 808080, Menu part 8's; its shortcut texts nearer the
        // right edge: the window menu's "Alt+F4")
        let color = match (e.disabled, menu.vista) {
            (true, true) => VISTA_DISABLED,
            (true, false) => DISABLED,
            _ => TEXT,
        };
        let (text, shortcut) = e.parts();
        let font = if e.bold && menu.explorer_bold && !menu.vista { crate::text::segoe_bold(dpi.segoe_px()) } else { font };
        let y = text_top(font, r.y, r.h, TEXT_DY);
        draw_label(fb, font, g.text_x, y, text, color, menu.show_keys);
        if let Some(s) = shortcut {
            let right = if menu.vista { VISTA_SHORTCUT_RIGHT } else { g.border + 22 };
            font.draw(fb, w - right - font.measure(s), y, s, color);
        }
        if e.kind == EntryKind::Submenu {
            at_size(fb, ARROW, off, w - 19, r.y + (r.h - ARROW.h) / 2);
        }
    }
}

// ---- a stack's list of windows ----

/// Every length of the list at a scale (measured at 100%; the others the scale's multiples,
/// PROVISIONAL).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct ListGeo {
    pub pad: i32,
    pub pitch: i32,
    pub hot_h: i32,
    pub left: i32,
    pub right: i32,
    pub icon: i32,
    pub icon_x: i32,
    pub gap: i32,
    /// The least width of an entry (the owner's capture: 119 at 100%).
    pub least: i32,
}

impl ListGeo {
    pub fn of(_dpi: Dpi) -> ListGeo {
        ListGeo { pad: 9, pitch: 33, hot_h: 34, left: 13, right: 12, icon: 16, icon_x: 7, gap: 5, least: 119 }
    }
}

/// Where the list's entries go at `dpi`: one per window, each its row for pointing.
pub fn list_layout(menu: &Menu, dpi: Dpi) -> MenuLayout {
    if menu.vista {
        return vista_list_layout(menu);
    }
    let g = ListGeo::of(dpi);
    let font = dpi.letters(false);
    let widest = menu.entries.iter().map(|e| font.measure(&split_access_key(&e.label).0)).max().unwrap_or(0);
    // (the room right of the letters for Windows' close button: 7, 14, 7; PROVISIONAL)
    let entry_w = (g.icon_x + g.icon + g.gap + widest + 28).max(g.least);
    let width = g.left + entry_w + g.right;
    let rects: Vec<Rect> = (0..menu.entries.len() as i32).map(|k| Rect::new(g.left, g.pad + k * g.pitch, entry_w, g.hot_h)).collect();
    let height = 2 * g.pad + g.pitch * menu.entries.len() as i32;
    MenuLayout { width, height, rects, shortcut_x: 0, frame: 0, columns: vec![(0, width)], lines: Vec::new(), scroll: None }
}

/// Paints the list (`fb` as `list_layout` makes it).
pub fn list_paint(fb: &mut Framebuffer, menu: &Menu, l: &MenuLayout, dpi: Dpi) {
    if menu.vista {
        return vista_list_paint(fb, menu, l);
    }
    crate::seven4::popup::note(|| crate::seven4::popup::Recorded::List { menu: menu.clone(), layout: l.clone(), dpi });
    let g = ListGeo::of(dpi);
    let font = dpi.letters(false);
    nine(fb, LIST_FACE, 0, Rect::new(0, 0, l.width, l.height), (2, 2, 2, 2));
    for (i, (e, r)) in menu.entries.iter().zip(&l.rects).enumerate() {
        if menu.hover == Some(i) {
            // (its fourth state: the owner's capture of an entry under the pointer)
            nine(fb, LIST_HOT, 3, *r, (3, 3, 3, 6));
        }
        let row = Rect::new(r.x, r.y, r.w, g.pitch);
        if let Some(icon) = &e.icon {
            let (x, y) = (r.x + g.icon_x, row.y + (row.h - g.icon) / 2);
            fb.draw_icon(icon, x + (g.icon - icon.width) / 2, y + (g.icon - icon.height) / 2);
        }
        let y = text_top(font, row.y, row.h, 1);
        draw_label(fb, font, r.x + g.icon_x + g.icon + g.gap, y, &e.label, LIST_TEXT, false);
    }
}

/// Windows Vista Basic's group list at 100% (2026-12-09; the Reference PC's capture of a group of
/// two Notepads): entries 26 apart with no room above and below, the picture 12 in and centred in
/// its entry, the letters 7 after it; 25 right of the longest name (PROVISIONAL: one capture).
const VISTA_LIST_PITCH: i32 = 26;
pub(crate) const VISTA_LIST_ICON_X: i32 = 12;
pub(crate) const VISTA_LIST_TEXT_GAP: i32 = 7;
const VISTA_LIST_RIGHT: i32 = 25;

fn vista_list_layout(menu: &Menu) -> MenuLayout {
    let font = Dpi::P100.letters(false);
    let widest = menu.entries.iter().map(|e| font.measure(&split_access_key(&e.label).0)).max().unwrap_or(0);
    let width = VISTA_LIST_ICON_X + 16 + VISTA_LIST_TEXT_GAP + widest + VISTA_LIST_RIGHT;
    let rects: Vec<Rect> = (0..menu.entries.len() as i32).map(|k| Rect::new(0, k * VISTA_LIST_PITCH, width, VISTA_LIST_PITCH)).collect();
    let height = VISTA_LIST_PITCH * menu.entries.len() as i32;
    MenuLayout { width, height, rects, shortcut_x: 0, frame: 0, columns: vec![(0, width)], lines: Vec::new(), scroll: None }
}

fn vista_list_paint(fb: &mut Framebuffer, menu: &Menu, l: &MenuLayout) {
    crate::seven4::popup::note(|| crate::seven4::popup::Recorded::List { menu: menu.clone(), layout: l.clone(), dpi: Dpi::P100 });
    let font = Dpi::P100.letters(false);
    nine(fb, VISTA_LIST_FACE, 0, Rect::new(0, 0, l.width, l.height), (2, 3, 2, 3));
    for (i, (e, r)) in menu.entries.iter().zip(&l.rects).enumerate() {
        if menu.hover == Some(i) {
            // (its second state: PROVISIONAL, no capture shows an entry under the pointer)
            nine(fb, VISTA_LIST_HOT, 1, Rect::new(r.x + 2, r.y + 1, r.w - 4, r.h - 1), (1, 2, 1, 1));
        }
        if let Some(icon) = &e.icon {
            fb.draw_icon(icon, r.x + VISTA_LIST_ICON_X + (16 - icon.width) / 2, r.y + (r.h - icon.height) / 2);
        }
        let y = text_top(font, r.y, r.h, 0);
        draw_label(fb, font, r.x + VISTA_LIST_ICON_X + 16 + VISTA_LIST_TEXT_GAP, y, &e.label, LIST_TEXT, false);
    }
}

// ---- tooltips ----

/// A network tooltip lists the speed and packet counts on separate lines. Keep the
/// original single line in English, and use the same rows in both painting paths.
fn tip_lines(text: &str) -> impl Iterator<Item = &str> {
    let count = if crate::language::current() == crate::language::Language::En { 1 } else { usize::MAX };
    text.splitn(count, '\n').map(|s| s.trim_end_matches('\r'))
}

pub(crate) fn tip_rows<'a>(font: &Font, text: &'a str, h: i32) -> impl Iterator<Item = (i32, &'a str)> {
    let pitch = font.height;
    let single = h - (tip_lines(text).count() as i32 - 1) * pitch;
    let top = text_top(font, 0, single, 0);
    tip_lines(text).enumerate().map(move |(i, line)| (top + pitch * i as i32, line))
}

/// A tooltip's size for `text` at `dpi` (measured at 100%: the letters' width and 12, 21 high;
/// other scales the letters' size and these times the scale, PROVISIONAL).
pub fn tooltip_size(dpi: Dpi, text: &str) -> (i32, i32) {
    let font = dpi.letters(false);
    let width = tip_lines(text).map(|s| font.measure(s)).max().unwrap_or(0);
    (width + 12, 21 + (tip_lines(text).count() as i32 - 1) * font.height)
}

/// The bar's own tooltips (Start, a pinned program, Show desktop, the hidden icons' arrow) are a
/// column wider and a row lower than the clock's: 13 more than the letters and 20 high at 100%
/// (the Windows 7 VM, 2026-12-10; other scales a pixel times the scale, PROVISIONAL).
pub fn bar_tooltip_size(dpi: Dpi, text: &str) -> (i32, i32) {
    let (w, h) = tooltip_size(dpi, text);
    (w + 1, h - 1)
}

/// Paints a tooltip for `text` filling `fb` (made `tooltip_size`) over `behind` (the colour its
/// see-through corners show).
/// Vista's tooltip's size for `text` at 100% (2026-12-09; Quick Launch's "Show desktop" on the
/// Reference PC): the letters' width and 13, 20 high.
pub fn tooltip_size_vista(text: &str) -> (i32, i32) {
    bar_tooltip_size(Dpi::P100, text)
}

/// Paints Vista's tooltip for `text` at 100% (`tooltip_size_vista`): its own picture (771), the
/// letters in 575757 (TooltipStyle) 6 in.
pub fn tooltip_paint_vista(fb: &mut Framebuffer, text: &str, behind: u32) {
    let (w, h) = (fb.width, fb.height);
    crate::seven4::popup::note(|| crate::seven4::popup::Recorded::VistaTip { text: text.to_string(), size: (w, h) });
    let font = Dpi::P100.letters(false);
    for y in 0..h {
        for x in 0..w {
            fb.set(x, y, behind);
        }
    }
    nine(fb, VISTA_TIP, 0, Rect::new(0, 0, w, h), (4, 4, 4, 4));
    for (y, line) in tip_rows(font, text, h) {
        font.draw(fb, 6, y, line, TIP_TEXT);
    }
}

pub fn tooltip_paint(fb: &mut Framebuffer, dpi: Dpi, text: &str, behind: u32) {
    let (w, h) = (fb.width, fb.height);
    crate::seven4::popup::note(|| crate::seven4::popup::Recorded::Tip { text: text.to_string(), size: (w, h), dpi });
    let font = dpi.letters(false);
    for y in 0..h {
        for x in 0..w {
            fb.set(x, y, behind);
        }
    }
    nine(fb, TIP, 0, Rect::new(0, 0, w, h), (4, 4, 4, 4));
    for (y, line) in tip_rows(font, text, h) {
        font.draw(fb, 6, y, line, TIP_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::paint::MenuEntry;

    fn bar_menu() -> Menu {
        let item = |s: &str| MenuEntry::item(s, None);
        let mut entries = vec![MenuEntry::submenu("Toolbars", None), MenuEntry::separator()];
        entries.extend(["Cascade windows", "Show windows stacked", "Show windows side by side", "Show the desktop"].map(item));
        entries.extend([MenuEntry::separator(), item("Start Task Manager"), MenuEntry::separator(), item("Lock the taskbar"), item("Properties")]);
        Menu::new(entries)
    }

    /// The Reference PC's Windows 7 at 100%: the bar's menu, the list of three windows and the clock's
    /// tooltip are Windows' own sizes (the 125..200% sizes went on 2026-12-15).
    #[test]
    fn sizes_follow_the_owners_pc() {
        let l = layout(&bar_menu(), Dpi::P100);
        assert_eq!((l.width, l.height), (233, 206));
        assert!(l.rects.iter().all(|r| r.x == 3 && r.right() == l.width - 3));
        assert_eq!(TEXT_DY, 0);
        let list = Menu::new(["Libraries", "Computer", "Computer"].map(|n| MenuEntry::item(n, None)).to_vec());
        let l = list_layout(&list, Dpi::P100);
        assert_eq!((l.width, l.height), (144, 117));
        assert_eq!(l.rects[2], Rect::new(13, 75, 119, 34));
        assert_eq!(tooltip_size(Dpi::P100, "Wednesday, November 25, 2026"), (180, 21));
        // The VM's Start and Internet Explorer tooltips: 37 x 20 and 99 x 20.
        assert_eq!(bar_tooltip_size(Dpi::P100, "Start"), (37, 20));
        assert_eq!(bar_tooltip_size(Dpi::P100, "Internet Explorer"), (99, 20));
    }
}
