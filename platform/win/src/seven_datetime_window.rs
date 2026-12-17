//! Windows 7's own "Date and Time" under the 7 style (`bevel_core::seven::date_time`): opened where
//! Date/Time Properties opens (a double-click on the clock, Adjust date/time); its clock runs with
//! Bevel95's own clock. "Change date and time..." and "Change time zone..." open Windows' own date
//! and time settings (since 2026-12-16: until then 2000's pages in 7's frame, another look's dress).
//! OK and Cancel only close it: nothing on this tab is set here.

use bevel_core::aero_controls::Glass;
use bevel_core::fb::Framebuffer;
use bevel_core::seven::date_time::{self, Part, SevenDateTime};
use windows_sys::Win32::Foundation::HWND;

use crate::bar::{self, with_app};
use crate::kit::{self, Hosted};
use crate::log::log;
use crate::util::take_focus;
use crate::zones;

/// The timer that lets the clock run (a few times a second, so it turns over on time).
const TICK: usize = 2;

pub struct SevenDateTimeHost {
    form: SevenDateTime,
    /// The zone and daylight saving the words were made for (made again when they change).
    shown_for: (Option<&'static str>, bool),
}

/// The zone's name and the daylight saving note for Bevel95's clock now.
fn words(zone: Option<&'static str>, dst: bool, now: bevel_core::datetime::Moment) -> (String, Option<String>) {
    let name = zones::display_name(zone);
    let note = zones::dst_rules(zone, dst, now.year as u16).and_then(|(begins, ends, shift)| date_time::dst_note(now, begins, ends, shift));
    (name, note)
}

impl Hosted for SevenDateTimeHost {
    type F = SevenDateTime;
    fn form(&self) -> &SevenDateTime {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SevenDateTime {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Ok | Part::Cancel | Part::Close => close(),
            // Windows 7's Date and Time Settings and Time Zone Settings are not built: Windows' own
            // date and time settings (2026-12-16, the person's rule: never another look's dress).
            Part::ChangeDateTime | Part::ChangeZone => crate::windows_own::open(bevel_core::dress::DATE_AND_TIME),
            Part::ZoneLink => crate::window_list::launch("https://support.microsoft.com/windows"),
            Part::HelpLink => crate::window_list::launch("https://support.microsoft.com/windows"),
            Part::Tab | Part::Notify | Part::Apply => {}
        }
    }
    fn timers() -> &'static [(usize, u32)] {
        &[(TICK, 250)]
    }
    /// The clock runs with Bevel95's; a new zone or daylight saving choice makes the words again.
    fn timer(&mut self, _id: usize) -> bool {
        let Some((offset, zone, dst)) = with_app(|app| (app.clock_offset, app.clock_zone, app.clock_dst)) else {
            return false;
        };
        let now = bar::clock_now(offset);
        let mut changed = false;
        if (zone, dst) != self.shown_for || now.day != self.form.now.day {
            (self.form.zone, self.form.dst) = words(zone, dst, now);
            self.shown_for = (zone, dst);
            changed = true;
        }
        if now != self.form.now {
            self.form.now = now;
            changed = true;
        }
        changed
    }
    fn created(hwnd: HWND) {
        let aero = with_app(|app| app.aero_glass()).unwrap_or(false);
        crate::window_anim::opened::<SevenDateTimeHost>(hwnd, true, aero);
    }
    fn request_close() {
        close();
    }
}

/// Opens the window (or brings it forward), near the main screen's top left as Date/Time
/// Properties opens.
pub fn open() {
    if let Some(hwnd) = kit::hwnd::<SevenDateTimeHost>() {
        take_focus(hwnd);
        return;
    }
    let Some((offset, zone, dst, color, aero)) = with_app(|app| (app.clock_offset, app.clock_zone, app.clock_dst, app.seven_color, app.aero_glass())) else {
        return;
    };
    let now = bar::clock_now(offset);
    let (name, note) = words(zone, dst, now);
    let glass = Glass { glass: Framebuffer::new(1, 1, color.opaque()), at: (0, 0), screen: (1, 1), basic: !aero, active: true, vista: false };
    let form = SevenDateTime::new(now, name, note, glass);
    let place = |w: i32, h: i32| {
        with_app(|app| {
            let s = app.scale;
            let x = (app.monitor.left + s.len(100)).min(app.monitor.right - w).max(app.monitor.left);
            let y = (app.monitor.top + s.len(100)).min(app.bar_top_on_screen() - h).max(app.monitor.top);
            (x, y)
        })
        .unwrap_or((0, 0))
    };
    if kit::open_seven_window(SevenDateTimeHost { form, shown_for: (zone, dst) }, place).is_some() {
        log("opened Windows 7's Date and Time");
    }
}

/// Closes the window, if open.
pub fn close() {
    let aero = with_app(|app| app.aero_glass()).unwrap_or(false);
    crate::window_anim::close::<SevenDateTimeHost>(aero);
}
