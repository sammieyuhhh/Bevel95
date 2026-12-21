//! Windows Vista Basic's Start menu (2026-12-09), the Vista style's own: the model, the entries'
//! behaviour, All Programs opened in place, the keys and the search box are Windows 7's menu's
//! (`seven_start`, `seven::menu`: the same `SevenMenu` with `vista` set); this module lays it out
//! and paints it from Vista's own pictures, at 100% only (the Vista style enlarges its 100% pictures
//! whole above size 1, as its bar).
//!
//! Measured on the Vista Reference PC's captures at 800x600 (`private/reference/refs/vm/vista`,
//! `vista-sm-*`): the menu 406 wide, 569 high, standing on the bar from the screen's left edge.
//! Its window is shaped by its pictures' alpha (a pixel below 10 of 255 is see-through, the
//! StartPanel parts' ALPHATHRESHOLD) and painted over black:
//!
//! - the left part (x 0..261): the left pane (StartPanel part 4, 708) down to All Programs' rows, All
//!   Programs' rows (part 2, 696: 30 rows, the pane's rounded foot in them), then the search band (37
//!   rows of black inside a 737373 line at its left and foot; no picture of the theme's matches it:
//!   PROVISIONAL as a picture, exact as measured);
//! - the right part (x 261..406): the right column (part 6, 706) over the whole height;
//! - over them: the left pane's line (711) two rows above All Programs' rows, the right column's
//!   separators (707), the user tile (cut from the capture), a row under the pointer in either column
//!   (567, the hover picture of the Start menu's tree), All Programs under the pointer (697), the
//!   arrows (698/700, Back's 702/704), the search box (756) with its magnifier (cut), the power and
//!   lock buttons (explorer.exe's 7051..7053) and the arrow button (712 with its glyph 713).
//!
//! The rows are Windows 7's at 100% (the same rules measured anew on Vista): program rows from 11,
//! 38 apart; the right column's entries from 75, 35 apart, 3 more at a separator; All Programs' tree
//! 19 apart. Letters: the stored Segoe UI 9 pt with ClearType (`text::segoe`), the program names in
//! 282828, the right column's in white, the search hint in the stored italic; the bold words (All
//! Programs, Back) in Segoe UI Bold. English keeps the hint and both words from the captures.

use crate::art::Look;
use crate::fb::{Framebuffer, Rect};
use crate::language::{Language, current, tr};
use crate::seven::Dpi;
use crate::seven::menu::{self as sm, Geo, Hot, MenuLayout, RightEntry, SevenMenu, FIRST_ROW, PANE_X};

/// The menu's width, its two parts and its height on the Reference PC (800x600).
pub const W: i32 = 406;
pub const LEFT_W: i32 = 261;
pub const RIGHT_W: i32 = W - LEFT_W;
pub const H: i32 = 569;
/// The search band at the foot of the left part, All Programs' rows above it.
pub const BAND_H: i32 = 37;
pub const ALL_H: i32 = 30;
/// The search box and the buttons beside it: 6 below the band's top, 24 high.
pub const BOX_Y: i32 = 6;
pub const BOX_H: i32 = 24;
/// The programs Vista lists at most ("Number of recent programs to display": 9 by default).
pub const MAX_PROGRAMS: usize = 9;
/// The right column's first entry while the user tile shows.
pub const FIRST_ENTRY: i32 = 75;
/// The user tile (cut: frame and picture), its top left.
pub const TILE: Rect = Rect::new(303, 5, 62, 62);
/// The search box (with its ring), the power and lock buttons and the arrow button, from the left.
pub const BOX_X: i32 = 7;
pub const BOX_W: i32 = 254;
pub const POWER_X: i32 = 266;
pub const BUTTON_W: i32 = 53;
pub const ARROW_W: i32 = 23;
/// The name of a program row and of the right column's entries, from the menu's left.
pub const NAME_X: i32 = 49;
pub const ENTRY_X: i32 = LEFT_W + 15;
/// The bold words' ink boxes: from x 49, 10 rows into All Programs' rows.
pub(crate) const WORD_X: i32 = 49;
pub(crate) const WORD_DOWN: i32 = 10;
/// Colours: the program names (the theme's StartPanel part 4 text, 282828), the right column's,
/// the search hint's, the search band's line.
pub const PANE_TEXT: u32 = 0xFF28_2828;
pub const RIGHT_TEXT: u32 = 0xFFFF_FFFF;
pub const HINT_TEXT: u32 = 0xFF57_5757;
pub(crate) const BAND_LINE: u32 = 0xFF73_7373;
/// A pixel of the pictures below this alpha is see-through (the window's shape).
const SHAPE_ALPHA: u32 = 10;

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
        let b = &self.bytes;
        u32::from_be_bytes([b[i + 3], b[i], b[i + 1], b[i + 2]])
    }
}

macro_rules! pic {
    ($name:literal, $w:expr, $h:expr, $states:expr) => {
        Pic::new($w, $h, crate::art::pic_exactly::<{ $w * $h * $states * 4 }>($name, Look::Vista))
    };
}

const LEFT: Pic = pic!("vista/sm-left-708-pm", 20, 360, 1);
const ALL: Pic = pic!("vista/sm-all-programs-696-pm", 20, 23, 1);
const ALL_HOT: Pic = pic!("vista/sm-all-programs-hot-697-pm", 5, 23, 5);
const RIGHT: Pic = pic!("vista/sm-right-706-pm", 8, 427, 1);
const LINE: Pic = pic!("vista/sm-line-711-pm", 232, 2, 1);
const SEPARATOR: Pic = pic!("vista/sm-separator-707-pm", 133, 2, 1);
const ARROW: Pic = pic!("vista/sm-arrow-698-pm", 18, 18, 1);
const ARROW_HOT: Pic = pic!("vista/sm-arrow-hot-700-pm", 18, 18, 1);
const BACK: Pic = pic!("vista/sm-back-702-pm", 18, 18, 1);
const BACK_HOT: Pic = pic!("vista/sm-back-hot-704-pm", 18, 18, 1);
const SPLIT: Pic = pic!("vista/sm-split-712-pm", 23, 30, 3);
const SPLIT_GLYPH: Pic = pic!("vista/sm-split-glyph-713-pm", 7, 9, 3);
const HOT: Pic = pic!("vista/sm-hot-567-pm", 7, 74, 1);
const SEARCH_BOX: Pic = pic!("vista/sm-search-box-756-pm", 9, 23, 4);
const POWER: Pic = pic!("vista/sm-power-pm", 53, 24, 3);
const LOCK: Pic = pic!("vista/sm-lock-pm", 53, 24, 3);
const USER_TILE: Pic = pic!("vista/sm-user-tile", 62, 62, 1);
const GLASS: Pic = pic!("vista/sm-search-glass", 17, 17, 1);
const HINT: Pic = pic!("vista/sm-search-hint", 61, 9, 1);
const WORD_ALL: (i32, i32, crate::art::Pic) = (71, 12, crate::art::pic_exactly::<{ 71 * 12 * 3 }>("vista/sm-word-all-programs", Look::Vista));
const WORD_BACK: (i32, i32, crate::art::Pic) = (28, 9, crate::art::pic_exactly::<{ 28 * 9 * 3 }>("vista/sm-word-back", Look::Vista));

/// The states of the power and lock buttons (explorer.exe's 7051, 7052, 7053) and of the arrow
/// button (712): normal, under the pointer, pressed.
pub(crate) const NORMAL: i32 = 0;
pub(crate) const BUTTON_HOT: i32 = 2;
pub(crate) const BUTTON_PRESSED: i32 = 1;
pub(crate) const SPLIT_HOT: i32 = 1;
pub(crate) const SPLIT_PRESSED: i32 = 2;
/// All Programs' row under the pointer: the state of 697.
pub(crate) const ALL_HOT_STATE: i32 = 1;

/// Every length of the menu (Windows 7's `Geo` at 100% with Vista's widths and foot).
pub fn geo() -> Geo {
    Geo { right_w: RIGHT_W, width: W, box_h: BOX_H, band_h: BAND_H, ..Geo::of(Dpi::P100) }
}

/// The menu's height, how many programs and right-column lines it keeps and whether the user tile
/// shows, in a room `max_h` rows high: Vista's own height while it fits; shorter, the programs that
/// do not fit go, then the user tile, then the right column's lines from its bottom (as the 7
/// style's menu: `seven::menu::fit`). All Programs, the search box and the buttons always stay.
pub fn fit(programs: usize, right: &[RightEntry], max_h: i32) -> (i32, usize, usize, bool) {
    let g = geo();
    let least = FIRST_ROW + g.entry_pitch + 2 + ALL_H + BAND_H;
    let h = max_h.clamp(least, H);
    let line = h - BAND_H - ALL_H - 2;
    let p = programs.min(MAX_PROGRAMS).min(((line - FIRST_ROW).max(0) / g.pitch) as usize);
    // (the last entry ends above the buttons: on the PC Help and Support ends 4 rows above them)
    let room = h - BAND_H + BOX_Y - 4;
    let fits = |first: i32, r: usize| {
        let (rows, _) = sm::entries_from(&g, &sm::trimmed(right, r), first);
        rows.last().is_none_or(|e| e.bottom() <= room)
    };
    if fits(FIRST_ENTRY, right.len()) {
        return (h, p, right.len(), true);
    }
    let mut r = right.len();
    while r > 0 && !fits(FIRST_ROW, r) {
        r -= 1;
    }
    (h, p, r, false)
}

/// The layout of `menu` standing on a taskbar whose top row is `bar_top`.
pub fn layout(menu: &SevenMenu, bar_top: i32) -> MenuLayout {
    let mut g = geo();
    g.fit_labels(menu);
    let shift = (g.right_w - RIGHT_W) / 2;
    let h = menu.height;
    let band_top = h - BAND_H;
    let all_top = band_top - ALL_H;
    let line_row = all_top - 2;
    let program_rows: Vec<Rect> = (0..menu.programs.len() as i32).map(|k| Rect::new(PANE_X + 2, FIRST_ROW + g.pitch * k, g.pane_w - 4, g.pitch - 2)).collect();
    let program_icons = program_rows.iter().map(|r| Rect::new(r.x + sm::ROW_ICON_IN, r.y + sm::ROW_ICON_IN, g.icon, g.icon)).collect();
    let first = if menu.tile { FIRST_ENTRY } else { FIRST_ROW };
    let (entry_rows, separators) = sm::entries_from(&g, &menu.right, first);
    let (list_area, list_rows, list_icons, scroll) = match &menu.list {
        Some(list) => {
            // (a row's picture and name a column further right than Windows 7's: measured)
            // (the tree's window as tall as its whole rows, its scroll bar too: measured)
            let whole = FIRST_ROW + (line_row - FIRST_ROW) / g.list_pitch * g.list_pitch;
            let (area, rows, icons, scroll) = sm::list_layout(&g, list, whole);
            (area, rows, icons.into_iter().map(|r| Rect { x: r.x + 1, ..r }).collect(), scroll)
        }
        None => (Rect::default(), Vec::new(), Vec::new(), None),
    };
    let y = band_top + BOX_Y;
    MenuLayout {
        place: Rect::new(0, bar_top - h, g.width, h),
        geo: g,
        program_icons,
        program_rows,
        line_row,
        all_rows: Rect::new(0, all_top, LEFT_W, ALL_H),
        band_top,
        all_programs: Rect::new(PANE_X + 2, all_top + 3, g.pane_w - 4, 23),
        search_box: Rect::new(BOX_X, y, BOX_W, BOX_H),
        entry_rows,
        separators,
        tile: if menu.tile { Rect { x: TILE.x + shift, ..TILE } } else { Rect::default() },
        shut_down: Rect::new(POWER_X + shift, y, BUTTON_W, BOX_H),
        lock: Rect::new(POWER_X + shift + BUTTON_W, y, BUTTON_W, BOX_H),
        shut_down_arrow: Rect::new(POWER_X + shift + 2 * BUTTON_W, y, ARROW_W, BOX_H),
        list_area,
        list_rows,
        list_icons,
        scroll,
    }
}

// ---------------------------------------------------------------------------------------------
// The search view (2026-12-16, the person's decision: Vista's box searches inside the menu as 7's
// does). Measured on the Reference PC's capture `vista-sm-search-typed` ("note" typed, 800x600):
// the results stand in the left pane only (the right column, the user tile and the buttons stay;
// All Programs' row, its line and the programs go), each group under its name in 1E3287-like blue
// Segoe UI 9 pt (no count, unlike 7's) with a D8E0EF line from 6 after the name to 15 short of the
// pane's right; rows 20 apart, each box 242 x 19 from x 15, its 16 x 16 picture 5 in and 1 down, its
// name from x 37, capitals 5 down; at the pane's foot "See all results" and "Search the Internet",
// 22 apart, each with its magnifier; the row chosen by the keys Vista's own picture 565, under the
// pointer 567 (as the program rows); the typed text in the box (Windows 7's rule: 6 in), the
// magnifier replaced by Vista's blue cross.
// A second group (the capture `vista-dlg-search-n2`, "n" typed: Programs, then Favorites and History)
// starts at the foot of the last row's box above it. PROVISIONAL: its line's colour (B2C1E0 there, read at
// one column) is drawn as the first's.

/// The typed text's cell top below the box's top (measured: "note"'s x-height from row 9 of the box).
const BOX_TEXT_DOWN: i32 = 5;

/// The box as the typed text's rule sees it (`search::box_line`: 6 in from its left): Vista's ring is
/// one pixel wider on the left than 7's box, so its text stands one further in (measured: "note").
pub(crate) fn text_box(s: Rect) -> Rect {
    Rect { x: s.x + 1, w: s.w - 1, ..s }
}

/// The search view's lengths (the menu's own coordinates).
pub(crate) mod found {
    pub const ROW_X: i32 = 15;
    pub const ROW_W: i32 = 242;
    pub const ROW: i32 = 20;
    pub const ROW_BOX: i32 = 19;
    pub const FIRST_HEADER: i32 = 9;
    /// From a header's block top: its capitals, its line's row, its first row's box.
    pub const HEADER_CAPS: i32 = 9;
    pub const HEADER_LINE: i32 = 13;
    pub const HEADER: i32 = 25;
    pub const HEADER_TEXT_X: i32 = 23;
    pub const LINE_GAP: i32 = 6;
    pub const LINE_END: i32 = 246;
    pub const ICON_AT: (i32, i32) = (5, 1);
    pub const TEXT_X: i32 = 37;
    pub const CAPS: i32 = 5;
    /// "See all results" and "Search the Internet": their boxes' tops above the band, their
    /// magnifier's place and their letters'.
    pub const ALL_ABOVE_BAND: i32 = 47;
    pub const FOOT_ROW: i32 = 22;
    pub const FOOT_ICON_AT: (i32, i32) = (0, 2);
    pub const FOOT_TEXT_X: i32 = 35;
    pub const FOOT_CAPS: i32 = 5;
    /// The rows end this far above "See all results".
    pub const ROWS_GAP: i32 = 4;
}

pub const ALL_RESULTS: &str = "See all results";
pub const INTERNET: &str = "Search the Internet";
/// A group's name (Vista's colour, read off the capture's stems).
pub const HEADER_TEXT: u32 = 0xFF1E_3287;
pub const HEADER_LINE_COLOR: u32 = 0xFFD8_E0EF;

const SELECTED: Pic = pic!("vista/sm-search-selected-565-pm", 7, 74, 1);
const CLEAR: Pic = pic!("vista/sm-search-clear", 15, 15, 1);
const MORE_GLASS: Pic = pic!("vista/sm-search-more", 16, 16, 1);

/// The search's results laid out in a menu `h` rows high (`search::Layout`, Vista's places): the
/// groups' headers and rows in the left pane, as many as fit above "See all results" (dealt as 7's:
/// `search::allot`), then "See all results" and "Search the Internet"; the clear cross where the
/// magnifier stood.
pub fn search_layout(h: i32, search: &crate::seven::search::Search) -> crate::seven::search::Layout {
    use crate::seven::search::{Layout, MAX_HITS, Spot, allot};
    use found::*;
    let band_top = h - BAND_H;
    let all = Rect::new(ROW_X, band_top - ALL_ABOVE_BAND, ROW_W, ROW_BOX + 1);
    let internet = Rect { y: all.y + FOOT_ROW, ..all };
    let lens: Vec<usize> = search.groups.iter().map(|g| g.hits.len().min(MAX_HITS)).collect();
    let shown = allot(&lens, all.y - ROWS_GAP - FIRST_HEADER, HEADER, ROW);
    let mut out = Layout { shown: shown.clone(), ..Layout::default() };
    let mut y = FIRST_HEADER;
    for (k, &n) in shown.iter().enumerate() {
        if n == 0 {
            continue;
        }
        out.spots.push((Spot::Header(k), Rect::new(ROW_X, y + HEADER_CAPS - 3, ROW_W, 15)));
        y += HEADER;
        for i in 0..n {
            let r = Rect::new(ROW_X, y, ROW_W, ROW_BOX);
            out.icons.push(Rect::new(r.x + ICON_AT.0, r.y + ICON_AT.1, 16, 16));
            out.spots.push((Spot::Row(k, i), r));
            y += ROW;
        }
        // The next group's block starts at the last row's box's foot (the Vista PC's `vista-dlg-search-n2`:
        // "Favorites and History" capitals at 162 after six Programs rows from 34).
        y -= ROW - ROW_BOX;
    }
    out.spots.push((Spot::More, all));
    out.spots.push((Spot::Internet, internet));
    // (the cross's cut stands where it was cut from: 241, 542 on the 569-row menu)
    out.clear = Rect::new(BOX_X + BOX_W - 20, band_top + BOX_Y - 1 + 5, CLEAR.w, CLEAR.h);
    out
}

/// The search results' pictures and their 1x boxes in Vista's Start menu while it searches (none
/// otherwise): laid at the final size over the menu enlarged above size 1, each once.
pub fn search_pictures(menu: &crate::paint::Menu) -> Vec<(Rect, crate::fb::Icon)> {
    use crate::seven::search::Spot;
    let (Some(search), Some(l)) = (menu.seven_search.as_deref(), crate::seven_start::search_layout(menu)) else { return Vec::new() };
    let mut icons = l.icons.iter();
    let mut out = Vec::new();
    for (spot, _) in &l.spots {
        if let Spot::Row(i, j) = *spot {
            let b = icons.next();
            if let (Some(b), Some(icon)) = (b, search.groups.get(i).and_then(|g| g.hits.get(j)).and_then(|h| h.icon.clone())) {
                out.push((*b, icon));
            }
        }
    }
    out
}

/// Paints the results over the left pane (the pane already laid): the chosen spot (`hot`: by the
/// keys 565, by the pointer 567), the headers with their lines, the rows, the two lines at the foot.
fn paint_search(fb: &mut Framebuffer, search: &crate::seven::search::Search, l: &crate::seven::search::Layout, hot: Option<usize>) {
    use crate::seven::search::Spot;
    use found::*;
    let font = crate::text::segoe(12, false);
    let (cap_top, _) = sm::capitals(font);
    if let Some((spot, r)) = hot.and_then(|i| l.spots.get(i)) {
        match spot {
            Spot::Header(_) => {}
            _ if search.pointer => paint_hot(fb, *r),
            _ => nine(fb, SELECTED, 0, *r, (3, 3, 3, 3)),
        }
    }
    let mut icons = l.icons.iter();
    for (spot, r) in &l.spots {
        match *spot {
            Spot::Header(i) => {
                let block = r.y - (HEADER_CAPS - 3);
                let caps = block + HEADER_CAPS;
                let title = search.groups[i].kind.title();
                let end = HEADER_TEXT_X + font.draw(fb, HEADER_TEXT_X, caps - cap_top, title, HEADER_TEXT);
                let x = end + LINE_GAP;
                if x < LINE_END {
                    fb.hline(x, block + HEADER_LINE, LINE_END - x + 1, HEADER_LINE_COLOR);
                }
            }
            Spot::Row(i, j) => {
                let hit = &search.groups[i].hits[j];
                if let (Some(b), Some(icon)) = (icons.next(), &hit.icon) {
                    // A picture read at the final size (drawn sharp above size 1, `search_pictures`)
                    // stands in its 16 x 16 box here, made smaller: it is laid once at the final size
                    // over the enlarged menu, never enlarged with it (the outside review of 2026-12-16).
                    let small;
                    let icon = if icon.width > b.w || icon.height > b.h {
                        small = icon.downscaled(b.w.min(b.h));
                        &small
                    } else {
                        icon
                    };
                    fb.draw_icon(icon, b.x + (b.w - icon.width) / 2, b.y + (b.h - icon.height) / 2);
                }
                let name = crate::seven::search::ellipsized(font, &hit.name, r.right() - 6 - TEXT_X);
                font.draw(fb, TEXT_X, r.y + CAPS - cap_top, &name, crate::seven::search::ROW_TEXT);
            }
            Spot::More | Spot::Internet => {
                at_size(fb, MORE_GLASS, 0, r.x + FOOT_ICON_AT.0, r.y + FOOT_ICON_AT.1);
                let words = if *spot == Spot::More { tr(ALL_RESULTS) } else { tr(INTERNET) };
                font.draw(fb, FOOT_TEXT_X, r.y + FOOT_CAPS - cap_top, words, crate::seven::search::MORE_TEXT);
            }
        }
    }
}

/// Lays state `state` of `pic` as a nine-grid (margins left, right, top, bottom) over `r`.
fn nine(fb: &mut Framebuffer, pic: Pic, state: i32, r: Rect, m: (i32, i32, i32, i32)) {
    for y in 0..r.h {
        let sy = state * pic.h + sm::row_of(y, r.h, pic.h, m.2, m.3);
        for x in 0..r.w {
            fb.over_premultiplied(r.x + x, r.y + y, pic.px(sm::col_of(x, r.w, pic.w, m.0, m.1), sy));
        }
    }
}

/// Lays state `state` of `pic` at its own size at (x, y).
fn at_size(fb: &mut Framebuffer, pic: Pic, state: i32, x: i32, y: i32) {
    for sy in 0..pic.h {
        for sx in 0..pic.w {
            fb.over_premultiplied(x + sx, y + sy, pic.px(sx, state * pic.h + sy));
        }
    }
}

/// Copies an opaque cut at (x, y).
fn cut_at(fb: &mut Framebuffer, pic: Pic, x: i32, y: i32) {
    for sy in 0..pic.h {
        for sx in 0..pic.w {
            fb.set(x + sx, y + sy, pic.px(sx, sy) | 0xFF00_0000);
        }
    }
}

/// A row under the pointer (567, margins 3) over `r`: in both columns and in All Programs' tree.
pub fn paint_hot(fb: &mut Framebuffer, r: Rect) {
    nine(fb, HOT, 0, r, (3, 3, 3, 3));
}

/// The menu's own picture at (x, y) of a menu `h` rows high, premultiplied (its alpha the window's
/// shape): the left pane, All Programs' rows, the search band, the right column.
pub fn part_at(x: i32, y: i32, h: i32) -> u32 {
    part_at_width(x, y, h, RIGHT_W)
}

fn part_at_width(x: i32, y: i32, h: i32, right_w: i32) -> u32 {
    let band_top = h - BAND_H;
    let all_top = band_top - ALL_H;
    if x >= LEFT_W {
        let sx = sm::col_of(x - LEFT_W, right_w, RIGHT.w, 0, 7);
        return RIGHT.px(sx, sm::row_of(y, h, RIGHT.h, 7, 2));
    }
    if y >= band_top {
        // Black inside its line: the line in column 1 and on the row above the foot.
        let line = (x == 1 && y < h - 1) || (y == h - 2 && x >= 1);
        return if line { BAND_LINE } else { 0xFF00_0000 };
    }
    let (pic, m, y0, ph) = if y >= all_top { (ALL, (13, 6, 4, 18), all_top, ALL_H) } else { (LEFT, (13, 6, 13, 0), 0, all_top) };
    pic.px(sm::col_of(x, LEFT_W, pic.w, m.0, m.1), sm::row_of(y - y0, ph, pic.h, m.2, m.3))
}

/// The two places where Vista's English is part of the artwork. Set a
/// translation at the same capital height in both the 1x and HD painters.
pub(crate) struct Label<'a> {
    pub font: &'static crate::text::Font,
    pub cell: (i32, i32),
    pub text: &'a str,
}

pub(crate) fn translated_word(menu: &SevenMenu, row: Rect) -> Option<Label<'_>> {
    (current() != Language::En).then(|| {
        let font = crate::text::segoe_bold(12);
        let text = if menu.list.is_some() { &menu.back } else { &menu.all_programs };
        Label { font, cell: (WORD_X, row.y + WORD_DOWN - sm::capitals(font).0), text }
    })
}

pub(crate) fn translated_hint(s: Rect) -> Option<Label<'static>> {
    (current() != Language::En).then(|| {
        let font = crate::text::segoe(12, true);
        Label { font, cell: (s.x + 9, s.y + 8 - sm::capitals(font).0), text: tr("Start Search") }
    })
}

/// Draws a bold word (its ClearType levels) in black with its ink box's top left at (x, y), through
/// the 7 style's ClearType table (`cleartype::blend`: a stock Windows 7's since 2026-12-09).
fn word(fb: &mut Framebuffer, word: (i32, i32, crate::art::Pic), x: i32, y: i32) {
    let (w, h, levels) = word;
    for yy in 0..h {
        for xx in 0..w {
            let i = ((yy * w + xx) * 3) as usize;
            let k = [levels[i], levels[i + 1], levels[i + 2]];
            if k != [0, 0, 0] {
                let back = fb.get(x + xx, y + yy);
                fb.set(x + xx, y + yy, crate::cleartype::blend(back, 0xFF00_0000, k));
            }
        }
    }
}

/// A line of letters with its pen at `x` and the top of its cell `down` rows below `r`'s top
/// (measured: 10 in a program row, 9 in a right-column entry).
fn text(fb: &mut Framebuffer, font: &crate::text::Font, x: i32, r: Rect, down: i32, s: &str, color: u32) {
    font.draw(fb, x, r.y + down, s, color);
}

/// The right column's fold-out arrow (Recent Items): 1, 2, 3, 4, 3, 2, 1 white columns, its tip
/// 12 columns and 12 rows into the entry's row from its right and top (the capture: a plain white
/// triangle, drawn by rule).
fn fold_arrow(fb: &mut Framebuffer, r: Rect) {
    let (x, y) = (r.right() - 12, r.y + 12);
    for (dy, n) in [1, 2, 3, 4, 3, 2, 1].into_iter().enumerate() {
        for dx in 0..n {
            fb.set(x + dx, y + dy as i32, 0xFFFF_FFFF);
        }
    }
}

/// Paints the menu into `fb` (at least the layout's width x the menu's height, its top left at (0, 0)): the
/// window's see-through pixels keep what `fb` holds there.
pub fn paint(fb: &mut Framebuffer, menu: &SevenMenu, l: &MenuLayout) {
    // (kept only while a recording runs: the menu drawn from its masters above size 1, `vista4`)
    crate::vista4::menu::note(menu, l);
    let h = menu.height;
    for y in 0..h {
        for x in 0..l.geo.width {
            let p = part_at_width(x, y, h, l.geo.right_w);
            if p >> 24 >= SHAPE_ALPHA {
                // (over the window's black)
                fb.set(x, y, 0xFF00_0000 | (p & 0xFF_FFFF));
            }
        }
    }
    // Searching: the results in the left pane (no programs, no All Programs, no line).
    let found = menu.search.as_ref().map(|s| (s, search_layout(h, s)));
    if let Some((s, sl)) = &found {
        let hot = match menu.hot {
            Some(Hot::Result(i)) => Some(i),
            _ => None,
        };
        paint_search(fb, s, sl, hot);
    }
    if let Some(list) = &menu.list {
        sm::paint_list(fb, menu, list, l);
    }
    if found.is_none() {
        at_size(fb, LINE, 0, PANE_X + 2 + (l.geo.pane_w - LINE.w) / 2, l.line_row);
    }
    for &row in &l.separators {
        at_size(fb, SEPARATOR, 0, LEFT_W + (l.geo.right_w - 128) / 2, row);
    }
    if l.tile.w > 0 {
        cut_at(fb, USER_TILE, l.tile.x, l.tile.y);
    }
    match menu.hot {
        Some(Hot::Program(i)) if i < l.program_rows.len() => paint_hot(fb, l.program_rows[i]),
        Some(Hot::AllPrograms) => nine(fb, ALL_HOT, ALL_HOT_STATE, l.all_programs, (2, 2, 11, 6)),
        Some(Hot::Right(k)) => {
            let items_before = std::iter::once(true).chain(menu.right.iter().map(|e| matches!(e, RightEntry::Item(_)))).take(k + 1).filter(|&item| item).count();
            if let Some(&r) = items_before.checked_sub(1).and_then(|i| l.entry_rows.get(i)) {
                paint_hot(fb, r);
            }
        }
        _ => {}
    }
    let font = crate::text::segoe(12, false);
    for (row, r) in menu.programs.iter().zip(&l.program_rows) {
        if let Some(icon) = &row.icon {
            let g = &l.geo;
            fb.draw_icon(icon, r.x + sm::ROW_ICON_IN + (g.icon - icon.width) / 2, r.y + sm::ROW_ICON_IN + (g.icon - icon.height) / 2);
        }
        text(fb, font, NAME_X, *r, 10, &row.name, PANE_TEXT);
    }
    // All Programs, or Back while All Programs is open: the arrow and the bold word.
    let hot = menu.hot == Some(Hot::AllPrograms);
    let (arrow, w) = match (&menu.list, hot) {
        (Some(_), false) => (BACK, WORD_BACK),
        (Some(_), true) => (BACK_HOT, WORD_BACK),
        (None, false) => (ARROW, WORD_ALL),
        (None, true) => (ARROW_HOT, WORD_ALL),
    };
    let a = l.all_rows;
    if found.is_none() {
        at_size(fb, arrow, 0, 13, a.y + (a.h - arrow.h - 1) / 2);
        if let Some(label) = translated_word(menu, a) {
            label.font.draw(fb, label.cell.0, label.cell.1, label.text, 0xFF00_0000);
        } else {
            word(fb, w, WORD_X, a.y + WORD_DOWN);
        }
    }
    // The search box: its fourth state (white, the caret's) as the menu opens; while a button is
    // held down the box has lost the focus (its first).
    let s = l.search_box;
    nine(fb, SEARCH_BOX, if menu.pressed { 0 } else { 3 }, s, (3, 5, 5, 5));
    match &found {
        // The typed text (7's rule: 6 in, the shown part as 7's box shows it), the caret, and
        // Vista's cross where the magnifier stood.
        Some((search, sl)) => {
            let g = &l.geo;
            let (first, shown, x) = crate::seven::search::box_line(g, text_box(s), &search.text, menu.caret.at, sl);
            let font = crate::text::segoe(12, false);
            font.draw(fb, x, s.y + BOX_TEXT_DOWN, shown, crate::seven::search::BOX_TEXT);
            if menu.caret.shown {
                let places = crate::seven::search::stops(font, x, shown);
                let k = menu.caret.at.min(search.text.chars().count()).saturating_sub(first).min(places.len() - 1);
                let r = crate::seven::search::caret_rect(s, places[k]);
                fb.vline(r.x, r.y, r.h, crate::seven::search::BOX_TEXT);
            }
            cut_at(fb, CLEAR, sl.clear.x, sl.clear.y);
        }
        None => {
            cut_at(fb, GLASS, s.x + 233, s.y + 3);
            if let Some(hint) = translated_hint(s) {
                hint.font.draw(fb, hint.cell.0, hint.cell.1, hint.text, HINT_TEXT);
            } else {
                cut_at(fb, HINT, s.x + 9, s.y + 8);
            }
            // The caret at the empty box's start while it shows (as 7's: 6 in).
            if menu.caret.shown {
                let r = crate::seven::search::caret_rect(s, text_box(s).x + crate::seven::search::TEXT_IN);
                fb.vline(r.x, r.y, r.h, crate::seven::search::BOX_TEXT);
            }
        }
    }
    let names = std::iter::once(menu.user.as_str()).chain(menu.right.iter().filter_map(|e| match e {
        RightEntry::Item(s) => Some(s.as_str()),
        RightEntry::Separator => None,
    }));
    for (name, r) in names.zip(&l.entry_rows) {
        text(fb, font, ENTRY_X, *r, 9, name, RIGHT_TEXT);
    }
    // The fold-out arrow of the entry that has one (counted as `Hot::Right`, separators too).
    if let Some(k) = menu.arrow_entry {
        let items_before = std::iter::once(true).chain(menu.right.iter().map(|e| matches!(e, RightEntry::Item(_)))).take(k + 1).filter(|&item| item).count();
        if let Some(&r) = items_before.checked_sub(1).and_then(|i| l.entry_rows.get(i)) {
            fold_arrow(fb, r);
        }
    }
    // The power and lock buttons and the arrow button, each in its state.
    let state = |part: Hot, hot_state: i32, pressed_state: i32| match menu.hot {
        Some(h) if h == part && menu.pressed => pressed_state,
        Some(h) if h == part => hot_state,
        _ => NORMAL,
    };
    at_size(fb, POWER, state(Hot::ShutDown, BUTTON_HOT, BUTTON_PRESSED), l.shut_down.x, l.shut_down.y);
    at_size(fb, LOCK, state(Hot::Lock, BUTTON_HOT, BUTTON_PRESSED), l.lock.x, l.lock.y);
    let arrow_state = state(Hot::ShutDownArrow, SPLIT_HOT, SPLIT_PRESSED);
    let b = l.shut_down_arrow;
    nine(fb, SPLIT, arrow_state, b, (3, 3, 3, 3));
    at_size(fb, SPLIT_GLYPH, arrow_state, b.x + (b.w - SPLIT_GLYPH.w) / 2, b.y + (b.h - SPLIT_GLYPH.h) / 2);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn right() -> Vec<RightEntry> {
        let item = |s: &str| RightEntry::Item(s.into());
        vec![
            item("Documents"),
            item("Pictures"),
            item("Music"),
            item("Games"),
            RightEntry::Separator,
            item("Search"),
            item("Recent Items"),
            item("Computer"),
            item("Network"),
            item("Connect To"),
            RightEntry::Separator,
            item("Control Panel"),
            item("Default Programs"),
            item("Help and Support"),
        ]
    }

    /// The rows of the Reference PC's capture: the right column's entries' tops (the user's name
    /// first), its separators, the search box and the buttons.
    #[test]
    fn the_rows_follow_the_capture() {
        let menu = SevenMenu { vista: true, height: H, right: right(), user: "User".into(), ..SevenMenu::default() };
        let l = layout(&menu, 570);
        let tops: Vec<i32> = l.entry_rows.iter().map(|r| r.y).collect();
        assert_eq!(tops, [75, 110, 145, 180, 215, 253, 288, 323, 358, 393, 431, 466, 501]);
        assert_eq!(l.separators, [250, 428]);
        assert_eq!(l.entry_rows[1], Rect::new(268, 110, 132, 33), "Documents under the pointer");
        assert_eq!(l.search_box, Rect::new(7, 538, 254, 24));
        assert_eq!((l.shut_down.x, l.lock.x, l.shut_down_arrow.x), (266, 319, 372));
        assert_eq!(l.place, Rect::new(0, 1, 406, 569));
        assert_eq!(l.line_row, 500);
    }

    /// A short room: the programs go first, then the tile, then the right column's lines; the
    /// menu never stands taller than its room (down to its least).
    #[test]
    fn the_menu_shortens_to_its_room() {
        assert_eq!(fit(12, &right(), 900), (569, 9, 14, true));
        let mut last = (usize::MAX, usize::MAX);
        for room in [569, 500, 450, 400, 300, 200] {
            let (h, p, r, _) = fit(9, &right(), room);
            assert!(h <= room.max(FIRST_ROW + 35 + 2 + ALL_H + BAND_H));
            assert!(p <= last.0 && r <= last.1, "{room}");
            last = (p, r);
        }
    }
}
