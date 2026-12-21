//! Live Aero frames of the two sheets and Quick Search. All capture and blur stays on the
//! existing glass worker. At most one read per window, plus a bit asking for the latest place.
use bevel_core::aero_controls::Glass;
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::scale::Scale;
use bevel_core::seven::glass::Colorization;
use std::sync::{Mutex, MutexGuard};
use windows_sys::Win32::Foundation::HWND;

use crate::bar::with_app;

/// Posted, never set: a read of the glass behind the window came back, or a window moved.
pub const GLASS_TIMER: usize = 5;
/// Set, once at a time: the next read of a long run of changes (`PACE_MS`, `Slot::pace`).
pub const GLASS_PACE: usize = 6;

/// Under Aero with Enable transparency, a sheet's live glass (`ask_glass`): the window it is for,
/// a read on the glass's thread under way and another asked meanwhile, what the last glass was
/// made from (the window's place, the colour, the screen round it), and the new glass to take.
/// What a glass was made from is only the screen under the frame's four strips (`strips`): a
/// change under the client, where no glass shows, reads nothing again. `run` counts the reads in
/// a row that found a change (a video playing behind the frame): after `RUN_MOST` the reads go on
/// only `PACE_MS` apart while the screen behind keeps changing (`paced`: that timer is set), until
/// a read finds nothing new; a window event (`screen_changed`) or the window's own move brings back
/// the quick pace. Reads come at most every `READ_GAP_MS`, one at a time, and the next is asked only
/// once the window took the last glass (painted it): never faster than the window presents.
/// (The bar's own glass follows the same rule, `glass::serve`: read after each window event, made
/// again only when what it is blurred from changed, reads going on while it keeps changing.)
struct Reads {
    generation: u64,
    scale: Scale,
    hwnd: usize,
    pending: bool,
    again: bool,
    from: Option<(Rect, Colorization, std::sync::Arc<[u32]>, Rect)>,
    ready: Option<Glass>,
    run: u32,
    paced: bool,
}

const NO_READS: Reads =
    Reads { generation: 0, scale: Scale::ONE, hwnd: 0, pending: false, again: false, from: None, ready: None, run: 0, paced: false };
/// Reads in a row that found a change before the reads slow to `PACE_MS`.
const RUN_MOST: u32 = 8;
/// The least time between two reads of a sheet's glass.
const READ_GAP_MS: u64 = 50;
/// The time between two reads while the screen behind keeps changing after `RUN_MOST` (four a
/// second: a video playing behind the frame is followed, at a quarter of the quick pace's cost).
const PACE_MS: u32 = 250;

/// What `ask_glass` does now: read (`true`), or wait for the pace's timer (a long run of changes,
/// not asked by that timer).
fn reads_now(run: u32, by_pace: bool) -> bool {
    run < RUN_MOST || by_pace
}

/// The run after another window's event: at least `RUN_MOST`, so its reads wait for the pace's
/// timer (a few a second at most); only the window's own move (`Slot::moving`: `run` 0) reads at the
/// quick pace, each time its place changed.
fn behind_run(run: u32) -> u32 {
    run.max(RUN_MOST)
}

#[derive(Clone, Copy)]
pub enum Slot {
    Taskbar,
    Settings,
    Search,
}

static READS: [Mutex<Reads>; 3] = [const { Mutex::new(NO_READS) }; 3];

impl Reads {
    fn reset(&mut self, hwnd: usize) {
        *self = Reads { hwnd, generation: self.generation.wrapping_add(1), ..NO_READS };
    }
}

impl Slot {
    pub const fn sheet(own: bool) -> Self {
        if own { Self::Settings } else { Self::Taskbar }
    }

    fn reads(self) -> MutexGuard<'static, Reads> {
        READS[self as usize].lock().unwrap_or_else(|e| e.into_inner())
    }

    /// Stop listening before the window is destroyed. Discard late replies even if Windows
    /// gives a new window the same handle.
    pub fn close(self, hwnd: HWND) {
        let mut r = self.reads();
        if r.hwnd == hwnd as usize {
            r.reset(0);
            drop(r);
            crate::glass::let_in(hwnd);
        }
    }

    /// Changes to our own windows are intentionally skipped by the global hook.
    /// A move merely queues a read. No paint, blur or waiting on the window thread.
    pub fn moving(self, hwnd: HWND) {
        {
            let mut r = self.reads();
            if r.hwnd != hwnd as usize {
                return;
            }
            r.run = 0;
            if r.pending {
                r.again = true;
                return;
            }
        }
        ask_glass(self, hwnd, false);
    }

    /// The pace's timer ran out (`GLASS_PACE`): the next read of a long run of changes.
    pub fn pace(self, hwnd: HWND) {
        // SAFETY: our own window's timer (none set: nothing happens).
        unsafe { windows_sys::Win32::UI::WindowsAndMessaging::KillTimer(hwnd, GLASS_PACE) };
        {
            let mut r = self.reads();
            if r.hwnd != hwnd as usize {
                return;
            }
            r.paced = false;
        }
        ask_glass(self, hwnd, true);
    }

    pub fn refresh(self, hwnd: HWND, frame: &mut Option<Glass>, s: Scale) {
        let Some(old) = frame else {
            self.close(hwnd);
            return;
        };
        let Some((monitor, color, aero)) = with_app(|app| (app.monitor, app.seven_color, app.aero_glass())) else {
            return;
        };
        let rect = window_rect(hwnd);
        let size = (s.old(rect.w).max(1), s.old(rect.h).max(1));
        let live = !old.vista && aero && live_glass();
        let keep = live && !old.basic && (old.glass.width, old.glass.height) == size && self.reads().from.is_some();
        if !keep {
            // A replaced one-colour frame must get a fresh read even when the last screen
            // signature is identical. Clear the signature and any reply from the previous look.
            if live {
                self.reads().reset(hwnd as usize);
            } else {
                self.close(hwnd);
            }
            old.glass = Framebuffer::new(size.0, size.1, color.opaque());
            old.at = (s.old(rect.x - monitor.left), s.old(rect.y - monitor.top));
            old.screen = (s.old(monitor.right - monitor.left), s.old(monitor.bottom - monitor.top));
            old.basic = old.vista || !aero;
        }
        if live {
            self.reads().scale = s;
            self.moving(hwnd);
        }
    }

    pub fn take(self, hwnd: HWND, frame: &mut Option<Glass>) -> bool {
        let Some(now) = frame.as_mut().filter(|g| !g.basic && live_glass()) else { return false };
        let ready = {
            let mut r = self.reads();
            if r.hwnd != hwnd as usize {
                return false;
            }
            r.ready.take()
        };
        ask_glass(self, hwnd, false);
        let Some(glass) = ready else { return false };
        *now = Glass { active: now.active, ..glass };
        true
    }
}

/// Where the window `hwnd` is on the screen.
fn window_rect(hwnd: windows_sys::Win32::Foundation::HWND) -> Rect {
    let mut r = windows_sys::Win32::Foundation::RECT::default();
    // SAFETY: our own window and a rectangle that lives through the call.
    unsafe { windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect(hwnd, &mut r) };
    Rect::new(r.left, r.top, r.right - r.left, r.bottom - r.top)
}

/// Whether the sheets' glass shows the screen behind them: Aero with Enable transparency. Never
/// read otherwise.
fn live_glass() -> bool {
    with_app(|app| app.aero_glass() && app.seven_transparency).unwrap_or(false)
}

/// Has the glass's thread read the screen behind the sheet `hwnd` (`glass::read_later`), never
/// waiting for it: one read at a time (asked again meanwhile, it reads once more after), and the
/// glass made again (only the frame's strips blurred) only when the screen, the window's place or
/// the colour changed; then the window is told (`GLASS_TIMER`) and asks once more. Called when the
/// window opens or moves, the look changes, or another window moves (`glass::follow`).
fn ask_glass(slot: Slot, hwnd: HWND, by_pace: bool) {
    // As the bar's glass: nothing read while it may not be (a fullscreen program in front, the bar
    // hidden or auto-hidden).
    if !live_glass() || !crate::glass::reading_allowed() {
        return;
    }
    let Some((monitor, color)) = with_app(|app| (app.monitor, app.seven_color)) else { return };
    let s = slot.reads().scale;
    let generation = {
        let mut r = slot.reads();
        if r.hwnd != hwnd as usize {
            return;
        }
        // A long run of changes (a video behind the frame): the next read only when the pace's
        // timer runs out (one set at a time), until a read finds nothing new.
        if !reads_now(r.run, by_pace) {
            if !r.paced {
                r.paced = true;
                // SAFETY: our own window; a timer of its own (`Slot::pace` takes it off).
                unsafe { windows_sys::Win32::UI::WindowsAndMessaging::SetTimer(hwnd, GLASS_PACE, PACE_MS, None) };
            }
            return;
        }
        if r.pending {
            r.again = true;
            return;
        }
        r.pending = true;
        r.generation
    };
    // The window itself is not in what is read.
    crate::glass::leave_out(hwnd);
    crate::glass::follow(screen_changed);
    let rect = window_rect(hwnd);
    let bar = crate::bar::BAR_HWND.load(std::sync::atomic::Ordering::SeqCst) as windows_sys::Win32::Foundation::HWND;
    let h = hwnd as usize;
    // (no quicker than the glass remade alone while the window moves allows: `kit::glass_gap`)
    let gap = crate::kit::glass_gap(std::time::Duration::from_millis(READ_GAP_MS), std::time::Duration::ZERO).as_millis() as u64;
    crate::glass::read_later(bar, rect, &monitor, gap, move |read| {
        // What the last glass was made from, taken out of the lock: the compare and the blur run
        // without it (the window's thread takes it too).
        let from = {
            let r = slot.reads();
            if r.hwnd != h || r.generation != generation {
                // The sheet closed meanwhile.
                return;
            }
            r.from.as_ref().map(|(rr, c, sig, a)| (*rr, *c, sig.clone(), *a))
        };
        let made = read.and_then(|(fb, at)| {
            let sig = strips_signature(&fb, at, rect, s);
            let same =
                from.as_ref().is_some_and(|(rr, c, f, a)| (*rr, *c, *a) == (rect, color, at) && f.as_ref() == sig);
            (!same).then(|| (made_glass(&fb, at, rect, &monitor, color, s), (rect, color, sig.into(), at)))
        });
        let mut r = slot.reads();
        if r.hwnd != h || r.generation != generation {
            return;
        }
        r.pending = false;
        let again = std::mem::take(&mut r.again);
        let changed = made.is_some();
        if let Some((glass, from)) = made {
            r.ready = Some(glass);
            r.from = Some(from);
            r.run += 1;
        } else {
            r.run = 0;
        }
        drop(r);
        // The window takes the new glass and asks again (`ask_glass` stops a long run of changes).
        if changed || again {
            // SAFETY: a plain post to the sheet, still open (its reads are cleared as it closes).
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                    h as _,
                    windows_sys::Win32::UI::WindowsAndMessaging::WM_TIMER,
                    GLASS_TIMER,
                    0,
                )
            };
        }
    });
}

/// Another window moved, showed, hid or came forward (the bar's hook): what lies behind a still
/// window changed, at low priority (the person, 2026-12-20: "windows don't often change under you
/// ... more commonly you move a window yourself"): its reads go at the slow pace only
/// (`behind_run`), never at the quick pace of the window's own move.
fn screen_changed() {
    for m in &READS {
        let h = {
            let mut r = m.lock().unwrap_or_else(|e| e.into_inner());
            r.run = behind_run(r.run);
            r.hwnd
        };
        if h != 0 {
            // SAFETY: a message without pointers for our own window.
            unsafe {
                windows_sys::Win32::UI::WindowsAndMessaging::PostMessageW(
                    h as _,
                    windows_sys::Win32::UI::WindowsAndMessaging::WM_TIMER,
                    GLASS_TIMER,
                    0,
                )
            };
        }
    }
}

/// The screen `fb` (read at `at`) that the frame's glass at `rect` is made from: the pixels within
/// the blur's reach of its four strips, nothing under the middle of the client. Two reads with the
/// same give the same glass.
fn strips_signature(fb: &Framebuffer, at: Rect, rect: Rect, s: bevel_core::scale::Scale) -> Vec<u32> {
    use bevel_core::aero_controls::{BORDER, TOP};
    use bevel_core::seven::glass::{REACH_X, REACH_Y};
    let (top, side) = (s.len(TOP) + 1, s.len(BORDER) + 1);
    // The part of the client no strip's blur reaches, in `fb`'s pixels.
    let inner = Rect::new(
        rect.x - at.x + side + REACH_X,
        rect.y - at.y + top + REACH_Y,
        rect.w - 2 * (side + REACH_X),
        rect.h - top - side - 2 * REACH_Y,
    );
    let left = inner.x.clamp(0, fb.width) as usize;
    let right = inner.right().clamp(left as i32, fb.width) as usize;
    let rows = (inner.bottom().min(fb.height) - inner.y.max(0)).max(0) as usize;
    let mut out = Vec::with_capacity(fb.pixels.len() - (right - left) * rows);
    for (y, row) in fb.pixels.chunks_exact(fb.width.max(1) as usize).enumerate() {
        if (inner.y..inner.bottom()).contains(&(y as i32)) {
            out.extend_from_slice(&row[..left]);
            out.extend_from_slice(&row[right..]);
        } else {
            out.extend_from_slice(row);
        }
    }
    out
}

/// The sheet's glass at `rect` (screen pixels) from the screen `fb` read at `at`, at the form's
/// 1x pixels (on the glass's thread). Only the frame's strips are blurred: the client covers the
/// rest (a quarter of the work of the whole window; a pixel more each way for the enlarged
/// form's rounding).
fn made_glass(
    fb: &Framebuffer,
    at: Rect,
    rect: Rect,
    monitor: &windows_sys::Win32::Foundation::RECT,
    color: Colorization,
    s: bevel_core::scale::Scale,
) -> Glass {
    use bevel_core::aero_controls::{BORDER, TOP};
    let mut big = Framebuffer::new(rect.w.max(1), rect.h.max(1), color.opaque());
    let (top, side) = (s.len(TOP) + 1, s.len(BORDER) + 1);
    let strips = [
        Rect::new(0, 0, rect.w, top),
        Rect::new(0, rect.h - side, rect.w, side),
        Rect::new(0, top, side, rect.h - top - side),
        // Started on a multiple of 4: the blur across goes by the column's phase.
        Rect::new((rect.w - side) & !3, top, rect.w - ((rect.w - side) & !3), rect.h - top - side),
    ];
    for r in strips.into_iter().filter(|r| r.w > 0 && r.h > 0) {
        let part = bevel_core::seven::glass::glass(fb, rect.x + r.x - at.x, rect.y + r.y - at.y, r.w, r.h, &color);
        big.blit(&part, r.x, r.y);
    }
    // The form is drawn at 1x and enlarged: a 1x pixel's glass is the screen's under its corner.
    let (w, h) = (s.old(rect.w).max(1), s.old(rect.h).max(1));
    let pixels = (0..h)
        .flat_map(|y| (0..w).map(move |x| (x, y)))
        .map(|(x, y)| big.get(s.len(x).min(big.width - 1), s.len(y).min(big.height - 1)));
    let glass = Framebuffer { width: w, height: h, pixels: pixels.collect() };
    let at = (s.old(rect.x - monitor.left), s.old(rect.y - monitor.top));
    let screen = (s.old(monitor.right - monitor.left), s.old(monitor.bottom - monitor.top));
    Glass { glass, at, screen, basic: false, active: true, vista: false }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn replacing_a_flat_frame_forgets_identical_pixels_and_late_replies() {
        let mut r = Reads { hwnd: 10, pending: true, again: true, run: RUN_MOST, ..NO_READS };
        let generation = r.generation;
        r.reset(10);
        assert_ne!(r.generation, generation);
        assert!(!r.pending && !r.again && r.ready.is_none() && r.from.is_none());
        assert_eq!(r.run, 0);
    }

    /// 2026-12-20 (the person: in 7 the glass follows what is behind it): a run of changes no longer
    /// stops the reads after `RUN_MOST`; they go on at the pace's timer while the screen keeps
    /// changing. A still screen stops them at once (a read that finds nothing new: `run` 0).
    #[test]
    fn a_long_run_of_changes_goes_on_at_the_slow_pace() {
        for run in 0..RUN_MOST {
            assert!(reads_now(run, false), "run {run}: read at once");
        }
        assert!(!reads_now(RUN_MOST, false), "a long run: wait for the pace's timer");
        assert!(reads_now(RUN_MOST + 40, true), "the pace's timer reads");
        assert!(PACE_MS >= 4 * READ_GAP_MS as u32, "the slow pace is at most a quarter of the quick one");
    }

    /// 2026-12-20, the person's rule: only the window's own move reads at the quick pace; another
    /// window's event (something changed behind a still window) reads at the slow pace only.
    #[test]
    fn only_the_windows_own_move_reads_quickly() {
        for run in [0, 3, RUN_MOST, RUN_MOST + 5] {
            assert!(!reads_now(behind_run(run), false), "behind (run {run}): wait for the pace");
            assert!(reads_now(behind_run(run), true), "the pace's timer reads");
        }
        assert!(reads_now(0, false), "the own move (run 0): at once");
    }

    /// What a sheet's glass is made from: a change under the middle of its client (a video playing
    /// behind it) reads as no change; one under the frame does.
    #[test]
    fn only_the_frames_strips_count_as_a_change() {
        let s = bevel_core::scale::Scale::ONE;
        let (rect, at) = (Rect::new(100, 100, 400, 300), Rect::new(90, 93, 420, 314));
        let fb = Framebuffer::new(at.w, at.h, 0xFF10_2030);
        let base = strips_signature(&fb, at, rect, s);
        let mut middle = fb.clone();
        middle.set(at.w / 2, at.h / 2, 0xFFFF_FFFF);
        assert_eq!(strips_signature(&middle, at, rect, s), base);
        let mut edge = fb.clone();
        edge.set(rect.x - at.x + 1, rect.y - at.y + 1, 0xFFFF_FFFF);
        assert_ne!(strips_signature(&edge, at, rect, s), base);
    }
}
