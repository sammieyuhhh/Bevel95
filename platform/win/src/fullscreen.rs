//! Fullscreen apps (a video, a game, a slide show): the bar steps behind them, like the real
//! taskbar. The rules are RetroBar's (ManagedShell's FullScreenHelper): a window counts if
//! Windows reported it as fullscreen, or if it fills the main screen (for a window with a
//! frame, its inside must), and it is not one of Windows' own see-through or full-screen
//! helpers. One rule is Bevel95's own: a maximized window with a title bar never counts. With
//! Auto hide the bar reserves no space, so maximized windows cover the whole screen, and
//! browsers that draw their own title bar fill it with their inside too. Since GitHub issue 59
//! neither does a maximized window that does not cover the whole screen, even when Windows
//! announced it (`bevel_core::maximized::fullscreen`, which holds the rule). And in the moment after
//! the bar's own place changed (`bevel_core::bar_place::Settle`) no maximized window counts at all
//! (`fullscreen_settling`; the person's report of 2026-12-15), except one the bar is already behind
//! (`behind_after`: the moment changes only new detections).

use std::collections::HashSet;
use std::ptr::null_mut;

use windows_sys::Win32::Foundation::{HWND, POINT, RECT};
use windows_sys::Win32::Graphics::Gdi::{
    MONITOR_DEFAULTTONEAREST, MONITOR_DEFAULTTOPRIMARY, MapWindowPoints, MonitorFromPoint, MonitorFromWindow,
};
use windows_sys::Win32::System::Threading::GetCurrentProcessId;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GWL_EXSTYLE, GWL_STYLE, GetClientRect, GetForegroundWindow, GetPropW, GetWindowLongPtrW, GetWindowRect,
    GetWindowThreadProcessId, IsIconic, IsWindow, IsWindowVisible, IsZoomed, WS_BORDER, WS_CAPTION, WS_EX_LAYERED,
    WS_EX_NOACTIVATE, WS_EX_TOPMOST, WS_EX_TRANSPARENT, WS_EX_WINDOWEDGE, WS_POPUP, WS_THICKFRAME,
};

use crate::util::wide;
use crate::window_list::{class_name, is_cloaked};

/// Shell hook codes Windows sends when a window enters or leaves fullscreen (also when a
/// program calls ITaskbarList2::MarkFullscreenWindow). Not in windows-sys or WinUser.h; the
/// values are ManagedShell's.
pub const HSHELL_FULLSCREENENTER: u32 = 53;
pub const HSHELL_FULLSCREENEXIT: u32 = 54;

#[derive(Default)]
pub struct Fullscreen {
    /// The app the bar stepped behind.
    behind: Option<usize>,
    /// Windows that Windows reported as fullscreen and that have not left it yet.
    reported: HashSet<usize>,
}

impl Fullscreen {
    /// Whether the bar is behind a fullscreen app now.
    pub fn is_behind(&self) -> bool {
        self.behind.is_some()
    }

    /// The shell hook said `window` entered fullscreen (`entered`) or left it.
    pub fn reported(&mut self, window: HWND, entered: bool) {
        if entered {
            self.reported.insert(window as usize);
        } else {
            self.reported.remove(&(window as usize));
        }
    }

    /// Works out which app, if any, the bar should be behind now (`screen` is the main
    /// screen's rectangle; `settling`: the moment after the bar's own place changed, when no
    /// maximized window counts, `bevel_core::maximized::fullscreen_settling`); true if that changed.
    /// The moment changes only NEW detections: a window the bar is already behind is judged as
    /// always (`behind_after`).
    pub fn update(&mut self, screen: &RECT, settling: bool) -> bool {
        // SAFETY: read-only queries; all accept any window handle, even one that has gone.
        let now = unsafe {
            self.reported.retain(|&w| IsWindow(w as HWND) != 0);
            let front = GetForegroundWindow();
            // A fullscreen app stays so while the window in front is on another screen, or
            // stays above every window (a volume pop-up, an overlay).
            let elsewhere =
                front.is_null() || !on_main_screen(front) || GetWindowLongPtrW(front, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0;
            behind_after(self.behind, front as usize, elsewhere, settling, |w, settling| self.counts(w as HWND, screen, settling))
        };
        let changed = now != self.behind;
        self.behind = now;
        changed
    }

    /// The bar takes over from Windows' taskbar (`bar::show_ours`): what is fullscreen NOW, judged
    /// before Windows' taskbar hides and the bar's strip is reserved (both change the work area, and
    /// Windows grows maximized windows with it), by the rule as always, never the settling moment's
    /// (`takeover`). True when the bar is behind a fullscreen app from the start. An outside review of
    /// 2026-12-16: the switch forgot what was fullscreen and the moment after the place changed then
    /// took a video or game in a maximized window without a title bar for an ordinary maximized
    /// window, so the bar came over it and `fit_maximized` could shrink it.
    pub fn taken_over(&mut self, screen: &RECT) -> bool {
        *self = Fullscreen::default();
        // SAFETY: read-only queries; all accept any window handle.
        let now = unsafe {
            let front = GetForegroundWindow();
            let elsewhere =
                front.is_null() || !on_main_screen(front) || GetWindowLongPtrW(front, GWL_EXSTYLE) as u32 & WS_EX_TOPMOST != 0;
            takeover(front as usize, elsewhere, |w, settling| self.counts(w as HWND, screen, settling))
        };
        self.behind = now;
        now.is_some()
    }

    /// Whether `window` is a fullscreen app on the main screen.
    ///
    /// # Safety
    /// Only read-only queries; any window handle.
    unsafe fn counts(&self, window: HWND, screen: &RECT, settling: bool) -> bool {
        // SAFETY: as above.
        unsafe {
            can_be_fullscreen(window)
                && on_main_screen(window)
                && bevel_core::maximized::fullscreen_settling(
                    seen(window, self.reported.contains(&(window as usize))),
                    edges(*screen),
                    settling,
                )
        }
    }
}

/// The window the bar is behind after a look: `behind` before, `front` the window in front (`elsewhere`:
/// on another screen, or above every window), `counts(window, settling)` the rule. The moment after the
/// bar's own place changed (`settling`) applies only to a window the bar is NOT behind yet: one it
/// already stepped behind (a video or a game in a maximized window without a title bar) stays
/// honoured, so a settle begun by a display change, a change of DPI, Explorer's restart or an owed
/// reservation never brings the bar over it, and `fit_maximized` (told something is fullscreen) never
/// shrinks it (a review of 2026-12-15, item 1).
fn behind_after(behind: Option<usize>, front: usize, elsewhere: bool, settling: bool, counts: impl Fn(usize, bool) -> bool) -> Option<usize> {
    let settling_for = |w: usize| settling && Some(w) != behind;
    if counts(front, settling_for(front)) {
        Some(front)
    } else {
        behind.filter(|&w| elsewhere && counts(w, settling_for(w)))
    }
}

/// The window the bar is behind as it takes over from Windows' taskbar (`Fullscreen::taken_over`):
/// the window in front if it counts by the rule as always (not the settling moment's).
fn takeover(front: usize, elsewhere: bool, counts: impl Fn(usize, bool) -> bool) -> Option<usize> {
    behind_after(None, front, elsewhere, false, counts)
}

/// # Safety
/// Only read-only queries; any window handle.
unsafe fn on_main_screen(window: HWND) -> bool {
    // SAFETY: as above.
    unsafe {
        MonitorFromWindow(window, MONITOR_DEFAULTTONEAREST)
            == MonitorFromPoint(POINT { x: 0, y: 0 }, MONITOR_DEFAULTTOPRIMARY)
    }
}

/// Not hidden, minimized or ours, and not the desktop, a taskbar, or one of Windows' own
/// full-screen helpers (Start, search) or see-through overlays (game overlays, recorders). (A
/// maximized window is judged by `bevel_core::maximized::fullscreen`.)
///
/// # Safety
/// Only read-only queries; any window handle.
unsafe fn can_be_fullscreen(window: HWND) -> bool {
    // SAFETY: as above; the property name is null-terminated.
    unsafe {
        if window.is_null() || IsWindowVisible(window) == 0 || IsIconic(window) != 0 {
            return false;
        }
        let mut process = 0;
        GetWindowThreadProcessId(window, &mut process);
        // The bar, its menus and its windows; the desktop marks itself (Windows 8 and later).
        if process == GetCurrentProcessId() || !GetPropW(window, wide("NonRudeHWND").as_ptr()).is_null() {
            return false;
        }
        if is_cloaked(window) {
            return false;
        }
        let ex = GetWindowLongPtrW(window, GWL_EXSTYLE) as u32;
        let helper = match class_name(window).as_str() {
            "Progman" | "WorkerW" | "Shell_TrayWnd" | "Shell_SecondaryTrayWnd" => true,
            // An app's frame has the edge style; Windows' own panels do not.
            "ApplicationFrameWindow"
            | "Windows.UI.Core.CoreWindow"
            | "StartMenuSizingFrame"
            | "Shell_LightDismissOverlay" => ex & WS_EX_WINDOWEDGE == 0,
            _ => false,
        };
        let overlay = ex & WS_EX_LAYERED != 0 && ex & (WS_EX_TRANSPARENT | WS_EX_NOACTIVATE) != 0;
        !helper && !overlay
    }
}

fn edges(r: RECT) -> bevel_core::start_failure::Edges {
    bevel_core::start_failure::Edges { left: r.left, top: r.top, right: r.right, bottom: r.bottom }
}

/// What the rule reads of `window` (`reported`: Windows announced it): maximized or not, Windows'
/// title bar or not, its outline, and what must cover the screen: a window with a frame by its
/// inside (so a maximized window's title bar keeps it from counting), any other by its outline.
///
/// # Safety
/// Only read-only queries; any window handle.
unsafe fn seen(window: HWND, reported: bool) -> bevel_core::maximized::Seen {
    // SAFETY: as above; `inside` is a RECT, which is two POINTs.
    unsafe {
        let style = GetWindowLongPtrW(window, GWL_STYLE) as u32;
        let has = |bits: u32| style & bits == bits;
        let mut outline = RECT::default();
        GetWindowRect(window, &mut outline);
        let mut inside = outline;
        if has(WS_CAPTION | WS_THICKFRAME) || has(WS_POPUP | WS_THICKFRAME) || has(WS_POPUP | WS_BORDER) {
            GetClientRect(window, &mut inside);
            MapWindowPoints(window, null_mut(), (&mut inside as *mut RECT).cast::<POINT>(), 2);
        }
        bevel_core::maximized::Seen {
            zoomed: IsZoomed(window) != 0,
            caption: has(WS_CAPTION),
            outline: edges(outline),
            inside: edges(inside),
            reported,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use bevel_core::bar_place::{SETTLE_MOST, Settle, refit_maximized};
    use bevel_core::maximized::{Seen, fullscreen_settling};
    use bevel_core::start_failure::Edges;

    /// A review of 2026-12-15, item 1: a video in a maximized window without a title bar covers the
    /// 2560x1440 screen, and the bar (the classic bar at size 2, its work area to 1384) has stepped
    /// behind it. Then a display change (or a DPI change, Explorer's restart, an owed reservation)
    /// begins the moment after the bar's own place changed: for the whole moment the bar stays
    /// behind that window, and the fitting of maximized windows, told something is fullscreen, leaves
    /// it untouched. A NEW maximized window that only looks fullscreen in that moment is still not
    /// taken for one.
    #[test]
    fn behind_a_fullscreen_window_a_display_change_leaves_the_bar_behind_and_the_window_untouched() {
        let screen = Edges { left: 0, top: 0, right: 2560, bottom: 1440 };
        let work = Edges { bottom: 1384, ..screen };
        let video = Seen { zoomed: true, caption: false, outline: screen, inside: screen, reported: true };
        let (v, other) = (0x1000usize, 0x2000usize);
        let seen = |w: usize| if w == v || w == other { video } else { Seen::default() };
        let counts = |w: usize, settling: bool| fullscreen_settling(seen(w), screen, settling);

        // Not settling: the bar steps behind the video.
        let mut settle = Settle::default();
        let mut behind = behind_after(None, v, false, settle.active(), counts);
        assert_eq!(behind, Some(v));

        // The display change: the moment begins; every tick of it the bar stays behind.
        settle.begin(bevel_core::bar_place::Stand::Reserves);
        for _ in 0..SETTLE_MOST {
            assert!(settle.active());
            behind = behind_after(behind, v, false, settle.active(), counts);
            assert_eq!(behind, Some(v), "still behind the video while the place settles");
            assert_eq!(refit_maximized(screen, work, screen, behind.is_some(), settle.active()), None, "the video is never shrunk");
            settle.tick();
        }

        // Before the fix the moment dropped the window: so does the rule alone, for a window the bar
        // is not behind yet (a new detection), which is what the moment is for.
        assert_eq!(behind_after(None, other, false, true, counts), None, "a new maximized window in the moment is not fullscreen");
        // And once behind, another window in front that does not count brings the bar back as always.
        assert_eq!(behind_after(Some(v), 0x3000, false, true, counts), None);
        // Behind, with an overlay in front (above every window): still behind, in the moment too.
        assert_eq!(behind_after(Some(v), 0x3000, true, true, counts), Some(v));
    }

    /// An outside review of 2026-12-16: a video in a maximized window without a title bar (not
    /// announced: the switch forgets Windows' announcements) already covers the whole 1920x1080
    /// screen while Windows' taskbar is in charge. Switching to Bevel95 judges it before the strip is
    /// reserved, by the rule as always: the bar is behind it from the start, stays behind through the
    /// whole moment after its place changed, and the window is never fitted to the bar's top. Judged
    /// only once the moment began (the fault), it was an ordinary maximized window and was shrunk.
    #[test]
    fn a_window_fullscreen_before_the_switch_is_never_shrunk() {
        let screen = Edges { left: 0, top: 0, right: 1920, bottom: 1080 };
        let work = Edges { bottom: 1000, ..screen };
        let video = Seen { zoomed: true, caption: false, outline: screen, inside: screen, reported: false };
        let v = 0x1000usize;
        let seen = |w: usize| if w == v { video } else { Seen::default() };
        let counts = |w: usize, settling: bool| fullscreen_settling(seen(w), screen, settling);

        let mut behind = takeover(v, false, counts);
        assert_eq!(behind, Some(v), "judged before the strip: fullscreen");
        let mut settle = Settle::default();
        settle.begin(bevel_core::bar_place::Stand::Reserves);
        for _ in 0..SETTLE_MOST {
            behind = behind_after(behind, v, false, settle.active(), counts);
            assert_eq!(behind, Some(v), "behind it through the moment");
            assert_eq!(refit_maximized(screen, work, screen, behind.is_some(), settle.active()), None, "never shrunk");
            settle.tick();
        }
        // The fault: judged only in the moment, from nothing, it did not count and was fitted.
        let mut settle = Settle::default();
        settle.begin(bevel_core::bar_place::Stand::Reserves);
        let late = behind_after(None, v, false, settle.active(), counts);
        assert_eq!(late, None);
        assert!(refit_maximized(screen, work, screen, late.is_some(), settle.active()).is_some(), "what the review found");
        // A window that does not cover the screen is not taken for one at the switch either.
        let small = Seen { zoomed: true, caption: false, outline: work, inside: work, reported: false };
        assert_eq!(takeover(v, false, |_, s| fullscreen_settling(small, screen, s)), None);
    }
}
