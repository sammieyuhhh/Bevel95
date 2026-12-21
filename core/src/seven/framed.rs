//! Windows 7's frame round any of Bevel95's classic kit windows (2026-12-16, the person's decision:
//! the windows a visitor opens first wear the 7 look's dress under the 7 style). The window inside
//! is painted as ever, with the 7 look's colours and controls (`theme::WIN7_DIALOGS`: the shared
//! control painters hand over to `aero_controls`), and its client is laid inside Windows 7's frame,
//! Aero's or Basic's (`aero_controls::frame`), `aero_controls::OFFSET` further in; every point
//! passes in and out of it here. The property sheets do the same themselves
//! (`properties::PropertiesWindow::seven`); this is that rule for every other window.
//!
//! The classic window's caption X becomes the frame's X (the part it hits in the classic window:
//! `window::title_button_rect`); a "?" button is left out (Windows 7's dialogs have none). Without
//! `seven` the wrapper is the window itself, pixel for pixel.

use std::ops::{Deref, DerefMut};

use crate::aero_controls::{self, Glass};
use crate::fb::{Framebuffer, Rect};
use crate::kit::{Browse, Button, Effect, Form, Key, Mods, Pointer, Press};
use crate::text::Fonts;
use crate::theme::Theme;
use crate::window::{self, TitleButton};

pub struct SevenFramed<F> {
    pub inner: F,
    /// Under the 7 style: the frame's glass (one colour, spread to the window's size).
    pub seven: Option<Glass>,
    close_held: bool,
}

impl<F> Deref for SevenFramed<F> {
    type Target = F;
    fn deref(&self) -> &F {
        &self.inner
    }
}

impl<F> DerefMut for SevenFramed<F> {
    fn deref_mut(&mut self) -> &mut F {
        &mut self.inner
    }
}

impl<F: Form> SevenFramed<F> {
    /// `inner` as it is (`seven` None) or in Windows 7's frame over that glass.
    pub fn new(inner: F, seven: Option<Glass>) -> SevenFramed<F> {
        SevenFramed { inner, seven, close_held: false }
    }

    fn shift(&self) -> (i32, i32) {
        self.seven.as_ref().map_or((0, 0), Glass::offset)
    }

    /// A point of the window in the classic window.
    fn classic(&self, x: i32, y: i32) -> (i32, i32) {
        let (dx, dy) = self.shift();
        (x - dx, y - dy)
    }

    /// The classic window's X (its middle), where the frame's X hands its clicks.
    fn classic_close(&self) -> Option<F::Part> {
        let r = window::title_button_rect(self.inner.size().0, TitleButton::Close);
        self.inner.hit(r.x + r.w / 2, r.y + r.h / 2)
    }

    fn close_rect(&self) -> Option<Rect> {
        let glass = self.seven.as_ref()?;
        Some(glass.close(self.size().0))
    }

    /// The classic client's rectangle in the classic window.
    fn classic_client(&self) -> Rect {
        let (w, h) = self.inner.size();
        Rect::new(window::FRAME, window::CLIENT_Y, w - 2 * window::FRAME, h - window::CLIENT_Y - window::FRAME)
    }
}

impl<F: Form> Form for SevenFramed<F> {
    type Part = F::Part;

    fn title(&self) -> &str {
        self.inner.title()
    }
    fn size(&self) -> (i32, i32) {
        let classic = self.inner.size();
        self.seven.as_ref().map_or(classic, |g| g.outer(classic))
    }
    fn layout(&mut self, fonts: &Fonts) {
        self.inner.layout(fonts);
        let (w, h) = self.size();
        if let Some(g) = self.seven.as_mut()
            && (g.glass.width, g.glass.height) != (w, h)
        {
            g.glass = Framebuffer::new(w, h, g.glass.get(0, 0));
        }
    }
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let Some(glass) = &self.seven else {
            self.inner.paint(fb, theme, fonts);
            return;
        };
        let (dx, dy) = self.shift();
        let (cw, ch) = self.inner.size();
        let mut classic = Framebuffer::new(cw, ch, 0);
        let hot = crate::luna_controls::hot().map(|(x, y)| (x - dx, y - dy));
        let inside = glass.client(fb.width, fb.height);
        let from = self.classic_client();
        // The part of the classic picture that is copied (its client within the frame's client), in
        // its own pixels: the 7 skin's parts it lays are noted there, at their place in the window
        // (above size 1 laid again from their masters; before 2026-12-16 they were noted at their
        // classic places, so their masters fell beside the controls and only left faint dots).
        let (x0, y0) = (from.x.max(inside.x - dx), from.y.max(inside.y - dy));
        let (x1, y1) = (from.right().min(inside.right() - dx), from.bottom().min(inside.bottom() - dy));
        let shown = Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0));
        crate::luna_masters::within((dx, dy), Some(shown), || {
            aero_controls::dressed(glass.vista, || crate::luna_controls::with_hot(hot, || self.inner.paint(&mut classic, theme, fonts)));
        });
        let close = self.close_rect().unwrap_or_default();
        // (no icon: the classic windows have none; Windows 7's Run had its picture there, which
        // Bevel95 does not have at 16 x 16 yet: PROVISIONAL)
        aero_controls::frame_no_icon(fb, glass, self.inner.title(), (close, self.close_held));
        for y in inside.y..inside.bottom().min(from.bottom() + dy) {
            for x in inside.x..inside.right().min(from.right() + dx) {
                fb.set(x, y, classic.get(x - dx, y - dy));
            }
        }
    }
    fn set_screen(&mut self, x: i32, y: i32) {
        let (dx, dy) = self.shift();
        self.inner.set_screen(x + dx, y + dy);
    }
    /// Windows 7's Aero frame: its round corners show what is behind the window.
    fn cut_rows(&self) -> Vec<(i32, i32, i32)> {
        match &self.seven {
            Some(g) => {
                let (w, h) = self.size();
                aero_controls::corner_cuts(g, w, h)
            }
            None => self.inner.cut_rows(),
        }
    }
    fn frame_glass(&self) -> Option<&Glass> {
        self.seven.as_ref().or_else(|| self.inner.frame_glass())
    }
    fn drop_rect(&self) -> Option<Rect> {
        let (dx, dy) = self.shift();
        self.inner.drop_rect().map(|r| Rect::new(r.x + dx, r.y + dy, r.w, r.h))
    }
    fn paint_drop(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        self.inner.paint_drop(fb, theme, fonts);
    }
    fn list_is_open(&self) -> bool {
        self.inner.list_is_open()
    }
    fn close_open_list(&mut self, take: bool) {
        self.inner.close_open_list(take);
    }
    fn hit(&self, x: i32, y: i32) -> Option<F::Part> {
        if self.seven.is_none() {
            return self.inner.hit(x, y);
        }
        // An open list reaching past the window (Run's earlier commands, below the field or above it,
        // at negative rows) takes its rows' and scroll bar's presses before the frame's places (the
        // outside review of 2026-12-16: a click on a row shown there was thrown away).
        if self.drop_rect().is_some_and(|r| r.contains(x, y)) {
            let (cx, cy) = self.classic(x, y);
            return self.inner.hit(cx, cy);
        }
        if self.close_rect().is_some_and(|r| r.contains(x, y)) {
            return self.classic_close();
        }
        if !self.seven.as_ref().is_some_and(|g| g.client(self.size().0, self.size().1).contains(x, y)) {
            return None;
        }
        let (cx, cy) = self.classic(x, y);
        self.inner.hit(cx, cy)
    }
    fn title_rows(&self) -> std::ops::Range<i32> {
        match &self.seven {
            Some(g) => 0..g.top(),
            None => self.inner.title_rows(),
        }
    }
    fn hot_area(&self, x: i32, y: i32) -> Option<Rect> {
        let (cx, cy) = self.classic(x, y);
        let (dx, dy) = self.shift();
        self.inner.hot_area(cx, cy).map(|r| Rect::new(r.x + dx, r.y + dy, r.w, r.h))
    }
    fn rect(&self, part: F::Part) -> Option<Rect> {
        if self.seven.is_some() && self.classic_close() == Some(part) {
            return self.close_rect();
        }
        let (dx, dy) = self.shift();
        self.inner.rect(part).map(|r| Rect::new(r.x + dx, r.y + dy, r.w, r.h))
    }
    fn enabled(&self, part: F::Part) -> bool {
        self.inner.enabled(part)
    }
    fn focus(&self) -> F::Part {
        self.inner.focus()
    }
    fn set_focus(&mut self, part: F::Part) {
        self.inner.set_focus(part);
    }
    fn tab_stops(&self) -> Vec<F::Part> {
        self.inner.tab_stops()
    }
    fn set_pressed(&mut self, part: Option<F::Part>) {
        self.close_held = part.is_some() && part == self.classic_close();
        self.inner.set_pressed(part);
    }
    fn show_keys(&mut self) {
        self.inner.show_keys();
    }
    fn enter(&self) -> F::Part {
        self.inner.enter()
    }
    fn escape(&self) -> F::Part {
        self.inner.escape()
    }
    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<F::Part>>> {
        self.inner.key(key, mods)
    }
    fn alt_key(&mut self, key: Key) -> bool {
        self.inner.alt_key(key)
    }
    fn alt_key_with_mods(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<F::Part>>> {
        self.inner.alt_key_with_mods(key, mods)
    }
    fn typed(&mut self, ch: char) -> Vec<Effect<F::Part>> {
        self.inner.typed(ch)
    }
    fn access(&mut self, ch: char) -> Vec<Effect<F::Part>> {
        self.inner.access(ch)
    }
    fn space(&mut self) -> Vec<Effect<F::Part>> {
        self.inner.space()
    }
    fn press(&mut self, part: Option<F::Part>, x: i32, y: i32) -> Press<F::Part> {
        let (cx, cy) = self.classic(x, y);
        self.inner.press(part, cx, cy)
    }
    fn double_click(&mut self, x: i32, y: i32) -> Option<Vec<Effect<F::Part>>> {
        let (cx, cy) = self.classic(x, y);
        self.inner.double_click(cx, cy)
    }
    fn release(&mut self, part: F::Part) -> Vec<Effect<F::Part>> {
        self.inner.release(part)
    }
    fn drag(&mut self, part: F::Part, grab_y: i32, value: i32, x: i32, y: i32) -> bool {
        let (cx, cy) = self.classic(x, y);
        let (_, dy) = self.shift();
        self.inner.drag(part, grab_y - dy, value, cx, cy)
    }
    fn dropped(&mut self, part: F::Part, x: i32, y: i32) -> Vec<Effect<F::Part>> {
        let (cx, cy) = self.classic(x, y);
        self.inner.dropped(part, cx, cy)
    }
    fn button(&mut self, button: Button, down: bool, x: i32, y: i32) -> Vec<Effect<F::Part>> {
        let (cx, cy) = self.classic(x, y);
        self.inner.button(button, down, cx, cy)
    }
    fn set_active(&mut self, active: bool) {
        if let Some(g) = self.seven.as_mut() {
            g.active = active;
        }
        self.inner.set_active(active);
    }
    fn activated_by_click(&mut self) {
        self.inner.activated_by_click();
    }
    fn menu_key(&mut self) -> Vec<Effect<F::Part>> {
        self.inner.menu_key()
    }
    fn hover(&mut self, x: i32, y: i32) -> bool {
        let (cx, cy) = self.classic(x, y);
        self.inner.hover(cx, cy)
    }
    fn pending(&mut self) -> Vec<Effect<F::Part>> {
        self.inner.pending()
    }
    fn pointer_left(&mut self) -> bool {
        self.inner.pointer_left()
    }
    fn wheel(&mut self, notches: i32) {
        self.inner.wheel(notches);
    }
    fn browse(&mut self, way: Browse) -> Option<Vec<Effect<F::Part>>> {
        self.inner.browse(way)
    }
    fn paste(&mut self, text: &str) {
        self.inner.paste(text);
    }
    fn take_copy(&mut self) -> Option<String> {
        self.inner.take_copy()
    }
    fn field_menu(&self, clipboard_has_text: bool) -> Option<crate::paint::Menu> {
        self.inner.field_menu(clipboard_has_text)
    }
    fn field_menu_at(&self) -> Option<(i32, i32)> {
        let (dx, dy) = self.shift();
        self.inner.field_menu_at().map(|(x, y)| (x + dx, y + dy))
    }
    fn field_menu_chosen(&mut self, index: usize) -> Vec<Effect<F::Part>> {
        self.inner.field_menu_chosen(index)
    }
    fn context_help(&self) -> bool {
        self.inner.context_help()
    }
    fn pointer(&self, x: i32, y: i32) -> Pointer {
        let (cx, cy) = self.classic(x, y);
        self.inner.pointer(cx, cy)
    }
    fn has_caret(&self) -> bool {
        self.inner.has_caret()
    }
    fn blink(&mut self, on: bool) {
        self.inner.blink(on);
    }
    fn caret_rect(&self) -> Option<Rect> {
        // (Under the frame the whole window is painted again at each blink: the frame is drawn
        // round the classic picture, not apart from it.)
        if self.seven.is_some() { None } else { self.inner.caret_rect() }
    }
    fn mouse_mods(&mut self, mods: Mods) {
        self.inner.mouse_mods(mods);
    }
    fn keyboard_to_child(&mut self) {
        self.inner.keyboard_to_child();
    }
    fn take_dirty(&mut self) -> Option<Vec<Rect>> {
        let dirty = self.inner.take_dirty();
        if self.seven.is_some() { None } else { dirty }
    }
    fn paint_part(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts, part: Rect) -> bool {
        self.seven.is_none() && self.inner.paint_part(fb, theme, fonts, part)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::{Dialog, DialogWindow, Part};
    use crate::droplist::ListPart;
    use crate::kit::Controller;

    fn run(basic: bool, vista: bool, above: bool) -> SevenFramed<DialogWindow> {
        let history: Vec<String> = (0..12).map(|i| format!("command {i}")).collect();
        let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF40_6080), at: (0, 0), screen: (1920, 1080), basic, active: true, vista };
        let mut w = SevenFramed::new(DialogWindow::new(Dialog::new_seven_run(), history), Some(glass));
        w.layout(&Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) });
        // (a window near the screen's foot: the list opens above the field)
        w.inner.screen_bottom = if above { 1 } else { i32::MAX };
        w
    }

    fn middle(r: Rect) -> (i32, i32) {
        (r.x + r.w / 2, r.y + r.h / 2)
    }

    /// The outside review of 2026-12-16: in Windows 7's and Vista's frame a click on a row of Run's
    /// open list of earlier commands was thrown away (the list closed, the field stayed empty),
    /// below the field and above it (at negative rows). Every row shown takes its command now, and
    /// the list's scroll bar scrolls it both ways.
    #[test]
    fn runs_list_rows_take_their_command_in_the_frame() {
        for (basic, vista) in [(false, false), (true, false), (true, true)] {
            for above in [false, true] {
                for row in [0usize, 5, 11] {
                    let mut w = run(basic, vista, above);
                    let mut c = Controller::default();
                    c.key(&mut w, crate::kit::Key::F4, crate::kit::Mods::default());
                    let d = w.drop_rect().expect("the list is open");
                    assert_eq!(d.y < 0, above, "basic {basic} vista {vista}: the list {}", if above { "above" } else { "below" });
                    // Scrolled so the row is shown (the list shows fewer rows than 12 only if it must).
                    let Some(r) = w.rect(Part::List(ListPart::Row(row))) else { continue };
                    let (x, y) = middle(r);
                    assert_eq!(w.hit(x, y), Some(Part::List(ListPart::Row(row))), "basic {basic} vista {vista} above {above} row {row}");
                    assert!(c.mouse_move(&mut w, x, y) || w.inner.list.and_then(|s| s.selected) == Some(row));
                    c.mouse_down(&mut w, x, y);
                    c.mouse_up(&mut w, x, y);
                    assert_eq!(w.inner.dialog.text, format!("command {row}"), "basic {basic} vista {vista} above {above} row {row}");
                    assert!(w.inner.list.is_none());
                }
            }
        }
    }

    /// The scroll bar of a long list (30 commands, more than its rows) answers in the frame, the list
    /// above the field and below it.
    #[test]
    fn runs_list_scroll_bar_answers_in_the_frame() {
        for above in [false, true] {
            let history: Vec<String> = (0..30).map(|i| format!("command {i}")).collect();
            let mut w = run(false, false, above);
            w.inner.history = history;
            let mut c = Controller::default();
            c.key(&mut w, crate::kit::Key::F4, crate::kit::Mods::default());
            let top = |w: &SevenFramed<DialogWindow>| w.inner.list.map(|s| s.top);
            let down = w.rect(Part::List(ListPart::Down)).expect("a scroll bar");
            let (x, y) = middle(down);
            c.mouse_down(&mut w, x, y);
            c.mouse_up(&mut w, x, y);
            assert_eq!(top(&w), Some(1), "above {above}: down one row");
            let up = w.rect(Part::List(ListPart::Up)).unwrap();
            let (x, y) = middle(up);
            c.mouse_down(&mut w, x, y);
            c.mouse_up(&mut w, x, y);
            assert_eq!(top(&w), Some(0), "above {above}: back up");
            assert!(w.inner.list.is_some(), "the list stays open");
        }
    }
}
