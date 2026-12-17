//! The Vista orb's rows above the bar (2026-12-09, from the person's first live try): Windows
//! Vista draws its orb as a window of its own, its picture standing 8 rows above the taskbar's top,
//! and that overhang is the look's signature. The bar's own window paints the orb's part inside the
//! bar (`bevel_core::vista`); this small layered window shows the rows above it, with the picture's
//! own per-pixel see-through shares (`bevel_core::vista::paint_orb_top`), over whatever is behind.
//!
//! Why a window of its own and not a taller bar: the bar's window is an app bar whose rectangle is
//! the space it reserves on the screen and the place every click, drag and auto-hide step is worked
//! out in; a see-through strip on top of it would reserve 8 more rows and take clicks there. This
//! window is owned by the bar, so Windows keeps it just above the bar among the windows (topmost
//! when the bar is, behind a full-screen program with it) and destroys it with the bar; it is
//! never a task button. It shows only under the Vista style while the bar shows whole (not slid
//! away by auto-hide, not behind a full-screen program, not switched to Windows' taskbar), follows
//! the bar's place, size and the orb's state (normal, under the pointer, pressed or menu open), and
//! is enlarged with the bar above size 1. A press on its round part is a press on the orb (handed to
//! the bar); its wholly see-through corners let the pointer through to what is behind (a layered
//! window's alpha 0).

use std::cell::RefCell;
use std::ptr::{null, null_mut};
use std::sync::Once;
use std::sync::atomic::{AtomicUsize, Ordering};

use bevel_core::fb::{Framebuffer, Rect};
use windows_sys::Win32::Foundation::{HWND, LPARAM, LRESULT, RECT, WPARAM};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Controls::WM_MOUSELEAVE;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{TME_LEAVE, TRACKMOUSEEVENT, TrackMouseEvent};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, GetWindowRect, HWND_TOP, IsWindowVisible, MA_NOACTIVATE, RegisterClassExW, SW_HIDE,
    SW_SHOWNOACTIVATE, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SendMessageW, SetWindowPos, ShowWindow, WM_LBUTTONDBLCLK,
    WM_LBUTTONDOWN, WM_LBUTTONUP, WM_MOUSEACTIVATE, WM_MOUSEMOVE, WM_NCDESTROY, WNDCLASSEXW, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_POPUP,
};

use crate::log::{log, log_win32};
use crate::util::wide;

/// The window's class.
pub const CLASS: &str = "Bevel95OrbCap";

/// The window (0: none yet), made once for the bar and kept (hidden when not wanted).
static WINDOW: AtomicUsize = AtomicUsize::new(0);

/// What the window shows now: its place (screen pixels) and the orb's state; `None`: hidden.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Shown {
    at: Rect,
    state: i32,
    /// Drawn from the orb's master (`vista4::bar::cap`), else the 1x rows enlarged: a switch of the
    /// way shows anew even at the same place and state (the delivery's note).
    sharp: bool,
}

thread_local! {
    static NOW: RefCell<Option<Shown>> = const { RefCell::new(None) };
    /// The pointer is over the window (its WM_MOUSELEAVE is asked for).
    static TRACKING: RefCell<bool> = const { RefCell::new(false) };
}

/// Whether `hwnd` is this window (the window list skips it).
pub fn is_ours(hwnd: HWND) -> bool {
    !hwnd.is_null() && WINDOW.load(Ordering::SeqCst) == hwnd as usize
}

fn bar() -> HWND {
    crate::bar::BAR_HWND.load(Ordering::SeqCst) as HWND
}

/// What should show now, from the bar's state: `None` unless the Vista style's bar shows whole.
fn wanted() -> Option<Shown> {
    let bar = bar();
    // SAFETY: plain queries on our own window.
    if bar.is_null() || unsafe { IsWindowVisible(bar) } == 0 {
        return None;
    }
    let mut rc = RECT::default();
    // SAFETY: a valid out-pointer.
    if unsafe { GetWindowRect(bar, &mut rc) } == 0 {
        return None;
    }
    crate::bar::with_app(|app| {
        let state = app.orb_cap_state()?;
        let scale = app.bar_scale();
        let (w, h) = (scale.len(bevel_core::vista::ORB_W), scale.len(bevel_core::vista::ORB_TOP_H));
        Some(Shown { at: Rect::new(rc.left, rc.top - h, w, h), state, sharp: app.vista_upscaled_now() })
    })
    .flatten()
}

/// Brings the window in line with the bar (call wherever the bar moved, showed, hid, changed its
/// look or the orb's state): nothing happens when nothing changed.
pub fn sync() {
    let want = wanted();
    if NOW.with(|n| *n.borrow() == want) {
        return;
    }
    NOW.with(|n| *n.borrow_mut() = want);
    let Some(s) = want else {
        let window = WINDOW.load(Ordering::SeqCst) as HWND;
        if !window.is_null() {
            // SAFETY: our own window.
            unsafe { ShowWindow(window, SW_HIDE) };
        }
        return;
    };
    let Some(window) = window() else {
        return;
    };
    let scale = crate::bar::with_app(|app| app.bar_scale()).unwrap_or_default();
    let (black, coverage) = if s.sharp {
        // The top rows of the very sample the bar shows the rest of (`vista4::bar`): the two
        // windows meet without a seam. Premultiplied: over black its colours, its alpha the share.
        let cap = bevel_core::vista4::bar::cap(s.state, scale);
        let mut black = Framebuffer::new(cap.w, cap.h, 0xFF00_0000);
        for (d, &p) in black.pixels.iter_mut().zip(&cap.px) {
            *d = 0xFF00_0000 | (p & 0x00FF_FFFF);
        }
        (black, cap.px.iter().map(|p| (p >> 24) as u8).collect())
    } else {
        let paint = |back: u32| {
            let mut fb = Framebuffer::new(bevel_core::vista::ORB_W, bevel_core::vista::ORB_TOP_H, back);
            bevel_core::vista::paint_orb_top(&mut fb, s.state);
            scale.enlarge(&fb)
        };
        let (black, white) = (paint(0xFF00_0000), paint(0xFFFF_FFFF));
        let coverage = bevel_core::fb::coverage(&black, &white);
        (black, coverage)
    };
    let at = Rect::new(s.at.x, s.at.y, black.width, black.height);
    if !crate::layered::present(window, at, &black, &coverage) {
        NOW.with(|n| *n.borrow_mut() = None);
        return;
    }
    // SAFETY: our own window, shown without taking the focus.
    unsafe {
        if IsWindowVisible(window) == 0 {
            ShowWindow(window, SW_SHOWNOACTIVATE);
        }
    }
}

/// Puts the window above the bar's other windows (the Start menu stands under the orb, as on
/// Vista: the orb's top overlaps the menu's foot).
pub fn raise() {
    let window = WINDOW.load(Ordering::SeqCst) as HWND;
    if window.is_null() || NOW.with(|n| n.borrow().is_none()) {
        return;
    }
    // SAFETY: our own window; only its place among the windows changes.
    unsafe { SetWindowPos(window, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE) };
}

/// The window, made at its first need (owned by the bar).
fn window() -> Option<HWND> {
    let made = WINDOW.load(Ordering::SeqCst) as HWND;
    if !made.is_null() {
        return Some(made);
    }
    register_class();
    let class = wide(CLASS);
    // SAFETY: a registered class; owned by the bar (kept above it, destroyed with it).
    let hwnd = unsafe {
        CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), null(), WS_POPUP, 0, 0, 1, 1, bar(), null_mut(), GetModuleHandleW(null()), null())
    };
    if hwnd.is_null() {
        log_win32("CreateWindowExW(orb cap)");
        return None;
    }
    WINDOW.store(hwnd as usize, Ordering::SeqCst);
    log("Vista orb: its rows above the bar have their window");
    Some(hwnd)
}

fn register_class() {
    static ONCE: Once = Once::new();
    ONCE.call_once(|| {
        let class = wide(CLASS);
        let wc = WNDCLASSEXW {
            cbSize: size_of::<WNDCLASSEXW>() as u32,
            lpfnWndProc: Some(proc_),
            // SAFETY: this program's own module.
            hInstance: unsafe { GetModuleHandleW(null()) },
            lpszClassName: class.as_ptr(),
            ..Default::default()
        };
        // SAFETY: a valid class description; the name lives through the call (Windows copies it).
        if unsafe { RegisterClassExW(&wc) } == 0 {
            log_win32("RegisterClassExW(orb cap)");
        }
    });
}

/// A point of this window as the same column of the bar's middle row (the bar's own pixels).
fn on_bar(lparam: LPARAM) -> LPARAM {
    let x = (lparam & 0xFFFF) as u16 as i16 as i32;
    let mut rc = RECT::default();
    // SAFETY: a valid out-pointer for our own window.
    unsafe { GetWindowRect(bar(), &mut rc) };
    let y = (rc.bottom - rc.top) / 2;
    ((y as u32) << 16 | (x as u32 & 0xFFFF)) as LPARAM
}

unsafe extern "system" fn proc_(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    match msg {
        WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
        WM_MOUSEMOVE => {
            if !TRACKING.with(|t| t.replace(true)) {
                let mut track = TRACKMOUSEEVENT { cbSize: size_of::<TRACKMOUSEEVENT>() as u32, dwFlags: TME_LEAVE, hwndTrack: hwnd, dwHoverTime: 0 };
                // SAFETY: a correctly sized struct for our own window.
                unsafe { TrackMouseEvent(&mut track) };
            }
            // (at every move: the bar's own leaving, which may come after, clears it)
            crate::bar::orb_pointer(true);
            return 0;
        }
        WM_MOUSELEAVE => {
            TRACKING.with(|t| t.replace(false));
            crate::bar::orb_pointer(false);
            return 0;
        }
        // A press on the orb's round part is a press on the orb: handed to the bar, as at the same
        // column of its middle row.
        WM_LBUTTONDOWN | WM_LBUTTONUP | WM_LBUTTONDBLCLK => {
            let bar = bar();
            if !bar.is_null() {
                let msg = if msg == WM_LBUTTONDBLCLK { WM_LBUTTONDOWN } else { msg };
                // SAFETY: our own bar window, on this thread.
                unsafe { SendMessageW(bar, msg, wparam, on_bar(lparam)) };
            }
            return 0;
        }
        WM_NCDESTROY => {
            WINDOW.store(0, Ordering::SeqCst);
            NOW.with(|n| *n.borrow_mut() = None);
        }
        _ => {}
    }
    // SAFETY: default handling for everything else.
    unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The handles test runs alone in a process of its own: the counts are the process's, and the
    /// other tests of this program make windows and pictures beside it (it failed so in a full
    /// `cargo test --workspace` on 2026-12-09, and passed alone).
    #[test]
    fn presenting_the_orb_leaks_nothing() {
        let me = std::env::current_exe().unwrap();
        let out = bevel_winkit::quiet::command(me)
            .args(["--ignored", "--exact", "orb_cap::tests::presenting_the_orb_leaks_nothing_alone", "--test-threads=1"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && text.contains("1 passed"), "{text}{}", String::from_utf8_lossy(&out.stderr));
    }

    /// The orb's picture given to its window 20 times (every state, sizes 1 to 3, as look and size
    /// changes give it) leaves no picture or drawing object behind; its corners are see-through.
    #[test]
    #[ignore = "run alone by presenting_the_orb_leaks_nothing"]
    fn presenting_the_orb_leaks_nothing_alone() {
        use windows_sys::Win32::System::Threading::{GR_GDIOBJECTS, GR_USEROBJECTS, GetCurrentProcess, GetGuiResources};
        use windows_sys::Win32::UI::WindowsAndMessaging::DestroyWindow;
        register_class();
        let class = wide(CLASS);
        // SAFETY: a window of the registered class, never shown, destroyed below.
        let hwnd = unsafe { CreateWindowExW(WS_EX_LAYERED | WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, class.as_ptr(), null(), WS_POPUP, -30000, -30000, 1, 1, null_mut(), null_mut(), GetModuleHandleW(null()), null()) };
        assert!(!hwnd.is_null());
        // SAFETY: plain queries on this process.
        let count = || unsafe { (GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS), GetGuiResources(GetCurrentProcess(), GR_USEROBJECTS)) };
        let present = |k: i32| {
            let scale = bevel_core::scale::Scale::whole(1 + k % 3);
            let paint = |back: u32| {
                let mut fb = Framebuffer::new(bevel_core::vista::ORB_W, bevel_core::vista::ORB_TOP_H, back);
                bevel_core::vista::paint_orb_top(&mut fb, k % 3);
                scale.enlarge(&fb)
            };
            let (black, white) = (paint(0xFF00_0000), paint(0xFFFF_FFFF));
            let coverage = bevel_core::fb::coverage(&black, &white);
            assert_eq!(coverage[0], 0, "the top-left corner is see-through");
            assert!(crate::layered::present(hwnd, Rect::new(-30000, -30000, black.width, black.height), &black, &coverage));
        };
        present(0);
        let before = count();
        for k in 0..20 {
            present(k);
        }
        let after = count();
        // SAFETY: the test's own window.
        unsafe { DestroyWindow(hwnd) };
        assert_eq!(after, before, "GDI and USER objects before and after 20 showings");
    }
}
