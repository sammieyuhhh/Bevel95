//! Windows XP's Customize Notifications (GitHub issue 13), under the XP style: Taskbar Properties'
//! Customize... (beside Hide inactive icons) opens it, as Bevel95 Settings' Customize... does there.
//! Drawn as a classic dialog of the control kit, which XP's frame and Luna's controls dress (as XP
//! dressed its own windows).
//!
//! As XP had it: two lines of words, "Select an item, then choose its notification behavior:", a list
//! with the columns Name and Behavior holding "Current Items" (the icons there now, each named by its
//! tooltip as XP named them) and "Past Items" (remembered icons whose program is not running), each
//! row's behavior one of XP's three: Hide when inactive (the rule), Always hide, Always show. The
//! selected row's Behavior is a drop-down list; Restore Defaults puts every row back to Hide when
//! inactive; OK keeps the changes, Cancel forgets them. Sizes and places are Bevel95's own, from
//! memory of XP's window (PROVISIONAL: no capture of it from the owner's XP exists).

use crate::dialog::{self, TitleButtons};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::{Era, Theme, rgb};
use crate::tray_choice::Choice;
use crate::window::{self, TitleButton};

pub const TITLE: &str = "Customize Notifications";

const WIDTH: i32 = 392;
const MARGIN: i32 = 11;
const TEXT: [&str; 2] = ["Windows displays icons for active and urgent notifications, and hides", "inactive ones. You can change this behavior for items in the list below."];
const SELECT: &str = "Select an item, then choose its notification behavior:";
/// The list: its header, then rows of `ROW_H`.
const LIST: Rect = Rect::new(MARGIN, 82, WIDTH - 2 * MARGIN, 214);
const HEADER_H: i32 = 17;
const ROW_H: i32 = 18;
/// The Behavior column's left edge, from the list's.
const BEHAVIOR_X: i32 = 228;
const CHOICES: [Choice; 3] = [Choice::Default, Choice::Hide, Choice::Show];
const BUTTON_W: i32 = 75;
const BUTTON_H: i32 = 23;

/// XP's words for a behavior.
pub fn behavior(choice: Choice) -> &'static str {
    match choice {
        Choice::Default => "Hide when inactive",
        Choice::Hide => "Always hide",
        Choice::Show => "Always show",
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    TitleHelp,
    TitleClose,
    /// The list (one stop for the keyboard) and a line of it (an index into `lines`).
    List,
    Line(usize),
    /// The selected row's Behavior drop-down, and a choice of its open list.
    Behavior,
    Choice(usize),
    RestoreDefaults,
    Ok,
    Cancel,
}

/// One icon of the list.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Row {
    pub picture: Option<Icon>,
    /// Its name as XP showed it: its tooltip (else its program's name).
    pub name: String,
    /// Its program runs now ("Current Items"), else it is remembered ("Past Items").
    pub current: bool,
}

/// What a line of the list shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Line {
    Heading(bool),
    Row(usize),
}

/// The window.
pub struct XpNotifyWindow {
    pub era: Era,
    pub rows: Vec<Row>,
    /// Each row's behavior now, and as it opened.
    pub choices: Vec<Choice>,
    pub opened: Vec<Choice>,
    lines: Vec<Line>,
    /// The selected row (an index into `rows`).
    sel: Option<usize>,
    top: usize,
    open: bool,
    focus: Part,
    pressed: Option<Part>,
    active: bool,
    keys: bool,
}

impl XpNotifyWindow {
    pub fn new(era: Era, rows: Vec<(Row, Choice)>) -> XpNotifyWindow {
        let choices: Vec<Choice> = rows.iter().map(|&(_, c)| c).collect();
        let rows: Vec<Row> = rows.into_iter().map(|(r, _)| r).collect();
        let mut lines = vec![Line::Heading(true)];
        lines.extend((0..rows.len()).filter(|&i| rows[i].current).map(Line::Row));
        lines.push(Line::Heading(false));
        lines.extend((0..rows.len()).filter(|&i| !rows[i].current).map(Line::Row));
        XpNotifyWindow {
            era,
            opened: choices.clone(),
            choices,
            lines,
            sel: None,
            top: 0,
            open: false,
            focus: Part::List,
            pressed: None,
            active: true,
            keys: false,
            rows,
        }
    }

    /// The rows whose behavior differs from what it was when the window opened.
    pub fn changes(&self) -> Vec<(usize, Choice)> {
        (0..self.rows.len()).filter(|&i| self.choices[i] != self.opened[i]).map(|i| (i, self.choices[i])).collect()
    }

    /// The selected row.
    pub fn selected(&self) -> Option<usize> {
        self.sel
    }

    fn visible() -> usize {
        ((LIST.h - 2 - HEADER_H) / ROW_H) as usize
    }

    fn line_rect(&self, k: usize) -> Option<Rect> {
        let inside = LIST.inset(1, 1, 1, 1);
        (k >= self.top && k < self.top + Self::visible() && k < self.lines.len())
            .then(|| Rect::new(inside.x, inside.y + HEADER_H + (k - self.top) as i32 * ROW_H, inside.w, ROW_H))
    }

    fn line_of(&self, row: usize) -> Option<usize> {
        self.lines.iter().position(|&l| l == Line::Row(row))
    }

    fn select(&mut self, row: usize) {
        self.sel = Some(row);
        self.open = false;
        if let Some(k) = self.line_of(row) {
            if k < self.top {
                self.top = k;
            } else if k >= self.top + Self::visible() {
                self.top = k + 1 - Self::visible();
            }
        }
    }

    /// The selected row's Behavior field (shown only while its row is on view).
    fn behavior_rect(&self) -> Option<Rect> {
        let r = self.line_rect(self.line_of(self.sel?)?)?;
        Some(Rect::new(r.x + BEHAVIOR_X, r.y, r.w - BEHAVIOR_X, r.h))
    }

    fn choice_rect(&self, i: usize) -> Option<Rect> {
        let field = self.behavior_rect()?;
        let below = field.bottom() + 3 * ROW_H <= LIST.bottom() + 40;
        let y0 = if below { field.bottom() } else { field.y - 3 * (ROW_H - 2) };
        Some(Rect::new(field.x, y0 + i as i32 * (ROW_H - 2), field.w, ROW_H - 2))
    }

    fn buttons_y(&self) -> i32 {
        LIST.bottom() + 8
    }

    fn set_choice(&mut self, c: Choice) {
        if let Some(row) = self.sel {
            self.choices[row] = c;
        }
        self.open = false;
    }

    fn paint_list(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let font = fonts.regular;
        let inside = dialog::well(fb, LIST, c);
        let inside = if c.luna { inside } else { LIST.inset(2, 2, 2, 2) };
        // The header: XP's Header items (light, three rows of shade at the bottom; PROVISIONAL).
        let header = Rect::new(inside.x, inside.y, inside.w, HEADER_H);
        fb.fill(header, rgb(0xEBEADB));
        for (dy, shade) in [(3, 0xE2DECD), (2, 0xD6D2C2), (1, 0xCBC7B8)] {
            fb.fill(Rect::new(header.x, header.bottom() - dy, header.w, 1), rgb(shade));
        }
        fb.fill(Rect::new(header.x + BEHAVIOR_X - 1, header.y + 3, 1, HEADER_H - 7), rgb(0xACA899));
        font.draw(fb, header.x + 6, header.y + 3, "Name", c.text);
        font.draw(fb, header.x + BEHAVIOR_X + 5, header.y + 3, "Behavior", c.text);
        let focused = self.focus == Part::List || self.focus == Part::Behavior;
        for k in self.top..(self.top + Self::visible()).min(self.lines.len()) {
            let Some(r) = self.line_rect(k) else { continue };
            match self.lines[k] {
                Line::Heading(current) => {
                    let word = if current { "Current Items" } else { "Past Items" };
                    fonts.bold.draw(fb, r.x + 6, r.y + 3, word, c.text);
                }
                Line::Row(i) => {
                    let row = &self.rows[i];
                    let selected = self.sel == Some(i);
                    let ink = if selected && focused && self.active { c.menu_highlight_text } else { c.text };
                    if selected {
                        let back = if focused && self.active { c.menu_highlight } else { c.face };
                        fb.fill(Rect::new(r.x, r.y, BEHAVIOR_X - 1, r.h), back);
                    }
                    if let Some(p) = &row.picture {
                        fb.draw_icon(p, r.x + 4, r.y + 1);
                    }
                    let name = font.elide(&row.name, BEHAVIOR_X - 30);
                    font.draw(fb, r.x + 24, r.y + 3, &name, ink);
                    if !selected {
                        font.draw(fb, r.x + BEHAVIOR_X + 5, r.y + 3, behavior(self.choices[i]), c.text);
                    }
                }
            }
        }
        // The selected row's Behavior: a drop-down list, open or not.
        if let Some(field) = self.behavior_rect() {
            let box_r = Rect::new(field.x, field.y, field.w, field.h);
            let inner = dialog::well(fb, box_r, c);
            let text_r = if c.luna { inner } else { box_r.inset(2, 2, 2, 2) };
            let button = Rect::new(text_r.right() - 16, text_r.y, 16, text_r.h);
            dialog::drop_down(fb, button, c, self.open);
            let row = self.sel.unwrap_or(0);
            font.draw(fb, text_r.x + 3, text_r.y + 2, behavior(self.choices[row]), c.text);
            if self.open {
                let frame = Rect::new(field.x, self.choice_rect(0).map_or(field.bottom(), |r| r.y), field.w, 3 * (ROW_H - 2) + 2);
                fb.fill(frame, rgb(0x000000));
                fb.fill(frame.inset(1, 1, 1, 1), rgb(0xFFFFFF));
                for (i, &ch) in CHOICES.iter().enumerate() {
                    let Some(r) = self.choice_rect(i) else { continue };
                    let r = Rect::new(r.x + 1, r.y + 1, r.w - 2, r.h);
                    let on = ch == self.choices[row];
                    if on {
                        fb.fill(r, c.menu_highlight);
                    }
                    font.draw(fb, r.x + 2, r.y + 2, behavior(ch), if on { c.menu_highlight_text } else { c.text });
                }
            }
        }
    }
}

impl Form for XpNotifyWindow {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        (WIDTH, self.buttons_y() + BUTTON_H + 10)
    }
    fn layout(&mut self, _fonts: &Fonts) {}

    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let c = &theme.colors;
        let font = fonts.regular;
        let held = |p: Part| self.pressed == Some(p);
        let buttons = TitleButtons {
            help: self.rect(Part::TitleHelp).map(|r| (r, held(Part::TitleHelp))),
            close: self.rect(Part::TitleClose).map(|r| (r, held(Part::TitleClose))),
        };
        dialog::window_frame(fb, theme, fonts, self.era, TITLE, &buttons);
        for (k, line) in TEXT.iter().enumerate() {
            font.draw(fb, MARGIN, 34 + 13 * k as i32, line, c.text);
        }
        font.draw(fb, MARGIN, 66, SELECT, c.text);
        self.paint_list(fb, theme, fonts);
        let default = if matches!(self.focus, Part::Ok | Part::Cancel | Part::RestoreDefaults) { self.focus } else { Part::Ok };
        for (part, label) in [(Part::RestoreDefaults, "&Restore Defaults"), (Part::Ok, "OK"), (Part::Cancel, "Cancel")] {
            let Some(r) = self.rect(part) else { continue };
            let focused = self.focus == part && self.keys && self.active;
            dialog::push_button(fb, theme, font, r, label, part == default, held(part), focused, true, self.keys);
        }
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        let right = WIDTH - MARGIN;
        let y = self.buttons_y();
        Some(match part {
            Part::TitleHelp => window::title_button_rect(WIDTH, TitleButton::Help),
            Part::TitleClose => window::title_button_rect(WIDTH, TitleButton::Close),
            Part::RestoreDefaults => Rect::new(MARGIN, y, 100, BUTTON_H),
            Part::Cancel => Rect::new(right - BUTTON_W, y, BUTTON_W, BUTTON_H),
            Part::Ok => Rect::new(right - 2 * BUTTON_W - 6, y, BUTTON_W, BUTTON_H),
            Part::List => LIST,
            Part::Line(k) => return self.line_rect(k),
            Part::Behavior => return self.behavior_rect(),
            Part::Choice(i) if self.open && i < CHOICES.len() => return self.choice_rect(i),
            Part::Choice(_) => return None,
        })
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        let choices = (0..CHOICES.len()).map(Part::Choice);
        let fixed = [Part::TitleHelp, Part::TitleClose, Part::RestoreDefaults, Part::Ok, Part::Cancel, Part::Behavior];
        choices
            .chain(fixed)
            .chain((self.top..self.lines.len()).map(Part::Line))
            .chain([Part::List])
            .find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }

    fn enabled(&self, _part: Part) -> bool {
        true
    }
    fn focus(&self) -> Part {
        self.focus
    }
    /// The selected row's Behavior list (its keys choose at once: nothing to take on closing).
    fn list_is_open(&self) -> bool {
        self.open
    }
    fn close_open_list(&mut self, _take: bool) {
        self.open = false;
    }
    fn set_focus(&mut self, part: Part) {
        self.open = false;
        match part {
            Part::TitleHelp | Part::TitleClose | Part::Line(_) | Part::Choice(_) | Part::Behavior => self.focus = Part::List,
            p => self.focus = p,
        }
    }
    fn tab_stops(&self) -> Vec<Part> {
        vec![Part::List, Part::RestoreDefaults, Part::Ok, Part::Cancel]
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn set_active(&mut self, active: bool) {
        self.active = active;
        if !active {
            self.open = false;
        }
    }
    fn show_keys(&mut self) {
        self.keys = true;
    }
    fn enter(&self) -> Part {
        match self.focus {
            p @ (Part::Cancel | Part::RestoreDefaults) => p,
            _ => Part::Ok,
        }
    }
    fn escape(&self) -> Part {
        Part::Cancel
    }
    /// In the list: Up and Down select another row; F4 opens the selected row's Behavior list, in
    /// which Up and Down choose, Enter and Esc close it.
    fn key(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        if self.focus != Part::List || self.rows.is_empty() {
            return None;
        }
        let rows: Vec<usize> = self.lines.iter().filter_map(|l| if let Line::Row(i) = l { Some(*i) } else { None }).collect();
        if self.open {
            let row = self.sel?;
            let at = CHOICES.iter().position(|&c| c == self.choices[row]).unwrap_or(0);
            match key {
                Key::Up => self.choices[row] = CHOICES[at.saturating_sub(1)],
                Key::Down => self.choices[row] = CHOICES[(at + 1).min(CHOICES.len() - 1)],
                Key::Enter | Key::Escape | Key::F4 => self.open = false,
                _ => return None,
            }
            return Some(Vec::new());
        }
        let at = self.sel.and_then(|s| rows.iter().position(|&r| r == s));
        let to = match key {
            Key::Up => at.map_or(0, |a| a.saturating_sub(1)),
            Key::Down => at.map_or(0, |a| (a + 1).min(rows.len() - 1)),
            Key::Home => 0,
            Key::End => rows.len() - 1,
            Key::F4 if self.sel.is_some() => {
                self.open = true;
                return Some(Vec::new());
            }
            _ => return None,
        };
        self.select(rows[to]);
        Some(Vec::new())
    }
    fn alt_key(&mut self, key: Key) -> bool {
        if matches!(key, Key::Down | Key::Up) && self.focus == Part::List && self.sel.is_some() {
            self.open = !self.open;
            return true;
        }
        false
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        match ch.to_ascii_lowercase() {
            'r' => vec![Effect::Activate(Part::RestoreDefaults)],
            _ => Vec::new(),
        }
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            p @ (Part::Ok | Part::Cancel | Part::RestoreDefaults) => vec![Effect::Activate(p)],
            _ => Vec::new(),
        }
    }
    fn wheel(&mut self, notches: i32) {
        let max = self.lines.len().saturating_sub(Self::visible());
        self.top = (self.top as i32 - 3 * notches).clamp(0, max as i32) as usize;
        self.open = false;
    }
    fn press(&mut self, part: Option<Part>, _x: i32, _y: i32) -> Press<Part> {
        match part {
            Some(Part::Choice(i)) => {
                self.set_choice(CHOICES[i]);
                Press::Done
            }
            Some(Part::Behavior) => {
                self.focus = Part::List;
                self.open = !self.open;
                Press::Done
            }
            Some(Part::Line(k)) => {
                self.focus = Part::List;
                if let Some(&Line::Row(i)) = self.lines.get(k) {
                    self.select(i);
                } else {
                    self.open = false;
                }
                Press::Done
            }
            Some(Part::List) => {
                self.focus = Part::List;
                self.open = false;
                Press::Done
            }
            Some(p) => {
                self.open = false;
                if !matches!(p, Part::TitleClose | Part::TitleHelp) {
                    self.focus = p;
                }
                Press::Hold(p)
            }
            None => {
                self.open = false;
                Press::Nothing
            }
        }
    }
}

impl XpNotifyWindow {
    /// Restore Defaults: every row back to Hide when inactive (in effect at OK).
    pub fn restore_defaults(&mut self) {
        self.choices.iter_mut().for_each(|c| *c = Choice::Default);
        self.open = false;
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window() -> XpNotifyWindow {
        let row = |name: &str, current: bool| Row { picture: None, name: name.into(), current };
        XpNotifyWindow::new(Era::Win2000, vec![(row("Volume", true), Choice::Show), (row("Mail", true), Choice::Default), (row("Old", false), Choice::Hide)])
    }

    #[test]
    fn current_and_past_items_each_under_their_heading() {
        let w = window();
        assert_eq!(w.lines, vec![Line::Heading(true), Line::Row(0), Line::Row(1), Line::Heading(false), Line::Row(2)]);
        assert_eq!([behavior(Choice::Default), behavior(Choice::Hide), behavior(Choice::Show)], ["Hide when inactive", "Always hide", "Always show"]);
    }

    #[test]
    fn a_rows_behavior_is_chosen_from_its_drop_down_and_restore_defaults_puts_all_back() {
        let mut w = window();
        // A click on Mail's line selects it; its Behavior field appears; a click opens the list.
        let r = w.rect(Part::Line(2)).unwrap();
        assert_eq!(w.hit(r.x + 30, r.y + 5), Some(Part::Line(2)));
        w.press(Some(Part::Line(2)), 0, 0);
        assert_eq!(w.selected(), Some(1));
        let field = w.rect(Part::Behavior).unwrap();
        assert_eq!(w.hit(field.x + 5, field.y + 5), Some(Part::Behavior));
        w.press(Some(Part::Behavior), 0, 0);
        let always_hide = w.rect(Part::Choice(1)).unwrap();
        assert_eq!(w.hit(always_hide.x + 5, always_hide.y + 5), Some(Part::Choice(1)));
        w.press(Some(Part::Choice(1)), 0, 0);
        assert_eq!(w.changes(), vec![(1, Choice::Hide)]);
        // By the keyboard: Down to Old (the heading is skipped), F4, Up, Enter.
        w.key(Key::Down, Mods::default());
        assert_eq!(w.selected(), Some(2));
        w.key(Key::F4, Mods::default());
        w.key(Key::Up, Mods::default());
        w.key(Key::Enter, Mods::default());
        assert_eq!(w.changes(), vec![(1, Choice::Hide), (2, Choice::Default)]);
        w.restore_defaults();
        assert_eq!(w.choices, vec![Choice::Default; 3]);
        assert_eq!((w.enter(), w.escape()), (Part::Ok, Part::Cancel));
    }

    #[test]
    fn the_words_fit() {
        let tahoma = crate::text::stored("Tahoma", 11, false).unwrap();
        for line in TEXT.iter().chain([&SELECT]) {
            assert!(tahoma.measure(line) <= WIDTH - 2 * MARGIN, "{line}");
        }
    }
}
