//! Windows 2000's "Add/Remove Programs": APPWIZ.CPL's HTML application (its DEFAULT.HTA, ARP.CSS,
//! LISTBOX.HTC and PLACES.HTC, read out of the 2000 disc's file) as Service Pack 4 showed it on the
//! Reference PC (`vm/win2000-truecolor-appwiz-*`; docs/theme-spec.md, "Add/Remove Programs (2000)").
//!
//! - **The Places bar** on the left (Windows' button-shadow gray): Change or Remove Programs, Add New
//!   Programs, Add/Remove Windows Components, Set Program Access and Defaults; the current one sunken,
//!   the one under the pointer raised.
//! - **Change or Remove Programs**: "Currently installed programs:", the "Sort by" box (Name, Size,
//!   Frequency Of Use, Date Last Used: all four always offered, as the original's empty list showed
//!   them), and the list. Each row: the program's small picture, its name, "Size" and the size when
//!   the entry gives one. The selected row is a band: the name in bold, "Click here for support
//!   information." for a Windows Installer entry (drawn; its window is left out), the sentence and the
//!   buttons: Change and Remove for a Windows Installer entry or one with a change command, else
//!   Change/Remove. The band is the selection color while the list has the keyboard, the face color
//!   otherwise. The first program is selected when the list is read, as the original did. **Enter in
//!   the list does nothing** (the original's list had no default button: tried on the Reference PC);
//!   Enter or Space on a focused button presses it.
//! - Used, Last Used On and Frequency of Use: today's Windows keeps none of them for an installed
//!   program (2000 kept them in its own cache), so the band shows none of those lines, as 2000 showed a
//!   program it had no such facts for, and sorting by Frequency Of Use or Date Last Used keeps the names'
//!   order.
//! - **Add New Programs**: the original's page (CD or Floppy, Windows Update; the network part only
//!   showed on a domain); its buttons are carried out by the platform.
//! - Before Remove starts a Windows Installer entry's uninstaller the original asked "Are you sure you
//!   want to remove <name> from your computer?" (Yes, No; the capture `-remove-question`); the platform
//!   asks the same. Change/Remove and Change ask nothing (the original started them at once).

use crate::display::form::Bar;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::icons::ClassicIcon;
use crate::kit::{self, Effect, Form, Key, Mods, Press};
use crate::scroll::ScrollBar;
use crate::text::{Font, Fonts};
use crate::theme::{Era, Theme, rgb};
use crate::window::{self, TitleButton};

pub const TITLE: &str = "Add/Remove Programs";
/// The window as it opened (the HTA's `window.resizeTo(600, 450)`).
pub const SIZE: (i32, i32) = (600, 450);
/// The sizing frame.
const BORDER: i32 = 4;
/// The Places bar's width (its buttons' offsetWidth, 87).
const PLACES_W: i32 = 87;
/// The page's margins (the HTA's 11 pixels).
const MARGIN: i32 = 11;
/// A row as it is drawn unselected: the picture's cell, 4 above and 2 below a 16-pixel picture.
const ROW_H: i32 = 22;
/// The selected row's band: the name's row, the support line's, the sentence and buttons'.
const BAND_H: i32 = 77;
const SUPPORT_Y: i32 = 22;
const BUTTONS_Y: i32 = 46;
const BUTTON_H: i32 = 23;
const PAIR_W: i32 = 64;
const PAIR_GAP: i32 = 6;
const SINGLE_W: i32 = 123;
/// Where the name, the support line and the sentence start in a row (the picture's cell before them).
const TEXT_DX: i32 = 26;
const PICTURE_DX: i32 = 5;
const PICTURE_DY: i32 = 4;
/// Where "Size" ends and where the size ends, from the row's right edge.
const LABEL_END: i32 = 85;
const VALUE_END: i32 = 7;
/// The width the sentence wraps in, without the buttons' cell (the HTA's 15em).
const BUTTON_PANE_W: i32 = 165;
/// The Sort by box: 19 high, its button 16 x 15; its open list's rows 13.
const SORT_W: i32 = 113;
const SORT_H: i32 = 19;
const SORT_ROW: i32 = 13;

pub const SORT_CHOICES: [&str; 4] = ["Name", "Size", "Frequency Of Use", "Date Last Used"];
const PLACE_LABELS: [&str; 4] = ["Change or Remove Programs", "Add New Programs", "Add/Remove Windows Components", "Set Program Access and Defaults"];
pub const HEADER: &str = "Currently installed programs:";
pub const EMPTY: &str = "There are no programs installed on this computer";
const SUPPORT_LEAD: &str = "Click here for ";
const SUPPORT_LINK: &str = "support information";
const PAIR_TEXT: &str = "To change this program or remove it from your computer, click Change or Remove.";
const SINGLE_TEXT: &str = "To change this program or remove it from your computer, click Change/Remove.";
const CD_HEADER: &str = "Add a program from CD-ROM or floppy disk";
const CD_TEXT: &str = "To add a program from a CD-ROM or floppy disk, click CD or Floppy.";
const UPDATE_HEADER: &str = "Add programs from Microsoft";
const UPDATE_TEXT: &str = "To add new Windows features, device drivers, and system updates over the Internet, click Windows Update.";

static TITLE_PICTURE: ClassicIcon = ClassicIcon::art("appwiz2000/title", crate::art::Look::Win2000);
static PROGRAM_PICTURE: ClassicIcon = ClassicIcon::art("appwiz2000/program", crate::art::Look::Win2000);
static PLACE_PICTURES: [ClassicIcon; 4] = [
    ClassicIcon::art("appwiz2000/change-remove", crate::art::Look::Win2000),
    ClassicIcon::art("appwiz2000/add", crate::art::Look::Win2000),
    ClassicIcon::art("appwiz2000/components", crate::art::Look::Win2000),
    ClassicIcon::art("appwiz2000/program-access", crate::art::Look::Win2000),
];
static UPDATE_PICTURE: ClassicIcon = ClassicIcon::art("appwiz2000/update", crate::art::Look::Win2000);

/// The window's small picture (its title bar and task button).
pub fn title_picture() -> Icon {
    TITLE_PICTURE.icon()
}

/// Which buttons a row's band has (2000's rule, the HTA's `APPCAP_MODIFYREMOVE`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Buttons {
    /// Change and Remove: a Windows Installer entry, or one with its own change command. Each usable
    /// unless the entry says otherwise (`NoModify`, `NoRemove`, or no change command).
    Pair { change: bool, remove: bool },
    /// One Change/Remove: the uninstall command.
    Single { usable: bool },
}

/// One row as the window shows it; the platform makes it from an `appwiz::Entry`.
#[derive(Clone, Debug, PartialEq)]
pub struct Row {
    /// The entry's identity (`Entry::identity`): the selection follows it and a press acts on it.
    pub id: String,
    pub name: String,
    /// `EstimatedSize`, kilobytes.
    pub size_kb: Option<u32>,
    /// The program's own small picture (from `DisplayIcon`), if one was read.
    pub picture: Option<Icon>,
    pub buttons: Buttons,
    /// "Click here for support information." shows (a Windows Installer entry).
    pub support: bool,
}

/// What `entry` shows in 2000's list (its picture is read by the platform).
pub fn row_of(entry: &super::Entry) -> Row {
    let has = |v: &Option<String>| v.as_deref().is_some_and(|s| !s.trim().is_empty());
    let buttons = if entry.windows_installer {
        Buttons::Pair { change: !entry.no_modify, remove: !entry.no_remove }
    } else if has(&entry.modify_path) && !entry.no_modify {
        Buttons::Pair { change: true, remove: has(&entry.uninstall_string) && !entry.no_remove }
    } else {
        Buttons::Single { usable: has(&entry.uninstall_string) && !entry.no_remove }
    };
    Row {
        id: entry.identity(),
        name: entry.name().unwrap_or("").to_string(),
        size_kb: entry.estimated_size.filter(|&k| k > 0),
        picture: None,
        buttons,
        support: entry.windows_installer,
    }
}

/// A size as 2000's list wrote it ("19.1MB", "850KB": three figures, cut, not rounded, no space).
pub fn size_text(kb: u32) -> String {
    let units = ["KB", "MB", "GB", "TB"];
    let mut value = f64::from(kb);
    let mut unit = 0;
    while value >= 1000.0 && unit + 1 < units.len() {
        value /= 1024.0;
        unit += 1;
    }
    let shown = if value >= 100.0 || unit == 0 {
        format!("{}", value.trunc() as u64)
    } else if value >= 10.0 {
        format!("{:.1}", (value * 10.0).trunc() / 10.0)
    } else {
        format!("{:.2}", (value * 100.0).trunc() / 100.0)
    };
    format!("{shown}{}", units[unit])
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Page {
    ChangeRemove,
    AddNew,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Minimize,
    Maximize,
    Close,
    /// A Places bar button: 0 Change or Remove, 1 Add New, 2 Windows Components, 3 Program Access.
    Place(usize),
    SortBox,
    SortItem(usize),
    List,
    Row(usize),
    Scroll(Bar),
    Change,
    Remove,
    ChangeRemove,
    CdFloppy,
    WindowsUpdate,
}

impl Part {
    fn is_button(self) -> bool {
        matches!(self, Part::Change | Part::Remove | Part::ChangeRemove | Part::CdFloppy | Part::WindowsUpdate)
    }
}

/// The window as it is now.
#[derive(Clone, Debug)]
pub struct AddRemove2000 {
    pub page: Page,
    pub rows: Vec<Row>,
    /// The order chosen in Sort by (an index of `SORT_CHOICES`).
    pub sort: usize,
    /// The selected row (a place in `rows`).
    pub selected: Option<usize>,
    /// The list's first pixel row shown.
    pub scroll: i32,
    /// The identities whose uninstaller this window started and that may still run: their buttons
    /// are grayed (the review of 2026-12-06, finding 2).
    pub busy: Vec<String>,
    pub focus: Part,
    pub pressed: Option<Part>,
    /// The Sort by list is open, and the choice under the pointer or the keys in it.
    pub sort_open: Option<usize>,
    /// The Places button under the pointer.
    pub hot_place: Option<usize>,
    /// The list was read at least once (until then it shows nothing, not "no programs").
    pub read: bool,
    pub active: bool,
    pub screen: (i32, i32),
    parts: Vec<(Part, Rect)>,
}

impl Default for AddRemove2000 {
    fn default() -> Self {
        AddRemove2000::new()
    }
}

impl AddRemove2000 {
    /// The window as it opens: Change or Remove Programs, the list (empty until read) with the keyboard.
    pub fn new() -> AddRemove2000 {
        let mut s = AddRemove2000 {
            page: Page::ChangeRemove,
            rows: Vec::new(),
            sort: 0,
            selected: None,
            scroll: 0,
            busy: Vec::new(),
            focus: Part::List,
            pressed: None,
            sort_open: None,
            hot_place: None,
            read: false,
            active: true,
            screen: (0, 0),
            parts: Vec::new(),
        };
        s.lay_out();
        s
    }

    /// The list was read (again): its rows in Windows' order (by name). They are sorted as Sort by
    /// says; the selection stays on its entry, found by identity; without one, the first row is
    /// selected (the HTA's `defaultSelection=0`). A focus on a button that grays goes to the list.
    pub fn set_rows(&mut self, rows: Vec<Row>) {
        let was = self.chosen_id().map(str::to_string);
        self.rows = rows;
        self.read = true;
        self.sort_rows();
        self.selected = was.and_then(|id| self.rows.iter().position(|r| r.id == id)).or(if self.rows.is_empty() { None } else { Some(0) });
        self.busy.retain(|b| self.rows.iter().any(|r| r.id == *b));
        self.clamp_scroll();
        if !self.enabled(self.focus) || (self.focus.is_button() && self.rect(self.focus).is_none()) {
            self.focus = Part::List;
        }
        self.lay_out();
    }

    /// Sorts the rows as Sort by says, the selection kept on its entry. Name: as read (Windows'
    /// order); Size: the largest first, those without a size last; Frequency Of Use and Date Last
    /// Used: today's Windows records neither, so the names' order stays.
    fn sort_rows(&mut self) {
        let was = self.chosen_id().map(str::to_string);
        self.rows.sort_by_cached_key(|r| crate::text::fold(&r.name));
        if self.sort == 1 {
            self.rows.sort_by_key(|r| std::cmp::Reverse(r.size_kb.unwrap_or(0)));
        }
        if let Some(id) = was {
            self.selected = self.rows.iter().position(|r| r.id == id);
        }
    }

    /// The selected row's identity: what a press acts on.
    pub fn chosen_id(&self) -> Option<&str> {
        self.selected.and_then(|i| self.rows.get(i)).map(|r| r.id.as_str())
    }

    pub fn chosen(&self) -> Option<&Row> {
        self.selected.and_then(|i| self.rows.get(i))
    }

    /// Its uninstaller was started from this window and may still run: its buttons gray.
    pub fn set_busy(&mut self, busy: Vec<String>) {
        self.busy = busy;
        if !self.enabled(self.focus) {
            self.focus = Part::List;
        }
        self.lay_out();
    }

    fn is_busy(&self) -> bool {
        self.chosen_id().is_some_and(|id| self.busy.iter().any(|b| b == id))
    }

    // ---- geometry ----

    fn client(&self) -> Rect {
        let (w, h) = SIZE;
        let top = BORDER + window::CAPTION_H + 1;
        Rect::new(BORDER, top, w - 2 * BORDER, h - BORDER - top)
    }

    fn places(&self) -> Rect {
        let c = self.client();
        Rect::new(c.x, c.y, PLACES_W, c.h)
    }

    /// The page's area right of the Places bar.
    fn content(&self) -> Rect {
        let c = self.client();
        Rect::new(c.x + PLACES_W, c.y, c.w - PLACES_W, c.h)
    }

    /// A Places button: 83 wide, 6 in; its picture and up to three lines of 13 under it; 13 between.
    fn place_rects(&self, font: Option<&Font>) -> Vec<Rect> {
        let p = self.places();
        let mut y = p.y + 2;
        PLACE_LABELS
            .iter()
            .map(|label| {
                let lines = font.map_or(3, |f| crate::dialog::wrap(f, label, PLACE_TEXT_W).len() as i32);
                let r = Rect::new(p.x + 2, y, 83, 40 + 13 * lines);
                y = r.bottom() + 13;
                r
            })
            .collect()
    }

    fn sort_box(&self) -> Rect {
        let c = self.content();
        Rect::new(c.right() - MARGIN - SORT_W, c.y + 13, SORT_W, SORT_H)
    }

    fn sort_list(&self) -> Rect {
        let b = self.sort_box();
        Rect::new(b.x, b.bottom(), b.w, SORT_CHOICES.len() as i32 * SORT_ROW + 2)
    }

    /// The list's frame (one pixel of the face color around it).
    fn list(&self) -> Rect {
        let c = self.content();
        let top = c.y + 37;
        Rect::new(c.x + MARGIN, top, c.w - 2 * MARGIN, c.bottom() - 13 - top)
    }

    /// Where the rows are drawn: inside the frame, left of the scroll bar.
    fn rows_area(&self) -> Rect {
        let l = self.list().inset(1, 1, 1, 1);
        Rect::new(l.x, l.y, l.w - 16, l.h)
    }

    fn scroll_bar(&self) -> ScrollBar {
        let l = self.list().inset(1, 1, 1, 1);
        let view = self.rows_area().h;
        ScrollBar { bar: Rect::new(l.right() - 16, l.y, 16, l.h), total: self.content_h().max(view) as usize, page: view as usize }
    }

    fn row_h(&self, i: usize) -> i32 {
        if Some(i) == self.selected { BAND_H } else { ROW_H }
    }

    fn content_h(&self) -> i32 {
        (0..self.rows.len()).map(|i| self.row_h(i)).sum()
    }

    /// Row `i`'s place in the list's own coordinates (0 = its first pixel row).
    fn row_span(&self, i: usize) -> (i32, i32) {
        let y: i32 = (0..i).map(|k| self.row_h(k)).sum();
        (y, self.row_h(i))
    }

    fn scrolls(&self) -> bool {
        self.content_h() > self.rows_area().h
    }

    fn clamp_scroll(&mut self) {
        let most = (self.content_h() - self.rows_area().h).max(0);
        self.scroll = self.scroll.clamp(0, most);
    }

    /// Scrolls so that the selected row shows whole (its top first).
    fn show_selected(&mut self) {
        if let Some(i) = self.selected {
            let (y, h) = self.row_span(i);
            let view = self.rows_area().h;
            if y < self.scroll {
                self.scroll = y;
            } else if y + h > self.scroll + view {
                self.scroll = (y + h - view).min(y);
            }
        }
        self.clamp_scroll();
    }

    /// The band's buttons, in window coordinates, for the selected row (when it shows).
    fn band_buttons(&self) -> Vec<(Part, Rect)> {
        let Some(i) = self.selected else { return Vec::new() };
        let Some(row) = self.rows.get(i) else { return Vec::new() };
        let area = self.rows_area();
        let (y, _) = self.row_span(i);
        let top = area.y + y - self.scroll + BUTTONS_Y;
        let right = area.right() - 5;
        let found = match row.buttons {
            Buttons::Pair { .. } => {
                let remove = Rect::new(right - PAIR_W, top, PAIR_W, BUTTON_H);
                vec![(Part::Change, Rect::new(remove.x - PAIR_GAP - PAIR_W, top, PAIR_W, BUTTON_H)), (Part::Remove, remove)]
            }
            Buttons::Single { .. } => vec![(Part::ChangeRemove, Rect::new(right - SINGLE_W, top, SINGLE_W, BUTTON_H))],
        };
        // Only what shows in the list takes clicks.
        found.into_iter().filter(|(_, r)| r.y >= area.y && r.bottom() <= area.bottom()).collect()
    }

    fn add_buttons(&self) -> [(Part, Rect, &'static str); 2] {
        let c = self.content();
        let x = c.right() - MARGIN - 96;
        [(Part::CdFloppy, Rect::new(x, c.y + 35, 96, BUTTON_H), "CD or &Floppy"), (Part::WindowsUpdate, Rect::new(x, c.y + 101, 96, BUTTON_H), "Windows &Update")]
    }

    fn title_rect(&self, b: TitleButton) -> Rect {
        window::sizable_button_rect(SIZE.0, false, b)
    }

    fn lay_out(&mut self) {
        let mut parts = vec![
            (Part::Minimize, self.title_rect(TitleButton::Minimize)),
            (Part::Maximize, self.title_rect(TitleButton::Maximize)),
            (Part::Close, self.title_rect(TitleButton::Close)),
        ];
        if self.sort_open.is_some() && self.page == Page::ChangeRemove {
            let l = self.sort_list();
            parts.extend((0..SORT_CHOICES.len()).map(|i| (Part::SortItem(i), Rect::new(l.x + 1, l.y + 1 + i as i32 * SORT_ROW, l.w - 2, SORT_ROW))));
        }
        parts.extend(self.place_rects(None).into_iter().enumerate().map(|(i, r)| (Part::Place(i), r)));
        match self.page {
            Page::ChangeRemove => {
                parts.push((Part::SortBox, self.sort_box()));
                parts.extend(self.band_buttons());
                if self.scrolls() {
                    let r = self.scroll_bar().rects(self.scroll as usize);
                    parts.extend([
                        (Part::Scroll(Bar::Up), r.up),
                        (Part::Scroll(Bar::Down), r.down),
                        (Part::Scroll(Bar::Thumb), r.thumb),
                        (Part::Scroll(Bar::PageUp), r.page_up),
                        (Part::Scroll(Bar::PageDown), r.page_down),
                    ]);
                }
                let area = self.rows_area();
                let mut y = area.y - self.scroll;
                for i in 0..self.rows.len() {
                    let h = self.row_h(i);
                    let r = Rect::new(area.x, y.max(area.y), area.w, (y + h).min(area.bottom()) - y.max(area.y));
                    if r.h > 0 {
                        parts.push((Part::Row(i), r));
                    }
                    y += h;
                }
                parts.push((Part::List, self.list()));
            }
            Page::AddNew => parts.extend(self.add_buttons().into_iter().map(|(p, r, _)| (p, r))),
        }
        self.parts = parts;
    }

    fn part_rect(&self, part: Part) -> Option<Rect> {
        self.parts.iter().find(|(p, _)| *p == part).map(|&(_, r)| r)
    }

    fn select(&mut self, i: usize) {
        if i < self.rows.len() {
            self.selected = Some(i);
            self.show_selected();
            self.lay_out();
        }
    }

    fn scroll_by(&mut self, dy: i32) {
        self.scroll += dy;
        self.clamp_scroll();
        self.lay_out();
    }

    /// Chooses an order in Sort by.
    pub fn set_sort(&mut self, i: usize) {
        self.sort = i.min(SORT_CHOICES.len() - 1);
        self.sort_rows();
        self.show_selected();
        self.lay_out();
    }

    /// Goes to a page (Change or Remove, Add New); the other two Places buttons are carried out by
    /// the platform.
    pub fn show_page(&mut self, page: Page) {
        self.page = page;
        self.sort_open = None;
        self.focus = match page {
            Page::ChangeRemove => Part::List,
            Page::AddNew => Part::CdFloppy,
        };
        self.lay_out();
    }

    fn place_page(i: usize) -> Option<Page> {
        match i {
            0 => Some(Page::ChangeRemove),
            1 => Some(Page::AddNew),
            _ => None,
        }
    }

    fn current_place(&self) -> usize {
        if self.page == Page::ChangeRemove { 0 } else { 1 }
    }

    // ---- painting ----

    pub fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let title_held = match self.pressed {
            Some(Part::Minimize) => Some(TitleButton::Minimize),
            Some(Part::Close) => Some(TitleButton::Close),
            _ => None,
        };
        paint_frame(fb, theme, fonts, &TITLE_PICTURE.icon(), self.active, title_held);
        let white = rgb(0xFFFFFF);
        fb.fill(self.content(), white);
        self.paint_places(fb, theme, fonts.regular);
        match self.page {
            Page::ChangeRemove => self.paint_change_remove(fb, theme, fonts),
            Page::AddNew => self.paint_add(fb, theme, fonts.regular),
        }
    }

    fn paint_places(&self, fb: &mut Framebuffer, theme: &Theme, font: &Font) {
        let c = &theme.colors;
        fb.fill(self.places(), c.shadow);
        for (i, r) in self.place_rects(Some(font)).into_iter().enumerate() {
            // The current page's button sunken, its picture and words one pixel down and right;
            // the one under the pointer raised.
            let sunken = i == self.current_place() || self.pressed == Some(Part::Place(i));
            if sunken {
                fb.frame(r, c.dark_shadow, c.highlight);
            } else if self.hot_place == Some(i) {
                fb.frame(r, c.highlight, c.dark_shadow);
            }
            let s = i32::from(sunken);
            crate::colors16::draw_picture(fb, theme, &PLACE_PICTURES[i].icon(), r.x + (r.w - 32) / 2 + s, r.y + 3 + s);
            for (k, line) in crate::dialog::wrap(font, PLACE_LABELS[i], PLACE_TEXT_W).iter().enumerate() {
                let x = r.x + (r.w - font.measure(line)) / 2 + s;
                font.draw(fb, x, r.y + 37 + 13 * k as i32 + s, line, white_of(theme));
            }
        }
    }

    fn paint_change_remove(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let font = fonts.regular;
        let content = self.content();
        let b = self.sort_box();
        let text_y = b.y + 3;
        font.draw(fb, content.x + MARGIN, text_y + 1, HEADER, c.text);
        let label = "&Sort by:";
        font.draw_label(fb, (b.x - font.measure_label(label), text_y), label, i32::MAX, c.text, true);
        // The box: a sunken well, the choice, the button.
        let inside = crate::dialog::well(fb, b, c);
        let sort_focused = self.focus == Part::SortBox && self.sort_open.is_none();
        let choice = SORT_CHOICES[self.sort];
        let cell = Rect::new(inside.x + 1, inside.y + 1, inside.w - 18, inside.h - 2);
        if sort_focused {
            fb.fill(Rect::new(cell.x, cell.y, font.measure(choice) + 3, cell.h), c.menu_highlight);
            font.draw(fb, cell.x + 2, text_y, choice, c.menu_highlight_text);
        } else {
            font.draw(fb, cell.x + 2, text_y, choice, c.text);
        }
        sort_button(fb, c, Rect::new(inside.right() - 16, inside.y, 16, inside.h), self.pressed == Some(Part::SortBox));
        // The list.
        let list = self.list();
        fb.frame(list, c.face, c.face);
        let area = self.rows_area();
        let mut pane = Framebuffer::new(area.w, area.h, rgb(0xFFFFFF));
        if self.read && self.rows.is_empty() {
            // The list's message box has a face-colored line of its own (LISTBOX.HTC's feedback).
            pane.frame(Rect::new(0, 0, area.w, area.h), c.face, c.face);
            font.draw(&mut pane, 1, 1, EMPTY, c.text);
        }
        let list_has_keys = self.focus == Part::List;
        let mut y = -self.scroll;
        for (i, row) in self.rows.iter().enumerate() {
            let h = self.row_h(i);
            if y + h > 0 && y < area.h {
                self.paint_row(&mut pane, theme, fonts, row, Some(i) == self.selected, list_has_keys, y);
            }
            y += h;
        }
        fb.blit(&pane, area.x, area.y);
        // The band's buttons (in the window's coordinates, over the pane).
        if let Some(row) = self.chosen() {
            let busy = self.is_busy();
            for (part, r) in self.band_buttons() {
                let (label, usable) = match (part, row.buttons) {
                    (Part::Change, Buttons::Pair { change, .. }) => ("&Change", change),
                    (Part::Remove, Buttons::Pair { remove, .. }) => ("&Remove", remove),
                    (_, Buttons::Single { usable }) => ("&Change/Remove", usable),
                    _ => continue,
                };
                let enabled = usable && !busy;
                html_button(fb, theme, font, r, label, self.pressed == Some(part), self.focus == part, enabled);
            }
        }
        let bar = self.scroll_bar();
        let origin = (self.list().x + 1, self.list().y + 1);
        if self.scrolls() {
            let held = |b: Bar| self.pressed == Some(Part::Scroll(b));
            bar.paint_from(fb, c, self.scroll as usize, held(Bar::Up), held(Bar::Down), origin);
        } else {
            disabled_bar(fb, theme, bar.bar, origin);
        }
        if let Some(hot) = self.sort_open {
            let l = self.sort_list();
            fb.fill(l, rgb(0xFFFFFF));
            fb.frame(l, c.text, c.text);
            for (i, choice) in SORT_CHOICES.iter().enumerate() {
                let r = Rect::new(l.x + 1, l.y + 1 + i as i32 * SORT_ROW, l.w - 2, SORT_ROW);
                if i == hot {
                    fb.fill(r, c.menu_highlight);
                    font.draw(fb, r.x + 2, r.y, choice, c.menu_highlight_text);
                    focus_xor(fb, r, (r.x, r.y));
                } else {
                    font.draw(fb, r.x + 2, r.y, choice, c.text);
                }
            }
        }
    }

    #[allow(clippy::too_many_arguments)]
    fn paint_row(&self, pane: &mut Framebuffer, theme: &Theme, fonts: &Fonts, row: &Row, selected: bool, keys: bool, y: i32) {
        let c = &theme.colors;
        let w = pane.width;
        let ink = if selected {
            let fill = if keys { c.menu_highlight } else { c.face };
            pane.fill(Rect::new(0, y, w, BAND_H), fill);
            if keys { c.menu_highlight_text } else { c.text }
        } else {
            c.text
        };
        let picture = row.picture.clone().unwrap_or_else(|| PROGRAM_PICTURE.icon());
        let picture = crate::icon_style::shown(theme, &picture).map_or(picture, |p| (*p).clone());
        crate::colors16::draw_picture(pane, theme, &picture, PICTURE_DX, y + PICTURE_DY);
        let name_font = if selected { fonts.bold } else { fonts.regular };
        let font = fonts.regular;
        let size_room = row.size_kb.map_or(0, |_| LABEL_END + 2);
        let name = name_font.elide(&row.name, w - TEXT_DX - size_room - 4);
        name_font.draw(pane, TEXT_DX, y + 4, &name, ink);
        if let Some(kb) = row.size_kb {
            let value = size_text(kb);
            font.draw(pane, w - VALUE_END - font.measure(&value), y + 4, &value, ink);
            // The band's wider rows push "Size" 11 further left than a plain row's (each row is a
            // table of its own in the HTA).
            let end = if selected { LABEL_END } else { LABEL_END - 11 };
            font.draw(pane, w - end - font.measure("Size"), y + 4, "Size", ink);
        }
        if !selected {
            return;
        }
        if row.support {
            let ty = y + SUPPORT_Y + 4;
            // "Click here for", a space, the link underlined, its full stop.
            let x = TEXT_DX + font.draw(pane, TEXT_DX, ty, SUPPORT_LEAD, ink) + font.measure(" ");
            let link_w = font.draw(pane, x, ty, SUPPORT_LINK, ink);
            pane.hline(x, ty + font.height - 1, link_w, ink);
            font.draw(pane, x + link_w, ty, ".", ink);
        }
        let text = match row.buttons {
            Buttons::Pair { .. } => PAIR_TEXT,
            Buttons::Single { .. } => SINGLE_TEXT,
        };
        let wrap_w = w - TEXT_DX - BUTTON_PANE_W - 5;
        for (k, line) in crate::dialog::wrap(font, text, wrap_w).iter().take(2).enumerate() {
            font.draw(pane, TEXT_DX, y + SUPPORT_Y + 22 + k as i32 * font.height, line, ink);
        }
    }

    fn paint_add(&self, fb: &mut Framebuffer, theme: &Theme, font: &Font) {
        let c = &theme.colors;
        let content = self.content();
        let x = content.x + MARGIN;
        font.draw(fb, x, content.y + 13, CD_HEADER, c.text);
        crate::colors16::draw_picture(fb, theme, &PLACE_PICTURES[0].icon(), x, content.y + 31);
        let [(cd, cd_r, cd_label), (up, up_r, up_label)] = self.add_buttons();
        let text_w = cd_r.x - (x + 48) - 8;
        for (k, line) in crate::dialog::wrap(font, CD_TEXT, text_w).iter().enumerate() {
            font.draw(fb, x + 48, content.y + 40 + k as i32 * font.height, line, c.text);
        }
        font.draw(fb, x, content.y + 79, UPDATE_HEADER, c.text);
        crate::colors16::draw_picture(fb, theme, &UPDATE_PICTURE.icon(), x, content.y + 97);
        for (k, line) in crate::dialog::wrap(font, UPDATE_TEXT, text_w).iter().enumerate() {
            font.draw(fb, x + 48, content.y + 100 + k as i32 * font.height, line, c.text);
        }
        html_button(fb, theme, font, cd_r, cd_label, self.pressed == Some(cd), self.focus == cd, true);
        html_button(fb, theme, font, up_r, up_label, self.pressed == Some(up), self.focus == up, true);
    }
}

/// The Places buttons' text wraps in this width.
const PLACE_TEXT_W: i32 = 79;

fn white_of(_theme: &Theme) -> u32 {
    rgb(0xFFFFFF)
}

/// 2000's window frame: the sizing frame, the caption with the applet's picture, and Minimize,
/// Maximize (grayed: this window keeps its size) and Close.
fn paint_frame(fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts, icon: &Icon, active: bool, held: Option<TitleButton>) {
    window::paint_sizable_frame(fb, theme, fonts, Era::Win2000, TITLE, icon, active, held, false);
    let c = &theme.colors;
    let r = window::sizable_button_rect(fb.width, false, TitleButton::Maximize);
    // Maximize grayed (the glyph etched), as Windows grays it on a window that keeps its size.
    let mut grayed = Framebuffer::new(r.w, r.h, c.face);
    let look = window::ButtonLook { button: TitleButton::Maximize, rect: Rect::new(0, 0, r.w, r.h), pressed: false, enabled: false };
    window::paint_title_button(&mut grayed, c, &look);
    fb.blit(&grayed, r.x, r.y);
}

/// The Sort by box's button (16 x 15): raised, its 5 x 3 arrow 5 in and 7 down (the capture).
fn sort_button(fb: &mut Framebuffer, c: &crate::theme::Colors, r: Rect, pressed: bool) {
    fb.fill(r, c.face);
    if pressed {
        fb.frame(r, c.shadow, c.shadow);
    } else {
        fb.frame(r, c.light, c.dark_shadow);
        fb.frame(r.inset(1, 1, 1, 1), c.highlight, c.shadow);
    }
    let s = i32::from(pressed);
    for row in 0..3 {
        fb.hline(r.x + 5 + row + s, r.y + 7 + row + s, 5 - 2 * row, c.text);
    }
}

/// An HTML button as 2000's Internet Explorer drew one: raised, its access key always underlined,
/// the focus rectangle 3 in; pushed in while held.
#[allow(clippy::too_many_arguments)]
fn html_button(fb: &mut Framebuffer, theme: &Theme, font: &Font, r: Rect, label: &str, pressed: bool, focused: bool, enabled: bool) {
    let c = &theme.colors;
    fb.fill(r, c.face);
    // The focused button framed in black, as Windows' default button (the capture).
    let edge = if focused {
        fb.frame(r, c.text, c.text);
        r.inset(1, 1, 1, 1)
    } else {
        r
    };
    if pressed {
        fb.frame(edge, c.dark_shadow, c.highlight);
        fb.frame(edge.inset(1, 1, 1, 1), c.shadow, c.light);
    } else {
        crate::dialog::raised(fb, edge, c);
    }
    let s = i32::from(pressed);
    let w = font.measure_label(label);
    let (x, y) = (r.x + (r.w - w) / 2 + s, r.y + (r.h - font.height) / 2 - 1 + s);
    if enabled {
        font.draw_label(fb, (x, y), label, i32::MAX, c.text, true);
    } else {
        font.draw_label(fb, (x + 1, y + 1), label, i32::MAX, c.etch, true);
        font.draw_label(fb, (x, y), label, i32::MAX, c.shadow, true);
    }
    if focused {
        // The focus rectangle 3 in at the top left, 5 at the bottom right: every other pixel
        // inverted (DrawFocusRect), counted from the button's corner.
        focus_xor(fb, r.inset(3, 3, 5, 5), (r.x, r.y));
    }
}

/// Windows' focus rectangle (DrawFocusRect): every other pixel of `f`'s edge inverted, those an odd
/// number of pixels from `origin`.
fn focus_xor(fb: &mut Framebuffer, f: Rect, origin: (i32, i32)) {
    for y in f.y..f.bottom() {
        for x in f.x..f.right() {
            let edge = x == f.x || y == f.y || x == f.right() - 1 || y == f.bottom() - 1;
            if edge && (x - origin.0 + y - origin.1).rem_euclid(2) == 1 {
                fb.set(x, y, fb.get(x, y) ^ 0x00FF_FFFF);
            }
        }
    }
}

/// The list's scroll bar while there is nothing to scroll: the track's checkerboard, both arrows
/// grayed, no thumb (the HTA's `overflow-y: scroll`).
fn disabled_bar(fb: &mut Framebuffer, theme: &Theme, bar: Rect, origin: (i32, i32)) {
    let c = &theme.colors;
    fb.checker(Rect::new(bar.x, bar.y + 16, 16, bar.h - 32), origin, c.highlight, c.face);
    for (r, up) in [(Rect::new(bar.x, bar.y, 16, 16), true), (Rect::new(bar.x, bar.bottom() - 16, 16, 16), false)] {
        fb.fill(r, c.face);
        fb.frame(r, c.light, c.dark_shadow);
        fb.frame(r.inset(1, 1, 1, 1), c.highlight, c.shadow);
        for (d, color) in [(1, c.highlight), (0, c.shadow)] {
            for row in 0..4 {
                let w = if up { 2 * row + 1 } else { 7 - 2 * row };
                fb.hline(r.x + 7 - w / 2 + d, r.y + 6 + row + d, w, color);
            }
        }
    }
}

impl kit::Form for AddRemove2000 {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        SIZE
    }
    fn layout(&mut self, _fonts: &Fonts) {
        self.lay_out();
    }
    fn set_screen(&mut self, x: i32, y: i32) {
        self.screen = (x, y);
    }
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        AddRemove2000::paint(self, fb, theme, fonts);
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        self.parts.iter().find(|(_, r)| r.contains(x, y)).map(|&(p, _)| p)
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        self.part_rect(part)
    }
    fn enabled(&self, part: Part) -> bool {
        let busy = self.is_busy();
        match (part, self.chosen().map(|r| r.buttons)) {
            (Part::Maximize, _) => false,
            (Part::Change, Some(Buttons::Pair { change, .. })) => change && !busy,
            (Part::Remove, Some(Buttons::Pair { remove, .. })) => remove && !busy,
            (Part::ChangeRemove, Some(Buttons::Single { usable })) => usable && !busy,
            (Part::Change | Part::Remove | Part::ChangeRemove, _) => false,
            _ => true,
        }
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        self.focus = part;
        self.sort_open = None;
    }
    fn list_is_open(&self) -> bool {
        self.sort_open.is_some()
    }
    fn close_open_list(&mut self, take: bool) {
        if let Some(hot) = self.sort_open.take() {
            if take {
                self.set_sort(hot);
            }
            self.lay_out();
        }
    }
    fn tab_stops(&self) -> Vec<Part> {
        let place = Part::Place(self.current_place());
        let mut stops = vec![place];
        match self.page {
            Page::ChangeRemove => {
                stops.extend([Part::SortBox, Part::List]);
                stops.extend(self.band_buttons().into_iter().map(|(p, _)| p));
            }
            Page::AddNew => stops.extend([Part::CdFloppy, Part::WindowsUpdate]),
        }
        stops.into_iter().filter(|&p| self.enabled(p)).collect()
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn show_keys(&mut self) {}
    /// Enter presses a focused button and nothing else (the list had no default button).
    fn enter(&self) -> Part {
        if self.focus.is_button() { self.focus } else { Part::List }
    }
    /// Esc closes nothing (the HTML application had no Cancel); it closes an open Sort by list.
    fn escape(&self) -> Part {
        Part::List
    }
    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        if let Some(hot) = self.sort_open {
            let n = SORT_CHOICES.len();
            match key {
                Key::Up => self.sort_open = Some(hot.saturating_sub(1)),
                Key::Down => self.sort_open = Some((hot + 1).min(n - 1)),
                Key::Enter => {
                    self.sort_open = None;
                    self.set_sort(hot);
                }
                Key::Escape => self.sort_open = None,
                _ => return Some(Vec::new()),
            }
            self.lay_out();
            return Some(Vec::new());
        }
        let _ = mods;
        match (self.focus, key) {
            (Part::SortBox, Key::Up | Key::Down | Key::Home | Key::End) => {
                let last = SORT_CHOICES.len() - 1;
                let to = match key {
                    Key::Up => self.sort.saturating_sub(1),
                    Key::Down => (self.sort + 1).min(last),
                    Key::Home => 0,
                    _ => last,
                };
                if to != self.sort {
                    self.set_sort(to);
                }
                Some(Vec::new())
            }
            (Part::SortBox, Key::F4) => {
                self.sort_open = Some(self.sort);
                self.lay_out();
                Some(Vec::new())
            }
            (Part::List, Key::Up | Key::Down | Key::PageUp | Key::PageDown | Key::Home | Key::End) if !self.rows.is_empty() => {
                let last = self.rows.len() - 1;
                let page = ((self.rows_area().h - BAND_H) / ROW_H).max(1) as usize;
                let at = self.selected.unwrap_or(0);
                let to = match key {
                    Key::Up => at.saturating_sub(1),
                    Key::Down => (at + 1).min(last),
                    Key::PageUp => at.saturating_sub(page),
                    Key::PageDown => (at + page).min(last),
                    Key::Home => 0,
                    _ => last,
                };
                self.select(to);
                Some(Vec::new())
            }
            (Part::Place(i), Key::Up | Key::Down) => {
                let n = PLACE_LABELS.len();
                self.focus = Part::Place(if key == Key::Up { (i + n - 1) % n } else { (i + 1) % n });
                Some(Vec::new())
            }
            _ => None,
        }
    }
    fn alt_key(&mut self, key: Key) -> bool {
        // Alt+Down opens the Sort by list, as a drop-down list box.
        if key == Key::Down && self.focus == Part::SortBox {
            self.sort_open = Some(self.sort);
            self.lay_out();
            return true;
        }
        false
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        let target = match (self.page, ch.to_ascii_lowercase()) {
            (Page::ChangeRemove, 's') => {
                self.focus = Part::SortBox;
                return Vec::new();
            }
            (Page::ChangeRemove, 'c') => match self.chosen().map(|r| r.buttons) {
                Some(Buttons::Pair { .. }) => Part::Change,
                Some(Buttons::Single { .. }) => Part::ChangeRemove,
                None => return Vec::new(),
            },
            (Page::ChangeRemove, 'r') => Part::Remove,
            (Page::AddNew, 'f') => Part::CdFloppy,
            (Page::AddNew, 'u') => Part::WindowsUpdate,
            _ => return Vec::new(),
        };
        if self.enabled(target) && self.part_rect(target).is_some() {
            self.focus = target;
            vec![Effect::Activate(target)]
        } else {
            Vec::new()
        }
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            p if p.is_button() => kit::activate(self, p),
            Part::Place(i) => self.choose_place(i),
            _ => Vec::new(),
        }
    }
    fn press(&mut self, part: Option<Part>, _x: i32, _y: i32) -> Press<Part> {
        if self.sort_open.is_some() {
            if let Some(Part::SortItem(i)) = part {
                self.sort_open = None;
                self.set_sort(i);
            } else {
                self.sort_open = None;
                self.lay_out();
            }
            return Press::Done;
        }
        match part {
            Some(Part::SortBox) => {
                self.focus = Part::SortBox;
                self.sort_open = Some(self.sort);
                self.lay_out();
                Press::Done
            }
            Some(Part::Row(i)) => {
                self.focus = Part::List;
                if Some(i) != self.selected {
                    self.select(i);
                }
                Press::Done
            }
            Some(Part::List) => {
                self.focus = Part::List;
                Press::Done
            }
            Some(Part::Place(i)) => {
                self.focus = Part::Place(i);
                Press::Hold(Part::Place(i))
            }
            Some(Part::Scroll(b @ (Bar::Up | Bar::Down))) => {
                self.scroll_by(if b == Bar::Up { -ROW_H } else { ROW_H });
                Press::Hold(Part::Scroll(b))
            }
            Some(Part::Scroll(b @ (Bar::PageUp | Bar::PageDown))) => {
                let page = self.rows_area().h;
                self.scroll_by(if b == Bar::PageUp { -page } else { page });
                Press::Done
            }
            Some(Part::Scroll(Bar::Thumb)) => Press::Grab(Part::Scroll(Bar::Thumb), self.scroll),
            Some(p) if p.is_button() && self.enabled(p) => {
                self.focus = p;
                Press::Hold(p)
            }
            Some(p @ (Part::Minimize | Part::Close)) => Press::Hold(p),
            Some(_) => Press::Done,
            None => Press::Nothing,
        }
    }
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::Place(i) => self.choose_place(i),
            p if p.is_button() || matches!(p, Part::Minimize | Part::Close) => vec![Effect::Activate(p)],
            _ => Vec::new(),
        }
    }
    fn drag(&mut self, _part: Part, grab_y: i32, grab_top: i32, _x: i32, y: i32) -> bool {
        let top = self.scroll_bar().dragged(grab_top, y - grab_y) as i32;
        let changed = top != self.scroll;
        self.scroll = top;
        self.clamp_scroll();
        self.lay_out();
        changed
    }
    fn wheel(&mut self, notches: i32) {
        if self.page == Page::ChangeRemove {
            self.scroll_by(-3 * ROW_H * notches);
        }
    }
    fn hover(&mut self, x: i32, y: i32) -> bool {
        let hot = match self.hit(x, y) {
            Some(Part::Place(i)) => Some(i),
            _ => None,
        };
        let mut changed = hot != self.hot_place;
        self.hot_place = hot;
        if let (Some(_), Some(Part::SortItem(i))) = (self.sort_open, self.hit(x, y)) {
            changed |= self.sort_open != Some(i);
            self.sort_open = Some(i);
        }
        changed
    }
    fn pointer_left(&mut self) -> bool {
        let changed = self.hot_place.is_some();
        self.hot_place = None;
        changed
    }
    fn set_active(&mut self, active: bool) {
        self.active = active;
    }
}

impl AddRemove2000 {
    /// A Places button chosen: its page, or (Windows Components, Program Access) the platform's.
    fn choose_place(&mut self, i: usize) -> Vec<Effect<Part>> {
        match Self::place_page(i) {
            Some(page) => {
                if page != self.page {
                    self.show_page(page);
                } else if page == Page::ChangeRemove {
                    self.focus = Part::List;
                }
                Vec::new()
            }
            None => vec![Effect::Activate(Part::Place(i))],
        }
    }
}

/// A held scroll arrow scrolls on (the host's timer). True if the list moved.
pub fn scroll_on(s: &mut AddRemove2000) -> bool {
    let before = s.scroll;
    match s.pressed {
        Some(Part::Scroll(Bar::Up)) => s.scroll_by(-ROW_H),
        Some(Part::Scroll(Bar::Down)) => s.scroll_by(ROW_H),
        _ => {}
    }
    s.scroll != before
}

#[cfg(test)]
mod tests;
