//! Windows 7's "Taskbar and Start Menu Properties", its Taskbar tab, under the 7 style (2026-12-16,
//! the person's decision: Windows 7's own layout instead of Windows 2000's pages in 7's frame).
//!
//! Measured on both Windows 7 Reference PCs (`win7-aero-dlg-taskbar-properties`, Aero, and
//! `win7-truecolor-dlg-taskbar-properties`, Basic, 1024 x 768, the window at 0, 263): 414 x 461 with
//! Windows 7's frame and the sheet's icon; the tab row (Taskbar, Start Menu, Toolbars), the page, three
//! groups (Taskbar appearance; Notification area; Preview desktop with Aero Peek), the link "How do I
//! customize the taskbar?", OK, Cancel, Apply.
//!
//! What Bevel95 has (the rule "only the tabs that work show", decisions.md, 2026-11-21): the Taskbar
//! tab alone (the Start Menu tab's choices and the Toolbars have nothing in Bevel95 under 7).
//! Auto-hide the taskbar is `auto_hide`; Use Aero Peek is `seven_peek` (under Aero; greyed under
//! Basic, as Windows 7 Basic showed it); Customize... is Bevel95's notification icons window. Lock the
//! taskbar is ticked and greyed (Bevel95's bar is never moved or sized), Use small icons unticked and
//! greyed (no small 7 bar), the location "Bottom" and the buttons "Always combine, hide labels" greyed
//! (Bevel95's 7 bar always combines and stands at the bottom: `group` has no effect under 7).

use crate::aero_controls::{self, Glass};
use crate::fb::{Framebuffer, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::{Font, Fonts};
use crate::theme::Theme;

pub const TITLE: &str = "Taskbar and Start Menu Properties";
pub const FACE: u32 = 0xFFF0_F0F0;
/// The link's colour (measured: 0066CC).
pub const LINK: u32 = 0xFF00_66CC;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Tab,
    Lock,
    AutoHide,
    SmallIcons,
    Location,
    Buttons,
    Customize,
    Peek,
    Link,
    Ok,
    Cancel,
    Apply,
    /// The caption's X.
    Close,
}

/// The places, in the window's pixels at 1x (measured; see the module's notes).
pub const SIZE: (i32, i32) = (414, 461);
const TAB: (i32, i32) = (14, 37);
const PAGE: Rect = Rect::new(14, 57, 386, 360);
const APPEARANCE: Rect = Rect::new(29, 76, 357, 141);
const NOTIFY: Rect = Rect::new(29, 231, 357, 48);
const PEEK_GROUP: Rect = Rect::new(29, 293, 357, 71);
const BOX_X: i32 = 38;
const LOCK_Y: i32 = 89;
const AUTO_HIDE_Y: i32 = 112;
const SMALL_Y: i32 = 135;
const PEEK_Y: i32 = 338;
const LOCATION: Rect = Rect::new(194, 157, 165, 21);
const BUTTONS_LIST: Rect = Rect::new(194, 186, 165, 21);
const CUSTOMIZE: Rect = Rect::new(301, 244, 73, 21);
const OK: Rect = Rect::new(164, 424, 73, 21);
const CANCEL: Rect = Rect::new(245, 424, 73, 21);
const APPLY: Rect = Rect::new(326, 424, 73, 21);
/// The link's capitals' top row and its left edge.
const LINK_AT: (i32, i32) = (29, 386);

const LOCK_LABEL: &str = "&Lock the taskbar";
const AUTO_HIDE_LABEL: &str = "A&uto-hide the taskbar";
const SMALL_LABEL: &str = "Use small &icons";
const LOCATION_LABEL: &str = "&Taskbar location on screen:";
const BUTTONS_LABEL: &str = "Taskbar &buttons:";
const NOTIFY_LINES: [&str; 2] = ["Customize which icons and notifications appear in the", "notification area."];
const PEEK_LINES: [&str; 2] = ["Temporarily view the desktop when you move your mouse to the", "Show desktop button at end of the taskbar."];
const PEEK_LABEL: &str = "Use Aero &Peek to preview the desktop";
const LINK_TEXT: &str = "How do I customize the taskbar?";

pub struct SevenTaskbarWindow {
    pub auto_hide: bool,
    pub peek: bool,
    /// What the window showed when it opened or last applied: Apply is usable once they differ.
    opened: (bool, bool),
    pub glass: Glass,
    focus: Part,
    pressed: Option<Part>,
    keys: bool,
}

impl SevenTaskbarWindow {
    pub fn new(auto_hide: bool, peek: bool, glass: Glass) -> SevenTaskbarWindow {
        SevenTaskbarWindow { auto_hide, peek, opened: (auto_hide, peek), glass, focus: Part::AutoHide, pressed: None, keys: false }
    }

    /// Whether something differs from what is in effect (Apply usable).
    pub fn changed(&self) -> bool {
        (self.auto_hide, self.peek) != self.opened
    }

    /// What the person changed here, field by field, against what each showed when the window opened
    /// or last applied: (Auto-hide, Aero Peek), each `Some` only when changed here. Only those are put
    /// into effect: a field changed elsewhere meanwhile (Peek on the Show desktop menu) is never
    /// written back with this window's old value (an outside review of 2026-12-16).
    pub fn changes(&self) -> (Option<bool>, Option<bool>) {
        ((self.auto_hide != self.opened.0).then_some(self.auto_hide), (self.peek != self.opened.1).then_some(self.peek))
    }

    /// After OK or Apply: what it shows is in effect.
    pub fn applied(&mut self) {
        self.opened = (self.auto_hide, self.peek);
    }

    fn font() -> &'static Font {
        crate::text::tahoma_cleartype(false)
    }

    /// A text's cell top for its capitals' top row `caps` (the measured places are the capitals').
    fn top(caps: i32) -> i32 {
        caps - crate::seven::menu::capitals(Self::font()).0
    }

    fn tab_rect() -> Rect {
        Rect::new(TAB.0, TAB.1, Self::font().measure("Taskbar") + 16, 21)
    }

    /// A check box's place with its label (the part a click takes).
    fn check_rect(y: i32, label: &str) -> Rect {
        Rect::new(BOX_X, y, 15 + Self::font().measure_label(label) + 2, 13)
    }

    fn link_rect() -> Rect {
        Rect::new(LINK_AT.0, Self::top(LINK_AT.1), Self::font().measure(LINK_TEXT), Self::font().height)
    }

    fn toggle(&mut self, part: Part) {
        match part {
            Part::AutoHide => self.auto_hide = !self.auto_hide,
            Part::Peek if !self.glass.basic => self.peek = !self.peek,
            _ => {}
        }
    }
}

impl Form for SevenTaskbarWindow {
    type Part = Part;

    fn title(&self) -> &str {
        TITLE
    }
    fn size(&self) -> (i32, i32) {
        SIZE
    }
    fn layout(&mut self, _: &Fonts) {
        let (w, h) = SIZE;
        if (self.glass.glass.width, self.glass.glass.height) != (w, h) {
            self.glass.glass = Framebuffer::new(w, h, self.glass.glass.get(0, 0));
        }
    }
    fn paint(&self, fb: &mut Framebuffer, _: &Theme, _: &Fonts) {
        let font = Self::font();
        let (w, h) = SIZE;
        let keys = self.keys;
        fb.fill(aero_controls::client(w, h), FACE);
        aero_controls::page(fb, PAGE);
        let tab = Self::tab_rect();
        aero_controls::tab(fb, tab, true, true);
        font.draw(fb, tab.x + 8, tab.y + 3, "Taskbar", aero_controls::TEXT);
        if self.focus == Part::Tab && keys {
            aero_controls::focus(fb, Rect::new(tab.x + 4, tab.y + 3, tab.w - 8, tab.h - 5));
        }
        let text = |fb: &mut Framebuffer, x: i32, caps: i32, s: &str, color: u32| {
            font.draw_label(fb, (x, Self::top(caps)), s, i32::MAX, color, keys);
        };
        aero_controls::group_box(fb, font, APPEARANCE, "Taskbar appearance", keys);
        aero_controls::group_box(fb, font, NOTIFY, "Notification area", keys);
        aero_controls::group_box(fb, font, PEEK_GROUP, "Preview desktop with Aero Peek", keys);
        let peek_on = !self.glass.basic;
        for (part, y, label, checked, enabled) in [
            (Part::Lock, LOCK_Y, LOCK_LABEL, true, false),
            (Part::AutoHide, AUTO_HIDE_Y, AUTO_HIDE_LABEL, self.auto_hide, true),
            (Part::SmallIcons, SMALL_Y, SMALL_LABEL, false, false),
            (Part::Peek, PEEK_Y, PEEK_LABEL, self.peek, peek_on),
        ] {
            let area = Self::check_rect(y, label);
            aero_controls::lit_by(enabled.then_some(area), (BOX_X, y), || {
                aero_controls::check_box(fb, BOX_X, y, checked, self.pressed == Some(part), enabled);
            });
            let color = if enabled { aero_controls::TEXT } else { aero_controls::DISABLED_TEXT };
            font.draw_label(fb, (BOX_X + 15, y), label, i32::MAX, color, keys);
            if self.focus == part && keys {
                aero_controls::focus(fb, Rect::new(BOX_X + 14, y - 1, font.measure_label(label) + 3, 15));
            }
        }
        text(fb, BOX_X, 163, LOCATION_LABEL, aero_controls::TEXT);
        text(fb, BOX_X, 193, BUTTONS_LABEL, aero_controls::TEXT);
        for (r, value) in [(LOCATION, "Bottom"), (BUTTONS_LIST, "Always combine, hide labels")] {
            let inner = aero_controls::drop_list(fb, r, Rect::new(r.right() - 19, r.y, 17, r.h), false, false);
            font.draw(fb, inner.x + 3, r.y + (r.h - font.height) / 2, value, aero_controls::DISABLED_TEXT);
        }
        for (i, line) in NOTIFY_LINES.iter().enumerate() {
            text(fb, BOX_X, 246 + 13 * i as i32, line, aero_controls::TEXT);
        }
        for (i, line) in PEEK_LINES.iter().enumerate() {
            text(fb, BOX_X, 307 + 13 * i as i32, line, aero_controls::TEXT);
        }
        let link = Self::link_rect();
        font.draw(fb, link.x, link.y, LINK_TEXT, LINK);
        fb.hline(link.x, LINK_AT.1 + 10, link.w, LINK);
        if self.focus == Part::Link && keys {
            aero_controls::focus(fb, link.inset(-1, -1, -1, -1));
        }
        for (part, r, label, enabled) in [
            (Part::Customize, CUSTOMIZE, "&Customize...", true),
            (Part::Ok, OK, "OK", true),
            (Part::Cancel, CANCEL, "Cancel", true),
            (Part::Apply, APPLY, "&Apply", self.changed()),
        ] {
            let default = part == Part::Ok && !matches!(self.focus, Part::Customize | Part::Cancel | Part::Apply);
            aero_controls::push_button(fb, font, r.inset(-1, -1, -1, -1), label, default, self.pressed == Some(part), self.focus == part && keys, enabled, keys);
        }
        let close = aero_controls::close_button(w, self.glass.basic);
        aero_controls::frame(fb, &self.glass, TITLE, (close, self.pressed == Some(Part::Close)));
        aero_controls::sheet_icon(fb, &self.glass);
    }
    fn title_rows(&self) -> std::ops::Range<i32> {
        0..aero_controls::TOP
    }
    fn cut_rows(&self) -> Vec<(i32, i32, i32)> {
        aero_controls::corner_cuts(&self.glass, SIZE.0, SIZE.1)
    }
    fn frame_glass(&self) -> Option<&aero_controls::Glass> {
        Some(&self.glass)
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        Some(match part {
            Part::Tab => Self::tab_rect(),
            Part::Lock => Self::check_rect(LOCK_Y, LOCK_LABEL),
            Part::AutoHide => Self::check_rect(AUTO_HIDE_Y, AUTO_HIDE_LABEL),
            Part::SmallIcons => Self::check_rect(SMALL_Y, SMALL_LABEL),
            Part::Peek => Self::check_rect(PEEK_Y, PEEK_LABEL),
            Part::Location => LOCATION,
            Part::Buttons => BUTTONS_LIST,
            Part::Customize => CUSTOMIZE,
            Part::Link => Self::link_rect(),
            Part::Ok => OK,
            Part::Cancel => CANCEL,
            Part::Apply => APPLY,
            Part::Close => aero_controls::close_button(SIZE.0, self.glass.basic),
        })
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        use Part::*;
        [Close, Tab, Lock, AutoHide, SmallIcons, Location, Buttons, Customize, Peek, Link, Ok, Cancel, Apply]
            .into_iter()
            .find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }
    fn enabled(&self, part: Part) -> bool {
        match part {
            Part::Lock | Part::SmallIcons | Part::Location | Part::Buttons => false,
            Part::Peek => !self.glass.basic,
            Part::Apply => self.changed(),
            _ => true,
        }
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        if part != Part::Close {
            self.focus = part;
        }
    }
    fn tab_stops(&self) -> Vec<Part> {
        let mut stops = vec![Part::Tab, Part::AutoHide, Part::Customize];
        if !self.glass.basic {
            stops.push(Part::Peek);
        }
        stops.extend([Part::Link, Part::Ok, Part::Cancel]);
        if self.changed() {
            stops.push(Part::Apply);
        }
        stops
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn show_keys(&mut self) {
        self.keys = true;
    }
    fn enter(&self) -> Part {
        match self.focus {
            Part::Customize | Part::Cancel | Part::Apply | Part::Link => self.focus,
            _ => Part::Ok,
        }
    }
    fn escape(&self) -> Part {
        Part::Cancel
    }
    fn key(&mut self, _: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        None
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        let part = match ch.to_ascii_lowercase() {
            'u' => Part::AutoHide,
            'p' if !self.glass.basic => Part::Peek,
            'c' => return vec![Effect::Activate(Part::Customize)],
            'a' if self.changed() => return vec![Effect::Activate(Part::Apply)],
            _ => return Vec::new(),
        };
        self.focus = part;
        self.toggle(part);
        Vec::new()
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            p @ (Part::AutoHide | Part::Peek) => {
                self.toggle(p);
                Vec::new()
            }
            Part::Tab => Vec::new(),
            p => vec![Effect::Activate(p)],
        }
    }
    fn press(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        match part {
            Some(p) if self.enabled(p) && p != Part::Tab => {
                self.set_focus(p);
                Press::Hold(p)
            }
            Some(Part::Tab) => {
                self.focus = Part::Tab;
                Press::Done
            }
            _ => Press::Nothing,
        }
    }
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::AutoHide | Part::Peek => {
                self.toggle(part);
                Vec::new()
            }
            p => vec![Effect::Activate(p)],
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn window(basic: bool) -> SevenTaskbarWindow {
        let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF40_6080), at: (0, 0), screen: (1024, 768), basic, active: true, vista: false };
        let mut w = SevenTaskbarWindow::new(false, true, glass);
        let fonts = Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) };
        w.layout(&fonts);
        w
    }

    /// Only what was changed here is put into effect, each field against its own value when the
    /// window opened (an outside review of 2026-12-16: Peek unticked on the Show desktop menu while
    /// the window was open came back on when only Auto-hide was applied here).
    #[test]
    fn only_the_fields_changed_here_are_applied() {
        let mut w = window(false);
        assert_eq!(w.changes(), (None, None));
        w.auto_hide = true;
        assert_eq!(w.changes(), (Some(true), None), "Peek untouched here: not written");
        w.applied();
        assert_eq!(w.changes(), (None, None));
        w.peek = false;
        w.auto_hide = false;
        assert_eq!(w.changes(), (Some(false), Some(false)));
    }

    /// Auto-hide and Aero Peek follow a click, Space and their access keys; Apply is usable only
    /// while something differs from what is in effect; the greyed choices take nothing.
    #[test]
    fn the_two_working_choices_toggle_and_the_rest_are_greyed() {
        let mut w = window(false);
        assert!(!w.changed() && !w.enabled(Part::Apply));
        let r = w.rect(Part::AutoHide).unwrap();
        assert_eq!(w.hit(r.x + 3, r.y + 3), Some(Part::AutoHide));
        assert_eq!(w.press(Some(Part::AutoHide), 0, 0), Press::Hold(Part::AutoHide));
        w.release(Part::AutoHide);
        assert!(w.auto_hide && w.changed() && w.enabled(Part::Apply));
        w.access('p');
        assert!(!w.peek);
        w.focus = Part::AutoHide;
        w.space();
        assert!(!w.auto_hide);
        w.applied();
        assert!(!w.changed());
        for p in [Part::Lock, Part::SmallIcons, Part::Location, Part::Buttons] {
            assert!(!w.enabled(p), "{p:?}");
            assert_eq!(w.press(Some(p), 0, 0), Press::Nothing);
        }
        assert_eq!(w.release(Part::Customize), vec![Effect::Activate(Part::Customize)]);
        assert_eq!((w.enter(), w.escape()), (Part::Ok, Part::Cancel));
    }

    /// Under Windows 7 Basic Aero Peek is greyed (as Windows 7 Basic showed it) and keeps its value.
    #[test]
    fn basic_greys_aero_peek() {
        let mut w = window(true);
        assert!(!w.enabled(Part::Peek));
        w.access('p');
        w.release(Part::Peek);
        assert!(w.peek && !w.changed());
        assert!(!w.tab_stops().contains(&Part::Peek));
    }

    /// Every text fits inside the page, and the window paints whole under Aero and Basic.
    #[test]
    fn the_window_paints_and_its_parts_stay_in_the_page() {
        for basic in [false, true] {
            let w = window(basic);
            for p in [Part::Lock, Part::AutoHide, Part::SmallIcons, Part::Peek, Part::Link, Part::Tab] {
                let r = w.rect(p).unwrap();
                assert!(r.right() <= PAGE.right() - 2 && r.x >= PAGE.x, "{p:?} {r:?}");
            }
            let fonts = Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) };
            let mut fb = Framebuffer::new(SIZE.0, SIZE.1, 0);
            w.paint(&mut fb, &crate::theme::WIN7_DIALOGS, &fonts);
        }
    }
}
