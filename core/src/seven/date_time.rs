//! Windows 7's "Date and Time" (its Date and Time tab) under the 7 style (2026-12-16, the person's
//! decision: Windows 7's own layout instead of Windows 2000's pages in 7's frame).
//!
//! Measured on the Windows 7 Reference PC (`win7-truecolor-dlg-datetime-main`, Basic, the window at
//! 100, 100 on 1024 x 768; `win7-aero-dlg-datetime`, Aero): 463 x 482 in Windows 7's frame; the tab
//! row (Date and Time, Additional Clocks, Internet Time), the page with the round clock (Windows 7's
//! own face, 130 x 130, timedate.cpl's pictures), "Date:" and the long date, "Time:" and the time,
//! "Change date and time...", the "Time zone" line, the zone's name, "Change time zone...", the
//! daylight saving time note, "Notify me when the clock changes", two links, OK, Cancel, Apply.
//!
//! What Bevel95 has: its own clock (`clock_offset`, `clock_zone`, `clock_dst`; the PC's clock and zone
//! are never changed). So the Date and Time tab alone shows (the rule "only the tabs that work show",
//! decisions.md, 2026-11-21: Bevel95 has no additional clocks and no Internet time); "Change date
//! and time..." and "Change time zone..." open Bevel95's Date/Time Properties on the page that sets
//! them (Windows 7's own Date and Time Settings and Time Zone Settings windows are not built yet);
//! their shield is left out (they need no administrator here). "Notify me when the clock changes"
//! is greyed (Bevel95 has no such notice). The hands are drawn as the clock runs.

use crate::aero_controls::{self, Glass};
use crate::datetime::Moment;
use crate::fb::{Framebuffer, Icon, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::{Font, Fonts};
use crate::theme::Theme;

pub const TITLE: &str = "Date and Time";
pub const FACE: u32 = 0xFFF0_F0F0;
const LINK: u32 = 0xFF00_66CC;
/// The "Time zone" line (measured).
const RULE: u32 = 0xFFA0_A0A0;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Tab,
    ChangeDateTime,
    ChangeZone,
    Notify,
    ZoneLink,
    HelpLink,
    Ok,
    Cancel,
    Apply,
    /// The caption's X.
    Close,
}

/// The places, in the window's pixels at 1x (measured).
pub const SIZE: (i32, i32) = (463, 482);
const TAB: (i32, i32) = (14, 37);
const PAGE: Rect = Rect::new(14, 57, 435, 381);
/// The clock face's top-left corner.
pub const CLOCK: (i32, i32) = (30, 78);
const CLOCK_SIDE: i32 = 130;
/// Texts: their left edge and the top row of their capitals.
const DATE_LABEL: (i32, i32) = (180, 100);
const DATE_VALUE: (i32, i32) = (180, 118);
const TIME_LABEL: (i32, i32) = (180, 156);
const TIME_VALUE: (i32, i32) = (180, 175);
const ZONE_LABEL: (i32, i32) = (36, 233);
const RULE_LINE: (i32, i32, i32) = (97, 430, 237);
const ZONE_VALUE: (i32, i32) = (35, 259);
const DST_AT: (i32, i32) = (36, 323);
const DST_WIDTH: i32 = 384;
const NOTIFY_BOX: (i32, i32) = (36, 369);
const ZONE_LINK_AT: (i32, i32) = (36, 396);
const HELP_LINK_AT: (i32, i32) = (36, 415);
const CHANGE_DATE_TIME: Rect = Rect::new(264, 195, 166, 21);
const CHANGE_ZONE: Rect = Rect::new(264, 279, 166, 21);
const OK: Rect = Rect::new(213, 445, 73, 21);
const CANCEL: Rect = Rect::new(294, 445, 73, 21);
const APPLY: Rect = Rect::new(375, 445, 73, 21);

const ZONE_LINK: &str = "Get more time zone information online";
const HELP_LINK: &str = "How do I set the clock and time zone?";
const NOTIFY_LABEL: &str = "&Notify me when the clock changes";

const WEEKDAYS: [&str; 7] = ["Sunday", "Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday"];
const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];

/// The long date as Windows 7 wrote it for English (United States): "Wednesday, November 25, 2026".
pub fn long_date(m: Moment) -> String {
    let day = crate::datetime::weekday(m.year, m.month, m.day) as usize;
    format!("{}, {} {}, {}", WEEKDAYS[day % 7], MONTHS[(m.month as usize).clamp(1, 12) - 1], m.day, m.year)
}

/// The time as Windows 7 wrote it: "3:02:41 PM".
pub fn long_time(m: Moment) -> String {
    let h = m.hour % 12;
    format!("{}:{:02}:{:02} {}", if h == 0 { 12 } else { h }, m.minute, m.second, if m.hour < 12 { "AM" } else { "PM" })
}

/// A short time for the daylight saving note: "2:00 AM".
fn short_time(hour: u32, minute: u32) -> String {
    let h = hour % 12;
    format!("{}:{:02} {}", if h == 0 { 12 } else { h }, minute, if hour < 12 { "AM" } else { "PM" })
}

/// A zone's change of clock, as Windows' rules name it: in `month`, the `week`th (1 to 4; 5 the last)
/// `weekday` (0 Sunday), at `hour`:`minute` local time.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Rule {
    pub month: u32,
    pub week: u32,
    pub weekday: u32,
    pub hour: u32,
    pub minute: u32,
}

impl Rule {
    /// The day of the month the rule falls on in `year`.
    pub fn day_in(self, year: i32) -> u32 {
        let first = crate::datetime::weekday(year, self.month, 1);
        let mut day = 1 + (self.weekday + 7 - first) % 7 + 7 * (self.week.clamp(1, 5) - 1);
        let last = crate::datetime::days_in_month(year, self.month);
        while day > last {
            day -= 7;
        }
        day
    }

    fn moment_in(self, year: i32) -> Moment {
        Moment { year, month: self.month, day: self.day_in(year), hour: self.hour, minute: self.minute, second: 0 }
    }
}

/// Windows 7's note under the zone: when daylight saving time next begins or ends after `now`
/// (local), by the zone's two rules and how many minutes the clock moves (`shift`); `None` without
/// daylight saving time (PROVISIONAL: what Windows 7 wrote then was not seen; nothing is written).
pub fn dst_note(now: Moment, begins: Rule, ends: Rule, shift: i32) -> Option<String> {
    if begins.month == 0 || ends.month == 0 || shift == 0 {
        return None;
    }
    let next = [now.year, now.year + 1]
        .iter()
        .flat_map(|&y| [(begins.moment_in(y), true), (ends.moment_in(y), false)])
        .filter(|(m, _)| m.to_seconds() > now.to_seconds())
        .min_by_key(|(m, _)| m.to_seconds())?;
    let (m, forward) = next;
    let hours = shift.abs() / 60;
    let amount = match (hours, shift.abs() % 60) {
        (1, 0) => "1 hour".to_string(),
        (h, 0) => format!("{h} hours"),
        (0, mins) => format!("{mins} minutes"),
        (h, mins) => format!("{h} hours {mins} minutes"),
    };
    Some(format!(
        "Daylight Saving Time {} on {} at {}. The clock is set to go {} {} at that time.",
        if forward { "begins" } else { "ends" },
        long_date(m),
        short_time(m.hour, m.minute),
        if forward { "forward" } else { "back" },
        amount
    ))
}

/// The face and the glass over the hands: Windows 7's own (timedate.cpl), looked up while the program
/// is built.
const FACE_PIC: crate::art::Pic = crate::art::pic_exactly::<{ 130 * 130 * 4 }>("seven/clock-face", crate::art::Look::Win7);
const GLASS_PIC: crate::art::Pic = crate::art::pic_exactly::<{ 130 * 130 * 4 }>("seven/clock-glass", crate::art::Look::Win7);

fn face() -> Icon {
    crate::luna::icon_of(FACE_PIC, CLOCK_SIDE)
}

fn glass_picture() -> Icon {
    crate::luna::icon_of(GLASS_PIC, CLOCK_SIDE)
}

pub struct SevenDateTime {
    /// Bevel95's clock now (local in its zone).
    pub now: Moment,
    /// The zone's name as Windows writes it ("(UTC-08:00) Pacific Time (US & Canada)").
    pub zone: String,
    /// The daylight saving note (`dst_note`), if any.
    pub dst: Option<String>,
    pub glass: Glass,
    focus: Part,
    pressed: Option<Part>,
    keys: bool,
}

impl SevenDateTime {
    pub fn new(now: Moment, zone: String, dst: Option<String>, glass: Glass) -> SevenDateTime {
        SevenDateTime { now, zone, dst, glass, focus: Part::ChangeDateTime, pressed: None, keys: false }
    }

    fn font() -> &'static Font {
        crate::text::segoe(12, false)
    }

    fn top(caps: i32) -> i32 {
        caps - crate::seven::menu::capitals(Self::font()).0
    }

    fn tab_rect() -> Rect {
        Rect::new(TAB.0, TAB.1, Self::font().measure(TITLE) + 16, 21)
    }

    fn link_rect(at: (i32, i32), text: &str) -> Rect {
        Rect::new(at.0, Self::top(at.1), Self::font().measure(text), Self::font().height)
    }

    /// The daylight saving note in lines as wide as Windows 7's (two at most).
    pub fn dst_lines(&self) -> Vec<String> {
        self.dst.as_deref().map(|d| crate::dialog::wrap(Self::font(), d, DST_WIDTH).into_iter().take(2).collect()).unwrap_or_default()
    }
}

/// Paints the clock: the face, the hands for `now` (hour, minute and second, Windows 7's measured
/// lengths, widths and colours: PROVISIONAL, fitted to one capture), the glass over them.
pub fn paint_clock(fb: &mut Framebuffer, at: (i32, i32), now: Moment) {
    // Above size 1 the face and the glass are laid again from their 4x masters (the dialog masters of
    // 2026-12-16); the hands are the 1x hands enlarged (PROVISIONAL: not yet drawn at the size).
    let (face, glass) = (face(), glass_picture());
    if crate::luna_masters::noting() {
        crate::luna_masters::note_seven_icon(fb, aero_controls::H_CLOCK_FACE, &face, at);
    }
    fb.draw_icon(&face, at.0, at.1);
    let centre = (at.0 as f32 + 63.5, at.1 as f32 + 63.5);
    let seconds = now.second as f32;
    let minutes = now.minute as f32 + seconds / 60.0;
    let hours = (now.hour % 12) as f32 + minutes / 60.0;
    hand(fb, centre, hours * 30.0, 0.0, 34.5, 2.0, 2.0, 0x56_69_71);
    hand(fb, centre, minutes * 6.0, 0.0, 47.5, 2.0, 1.2, 0x4E_60_68);
    hand(fb, centre, seconds * 6.0, 18.0, 46.5, 1.0, 1.0, 0x2C_4A_53);
    if crate::luna_masters::noting() {
        crate::luna_masters::note_seven_icon(fb, aero_controls::H_CLOCK_GLASS, &glass, at);
    }
    fb.draw_icon(&glass, at.0, at.1);
}

/// One hand from `back` behind the centre to `length` before it at `degrees` clockwise from twelve,
/// `w0` wide at the centre narrowing to `w1` at its tip, smoothed (4 x 4 samples a pixel).
#[allow(clippy::too_many_arguments)]
fn hand(fb: &mut Framebuffer, c: (f32, f32), degrees: f32, back: f32, length: f32, w0: f32, w1: f32, rgb: u32) {
    let (s, k) = degrees.to_radians().sin_cos();
    let dir = (s, -k);
    let reach = length.max(back) + w0;
    let (x0, x1) = ((c.0 - reach).floor() as i32, (c.0 + reach).ceil() as i32);
    let (y0, y1) = ((c.1 - reach).floor() as i32, (c.1 + reach).ceil() as i32);
    for y in y0..=y1 {
        for x in x0..=x1 {
            let mut hits = 0;
            for sy in 0..4 {
                for sx in 0..4 {
                    let (px, py) = (x as f32 + (sx as f32 + 0.5) / 4.0 - c.0, y as f32 + (sy as f32 + 0.5) / 4.0 - c.1);
                    let along = px * dir.0 + py * dir.1;
                    let across = (px * dir.1 - py * dir.0).abs();
                    let t = (along / length).clamp(0.0, 1.0);
                    let w = w0 + (w1 - w0) * t;
                    if along >= -back && along <= length && across <= w / 2.0 {
                        hits += 1;
                    }
                }
            }
            if hits > 0 && x >= 0 && y >= 0 && x < fb.width && y < fb.height {
                let a = hits as u32 * 255 / 16;
                let under = fb.get(x, y);
                let mix = |sh: u32| ((((rgb >> sh) & 255) * a + ((under >> sh) & 255) * (255 - a) + 127) / 255) << sh;
                fb.set(x, y, 0xFF00_0000 | mix(16) | mix(8) | mix(0));
            }
        }
    }
}

impl Form for SevenDateTime {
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
        font.draw(fb, tab.x + 8, tab.y + 3, TITLE, aero_controls::TEXT);
        if self.focus == Part::Tab && keys {
            aero_controls::focus(fb, Rect::new(tab.x + 4, tab.y + 3, tab.w - 8, tab.h - 5));
        }
        paint_clock(fb, CLOCK, self.now);
        let text = |fb: &mut Framebuffer, at: (i32, i32), s: &str, color: u32| {
            font.draw_label(fb, (at.0, Self::top(at.1)), s, i32::MAX, color, keys);
        };
        // (values drawn as they are: a zone's name holds "&")
        let value = |fb: &mut Framebuffer, at: (i32, i32), s: &str| {
            font.draw(fb, at.0, Self::top(at.1), s, aero_controls::TEXT);
        };
        text(fb, DATE_LABEL, "Date:", aero_controls::TEXT);
        value(fb, DATE_VALUE, &long_date(self.now));
        text(fb, TIME_LABEL, "Time:", aero_controls::TEXT);
        value(fb, TIME_VALUE, &long_time(self.now));
        text(fb, ZONE_LABEL, "Time zone", aero_controls::TEXT);
        fb.hline(RULE_LINE.0, RULE_LINE.2, RULE_LINE.1 - RULE_LINE.0 + 1, RULE);
        value(fb, ZONE_VALUE, &self.zone);
        for (i, line) in self.dst_lines().iter().enumerate() {
            font.draw(fb, DST_AT.0, Self::top(DST_AT.1) + 15 * i as i32, line, aero_controls::TEXT);
        }
        aero_controls::check_box(fb, NOTIFY_BOX.0, NOTIFY_BOX.1, false, false, false);
        font.draw_label(fb, (NOTIFY_BOX.0 + 15, NOTIFY_BOX.1), NOTIFY_LABEL, i32::MAX, aero_controls::DISABLED_TEXT, keys);
        for (part, at, words) in [(Part::ZoneLink, ZONE_LINK_AT, ZONE_LINK), (Part::HelpLink, HELP_LINK_AT, HELP_LINK)] {
            let r = Self::link_rect(at, words);
            font.draw(fb, r.x, r.y, words, LINK);
            fb.hline(r.x, at.1 + 10, r.w, LINK);
            if self.focus == part && keys {
                aero_controls::focus(fb, r.inset(-1, -1, -1, -1));
            }
        }
        // OK stays the default button whatever has the focus (the Reference PC: the focus on Change
        // date and time..., OK framed in blue).
        let focus_is_button = matches!(self.focus, Part::Cancel);
        for (part, r, label, enabled) in [
            (Part::ChangeDateTime, CHANGE_DATE_TIME, "Change &date and time...", true),
            (Part::ChangeZone, CHANGE_ZONE, "Change time &zone...", true),
            (Part::Ok, OK, "OK", true),
            (Part::Cancel, CANCEL, "Cancel", true),
            (Part::Apply, APPLY, "&Apply", false),
        ] {
            let default = part == Part::Ok && !focus_is_button;
            aero_controls::push_button(fb, font, r.inset(-1, -1, -1, -1), label, default, self.pressed == Some(part), self.focus == part && keys, enabled, keys);
        }
        let close = aero_controls::close_button(w, self.glass.basic);
        // (no caption picture yet: Windows 7's has its clock icon, not cut at 16 x 16: PROVISIONAL)
        aero_controls::frame_no_icon(fb, &self.glass, TITLE, (close, self.pressed == Some(Part::Close)));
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
            Part::ChangeDateTime => CHANGE_DATE_TIME,
            Part::ChangeZone => CHANGE_ZONE,
            Part::Notify => Rect::new(NOTIFY_BOX.0, NOTIFY_BOX.1, 15 + Self::font().measure_label(NOTIFY_LABEL), 13),
            Part::ZoneLink => Self::link_rect(ZONE_LINK_AT, ZONE_LINK),
            Part::HelpLink => Self::link_rect(HELP_LINK_AT, HELP_LINK),
            Part::Ok => OK,
            Part::Cancel => CANCEL,
            Part::Apply => APPLY,
            Part::Close => aero_controls::close_button(SIZE.0, self.glass.basic),
        })
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        use Part::*;
        [Close, Tab, ChangeDateTime, ChangeZone, Notify, ZoneLink, HelpLink, Ok, Cancel, Apply]
            .into_iter()
            .find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }
    fn enabled(&self, part: Part) -> bool {
        !matches!(part, Part::Notify | Part::Apply)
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
        vec![Part::Tab, Part::ChangeDateTime, Part::ChangeZone, Part::ZoneLink, Part::HelpLink, Part::Ok, Part::Cancel]
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn show_keys(&mut self) {
        self.keys = true;
    }
    fn enter(&self) -> Part {
        match self.focus {
            Part::ChangeDateTime | Part::ChangeZone | Part::Cancel | Part::ZoneLink | Part::HelpLink => self.focus,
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
        match ch.to_ascii_lowercase() {
            'd' => vec![Effect::Activate(Part::ChangeDateTime)],
            'z' => vec![Effect::Activate(Part::ChangeZone)],
            _ => Vec::new(),
        }
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        match self.focus {
            Part::Tab => Vec::new(),
            p => vec![Effect::Activate(p)],
        }
    }
    fn press(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        match part {
            Some(Part::Tab) => {
                self.focus = Part::Tab;
                Press::Done
            }
            Some(p) if self.enabled(p) => {
                self.set_focus(p);
                Press::Hold(p)
            }
            _ => Press::Nothing,
        }
    }
    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        vec![Effect::Activate(part)]
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn m(year: i32, month: u32, day: u32, hour: u32, minute: u32, second: u32) -> Moment {
        Moment { year, month, day, hour, minute, second }
    }

    const US_BEGINS: Rule = Rule { month: 3, week: 2, weekday: 0, hour: 2, minute: 0 };
    const US_ENDS: Rule = Rule { month: 11, week: 1, weekday: 0, hour: 2, minute: 0 };

    /// The date, time and daylight saving note as the Reference PC wrote them (2026-11-25, 3:02:41 PM,
    /// Pacific Time: "Daylight Saving Time begins on Sunday, March 14, 2027 at 2:00 AM. The clock is
    /// set to go forward 1 hour at that time.").
    #[test]
    fn the_words_are_windows_7s() {
        let now = m(2026, 11, 25, 15, 2, 41);
        assert_eq!(long_date(now), "Wednesday, November 25, 2026");
        assert_eq!(long_time(now), "3:02:41 PM");
        assert_eq!(long_time(m(2026, 1, 1, 0, 5, 9)), "12:05:09 AM");
        assert_eq!(
            dst_note(now, US_BEGINS, US_ENDS, 60).as_deref(),
            Some("Daylight Saving Time begins on Sunday, March 14, 2027 at 2:00 AM. The clock is set to go forward 1 hour at that time.")
        );
        assert_eq!(
            dst_note(m(2026, 6, 1, 12, 0, 0), US_BEGINS, US_ENDS, 60).as_deref(),
            Some("Daylight Saving Time ends on Sunday, November 1, 2026 at 2:00 AM. The clock is set to go back 1 hour at that time.")
        );
        let none = Rule { month: 0, week: 0, weekday: 0, hour: 0, minute: 0 };
        assert_eq!(dst_note(now, none, none, 0), None);
        // The last Sunday of October (Europe's "week 5").
        assert_eq!(Rule { month: 10, week: 5, weekday: 0, hour: 3, minute: 0 }.day_in(2026), 25);
    }

    /// The note fits its two lines; the window paints under Aero and Basic; the change buttons and
    /// links answer, Notify and Apply are greyed.
    #[test]
    fn the_window_paints_and_answers() {
        for basic in [false, true] {
            let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF40_6080), at: (0, 0), screen: (1024, 768), basic, active: true, vista: false };
            let now = m(2026, 11, 25, 15, 2, 41);
            let mut w = SevenDateTime::new(now, "(UTC-08:00) Pacific Time (US & Canada)".into(), dst_note(now, US_BEGINS, US_ENDS, 60), glass);
            let fonts = Fonts { regular: crate::text::tahoma_cleartype(false), bold: crate::text::tahoma_cleartype(true) };
            w.layout(&fonts);
            assert_eq!(w.dst_lines().len(), 2);
            let mut fb = Framebuffer::new(SIZE.0, SIZE.1, 0);
            w.paint(&mut fb, &crate::theme::WIN7_DIALOGS, &fonts);
            let r = w.rect(Part::ChangeZone).unwrap();
            assert_eq!(w.hit(r.x + 5, r.y + 5), Some(Part::ChangeZone));
            assert_eq!(w.press(Some(Part::ChangeZone), 0, 0), Press::Hold(Part::ChangeZone));
            assert_eq!(w.release(Part::ChangeZone), vec![Effect::Activate(Part::ChangeZone)]);
            assert_eq!(w.press(Some(Part::Notify), 0, 0), Press::Nothing);
            assert!(!w.enabled(Part::Apply));
            assert_eq!(w.access('d'), vec![Effect::Activate(Part::ChangeDateTime)]);
        }
    }
}
