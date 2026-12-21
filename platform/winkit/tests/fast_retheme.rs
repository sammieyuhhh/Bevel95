//! Fast switching of looks (2026-12-08, a review video: the welcome only partly drawn after its
//! look options were clicked quickly): a kit window rethemed many times in quick succession, the
//! classic frame and XP's taller frame by turns, with messages handled between the changes at
//! 0, 20 and 40 ms, must end exactly as its last look wants it: its size, its region (XP's cut
//! corners, or none) and a whole painting. The window is the welcome's own form, placed off the
//! screen; nothing is photographed.

use std::ptr::null_mut;

use bevel_core::scale::Scale;
use bevel_core::theme::{BarStyle, Depth, Era};
use bevel_core::welcome::{Answers, Part, Welcome, WelcomeWindow};
use bevel_winkit::kit::{self, Hosted, Kind};
use bevel_winkit::look;
use windows_sys::Win32::Foundation::RECT;
use windows_sys::Win32::Graphics::Gdi::{CreateRectRgn, DeleteObject, GetRgnBox, GetUpdateRect, GetWindowRgn};
use windows_sys::Win32::UI::WindowsAndMessaging::{DispatchMessageW, GetWindowRect, MSG, PM_REMOVE, PeekMessageW, TranslateMessage};

struct Host {
    form: WelcomeWindow,
}

impl Hosted for Host {
    type F = WelcomeWindow;
    fn form(&self) -> &WelcomeWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut WelcomeWindow {
        &mut self.form
    }
    fn activate(_part: Part) {}
}

fn pump(ms: u64) {
    let until = std::time::Instant::now() + std::time::Duration::from_millis(ms);
    loop {
        let mut msg = MSG::default();
        // SAFETY: this thread's own queue.
        unsafe {
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                TranslateMessage(&msg);
                DispatchMessageW(&msg);
            }
        }
        if std::time::Instant::now() >= until {
            break;
        }
        std::thread::sleep(std::time::Duration::from_millis(2));
    }
}

/// The main screen's work area in screen pixels, as the kit reads it.
fn work_area() -> Option<(i32, i32)> {
    use windows_sys::Win32::Foundation::POINT;
    use windows_sys::Win32::Graphics::Gdi::{GetMonitorInfoW, MONITOR_DEFAULTTOPRIMARY, MONITORINFO, MonitorFromPoint};
    let mut info = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
    // SAFETY: plain queries; a correctly sized structure.
    let ok = unsafe { GetMonitorInfoW(MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY), &mut info) } != 0;
    let r = info.rcWork;
    (ok && r.right > r.left && r.bottom > r.top).then_some((r.right - r.left, r.bottom - r.top))
}

#[test]
fn a_window_rethemed_quickly_ends_as_its_last_look() {
    let looks = [(Era::Win2000, BarStyle::Classic), (Era::Win95, BarStyle::Classic), (Era::Win98, BarStyle::Classic), (Era::Win2000, BarStyle::Xp)];
    for scale in [Scale::ONE, Scale::whole(2)] {
        let look_of = |(era, style): (Era, BarStyle)| look::for_look_in(era, Depth::TrueColor, scale, style);
        let first = look_of(looks[0]);
        let welcome = Welcome::new(Answers::default(), scale);
        let form = WelcomeWindow::new(welcome, &first.regular);
        let hwnd = kit::open_as(Kind::Tool, Host { form }, first, |_, _| (-6000, -6000)).expect("the window");
        pump(30);
        for i in 0..24 {
            let (era, style) = looks[i % looks.len()];
            kit::update::<Host>(|h| h.form.welcome.follow(era, style, scale, true));
            kit::retheme_with::<Host>(look_of((era, style)), |_, _, now| (now.left, now.top));
            pump([0, 20, 40][i % 3]);
        }
        // The last look, then everything handled.
        let last = looks[23 % looks.len()];
        pump(100);
        let (w, h) = kit::with::<Host, _>(|h| bevel_core::kit::Form::size(&h.form)).unwrap();
        let dy = kit::origin_of::<Host>().1;
        let mut r = RECT::default();
        // SAFETY: our own window; out-structs of the right size; a region made and deleted here.
        let (region, update_left) = unsafe {
            GetWindowRect(hwnd, &mut r);
            let rgn = CreateRectRgn(0, 0, 0, 0);
            let kind = GetWindowRgn(hwnd, rgn);
            let mut b = RECT::default();
            GetRgnBox(rgn, &mut b);
            DeleteObject(rgn);
            let mut u = RECT::default();
            let left = GetUpdateRect(hwnd, &mut u, 0) != 0;
            ((kind, b), left)
        };
        // A window never opens larger than the work area (`Scale::fitting`): on a small screen the
        // size asked for becomes the largest one that fits, and that is the size to expect.
        let scale = work_area().map_or(scale, |room| scale.fitting((w, h + dy), room, false));
        assert_eq!((r.right - r.left, r.bottom - r.top), (scale.len(w), scale.len(h + dy)), "{scale}: the size of the last look");
        if last.1 == BarStyle::Xp {
            assert!(dy > 0, "XP's frame above the form");
            assert_eq!((region.1.left, region.1.top, region.1.right, region.1.bottom), (0, 0, scale.len(w), scale.len(h + dy)), "{scale}: XP's region covers the whole window");
        } else {
            assert_eq!(region.0, 0, "{scale}: no region under the classic frame (ERROR: none set)");
        }
        assert!(!update_left, "{scale}: nothing left unpainted");
        kit::close::<Host>();
        pump(20);
    }
}
