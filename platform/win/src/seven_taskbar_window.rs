//! Windows 7's own "Taskbar and Start Menu Properties" under the 7 style (`bevel_core::seven::
//! taskbar_props`): opened where Taskbar Properties opens. OK and Apply put Auto-hide (`auto_hide`, as
//! the other looks' Taskbar Properties: `bar::apply_properties`, the other settings as they are in
//! effect) and Aero Peek (`seven_peek`) into effect; Customize... is Bevel95's notification icons
//! window (as the 7 box's Customize line); the link opens Microsoft's help pages.

use bevel_core::aero_controls::Glass;
use bevel_core::fb::Framebuffer;
use bevel_core::seven::taskbar_props::{Part, SevenTaskbarWindow};
use windows_sys::Win32::Foundation::HWND;

use crate::bar::with_app;
use crate::kit::{self, Hosted};
use crate::log::log;
use crate::util::take_focus;

pub struct SevenTaskbarHost {
    form: SevenTaskbarWindow,
}

impl Hosted for SevenTaskbarHost {
    type F = SevenTaskbarWindow;
    fn form(&self) -> &SevenTaskbarWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SevenTaskbarWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Ok => {
                apply();
                close();
            }
            Part::Apply => apply(),
            Part::Cancel | Part::Close => close(),
            // (as the bar's Customize Icons command: Bevel95 Settings' Taskbar page, then its window)
            Part::Customize => {
                crate::properties_window::open_settings_on(bevel_core::properties::Page::OwnTaskbar);
                crate::notify_window::open::<true>();
            }
            Part::Link => crate::window_list::launch("https://support.microsoft.com/windows"),
            _ => {}
        }
    }
    fn created(hwnd: HWND) {
        let aero = with_app(|app| app.aero_glass()).unwrap_or(false);
        crate::window_anim::opened::<SevenTaskbarHost>(hwnd, true, aero);
    }
    fn request_close() {
        close();
    }
}

/// Puts what the window shows into effect: Auto-hide through the path every Taskbar Properties
/// takes (only it changed: every other setting as it is in effect now), Aero Peek by itself.
fn apply() {
    // Only the fields changed here, each against its own value when the window opened (or last
    // applied): one changed elsewhere meanwhile keeps that change (an outside review of 2026-12-16).
    let Some((auto_hide, peek)) = kit::with::<SevenTaskbarHost, _>(|h| h.form.changes()) else {
        return;
    };
    if auto_hide.is_none() && peek.is_none() {
        return;
    }
    if let Some(auto_hide) = auto_hide
        && let Some((mut values, _)) = crate::properties_window::current_values()
        && values.options.auto_hide != auto_hide
    {
        values.options.auto_hide = auto_hide;
        crate::bar::apply_properties(values, false, false);
    }
    if let Some(peek) = peek
        && with_app(|app| app.seven_peek != peek).unwrap_or(false)
    {
        crate::bar::set_seven_peek(peek);
    }
    kit::update::<SevenTaskbarHost>(|h| h.form.applied());
    log(&format!("Windows 7's Taskbar tab: auto-hide {auto_hide:?}, Aero Peek {peek:?} (changed here)"));
}

/// Opens the window (or brings it forward), in the screen's lower left above the bar as the
/// Reference PC showed it (0, 263 on 1024 x 768: its foot 5 above the bar).
pub fn open() {
    if let Some(hwnd) = kit::hwnd::<SevenTaskbarHost>() {
        take_focus(hwnd);
        return;
    }
    let Some((options, peek, color, aero)) = with_app(|app| (app.options, app.seven_peek, app.seven_color, app.aero_glass())) else {
        return;
    };
    let glass = Glass { glass: Framebuffer::new(1, 1, color.opaque()), at: (0, 0), screen: (1, 1), basic: !aero, active: true, vista: false };
    let form = SevenTaskbarWindow::new(options.auto_hide, peek, glass);
    let place = |_w: i32, h: i32| {
        with_app(|app| {
            let s = app.scale;
            (app.monitor.left, (app.bar_top_on_screen() - h - s.len(5)).max(app.monitor.top))
        })
        .unwrap_or((0, 0))
    };
    if kit::open_seven_window(SevenTaskbarHost { form }, place).is_some() {
        log("opened Windows 7's Taskbar and Start Menu Properties");
    }
}

/// Closes the window, if open.
pub fn close() {
    let aero = with_app(|app| app.aero_glass()).unwrap_or(false);
    crate::window_anim::close::<SevenTaskbarHost>(aero);
}
