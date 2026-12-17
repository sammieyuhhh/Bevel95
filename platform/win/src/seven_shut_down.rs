//! Windows 7's "Shut Down Windows" under the 7 style (`bevel_core::seven::shut_down`): opened by the
//! Start menu's Shut down button (Shut down chosen) and by Restart and Log off in its Shut down
//! options (that choice chosen); nothing ends the session until OK. Its frame: Aero's or Basic's
//! as the bar has it, one colour behind (no reading of the screen, as Connect to a Network).
//! What OK carries out is the existing code of the other looks' Shut Down windows
//! (`dialogs::carry_out`).

use bevel_core::aero_controls::Glass;
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::seven::shut_down::{Choice, Part, ShutDownWindow};
use windows_sys::Win32::Foundation::HWND;

use crate::bar::with_app;
use crate::kit::{self, Hosted};
use crate::log::log;
use crate::util::{rect_h, rect_w};

pub struct ShutDownHost {
    form: ShutDownWindow,
}

impl Hosted for ShutDownHost {
    type F = ShutDownWindow;
    fn form(&self) -> &ShutDownWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut ShutDownWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Ok => {
                let choice = kit::with::<ShutDownHost, _>(|h| h.form.choice());
                close();
                if let Some(choice) = choice {
                    crate::dialogs::carry_out_seven(choice);
                }
            }
            Part::Cancel => close(),
            Part::Help => crate::window_list::launch("https://support.microsoft.com/windows"),
            Part::List | Part::Row(_) => {}
        }
    }
    fn created(hwnd: HWND) {
        let aero = with_app(|app| app.aero_glass()).unwrap_or(false);
        crate::window_anim::opened::<ShutDownHost>(hwnd, true, aero);
    }
    fn request_close() {
        close();
    }
}

/// Opens the window with `choice` chosen (an open one is closed first), across the screen's middle
/// and a third of the way down, as Windows 7 placed it.
pub fn open(choice: Choice) {
    close();
    let Some((m, color, aero, vista)) = with_app(|app| (app.monitor, app.seven_color, app.aero_glass(), app.vista())) else {
        return;
    };
    // Under the Vista style (2026-12-16) Windows Vista's Shut Down Windows: Vista Basic's frame, its
    // banner, its list and controls (the same form, Vista's layout: `ShutDownWindow::new`).
    let glass = Glass { glass: Framebuffer::new(1, 1, color.opaque()), at: (0, 0), screen: (1, 1), basic: vista || !aero, active: true, vista };
    // Hibernate in the list only where this PC can hibernate (asked now, as Windows 7 and Vista did).
    let form = ShutDownWindow::new(choice, glass, crate::dialogs::can_hibernate());
    let screen = Rect::new(m.left, m.top, rect_w(&m), rect_h(&m));
    let place = |w: i32, h: i32| bevel_core::seven::shut_down::place(screen, w, h);
    if kit::open_seven_window(ShutDownHost { form }, place).is_some() {
        let which = if vista { "Vista" } else { "7" };
        log(&format!("opened Windows {which}'s Shut Down Windows ({choice:?} chosen)"));
    }
}

/// Closes the window, if open (shrinking away under Aero, as Windows 7's did).
pub fn close() {
    let aero = with_app(|app| app.aero_glass()).unwrap_or(false);
    crate::window_anim::close::<ShutDownHost>(aero);
}
