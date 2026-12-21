//! Windows 7's "Shut Down Windows" (Alt+F4 on its desktop), Bevel95's window for the 7 style's
//! Shut down button and for Restart and Log off in its Shut down options (2026-12-16, the person's
//! decision: a click on Shut down never ends the session at once; it opens this window with Shut
//! down chosen, as Windows 7 itself showed it at another moment).
//!
//! Measured on both Windows 7 Reference PCs (`win7-truecolor-dlg-shutdown`, Basic, and
//! `win7-aero-dlg-shutdown`, Aero, 1024 x 768, 2026-12-16): a window 474 x 261 with Windows 7's frame
//! (8 wide, 30 above the client) but neither icon nor X; its client F0F0F0; the edition's banner;
//! the computer picture; "What do you want the computer to do?"; a read-only drop-down list; the
//! chosen entry's description in two lines at most; OK, Cancel, Help 73 x 21, 8 apart. Its letters
//! are Tahoma 8 with ClearType (MS Shell Dlg 2), as the 7 look's property sheets. Its place: across
//! the screen's middle, a third of the way down (`place`).
//!
//! Windows 7's list (the Reference PC's): Switch user, Log off, Restart, Hibernate, Shut down (Sleep
//! where the PC can sleep). Bevel95 offers those it can carry out (`ALL`); Hibernate only where this
//! PC can hibernate, as Windows 7 showed it (`choices`, the 2026-12-16 decision).

use crate::aero_controls::{self, Glass};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::language::{Language, current, tr};
use crate::text::{Font, Fonts};
use crate::theme::Theme;

pub const TITLE: &str = "Shut Down Windows";
const QUESTION: &str = "&What do you want the computer to do?";
/// The client's colour (COLOR_BTNFACE).
pub const FACE: u32 = 0xFFF0_F0F0;

/// What the window can do, in Windows 7's order.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    SwitchUser,
    LogOff,
    Restart,
    Sleep,
    Hibernate,
    ShutDown,
}

/// One entry of the list: what it does, its name, the line under it.
pub type Entry = (Choice, &'static str, &'static str);

/// The entries of the list, with the line under it: Windows 7's words, read on the Reference PC
/// (`win7-truecolor-dlg-shutdown-choice0` .. `6`: its list held Switch user, Log off, Restart,
/// Hibernate, Shut down; no Lock, which only the Start menu's arrow offers). Sleep: the PC cannot
/// sleep, so Windows left it out there; its place after Restart is the Start menu's order and its
/// words are Vista's and 7's Sleep button's tip (PROVISIONAL: not seen in this window). Hibernate:
/// only where this PC can hibernate (`choices`).
pub const ALL: [Entry; 6] = [
    (Choice::SwitchUser, "Switch user", "Switch users without closing programs."),
    (Choice::LogOff, "Log off", "Close programs and log off."),
    (Choice::Restart, "Restart", "Closes all open programs, shuts down Windows, and then starts Windows again."),
    (Choice::Sleep, "Sleep", "Keeps your session in memory and puts the computer in a low-power state so that you can quickly resume working."),
    (
        Choice::Hibernate,
        "Hibernate",
        "Saves your session and turns off the computer. When you turn on the computer, Windows restores your session.",
    ),
    (Choice::ShutDown, "Shut down", "Closes all open programs, shuts down Windows, and then turns off your computer."),
];

/// Windows Vista's entries and words (the Vista Reference PC, 2026-12-16: `vista-dlg3-shutdown-list`
/// and `-choice0` .. `6`: Switch User, Log off, Restart, Hibernate, Shut Down; its capitals as Vista
/// wrote them). Sleep: the PC cannot sleep, so Vista left it out there; Windows 7's words for it
/// (PROVISIONAL, as under 7). Vista's Hibernate line runs to a third line, which the window clips.
pub const VISTA_ALL: [Entry; 6] = [
    (Choice::SwitchUser, "Switch User", "Lets another user log on while your programs and files remain open."),
    (Choice::LogOff, "Log off", "Ends your session, leaving the computer running on full power."),
    (Choice::Restart, "Restart", "Closes all open programs, shuts down Windows, and then starts Windows again."),
    (Choice::Sleep, "Sleep", "Keeps your session in memory and puts the computer in a low-power state so that you can quickly resume working."),
    (
        Choice::Hibernate,
        "Hibernate",
        "Saves your session and turns off the computer. When you turn on the computer, Windows restores your session.",
    ),
    (Choice::ShutDown, "Shut Down", "Closes all open programs, shuts down Windows, and then turns off your computer."),
];

/// The list on a PC that can hibernate (`hibernate`) or cannot: Windows 7 left Hibernate out where
/// the PC could not hibernate, and so does Bevel95.
pub fn choices(hibernate: bool) -> Vec<Entry> {
    translated_entries(&ALL, hibernate)
}

/// Vista's list (`VISTA_ALL`), Hibernate as under 7.
pub fn vista_choices(hibernate: bool) -> Vec<Entry> {
    translated_entries(&VISTA_ALL, hibernate)
}

fn translated_entries(entries: &[Entry], hibernate: bool) -> Vec<Entry> {
    entries.iter().filter(|c| hibernate || c.0 != Choice::Hibernate)
        .map(|&(choice, name, description)| (choice, tr(name), tr(description)))
        .collect()
}

/// One look's places in the window, at 1x.
#[derive(Clone, Copy, Debug)]
pub struct Layout {
    pub size: (i32, i32),
    pub banner: Rect,
    pub icon: (i32, i32),
    pub question: (i32, i32),
    pub list: Rect,
    pub description: Rect,
    /// OK, Cancel, Help (each laid one pixel wider each side: the skins' clear ring).
    pub buttons: [Rect; 3],
}

/// Windows 7's (the module's notes).
pub const SEVEN: Layout = Layout { size: SIZE, banner: BANNER, icon: ICON, question: QUESTION_AT, list: LIST, description: DESCRIPTION, buttons: [OK, CANCEL, HELP] };

/// Windows Vista's, measured on `vista-dlg-shutdown` (Vista Basic, 800 x 600, the window at 186, 112):
/// 427 x 264, Basic's frame 28 above the client; the banner 411 x 77 across the client's top; the
/// computer, the question and the box as Windows 7's three rows lower (the box 270 wide); the
/// description from 75, 170 in the box's width; the buttons 75 x 23 at 170, 251, 332 and 219.
pub const VISTA: Layout = Layout {
    size: (427, 264),
    banner: Rect::new(8, 28, 411, 77),
    icon: (28, 116),
    question: (74, 115),
    list: Rect::new(74, 138, 270, 21),
    description: Rect::new(75, 170, 270, 26),
    buttons: [Rect::new(171, 220, 73, 21), Rect::new(252, 220, 73, 21), Rect::new(333, 220, 73, 21)],
};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    List,
    /// A row of the open list.
    Row(usize),
    Ok,
    Cancel,
    Help,
}

/// The places, in the window's pixels at 1x (measured; see the module's notes).
pub const SIZE: (i32, i32) = (474, 261);
pub const BANNER: Rect = Rect::new(56, 48, 362, 36);
pub const ICON: (i32, i32) = (28, 113);
pub const QUESTION_AT: (i32, i32) = (74, 112);
pub const LIST: Rect = Rect::new(74, 135, 317, 21);
pub const DESCRIPTION: Rect = Rect::new(74, 167, 318, 26);
pub const OK: Rect = Rect::new(218, 217, 73, 21);
pub const CANCEL: Rect = Rect::new(299, 217, 73, 21);
pub const HELP: Rect = Rect::new(380, 217, 73, 21);
/// The open list's rows (as Windows 7's drop-down lists: `aero_controls::open_list`).
const ROW_H: i32 = 13;

/// The window's place on a screen `screen`: centred across, a third of the way down (the Reference
/// PCs: 275, 169 on 1024 x 768).
pub fn place(screen: Rect, w: i32, h: i32) -> (i32, i32) {
    (screen.x + (screen.w - w) / 2, screen.y + (screen.h - h) / 3)
}

pub struct ShutDownWindow {
    /// The look's places (`SEVEN` or `VISTA`, by the glass).
    l: Layout,
    /// The list: `choices` for this PC.
    entries: Vec<Entry>,
    pub chosen: usize,
    pub glass: Glass,
    open: bool,
    hover: usize,
    focus: Part,
    pressed: Option<Part>,
    keys: bool,
}

/// The pictures, looked up while the program is built (a lookup while it runs would put every
/// picture of bevel-art into the program: `tools/size-check.ps1`).
const BANNER_PIC: crate::art::Pic = crate::art::pic_exactly::<{ 362 * 36 * 4 }>("seven/shutdown-banner", crate::art::Look::Win7);
/// Vista's banner (cut from Vista's capture, 411 x 77). The computer picture is Windows 7's under
/// Vista too: the same pixels on Vista's screen (`vista_pc.rs cut_vista_dialog_art`).
const VISTA_BANNER_PIC: crate::art::Pic = crate::art::pic_exactly::<{ 411 * 77 * 4 }>("vista/dlg-shutdown-banner", crate::art::Look::Vista);
const COMPUTER_PIC: crate::art::Pic = crate::art::pic_exactly::<{ 32 * 32 * 4 }>("seven/shutdown-icon", crate::art::Look::Win7);

/// The look's banner, and its master above size 1.
fn banner(vista: bool) -> (Icon, u8) {
    if vista {
        (crate::luna::icon_of(VISTA_BANNER_PIC, 411), aero_controls::H_VISTA_BANNER)
    } else {
        (crate::luna::icon_of(BANNER_PIC, 362), aero_controls::H_SEVEN_BANNER)
    }
}

fn computer() -> Icon {
    crate::luna::icon_of(COMPUTER_PIC, 32)
}

impl ShutDownWindow {
    /// The window with `choice` chosen, its list for a PC that can hibernate (`hibernate`) or not;
    /// Windows 7's or, with a Vista glass, Windows Vista's.
    pub fn new(choice: Choice, glass: Glass, hibernate: bool) -> ShutDownWindow {
        let (mut l, entries) = if glass.vista { (VISTA, vista_choices(hibernate)) } else { (SEVEN, choices(hibernate)) };
        if current() != Language::En {
            // Vista cut off the third line of Hibernate. Keep the English drawing but
            // allow every translated line, reserving space before any choice is made.
            let font = Self::font();
            let lines = entries.iter().map(|e| crate::dialog::wrap(font, e.2, l.description.w).len()).max().unwrap_or(0);
            l.description.h = l.description.h.max(lines as i32 * font.height);
            let extra = (l.description.bottom() + 12 - l.buttons[0].y).max(0);
            l.size.1 += extra;
            for r in &mut l.buttons {
                r.y += extra;
            }
        }
        let chosen = entries.iter().position(|c| c.0 == choice).unwrap_or(entries.len() - 1);
        ShutDownWindow { l, entries, chosen, glass, open: false, hover: chosen, focus: Part::List, pressed: None, keys: false }
    }

    /// The window's places.
    pub fn layout_of(&self) -> &Layout {
        &self.l
    }

    /// What OK carries out.
    pub fn choice(&self) -> Choice {
        self.entries[self.chosen].0
    }

    /// The list's entries, in their order.
    pub fn entries(&self) -> &[Entry] {
        &self.entries
    }

    pub fn is_open(&self) -> bool {
        self.open
    }

    fn font() -> &'static Font {
        crate::text::tahoma_cleartype(false)
    }

    /// The open list under the box.
    fn list_frame(&self) -> Rect {
        let list = self.l.list;
        Rect::new(list.x, list.bottom(), list.w, ROW_H * self.entries.len() as i32 + 2)
    }

    fn row_rect(&self, i: usize) -> Rect {
        let f = self.list_frame();
        Rect::new(f.x + 1, f.y + 1 + ROW_H * i as i32, f.w - 2, ROW_H)
    }

    fn step(&mut self, by: i32) {
        let n = self.entries.len() as i32;
        let next = (self.chosen as i32 + by).clamp(0, n - 1) as usize;
        self.chosen = next;
        self.hover = next;
    }
}

impl Form for ShutDownWindow {
    type Part = Part;

    fn title(&self) -> &str {
        tr(TITLE)
    }
    fn size(&self) -> (i32, i32) {
        self.l.size
    }
    fn layout(&mut self, _: &Fonts) {
        // `aero_controls::frame_plain` reads the glass under every pixel of the window: a one-colour
        // glass (the host's, 1 x 1) is spread to the window's size.
        let (w, h) = self.l.size;
        if (self.glass.glass.width, self.glass.glass.height) != (w, h) {
            self.glass.glass = Framebuffer::new(w, h, self.glass.glass.get(0, 0));
        }
    }
    fn paint(&self, fb: &mut Framebuffer, _: &Theme, _: &Fonts) {
        aero_controls::dressed(self.glass.vista, || self.paint_dressed(fb));
    }
    fn title_rows(&self) -> std::ops::Range<i32> {
        0..self.glass.top()
    }
    /// The frame's round corners (Aero's, or Basic's and Vista's caption) show what is behind.
    fn cut_rows(&self) -> Vec<(i32, i32, i32)> {
        aero_controls::corner_cuts(&self.glass, self.l.size.0, self.l.size.1)
    }
    fn frame_glass(&self) -> Option<&aero_controls::Glass> {
        Some(&self.glass)
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        match part {
            Part::List => Some(self.l.list),
            Part::Row(i) if self.open && i < self.entries.len() => Some(self.row_rect(i)),
            Part::Row(_) => None,
            Part::Ok => Some(self.l.buttons[0]),
            Part::Cancel => Some(self.l.buttons[1]),
            Part::Help => Some(self.l.buttons[2]),
        }
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        if self.open
            && let Some(i) = (0..self.entries.len()).find(|&i| self.row_rect(i).contains(x, y))
        {
            return Some(Part::Row(i));
        }
        [Part::List, Part::Ok, Part::Cancel, Part::Help].into_iter().find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }
    fn enabled(&self, _: Part) -> bool {
        true
    }
    fn list_is_open(&self) -> bool {
        self.open
    }
    fn close_open_list(&mut self, take: bool) {
        if take {
            self.chosen = self.hover;
        }
        self.hover = self.chosen;
        self.open = false;
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        if !matches!(part, Part::Row(_)) {
            self.focus = part;
        }
    }
    fn tab_stops(&self) -> Vec<Part> {
        vec![Part::List, Part::Ok, Part::Cancel, Part::Help]
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn show_keys(&mut self) {
        self.keys = true;
    }
    fn enter(&self) -> Part {
        match self.focus {
            Part::Cancel | Part::Help => self.focus,
            _ => Part::Ok,
        }
    }
    fn escape(&self) -> Part {
        Part::Cancel
    }
    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        self.key_pressed(key, mods)
    }
    fn alt_key(&mut self, key: Key) -> bool {
        self.alt_pressed(key)
    }
    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        self.letter(ch)
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        if crate::text::matches_access_key(tr(QUESTION), ch) {
            self.focus = Part::List;
        } else if crate::text::matches_access_key(tr("&Help"), ch) {
            return vec![Effect::Activate(Part::Help)];
        }
        Vec::new()
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            Part::List => Vec::new(),
            p => vec![Effect::Activate(p)],
        }
    }
    fn hover(&mut self, x: i32, y: i32) -> bool {
        if !self.open {
            return false;
        }
        match self.hit(x, y) {
            Some(Part::Row(i)) if i != self.hover => {
                self.hover = i;
                true
            }
            _ => false,
        }
    }
    fn press(&mut self, part: Option<Part>, x: i32, y: i32) -> Press<Part> {
        self.pressed_at(part, x, y)
    }
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        vec![Effect::Activate(part)]
    }
}

impl ShutDownWindow {
    fn paint_dressed(&self, fb: &mut Framebuffer) {
        let font = Self::font();
        let l = &self.l;
        let (w, h) = l.size;
        fb.fill(self.glass.client(w, h), FACE);
        let (banner, hd) = banner(self.glass.vista);
        aero_controls::picture(fb, &banner, hd, (l.banner.x, l.banner.y));
        aero_controls::picture(fb, &computer(), aero_controls::H_SHUTDOWN_ICON, l.icon);
        font.draw_label(fb, l.question, tr(QUESTION), i32::MAX, aero_controls::TEXT, self.keys);
        // The box: the look's read-only drop-down list, the chosen entry in it, the focus dots
        // round it while the box has the keyboard.
        let list = l.list;
        let inner = aero_controls::drop_list(fb, list, Rect::new(list.right() - 19, list.y, 17, list.h), self.pressed == Some(Part::List) || self.open, true);
        let text_at = (inner.x + 3, list.y + (list.h - font.height) / 2);
        font.draw(fb, text_at.0, text_at.1, self.entries[self.chosen].1, aero_controls::TEXT);
        if self.focus == Part::List && !self.open {
            // The box's focus: its dots invert what is under them (measured: F2F2F2 under 0D0D0D),
            // 3 in, ending 20 left of the box's right edge (Vista's the same: 77, 141, 247 x 15).
            let r = Rect::new(list.x + 3, list.y + 3, list.w - 23, list.h - 6);
            // (above size 1 drawn again at the final size with one-pixel dots: `kit_letters`)
            let noted = crate::kit_letters::note_focus(fb, r, 0x00FF_FFFF);
            for y in (r.y..r.bottom()).filter(|_| !noted) {
                for x in r.x..r.right() {
                    let edge = y == r.y || y == r.bottom() - 1 || x == r.x || x == r.right() - 1;
                    if edge && (x - r.x + y - r.y) % 2 == 1 {
                        fb.set(x, y, fb.get(x, y) ^ 0x00FF_FFFF);
                    }
                }
            }
        }
        let d = l.description;
        let rows = (d.h / font.height) as usize;
        for (i, line) in crate::dialog::wrap(font, self.entries[self.chosen].2, d.w).iter().take(rows).enumerate() {
            font.draw(fb, d.x, d.y + i as i32 * font.height, line, aero_controls::TEXT);
        }
        for (part, r, label) in [(Part::Ok, l.buttons[0], tr("OK")), (Part::Cancel, l.buttons[1], tr("Cancel")), (Part::Help, l.buttons[2], tr("&Help"))] {
            let default = part == Part::Ok;
            let focused = self.focus == part && self.keys;
            // (The skin's button picture keeps a clear ring round its edge: laid one pixel wider each
            // side, its edge is the button's, as measured.)
            aero_controls::push_button(fb, font, r.inset(-1, -1, -1, -1), label, default, self.pressed == Some(part), focused, true, self.keys);
        }
        aero_controls::frame_plain(fb, &self.glass, self.title());
        if self.open {
            let labels: Vec<&str> = self.entries.iter().map(|c| c.1).collect();
            aero_controls::open_list(fb, font, self.list_frame(), &labels, self.hover);
        }
    }

    fn key_pressed(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        // The open list: the keys move its light, Enter takes it, Esc closes it.
        if self.open {
            match key {
                Key::Up => self.hover = self.hover.saturating_sub(1),
                Key::Down => self.hover = (self.hover + 1).min(self.entries.len() - 1),
                Key::Enter | Key::F4 => {
                    self.chosen = self.hover;
                    self.open = false;
                }
                Key::Escape => {
                    self.hover = self.chosen;
                    self.open = false;
                }
                _ => return None,
            }
            return Some(Vec::new());
        }
        if self.focus != Part::List {
            return None;
        }
        match key {
            Key::F4 => self.open = true,
            Key::Up | Key::Left => self.step(-1),
            Key::Down | Key::Right => self.step(1),
            Key::Home => self.step(-(self.entries.len() as i32)),
            Key::End => self.step(self.entries.len() as i32),
            _ => return None,
        }
        self.hover = self.chosen;
        Some(Vec::new())
    }
    fn alt_pressed(&mut self, key: Key) -> bool {
        // Alt+Down or Alt+Up opens the list, or takes its light and closes it.
        if self.focus != Part::List || !matches!(key, Key::Up | Key::Down) {
            return false;
        }
        if self.open {
            self.chosen = self.hover;
        } else {
            self.hover = self.chosen;
        }
        self.open = !self.open;
        true
    }
    fn letter(&mut self, ch: char) -> Vec<Effect<Part>> {
        // A letter chooses the next entry starting with it, as a drop-down list does.
        if self.focus == Part::List {
            let lower = crate::text::fold_char(ch);
            let n = self.entries.len();
            let starts_with = |&i: &usize| self.entries[i].1.chars().next().map(crate::text::fold_char) == Some(lower);
            if let Some(i) = (1..=n).map(|k| (self.chosen + k) % n).find(starts_with) {
                self.chosen = i;
                self.hover = i;
            }
        }
        Vec::new()
    }
    fn pressed_at(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        match part {
            Some(Part::Row(i)) => {
                self.chosen = i;
                self.hover = i;
                self.open = false;
                self.focus = Part::List;
                Press::Done
            }
            Some(Part::List) => {
                self.open = !self.open;
                self.hover = self.chosen;
                self.focus = Part::List;
                Press::Done
            }
            _ if self.open => {
                // A press anywhere else closes the list (and does nothing more).
                self.open = false;
                self.hover = self.chosen;
                Press::Done
            }
            Some(p) => {
                self.set_focus(p);
                Press::Hold(p)
            }
            None => Press::Nothing,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(choice: Choice, basic: bool) -> ShutDownWindow {
        window_on(choice, basic, false)
    }

    fn window_on(choice: Choice, basic: bool, hibernate: bool) -> ShutDownWindow {
        let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF40_6080), at: (0, 0), screen: (1024, 768), basic, active: true, vista: false };
        let mut w = ShutDownWindow::new(choice, glass, hibernate);
        let fonts = Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) };
        w.layout(&fonts);
        w
    }

    /// Shut down is chosen as the window opens from Shut down; Restart from Restart; OK carries out
    /// what is chosen, never anything at the window's opening.
    #[test]
    fn the_window_opens_with_the_choice_it_was_given() {
        assert_eq!(window(Choice::ShutDown, false).choice(), Choice::ShutDown);
        assert_eq!(window(Choice::Restart, true).choice(), Choice::Restart);
        assert_eq!(window(Choice::LogOff, true).choice(), Choice::LogOff);
    }

    /// The keys walk the list without opening it, Alt+Down opens it, Esc closes it and keeps the
    /// choice, Enter takes the light; a letter finds the next entry starting with it.
    #[test]
    fn the_list_answers_the_keys() {
        let mut w = window(Choice::ShutDown, false);
        w.key(Key::Up, Mods::default());
        assert_eq!(w.choice(), Choice::Sleep);
        assert!(w.alt_key(Key::Down));
        assert!(w.is_open());
        w.key(Key::Up, Mods::default());
        w.key(Key::Escape, Mods::default());
        assert!(!w.is_open());
        assert_eq!(w.choice(), Choice::Sleep, "Esc keeps the choice");
        w.key(Key::F4, Mods::default());
        w.key(Key::Up, Mods::default());
        w.key(Key::Enter, Mods::default());
        assert_eq!(w.choice(), Choice::Restart);
        w.typed('l');
        assert_eq!(w.choice(), Choice::LogOff);
        w.typed('s');
        assert_eq!(w.choice(), Choice::Sleep);
        w.typed('s');
        assert_eq!(w.choice(), Choice::ShutDown);
        // Esc, the list closed: Cancel.
        assert_eq!(w.escape(), Part::Cancel);
        assert_eq!(w.enter(), Part::Ok);
    }

    /// A click on the box opens the list over the window, a click on a row chooses it.
    #[test]
    fn a_click_chooses_in_the_open_list() {
        let mut w = window(Choice::ShutDown, true);
        assert_eq!(w.press(Some(Part::List), 0, 0), Press::Done);
        assert!(w.is_open());
        let r = w.rect(Part::Row(1)).unwrap();
        assert_eq!(w.hit(r.x + 2, r.y + 2), Some(Part::Row(1)));
        let (_, h) = SIZE;
        assert!(w.list_frame().bottom() <= h - aero_controls::BORDER, "the open list stays in the client");
        w.press(Some(Part::Row(1)), 0, 0);
        assert_eq!((w.is_open(), w.choice()), (false, Choice::LogOff));
    }

    /// Hibernate stands in the list only on a PC that can hibernate, in Windows 7's place (after
    /// Restart and Sleep, before Shut down); the open list still fits in the window with it.
    #[test]
    fn hibernate_is_listed_only_where_the_pc_can_hibernate() {
        let names = |w: &ShutDownWindow| w.entries().iter().map(|c| c.1).collect::<Vec<_>>();
        let without = window_on(Choice::ShutDown, false, false);
        assert_eq!(names(&without), ["Switch user", "Log off", "Restart", "Sleep", "Shut down"]);
        let mut with = window_on(Choice::ShutDown, false, true);
        assert_eq!(names(&with), ["Switch user", "Log off", "Restart", "Sleep", "Hibernate", "Shut down"]);
        // One up from Shut down is Hibernate; the list open stays inside the client.
        with.key(Key::Up, Mods::default());
        assert_eq!(with.choice(), Choice::Hibernate);
        with.typed('h');
        assert_eq!(with.choice(), Choice::Hibernate, "the only entry starting with h");
        assert!(with.alt_key(Key::Down));
        assert!(with.list_frame().bottom() <= SIZE.1 - aero_controls::BORDER);
        // Asked for on a PC that cannot hibernate, the window opens on Shut down instead.
        assert_eq!(window_on(Choice::Hibernate, true, false).choice(), Choice::ShutDown);
        assert_eq!(window_on(Choice::Hibernate, true, true).choice(), Choice::Hibernate);
    }

    /// Every description fits its two lines in the room the Reference PC gave it.
    #[test]
    fn every_description_fits_two_lines() {
        let font = crate::text::tahoma_cleartype(false);
        for (_, _, words) in ALL {
            assert!(crate::dialog::wrap(font, words, DESCRIPTION.w).len() <= 2, "{words}");
        }
    }

    /// Under the Vista style the window is Vista's: its size, its list's words and capitals (the
    /// Vista Reference PC's), Vista's frame two rows shorter; its open list stays in the client.
    #[test]
    fn under_vista_the_window_is_vistas() {
        let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF40_6080), at: (0, 0), screen: (800, 600), basic: true, active: true, vista: true };
        let mut w = ShutDownWindow::new(Choice::ShutDown, glass, true);
        let fonts = Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) };
        w.layout(&fonts);
        assert_eq!(w.size(), (427, 264));
        assert_eq!(w.title_rows(), 0..28);
        let names: Vec<&str> = w.entries().iter().map(|c| c.1).collect();
        assert_eq!(names, ["Switch User", "Log off", "Restart", "Sleep", "Hibernate", "Shut Down"]);
        assert_eq!(w.choice(), Choice::ShutDown);
        assert_eq!(place(Rect::new(0, 0, 800, 600), 427, 264), (186, 112), "where Vista put it");
        assert!(w.alt_key(Key::Down));
        assert!(w.list_frame().bottom() <= 264 - aero_controls::BORDER);
        for words in VISTA_ALL.map(|c| c.2) {
            assert!(crate::dialog::wrap(crate::text::tahoma_cleartype(false), words, VISTA.description.w).len() <= 3, "{words}");
        }
        let mut fb = Framebuffer::new(427, 264, 0);
        w.paint(&mut fb, &crate::theme::VISTA_DIALOGS, &fonts);
        // The banner fills the client's top from its first row.
        assert_ne!(fb.get(8, 28), FACE);
    }

    /// Every look of the window the outside review of 2026-12-16 tried: 7 (Aero, Basic) and
    /// Vista, with Hibernate listed and not, laid out as the host lays it.
    fn every_window(choice: Choice) -> Vec<ShutDownWindow> {
        let mut all = Vec::new();
        for vista in [false, true] {
            for basic in [false, true] {
                for hibernate in [false, true] {
                    let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF40_6080), at: (0, 0), screen: (1024, 768), basic, active: true, vista };
                    let mut w = ShutDownWindow::new(choice, glass, hibernate);
                    let fonts = Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) };
                    w.layout(&fonts);
                    all.push(w);
                }
            }
        }
        all
    }

    fn carried_out(effects: &[Effect<Part>]) -> Vec<Part> {
        effects.iter().filter_map(|e| if let Effect::Activate(p) = e { Some(*p) } else { None }).collect()
    }

    #[test]
    fn translated_choices_and_descriptions_fit_at_each_size() {
        use crate::kit_letters;
        use crate::scale::Scale;
        use crate::text::{access_letter, extra, tahoma_cleartype};

        let font = ShutDownWindow::font();
        let fonts = Fonts { regular: font, bold: tahoma_cleartype(true) };
        for lang in Language::TRANSLATED {
            extra::with_metrics(lang, || {
                let question = access_letter(tr(QUESTION)).unwrap();
                let help = access_letter(tr("&Help")).unwrap();
                assert_ne!(question, help);
                for mut w in every_window(Choice::ShutDown) {
                    if w.entries.len() != ALL.len() || (w.glass.vista && !w.glass.basic) {
                        continue;
                    }
                    w.set_focus(Part::Cancel);
                    w.access(question);
                    assert_eq!(w.focus(), Part::List);
                    assert_eq!(carried_out(&w.access(help)), [Part::Help]);
                    let l = w.l;
                    let d = l.description;
                    assert!(l.question.0 + font.measure_label(tr(QUESTION)) <= l.size.0 - 20);
                    assert!(d.bottom() + 12 <= l.buttons[0].y);
                    for (r, label) in l.buttons.into_iter().zip([tr("OK"), tr("Cancel"), tr("&Help")]) {
                        assert!(font.measure_label(label) + 12 <= r.w, "{label}");
                    }
                    let mut fb = Framebuffer::new(l.size.0, l.size.1, 0);
                    for i in 0..w.entries.len() {
                        w.chosen = i;
                        let (_, name, words) = w.entries[i];
                        assert!(font.measure(name) + 28 <= l.list.w, "{name}");
                        let lines = crate::dialog::wrap(font, words, d.w);
                        assert!(lines.len() as i32 * font.height <= d.h, "{words}");
                        let (_, ops) = kit_letters::record(true, || w.paint(&mut fb, &crate::theme::WIN7_DIALOGS, &fonts));
                        for line in &lines {
                            assert!(font.measure(line) <= d.w, "{line}");
                            assert!(ops.iter().any(|op| op.text == *line), "{line} must be drawn");
                        }
                        for op in ops.iter().filter(|op| op.focus.is_none()) {
                            assert!(op.at.0 + op.width <= op.shown().right(), "{}", op.text);
                            for q in [6, 8] {
                                // The host refits Segoe to the 1x advances, including CJK.
                                let s = Scale::from_quarters(q);
                                let (hd, factor, at) = kit_letters::laid(op, s);
                                let (left, width) = crate::seven::ink(hd, &op.text);
                                let end = at.0 + (f64::from(left + width) * factor).ceil() as i32;
                                assert!(end <= s.rect(op.shown()).right(), "{} at {s}", op.text);
                            }
                        }
                    }
                }
            });
        }
    }

    /// The review's first path: F4, Up, Tab, Space. Tab now takes the highlighted entry and closes
    /// the list before the focus moves to OK; Space then carries out OK with the entry shown, never
    /// with the old one under a list still open. Shift+Tab the same. Only the effects are looked at:
    /// nothing here reaches a power action.
    #[test]
    fn tab_takes_the_open_lists_entry_before_ok_can_be_pressed() {
        use crate::kit::Controller;
        for back in [false, true] {
            for mut w in every_window(Choice::ShutDown) {
                let mut c = Controller::default();
                let none = Mods::default();
                assert!(c.key(&mut w, Key::F4, none).is_empty());
                assert!(c.key(&mut w, Key::Up, none).is_empty());
                assert!(w.is_open());
                let highlighted = w.entries()[w.hover].0;
                assert_ne!(highlighted, Choice::ShutDown);
                assert!(carried_out(&c.key(&mut w, Key::Tab, Mods { shift: back, ctrl: false })).is_empty());
                assert!(!w.is_open(), "Tab closed the list");
                assert_eq!(w.choice(), highlighted, "Tab took the highlighted entry");
                if !back {
                    assert_eq!(w.focus(), Part::Ok);
                    // OK now carries out what the box shows.
                    assert_eq!(carried_out(&c.key(&mut w, Key::Space, none)), [Part::Ok]);
                    assert_eq!(w.choice(), highlighted);
                }
            }
        }
    }

    /// No key and no press carries out a button while the list is open: Space, Enter (it takes the
    /// entry), Esc (it closes the list as it was), Alt+H, a press on OK beneath the list.
    #[test]
    fn nothing_is_carried_out_while_the_list_is_open() {
        use crate::kit::Controller;
        for mut w in every_window(Choice::Restart) {
            let mut c = Controller::default();
            let none = Mods::default();
            for key in [Key::Space, Key::Enter, Key::Escape] {
                c.key(&mut w, Key::F4, none);
                c.key(&mut w, Key::Down, none);
                assert!(w.is_open());
                assert!(carried_out(&c.key(&mut w, key, none)).is_empty(), "{key:?}");
                if key != Key::Space {
                    assert!(!w.is_open(), "{key:?} closes the list");
                }
                if key == Key::Escape {
                    assert_eq!(w.choice(), Choice::Restart, "Esc keeps the choice");
                }
                c.key(&mut w, Key::Escape, none);
                w.chosen = w.entries().iter().position(|e| e.0 == Choice::Restart).unwrap();
                w.hover = w.chosen;
            }
            c.key(&mut w, Key::F4, none);
            assert!(carried_out(&c.access(&mut w, 'h')).is_empty(), "Alt+H only closes the list");
            assert!(!w.is_open());
            c.key(&mut w, Key::F4, none);
            let ok = w.rect(Part::Ok).unwrap();
            let effects = [c.mouse_down(&mut w, ok.x + 5, ok.y + 5), c.mouse_up(&mut w, ok.x + 5, ok.y + 5)].concat();
            assert!(carried_out(&effects).is_empty(), "{effects:?}");
            assert!(!w.is_open(), "the press only closed the list (or took the row over OK)");
            // Closed, Esc is Cancel and a click on OK is OK, as ever.
            assert_eq!(carried_out(&c.key(&mut w, Key::Escape, none)), [Part::Cancel]);
            let effects = [c.mouse_down(&mut w, ok.x + 5, ok.y + 5), c.mouse_up(&mut w, ok.x + 5, ok.y + 5)].concat();
            assert_eq!(carried_out(&effects), [Part::Ok]);
        }
    }

    /// The review's second path: with Restart chosen and the list open, a double-click on its last
    /// row. The first press chooses the row and closes the list; the double-click's second press is
    /// the list's too and never reaches OK beneath it.
    #[test]
    fn a_double_click_on_a_row_never_presses_ok_beneath_it() {
        use crate::kit::Controller;
        for mut w in every_window(Choice::Restart) {
            let mut c = Controller::default();
            let list = w.rect(Part::List).unwrap();
            c.mouse_down(&mut w, list.x + 5, list.y + 5);
            c.mouse_up(&mut w, list.x + 5, list.y + 5);
            assert!(w.is_open());
            let last = w.entries().len() - 1;
            let r = w.rect(Part::Row(last)).unwrap();
            let (x, y) = (r.x + r.w / 2, r.y + r.h / 2);
            let mut effects = c.mouse_down(&mut w, x, y);
            effects.extend(c.mouse_up(&mut w, x, y));
            assert_eq!(w.choice(), Choice::ShutDown, "the first press chose the row");
            assert!(!w.is_open());
            effects.extend(c.double_click(&mut w, x, y));
            effects.extend(c.mouse_up(&mut w, x, y));
            assert!(carried_out(&effects).is_empty(), "{effects:?}");
            // A real double-click elsewhere later is an ordinary press again (OK carried out).
            let ok = w.rect(Part::Ok).unwrap();
            c.mouse_down(&mut w, ok.x + 5, ok.y + 5);
            c.mouse_up(&mut w, ok.x + 5, ok.y + 5);
            let again = [c.double_click(&mut w, ok.x + 5, ok.y + 5), c.mouse_up(&mut w, ok.x + 5, ok.y + 5)].concat();
            assert_eq!(carried_out(&again), [Part::Ok]);
        }
    }

    /// Enter held down: its first press takes the open list's entry; its repeats do nothing; a new
    /// press carries out OK.
    #[test]
    fn a_held_enter_that_took_an_entry_needs_a_new_press() {
        use crate::kit::Controller;
        for mut w in every_window(Choice::ShutDown) {
            let mut c = Controller::default();
            let none = Mods::default();
            c.key(&mut w, Key::F4, none);
            c.key(&mut w, Key::Up, none);
            assert!(carried_out(&c.key_with_repeat(&mut w, Key::Enter, none, false)).is_empty());
            assert!(!w.is_open());
            for _ in 0..5 {
                assert!(carried_out(&c.key_with_repeat(&mut w, Key::Enter, none, true)).is_empty());
            }
            assert_eq!(carried_out(&c.key_with_repeat(&mut w, Key::Enter, none, false)), [Part::Ok]);
        }
    }

    /// The window paints whole under Aero and Basic, open and closed.
    #[test]
    fn the_window_paints_with_a_one_colour_glass() {
        for basic in [false, true] {
            let mut w = window(Choice::ShutDown, basic);
            let fonts = Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) };
            for open in [false, true] {
                w.open = open;
                let mut fb = Framebuffer::new(SIZE.0, SIZE.1, 0);
                w.paint(&mut fb, &crate::theme::WIN7_DIALOGS, &fonts);
            }
        }
    }
}
