//! The Start menu's dialogs as windows: Run, Shut Down Windows and (Windows 98 and 2000) Log
//! Off Windows. `bevel_core::dialog` draws them and handles their keys and mouse
//! (`DialogWindow`, a window of the control kit); this module carries out the choice.
//!
//! Shut Down first dims the whole screen with a checkerboard of black dots, as Windows 95,
//! 98 and 2000 did (XP's style: the screen fades to gray); the dimming goes away if you cancel.

use std::cell::RefCell;
use std::ffi::c_void;
use std::ptr::{null, null_mut};
use std::time::{Duration, Instant};

use bevel_core::dialog::{self, Dialog, DialogKind, DialogWindow, Part, ShutDownChoice};
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::seven::framed::SevenFramed;
use windows_sys::Win32::Foundation::{CloseHandle, HANDLE, HWND, LPARAM, LRESULT, LUID, WPARAM};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BeginPaint, BitBlt, CreateCompatibleDC, CreateDIBSection, DIB_RGB_COLORS,
    DeleteDC, DeleteObject, EndPaint, GdiFlush, GetDC, InvalidateRect, PAINTSTRUCT, ReleaseDC, SRCCOPY, SelectObject,
};
use windows_sys::Win32::Security::{
    AdjustTokenPrivileges, LUID_AND_ATTRIBUTES, LookupPrivilegeValueW, SE_PRIVILEGE_ENABLED, SE_SHUTDOWN_NAME,
    TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES, TOKEN_QUERY,
};
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::System::Power::SetSuspendState;
use windows_sys::Win32::System::Shutdown::{EWX_LOGOFF, ExitWindowsEx, SHTDN_REASON_FLAG_PLANNED};
use windows_sys::Win32::System::Threading::{GetCurrentProcess, GetCurrentProcessId, OpenProcessToken};
use windows_sys::Win32::UI::Input::KeyboardAndMouse::VK_ESCAPE;
use windows_sys::Win32::UI::Controls::Dialogs::{
    GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OPENFILENAMEW,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DefWindowProcW, DestroyWindow, GetForegroundWindow, GetWindowThreadProcessId, IsWindow, IsWindowVisible,
    KillTimer, PBT_APMSUSPEND, SW_HIDE, SW_SHOWNA, SetForegroundWindow, SetTimer, ShowWindow, WM_ERASEBKGND, WM_PAINT, WM_TIMER,
    WS_EX_NOACTIVATE, WS_EX_TOOLWINDOW, WS_EX_TOPMOST, WS_POPUP,
};

use crate::bar::with_app;
use crate::kit::{self, Hosted};
use crate::log::{data_dir, log, log_win32};
use crate::util::{blit, rect_h, rect_w, wide};
use crate::window_list::launch;

pub const DIM_CLASS: &str = "Bevel95Dim";
/// How many Run commands are remembered (Up and Down in the Run box go through them).
const HISTORY_LEN: usize = 26;

/// The open dialog (one at a time); Run under the 7 style in Windows 7's frame and dialog look
/// (`kit::seven_glass`).
pub struct DialogHost {
    form: SevenFramed<DialogWindow>,
}

/// The screen behind a power window (Shut Down's dots in 95, 98 and 2000; XP's gray behind Turn
/// off computer and Log Off Windows): one full-screen window of the bar's, topmost. Since
/// 2026-12-18 (a report: a click on XP's gray put the gray above Turn off computer, which vanished
/// behind it, and the screen took no more clicks until the person signed out) it is a RULE that the
/// gray can never stand alone:
/// - its power window is OWNED by it (`kit::open_framed_over`), so Windows keeps the window above
///   it whatever is clicked, and it never takes the front or the keyboard (`WM_MOUSEACTIVATE`: a
///   click on it brings its window forward and does nothing else, as XP's modal box did);
/// - it lives in this value only: taken away (`end_gray`) when its window closes (`closed`,
///   `close`, `close_power_dialog`), and destroyed in `Drop`, so no path forgets it;
/// - its watchdog (`WATCH_TIMER`, `watch`) takes it away when its window has been gone or hidden for
///   `LOST_MS`, and cancels the power window when another program has had the front that long (the
///   gray would hide what the person turned to): the log says which;
/// - Esc, Alt+F4 and a WM_CLOSE reaching it cancel the power window; so do a change of the display
///   and the PC going to sleep.
struct Gray {
    hwnd: HWND,
    /// The picture it shows.
    shot: Framebuffer,
    /// Under XP's style: when the fade began and how many steps it has made.
    fade: Option<(Instant, u32)>,
    /// The power window it belongs to (null until that opened).
    window: HWND,
    /// The power window has had the front at least once.
    had_front: bool,
    /// Since when something is wrong (`watch`).
    lost: Option<Instant>,
}

impl Drop for Gray {
    fn drop(&mut self) {
        if !self.hwnd.is_null() {
            // SAFETY: our own window (a window already destroyed is refused harmlessly); nothing of
            // this thread's state is borrowed while a value is dropped (`end_gray`).
            unsafe { DestroyWindow(self.hwnd) };
        }
    }
}

thread_local! {
    static GRAY: RefCell<Option<Gray>> = const { RefCell::new(None) };
}

/// The watchdog's timer on the gray window, and how long its window may be missing (or another
/// program in front) before the gray goes.
const WATCH_TIMER: usize = 2;
const WATCH_MS: u32 = 200;
const LOST_MS: u128 = 600;

/// Takes the gray screen away, if one is up, saying `why` in the log when given.
fn end_gray(why: Option<&str>) {
    let gray = GRAY.with(|g| g.borrow_mut().take());
    if let (Some(_), Some(why)) = (&gray, why) {
        log(&format!("the gray screen behind a power window went: {why}"));
    }
    // (dropped here, nothing borrowed: its window is destroyed)
    drop(gray);
}

/// Whether a gray screen is up (tests and the watchdog's log).
#[cfg(test)]
fn gray_up() -> bool {
    GRAY.with(|g| g.borrow().as_ref().is_some_and(|g| !g.hwnd.is_null()))
}

/// What the watchdog decides from what it sees (`watch`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Watch {
    /// All is well (the window shows; the front is ours, or was never ours yet).
    Fine,
    /// Something is wrong, not yet for `LOST_MS`.
    Wait,
    /// The window has been gone or hidden for `LOST_MS`: the gray goes.
    Gone,
    /// Another program (or nothing: a lock screen, Ctrl+Alt+Del) has had the front for `LOST_MS`
    /// since the power window had it: the power window is cancelled.
    FrontLost,
}

/// The watchdog's rule: `shown` the power window exists and shows, `ours` the window in front is
/// one of this process's, `had_front` the power window has had the front, `lost_ms` how long
/// something has been wrong (None: it was fine at the last look).
fn watch_rule(shown: bool, ours: bool, had_front: bool, lost_ms: Option<u128>) -> Watch {
    let wrong = !shown || (had_front && !ours);
    match lost_ms {
        _ if !wrong => Watch::Fine,
        Some(ms) if ms >= LOST_MS => {
            if shown {
                Watch::FrontLost
            } else {
                Watch::Gone
            }
        }
        _ => Watch::Wait,
    }
}

/// The watchdog's look (every `WATCH_MS`) at the gray window `hwnd`.
fn watch(hwnd: HWND) {
    let Some(window) = GRAY.with(|g| g.borrow().as_ref().filter(|g| g.hwnd == hwnd).map(|g| g.window)) else {
        return;
    };
    // SAFETY: plain queries that accept any handle.
    let (shown, ours, in_front) = unsafe {
        let shown = !window.is_null() && IsWindow(window) != 0 && IsWindowVisible(window) != 0;
        let front = GetForegroundWindow();
        let mut pid = 0;
        if !front.is_null() {
            GetWindowThreadProcessId(front, &mut pid);
        }
        (shown, pid != 0 && pid == GetCurrentProcessId(), shown && front == window)
    };
    let verdict = GRAY.with(|g| {
        let mut g = g.borrow_mut();
        let g = g.as_mut().filter(|g| g.hwnd == hwnd)?;
        // (the power window itself, not any window of Bevel95's: the review of 2026-12-18, 3)
        g.had_front |= in_front;
        let lost = g.lost.map(|at| at.elapsed().as_millis());
        let verdict = watch_rule(shown, ours, g.had_front, lost);
        match verdict {
            Watch::Fine => g.lost = None,
            Watch::Wait => {
                g.lost.get_or_insert_with(Instant::now);
            }
            Watch::Gone | Watch::FrontLost => {}
        }
        Some(verdict)
    });
    match verdict {
        Some(Watch::Gone) => {
            log("the gray screen behind a power window went: its window was gone or hidden (the watchdog)");
            close();
        }
        Some(Watch::FrontLost) => {
            log("power window: another program had the front; cancelled with its gray screen (the watchdog)");
            close();
        }
        _ => {}
    }
}

/// XP's fade behind Turn off computer and Log Off Windows, measured on XP SP3 (2026-12-07): the
/// screen keeps its colors for 1.65 s after the box shows, then makes a step toward gray
/// (`toward_gray`) every 250 ms, 16 times. The timer looks at the clock every motion tick.
const FADE_DELAY: Duration = Duration::from_millis(1650);
const FADE_STEP: Duration = Duration::from_millis(250);
const FADE_STEPS: u32 = 16;
const FADE_TIMER: usize = 1;

impl Hosted for DialogHost {
    type F = SevenFramed<DialogWindow>;
    fn form(&self) -> &SevenFramed<DialogWindow> {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SevenFramed<DialogWindow> {
        &mut self.form
    }
    fn activate(part: Part) {
        activate(part);
    }
    fn closed(&mut self) {
        // The gray goes with its window, in the same place (`Gray`).
        end_gray(None);
    }
}

/// Opens a dialog (closing one that is already open).
pub fn open(kind: DialogKind) {
    open_choosing(kind, None);
}

/// Opens a dialog with Shut Down's `choice` chosen (the Vista style's power menu).
fn open_choosing(kind: DialogKind, choice: Option<ShutDownChoice>) {
    close();
    let Some((era, monitor, bar_top, style)) = with_app(|app| (app.era, app.monitor, app.bar_top_on_screen(), app.bar_style)) else {
        return;
    };
    // Under the 7 style (2026-12-16) Shut Down and Log Off are Windows 7's Shut Down Windows, with
    // that choice chosen; under the Vista style Windows Vista's (`seven_shut_down::open` takes the
    // look from the style): 2000's windows are never shown there (`bevel_core::dress`).
    let seven_like = matches!(style, bevel_core::theme::BarStyle::Seven | bevel_core::theme::BarStyle::Vista);
    if seven_like && kind != DialogKind::Run {
        use bevel_core::seven::shut_down::Choice;
        let seven = match (kind, choice) {
            (DialogKind::LogOff, _) | (_, Some(ShutDownChoice::LogOff)) => Choice::LogOff,
            (_, Some(ShutDownChoice::Restart | ShutDownChoice::RestartDos)) => Choice::Restart,
            (_, Some(ShutDownChoice::StandBy)) => Choice::Sleep,
            (_, Some(ShutDownChoice::SwitchUser)) => Choice::SwitchUser,
            _ => Choice::ShutDown,
        };
        crate::seven_shut_down::open(seven);
        return;
    }
    // Under XP's style XP's own dialogs (2026-12-04): Run in Luna's controls with XP's picture, and
    // XP's Turn off computer and Log Off Windows.
    let xp = style == bevel_core::theme::BarStyle::Xp;
    let scale = with_app(|app| app.scale).unwrap_or_default();
    let screen = Rect::new(monitor.left, monitor.top, rect_w(&monitor), rect_h(&monitor));
    // Windows 95, 98 and 2000 dimmed the screen behind Shut Down with black dots; XP turned it gray
    // behind Turn off computer and Log Off Windows.
    let dims = if xp { kind != DialogKind::Run } else { kind == DialogKind::ShutDown };
    let gray = if dims { dim_screen(screen, scale, xp) } else { None };
    let history = if kind == DialogKind::Run { history() } else { Vec::new() };
    let seven_run = seven_like && kind == DialogKind::Run;
    let mut dialog = if xp {
        Dialog::new_xp(kind)
    } else if seven_run {
        // Windows 7's own Run (its layout, picture and letters) in Windows 7's frame; under Vista the
        // same client in Vista Basic's frame with Vista's buttons (Vista's Run, measured: the same
        // places two rows higher, its box and pictures Windows 7's bytes).
        Dialog::new_seven_run()
    } else {
        Dialog::new(kind, era)
    };
    if let Some(choice) = choice {
        dialog.preselect(choice);
    }
    let mut form = DialogWindow::new(dialog, history);
    // Run's list opens above the field where it would reach past the screen's bottom edge
    // (Windows' rule, measured on the reference PCs: the screen's edge, not the taskbar's top).
    form.screen_bottom = scale.old(monitor.bottom);
    // Under the 7 style (only Run comes here then): Windows 7's frame and dialog look.
    let seven = kit::seven_glass();
    let framed = seven.is_some();
    // The power window opens owned by its gray screen (`Gray`): above it whatever is clicked.
    let place = move |w: i32, h: i32| match kind {
        // Windows 7's Run: 8 from the screen's left, 4 above the bar (the Reference PC: 8, 512 over
        // the bar's top at 728).
        DialogKind::Run if seven_run => (screen.x + scale.len(8), bar_top - h - scale.len(4)),
        // PROVISIONAL: Run opens in the lower left, above the Start button.
        DialogKind::Run => (screen.x + scale.len(12), bar_top - h - scale.len(12)),
        // Shut Down and Log Off: in the middle of the screen (Toasty Tech's screenshot).
        _ => (screen.x + (screen.w - w) / 2, screen.y + (screen.h - h) / 2),
    };
    let host = DialogHost { form: SevenFramed::new(form, seven) };
    open_over_gray(gray, |owner| kit::open_framed_over(host, framed, owner, place));
}

/// Puts the gray screen `gray` up (when there is one) and opens its power window over it (`open`,
/// given the gray window as its owner; null without a gray). A window that does not open takes its
/// gray away at once.
fn open_over_gray(gray: Option<Gray>, open: impl FnOnce(HWND) -> Option<HWND>) -> Option<HWND> {
    let owner = gray.as_ref().map_or(null_mut(), |g| g.hwnd);
    let old = GRAY.with(|g| std::mem::replace(&mut *g.borrow_mut(), gray));
    drop(old);
    let opened = open(owner);
    match opened {
        Some(window) => GRAY.with(|g| {
            if let Some(g) = g.borrow_mut().as_mut().filter(|g| g.hwnd == owner) {
                g.window = window;
            }
        }),
        None => end_gray(Some("its window could not open")),
    }
    opened
}

/// Closes the open dialog (and the dimming), and 7's or Vista's Shut Down Windows with it: another
/// dialog opening or a change of style never leaves an old Shut Down Windows open whose OK would
/// still carry out its choice (an outside review of 2026-12-16).
pub fn close() {
    kit::close::<DialogHost>();
    // (already gone with its window; here too, so that no way of closing can leave it)
    end_gray(None);
    if kit::hwnd::<crate::seven_shut_down::ShutDownHost>().is_some() {
        crate::seven_shut_down::close();
    }
}

/// A power dialog keeps its labels and button positions from when it opened.
/// The Run window is independent and may contain an unfinished command.
pub fn close_power_dialog() {
    if kit::with::<DialogHost, _>(|h| h.form.dialog.kind != DialogKind::Run) == Some(true) {
        kit::close::<DialogHost>();
    }
    // (only a power window has a gray screen)
    end_gray(None);
    if kit::hwnd::<crate::seven_shut_down::ShutDownHost>().is_some() {
        crate::seven_shut_down::close();
    }
}

/// A copy of the screen with every other pixel (counted in 1× pixels) black, shown over
/// everything, as Windows dimmed the screen behind Shut Down; under XP's style (`gray`) the copy
/// fading from its colors to gray (`fade_step`), as XP showed the screen behind Turn off computer
/// and Log Off Windows.
fn dim_screen(screen: Rect, scale: bevel_core::scale::Scale, gray: bool) -> Option<Gray> {
    let mut shot = capture(screen)?;
    let s = scale;
    let fade = gray.then(|| (Instant::now(), 0));
    if !gray {
        for y in 0..shot.height {
            for x in 0..shot.width {
                if (s.old(x) + s.old(y)) % 2 == 1 {
                    shot.pixels[(y * shot.width + x) as usize] = 0xFF00_0000;
                }
            }
        }
    }
    put_up(screen, shot, fade)
}

/// The gray window over `screen` showing `shot` (made and shown; not yet anyone's owner), with its
/// watchdog's timer and, under XP's style (`fade`), the fade's.
fn put_up(screen: Rect, shot: Framebuffer, fade: Option<(Instant, u32)>) -> Option<Gray> {
    let class = wide(DIM_CLASS);
    // SAFETY: a registered class; it never takes the front (`dim_proc`: WM_MOUSEACTIVATE).
    let hwnd = unsafe {
        CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE,
            class.as_ptr(),
            null(),
            WS_POPUP,
            screen.x,
            screen.y,
            screen.w,
            screen.h,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        )
    };
    if hwnd.is_null() {
        log_win32("CreateWindowExW(dim)");
        return None;
    }
    let gray = Gray { hwnd, shot, fade, window: null_mut(), had_front: false, lost: None };
    // SAFETY: our own window; the timers go with it.
    unsafe {
        // The watchdog first: without it the gray is not put up at all (dropped: destroyed).
        if SetTimer(hwnd, WATCH_TIMER, WATCH_MS, None) == 0 {
            log_win32("SetTimer(the gray screen's watchdog): no gray screen");
            return None;
        }
        ShowWindow(hwnd, SW_SHOWNA);
        if gray.fade.is_some() && SetTimer(hwnd, FADE_TIMER, crate::bar::MOTION_MS, None) == 0 {
            log_win32("SetTimer(the gray fade)");
        }
    }
    // Under the Monitor Lines at once (brief 102).
    crate::monitor_lines::raise();
    Some(gray)
}

/// The steps of XP's fade that are due on the dimming window `hwnd`; the timer stops after the last.
fn fade_step(hwnd: HWND) {
    let (moved, done) = GRAY.with(|g| {
        let mut g = g.borrow_mut();
        let Some(Gray { shot, fade: Some((began, made)), .. }) = g.as_mut().filter(|g| g.hwnd == hwnd) else {
            return (false, true);
        };
        let due = began.elapsed().checked_sub(FADE_DELAY).map_or(0, |t| {
            (t.as_millis() / FADE_STEP.as_millis()).min(FADE_STEPS as u128 - 1) as u32 + 1
        });
        for _ in *made..due {
            shot.pixels.iter_mut().for_each(|p| *p = toward_gray(*p));
        }
        let moved = due > *made;
        *made = due;
        (moved, due == FADE_STEPS)
    });
    // SAFETY: our own window.
    unsafe {
        if moved {
            InvalidateRect(hwnd, null(), 0);
        }
        if done {
            KillTimer(hwnd, FADE_TIMER);
        }
    }
}

/// One step of XP's fade: each of `p`'s channels keeps 213/256 of itself and takes 43/256 of the
/// pixel's gray (18, 182 and 54 256ths of red, green and blue), the sum rounded down once (since
/// 2026-12-08: each part rounded down on its own ended white at 236, XP at 239). Fitted to XP SP3's
/// screen after its 16 steps (2026-12-07, wallpaper and Paint's colors): white 239 and pure red 21,
/// 9, 9 as XP's, pure blue within 2; XP's own reckoning is not known.
fn toward_gray(p: u32) -> u32 {
    let ch = |s: u32| (p >> s) & 0xFF;
    let g = (18 * ch(16) + 182 * ch(8) + 54 * ch(0)) >> 8;
    let mix = |s: u32| (ch(s) * 213 + g * 43) >> 8;
    0xFF00_0000 | (mix(16) << 16) | (mix(8) << 8) | mix(0)
}
/// The screen's pixels, read through GDI.
fn capture(r: Rect) -> Option<Framebuffer> {
    let info = BITMAPINFO {
        bmiHeader: BITMAPINFOHEADER {
            biSize: size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: r.w,
            biHeight: -r.h,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..Default::default()
        },
        ..Default::default()
    };
    // SAFETY: a private DIB the size of the screen, released before returning; the pixels
    // are copied out while it exists.
    unsafe {
        let screen = GetDC(null_mut());
        let dc = CreateCompatibleDC(screen);
        let mut bits: *mut c_void = null_mut();
        let bitmap = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
        let out = if bitmap.is_null() || bits.is_null() {
            None
        } else {
            let old = SelectObject(dc, bitmap);
            let ok = BitBlt(dc, 0, 0, r.w, r.h, screen, r.x, r.y, SRCCOPY) != 0;
            GdiFlush();
            let pixels = std::slice::from_raw_parts(bits.cast::<u32>(), (r.w * r.h) as usize)
                .iter()
                .map(|p| p | 0xFF00_0000)
                .collect();
            SelectObject(dc, old);
            ok.then_some(Framebuffer { width: r.w, height: r.h, pixels })
        };
        if !bitmap.is_null() {
            DeleteObject(bitmap);
        }
        DeleteDC(dc);
        ReleaseDC(null_mut(), screen);
        out
    }
}

/// Carries out a button (or the title bar's close button).
fn activate(part: Part) {
    let Some(d) = kit::with::<DialogHost, _>(|h| h.form.dialog.clone()) else {
        return;
    };
    if !d.enabled(part) {
        return;
    }
    match (d.kind, part) {
        (_, Part::TitleClose | Part::Cancel | Part::No) => close(),
        (_, Part::TitleHelp | Part::Help) => launch("https://support.microsoft.com/windows"),
        // Ctrl+Shift with Enter or OK: as administrator, as today's Windows' Run box does (GitHub
        // issue 51). The box closes and Windows shows its own prompt; a failure shows Windows' own
        // message (ShellExecuteEx's), a cancelled prompt nothing.
        (DialogKind::Run, Part::Ok) if bevel_winkit::elevate::asked_by_keys() == bevel_core::elevate::Verb::Admin => {
            let text = d.text.clone();
            remember(&text);
            close();
            let spawned = bevel_winkit::worker::spawn("run as administrator", move || {
                let _ = bevel_winkit::shell::run_typed_as_admin(&text, null_mut());
            });
            if let Err(e) = spawned {
                log(&format!("Run: could not start a thread to run as administrator: {e}"));
            }
        }
        (DialogKind::Run, Part::Ok) => {
            if run_command(&d.text) {
                remember(&d.text);
                close();
            } else {
                // Each Windows' own message (titled with what was typed; nothing of it goes into the
                // log), and the Run box stays open with its text selected, as Windows left it.
                let (title, text) = dialog::run_not_found(d.xp, d.text.trim());
                kit::update::<DialogHost>(|h| h.form.select_command());
                crate::confirm_window::message(&title, &text);
            }
        }
        (DialogKind::Run, Part::Browse) => browse(),
        (DialogKind::ShutDown, Part::Ok | Part::Yes) => {
            let choice = dialog::shut_down_choices(d.era).get(d.choice).map(|c| c.0);
            close();
            if let Some(choice) = choice {
                shut_down(choice);
            }
        }
        (DialogKind::LogOff, Part::Yes) => {
            close();
            shut_down(ShutDownChoice::LogOff);
        }
        // XP's Turn off computer and Log Off Windows: a button carries out its choice at once.
        (DialogKind::ShutDown | DialogKind::LogOff, Part::Option(i)) if d.xp => {
            let choice = dialog::xp_choices(d.kind).get(i).map(|c| c.0);
            close();
            if let Some(choice) = choice {
                shut_down(choice);
            }
        }
        _ => {}
    }
}
/// Carries out an entry of the Vista style's power menu (its Start menu's arrow button). Lock and
/// Switch User both lock the session at once (today's Windows signs another account in from its lock
/// screen); Sleep is Stand by and Hibernate hibernates, at once (the session is kept). Restart, Shut
/// Down and Log Off open Windows Vista's Shut Down Windows with that choice chosen (since 2026-12-16;
/// until then 2000's windows; never a restart, a shut down or a log off from one click, the decision
/// of 2026-12-09: Vista itself did them at once).
pub fn vista_power(choice: bevel_core::seven_start::VistaPower) {
    use bevel_core::seven::shut_down::Choice;
    use bevel_core::seven_start::VistaPower;
    match choice {
        VistaPower::SwitchUser | VistaPower::Lock => shut_down(ShutDownChoice::SwitchUser),
        VistaPower::Sleep => shut_down(ShutDownChoice::StandBy),
        VistaPower::Hibernate => hibernate(),
        VistaPower::LogOff => crate::seven_shut_down::open(Choice::LogOff),
        VistaPower::Restart => crate::seven_shut_down::open(Choice::Restart),
        VistaPower::ShutDown => crate::seven_shut_down::open(Choice::ShutDown),
    }
}

/// Carries out an entry of the 7 Start menu's Shut down options (the arrow beside Shut down; the
/// person's decision of 2026-12-16): Lock and Switch user lock the session at once (as Vista's menu
/// does here), Sleep is Stand by at once and Hibernate hibernates at once (as Windows 7's menu did;
/// the session is kept); Restart and Log off open Windows 7's Shut Down Windows with that choice
/// chosen (never a restart or a log off from one click).
pub fn seven_power(choice: bevel_core::seven_start::VistaPower) {
    use bevel_core::seven::shut_down::Choice;
    use bevel_core::seven_start::VistaPower;
    match choice {
        VistaPower::SwitchUser | VistaPower::Lock => shut_down(ShutDownChoice::SwitchUser),
        VistaPower::Sleep => shut_down(ShutDownChoice::StandBy),
        VistaPower::Hibernate => hibernate(),
        VistaPower::LogOff => crate::seven_shut_down::open(Choice::LogOff),
        VistaPower::Restart => crate::seven_shut_down::open(Choice::Restart),
        VistaPower::ShutDown => crate::seven_shut_down::open(Choice::ShutDown),
    }
}

/// OK in Windows 7's Shut Down Windows: the other looks' actions (`shut_down`), Switch user as
/// Windows' lock screen.
pub fn carry_out_seven(choice: bevel_core::seven::shut_down::Choice) {
    use bevel_core::seven::shut_down::Choice;
    shut_down(match choice {
        Choice::SwitchUser => ShutDownChoice::SwitchUser,
        Choice::LogOff => ShutDownChoice::LogOff,
        Choice::Restart => ShutDownChoice::Restart,
        Choice::Sleep => ShutDownChoice::StandBy,
        Choice::Hibernate => return hibernate(),
        Choice::ShutDown => ShutDownChoice::ShutDown,
    });
}

/// Whether this PC can hibernate now, as Windows 7 asked before it listed Hibernate: the power
/// capabilities say the PC has the hibernation state (S4) and its hibernation file is there
/// (hibernation switched on). If Windows cannot say, no (Hibernate is left out).
pub fn can_hibernate() -> bool {
    use windows_sys::Win32::System::Power::{GetPwrCapabilities, SYSTEM_POWER_CAPABILITIES};
    // SAFETY: a plain structure of numbers and flags, filled by Windows.
    let mut caps: SYSTEM_POWER_CAPABILITIES = unsafe { std::mem::zeroed() };
    // SAFETY: a valid out-pointer.
    if !unsafe { GetPwrCapabilities(&mut caps) } {
        log_win32("GetPwrCapabilities");
        return false;
    }
    caps.SystemS4 && caps.HiberFilePresent
}

/// Hibernates the PC (Windows 7's Hibernate): Windows saves the session to disk and switches off;
/// the documented call, with the permission to shut down switched on first, as Stand by.
fn hibernate() {
    log("shut down dialog: Hibernate");
    enable_shutdown_privilege();
    // SAFETY: plain Win32 call.
    if !unsafe { SetSuspendState(true, false, false) } {
        log_win32("SetSuspendState (hibernate)");
    }
}

/// Locks the session (Vista's lock button): Windows' own lock screen.
pub fn lock() {
    shut_down(ShutDownChoice::SwitchUser);
}

/// Shuts down, restarts, logs off or sleeps. (Windows' own shutdown.exe does the first two,
/// so Windows asks programs with unsaved work as usual.)
fn shut_down(choice: ShutDownChoice) {
    log(&format!("shut down dialog: {choice:?}"));
    let shutdown = |args: &str| {
        // Windows' own, by its whole path: never a file of that name in the working folder.
        let system = std::env::var_os("SystemRoot").map_or_else(|| std::path::PathBuf::from("C:\\Windows"), std::path::PathBuf::from);
        let exe = wide(&system.join("System32\\shutdown.exe").to_string_lossy());
        let args = wide(args);
        let verb = wide("open");
        // SAFETY: valid null-terminated strings.
        let result = unsafe {
            windows_sys::Win32::UI::Shell::ShellExecuteW(
                null_mut(),
                verb.as_ptr(),
                exe.as_ptr(),
                args.as_ptr(),
                null(),
                SW_HIDE,
            )
        };
        if result as usize <= 32 {
            log(&format!("shutdown.exe could not start (ShellExecute error {})", result as usize));
        }
    };
    match choice {
        ShutDownChoice::ShutDown => shutdown("/s /t 0"),
        ShutDownChoice::Restart | ShutDownChoice::RestartDos => shutdown("/r /t 0"),
        // SAFETY: plain Win32 calls.
        ShutDownChoice::LogOff => unsafe {
            if ExitWindowsEx(EWX_LOGOFF, SHTDN_REASON_FLAG_PLANNED) == 0 {
                log_win32("ExitWindowsEx(log off)");
            }
        },
        // XP's Switch User: today's Windows locks the session and shows its lock screen, from which
        // another account signs in, the person's programs left running, as XP's Switch User left
        // them (Windows' own Switch user ends at the same sign-in screen).
        // SAFETY: plain Win32 call.
        ShutDownChoice::SwitchUser => unsafe {
            if windows_sys::Win32::System::Shutdown::LockWorkStation() == 0 {
                log_win32("LockWorkStation (switch user)");
            }
        },
        // SAFETY: plain Win32 call.
        ShutDownChoice::StandBy => unsafe {
            enable_shutdown_privilege();
            if !SetSuspendState(false, false, false) {
                log_win32("SetSuspendState (stand by)");
            }
        },
    }
}

/// Switches on the permission to shut down for this process. Every user has it, but switched
/// off, and SetSuspendState refuses to put the PC to sleep without it (Microsoft's docs).
fn enable_shutdown_privilege() {
    let mut token: HANDLE = null_mut();
    // SAFETY: valid out-pointers; the token handle is closed below.
    unsafe {
        if OpenProcessToken(GetCurrentProcess(), TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY, &mut token) == 0 {
            log_win32("OpenProcessToken (stand by)");
            return;
        }
        let mut privileges = TOKEN_PRIVILEGES {
            PrivilegeCount: 1,
            Privileges: [LUID_AND_ATTRIBUTES { Luid: LUID { LowPart: 0, HighPart: 0 }, Attributes: SE_PRIVILEGE_ENABLED }],
        };
        if LookupPrivilegeValueW(null(), SE_SHUTDOWN_NAME, &mut privileges.Privileges[0].Luid) == 0 {
            log_win32("LookupPrivilegeValueW (stand by)");
        } else if AdjustTokenPrivileges(token, 0, &privileges, 0, null_mut(), null_mut()) == 0 {
            log_win32("AdjustTokenPrivileges (stand by)");
        }
        CloseHandle(token);
    }
}

/// Starts what was typed in Run: a program (with arguments), a document, a folder or an
/// address, as Windows' Run box does. Returns false if Windows could not start it.
fn run_command(text: &str) -> bool {
    // The one way a typed command is started, shared with Program Manager's Run (`winkit::shell`).
    bevel_winkit::shell::run_typed(text, false)
}

#[cfg(test)]
use bevel_winkit::shell::in_folder;

fn history_path() -> std::path::PathBuf {
    data_dir().join("run-history.txt")
}

fn history() -> Vec<String> {
    bevel_winkit::state_file::read(&history_path()).text().unwrap_or_default().lines().map(str::to_string).collect()
}

/// The command goes first in the Run history (read again now; a history that cannot be read is
/// kept as it is and not saved over).
fn remember(command: &str) {
    let changed = bevel_winkit::state_file::change(&history_path(), "", |text| {
        let mut list: Vec<&str> = text.lines().collect();
        list.retain(|c| *c != command);
        list.insert(0, command);
        list.truncate(HISTORY_LEN);
        list.join("\n")
    });
    if let Err(e) = changed {
        log(&format!("could not save the Run history: {e}"));
    }
}


/// Browse...: Windows' file picker; the chosen file goes into the Run box.
fn browse() {
    let Some(owner) = kit::hwnd::<DialogHost>() else {
        return;
    };
    let filter: Vec<u16> = "Programs\0*.exe;*.com;*.bat;*.lnk\0All Files\0*.*\0\0".encode_utf16().collect();
    let mut file = [0u16; 1024];
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_HIDEREADONLY,
        ..Default::default()
    };
    // SAFETY: a fully initialized struct whose buffers outlive the call.
    if unsafe { GetOpenFileNameW(&mut ofn) } == 0 {
        return;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(0);
    let path = String::from_utf16_lossy(&file[..len]);
    let text = if path.contains(' ') { format!("\"{path}\"") } else { path };
    kit::update::<DialogHost>(|h| {
        let d = &mut h.form.dialog;
        d.caret = text.chars().count();
        d.anchor = None;
        d.text = text;
        d.focus = Part::Command;
    });
}

/// The power window the gray window `hwnd` belongs to (null: none known).
fn window_of(hwnd: HWND) -> HWND {
    // (`try_with`: a gray dropped as the thread ends is destroyed while its value is going)
    GRAY.try_with(|g| g.try_borrow().ok().and_then(|g| g.as_ref().filter(|g| g.hwnd == hwnd).map(|g| g.window))).ok().flatten().unwrap_or(null_mut())
}

/// The power window is cancelled from its gray screen (`why` for the log): as its Cancel, and the
/// gray goes with it.
fn cancel_from_gray(why: &str) {
    log(&format!("power window: cancelled ({why})"));
    close();
}

/// The gray window (`Gray`): paints, and never keeps the front: a click on it brings its power
/// window forward and does nothing else; Esc, Alt+F4 and WM_CLOSE cancel the power window.
pub unsafe extern "system" fn dim_proc(hwnd: HWND, msg: u32, wparam: WPARAM, lparam: LPARAM) -> LRESULT {
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        MA_NOACTIVATEANDEAT, WM_ACTIVATE, WM_CLOSE, WM_DESTROY, WM_DISPLAYCHANGE, WM_DPICHANGED, WM_KEYDOWN, WM_MOUSEACTIVATE,
        WM_POWERBROADCAST,
    };
    match msg {
        WM_ERASEBKGND => 1,
        WM_PAINT => {
            let mut ps = PAINTSTRUCT::default();
            // SAFETY: paired BeginPaint/EndPaint on our own window.
            let hdc = unsafe { BeginPaint(hwnd, &mut ps) };
            GRAY.with(|g| {
                if let Some(g) = g.borrow().as_ref()
                    && g.hwnd == hwnd
                {
                    blit(hdc, &g.shot, g.shot.width);
                }
            });
            // SAFETY: see above.
            unsafe { EndPaint(hwnd, &ps) };
            0
        }
        WM_TIMER if wparam == FADE_TIMER => {
            fade_step(hwnd);
            0
        }
        WM_TIMER if wparam == WATCH_TIMER => {
            watch(hwnd);
            0
        }
        // A press on the gray: it never takes the front (and never comes above its window, which it
        // owns); its power window comes forward with the keyboard, as XP's box stayed in front.
        WM_MOUSEACTIVATE => {
            let window = window_of(hwnd);
            if !window.is_null() {
                // SAFETY: our own window; a press is the person's input, so Windows lets it.
                unsafe { SetForegroundWindow(window) };
            }
            MA_NOACTIVATEANDEAT as LRESULT
        }
        // Should it ever be made active (it is no-activate), the keyboard goes back to its window.
        WM_ACTIVATE if wparam & 0xFFFF != 0 => {
            let window = window_of(hwnd);
            if !window.is_null() {
                // SAFETY: our own window.
                unsafe { SetForegroundWindow(window) };
            }
            0
        }
        WM_KEYDOWN if wparam == usize::from(VK_ESCAPE) => {
            cancel_from_gray("Esc on the gray screen");
            0
        }
        // Alt+F4 on it comes here too, and any program's WM_CLOSE: never the gray alone.
        WM_CLOSE => {
            cancel_from_gray("the gray screen was asked to close");
            0
        }
        // The screens changed (a resolution, a screen added or taken away, its size): the gray no
        // longer fits them; the PC goes to sleep.
        WM_DISPLAYCHANGE | WM_DPICHANGED => {
            cancel_from_gray("the display changed");
            0
        }
        WM_POWERBROADCAST if wparam == PBT_APMSUSPEND as usize => {
            cancel_from_gray("the PC goes to sleep");
            1
        }
        // Destroyed some other way (it never is: `Gray`'s drop does it): its value forgets it.
        WM_DESTROY => {
            // (`try_with`, `try_borrow_mut`: destroyed by `Gray`'s drop, also as the thread ends, its
            // value is already taken or going)
            let gone = GRAY
                .try_with(|g| {
                    let mut g = g.try_borrow_mut().ok()?;
                    let ours = g.as_ref().is_some_and(|g| g.hwnd == hwnd);
                    ours.then(|| g.take()).flatten()
                })
                .ok()
                .flatten();
            if let Some(mut gray) = gone {
                gray.hwnd = null_mut();
                log("the gray screen behind a power window was destroyed from outside");
            }
            0
        }
        // SAFETY: default handling.
        _ => unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) },
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// What Run types relative means the person's own folder; whole paths, addresses and
    /// Windows' places stay as typed (the second safety review of 2026-11-18, C2).
    #[test]
    fn run_finds_a_relative_name_in_the_persons_folder() {
        let home = std::path::Path::new("C:\\Users\\someone");
        assert_eq!(in_folder(home, "Documents"), home.join("Documents"));
        assert_eq!(in_folder(home, "notes\\a.txt"), home.join("notes\\a.txt"));
        for whole in ["D:\\Tools\\x.exe", "\\\\server\\share", "\\Windows", "C:x.txt", "https://example.com", "shell:startup", "::{20D04FE0-3AEA-1069-A2D8-08002B30309D}"] {
            assert_eq!(in_folder(home, whole), std::path::PathBuf::from(whole), "{whole}");
        }
    }

    /// The watchdog's rule: a window gone or hidden takes the gray away after `LOST_MS`; another
    /// program in front cancels only once the power window has had the front; all else waits.
    #[test]
    fn the_watchdog_takes_the_gray_away_after_a_moment() {
        assert_eq!(watch_rule(true, true, true, None), Watch::Fine);
        assert_eq!(watch_rule(true, false, false, Some(5000)), Watch::Fine, "never had the front: a click on the gray brings it");
        assert_eq!(watch_rule(false, true, true, None), Watch::Wait);
        assert_eq!(watch_rule(false, true, true, Some(LOST_MS - 1)), Watch::Wait);
        assert_eq!(watch_rule(false, true, true, Some(LOST_MS)), Watch::Gone);
        assert_eq!(watch_rule(false, false, false, Some(LOST_MS)), Watch::Gone);
        assert_eq!(watch_rule(true, false, true, Some(100)), Watch::Wait);
        assert_eq!(watch_rule(true, false, true, Some(LOST_MS)), Watch::FrontLost);
        assert_eq!(watch_rule(true, true, true, Some(LOST_MS * 10)), Watch::Fine);
    }

    mod on_the_host {
        use std::ptr::{null, null_mut};
        use std::time::{Duration, Instant};

        use bevel_core::fb::{Framebuffer, Rect};
        use windows_sys::Win32::Foundation::{HWND, LPARAM};
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows_sys::Win32::System::Threading::GetCurrentProcessId;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DefWindowProcW, DestroyWindow, DispatchMessageW, EnumWindows, GW_HWNDNEXT, GW_OWNER, GetClassNameW,
            GetWindow, GetWindowThreadProcessId, HWND_TOP, IsWindow, MA_NOACTIVATEANDEAT, MSG, PM_REMOVE, PeekMessageW,
            PostMessageW, RegisterClassW, SW_HIDE, SW_SHOWNA, SWP_NOACTIVATE, SWP_NOMOVE, SWP_NOSIZE, SendMessageW, SetWindowPos,
            ShowWindow, WM_CLOSE, WM_DISPLAYCHANGE, WM_KEYDOWN, WM_MOUSEACTIVATE, WM_SYSCOMMAND, SC_CLOSE, WNDCLASSW, WS_EX_TOOLWINDOW,
            WS_EX_TOPMOST, WS_POPUP,
        };

        use super::super::*;
        use crate::util::wide;

        /// Far outside every screen: nothing of the test is seen (as the tooltip's tests).
        const AWAY: i32 = -30000;

        /// This process's windows of the gray's class, shown or not: none may be left.
        fn grays_left() -> usize {
            unsafe extern "system" fn each(hwnd: HWND, count: LPARAM) -> i32 {
                let mut pid = 0;
                let mut name = [0u16; 32];
                // SAFETY: plain queries; `count` is the caller's counter, alive through the walk.
                unsafe {
                    GetWindowThreadProcessId(hwnd, &mut pid);
                    let n = GetClassNameW(hwnd, name.as_mut_ptr(), 32) as usize;
                    if pid == GetCurrentProcessId() && String::from_utf16_lossy(&name[..n]) == DIM_CLASS {
                        *(count as *mut usize) += 1;
                    }
                }
                1
            }
            let mut count = 0usize;
            // SAFETY: the callback only reads, the counter outlives the walk.
            unsafe { EnumWindows(Some(each), &mut count as *mut usize as LPARAM) };
            count
        }

        fn pump(ms: u64) {
            let end = Instant::now() + Duration::from_millis(ms);
            let mut msg = MSG::default();
            while Instant::now() < end {
                // SAFETY: this thread's own messages.
                unsafe {
                    while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                        DispatchMessageW(&msg);
                    }
                }
                std::thread::sleep(Duration::from_millis(10));
            }
        }

        /// The gray (the real window procedure, a blank picture, far away) with a stand-in power
        /// window opened over it exactly as `open_choosing` opens the real one (`open_over_gray`).
        fn gray_and_window() -> (HWND, HWND) {
            let (dim, plain) = (wide(DIM_CLASS), wide("Bevel95TestPowerWindow"));
            // SAFETY: classes of the test's own (registering twice is refused harmlessly).
            unsafe {
                let gray_class = WNDCLASSW { lpfnWndProc: Some(dim_proc), hInstance: GetModuleHandleW(null()), lpszClassName: dim.as_ptr(), ..Default::default() };
                RegisterClassW(&gray_class);
                let window_class = WNDCLASSW { lpfnWndProc: Some(DefWindowProcW), hInstance: GetModuleHandleW(null()), lpszClassName: plain.as_ptr(), ..Default::default() };
                RegisterClassW(&window_class);
            }
            let screen = Rect::new(AWAY, AWAY, 200, 150);
            let gray = put_up(screen, Framebuffer::new(200, 150, 0xFF80_8080), Some((Instant::now(), 0))).expect("the gray");
            let gray_hwnd = gray.hwnd;
            let window = open_over_gray(Some(gray), |owner| {
                // SAFETY: a window of the test's own class, owned as the kit's `ToolOver` owns it.
                let w = unsafe {
                    CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST, plain.as_ptr(), null(), WS_POPUP, AWAY + 50, AWAY + 40, 100, 60, owner, null_mut(), GetModuleHandleW(null()), null())
                };
                // SAFETY: as above.
                unsafe { ShowWindow(w, SW_SHOWNA) };
                (!w.is_null()).then_some(w)
            })
            .expect("the window");
            (gray_hwnd, window)
        }

        /// Every way the gray's window can go, or the gray be asked to go: each ends with no window
        /// of the gray's class left in this process, and a press on the gray never puts it above its
        /// window (the report of 2026-12-18; the gray was nobody's owner before and came above).
        #[test]
        fn the_gray_never_outlives_its_window() {
            assert_eq!(grays_left(), 0);
            // A press on the gray: it never takes the front, and it stays under its window even
            // when it is put on top (as a press put it before).
            let (gray, window) = gray_and_window();
            // SAFETY: plain queries and messages to the test's own windows.
            unsafe {
                assert_eq!(GetWindow(window, GW_OWNER), gray, "the power window is owned by its gray");
                assert_eq!(SendMessageW(gray, WM_MOUSEACTIVATE, window as usize, 0), MA_NOACTIVATEANDEAT as isize);
                SetWindowPos(gray, HWND_TOP, 0, 0, 0, 0, SWP_NOMOVE | SWP_NOSIZE | SWP_NOACTIVATE);
                let mut w = GetWindow(window, GW_HWNDNEXT);
                let mut below = false;
                while !w.is_null() {
                    below |= w == gray;
                    w = GetWindow(w, GW_HWNDNEXT);
                }
                assert!(below, "the gray stays below its window");
            }
            pump(300);
            assert!(gray_up(), "nothing wrong: the gray stays");
            close();
            assert_eq!(grays_left(), 0, "closed with its window");

            // The window destroyed behind the kit's back: the watchdog takes the gray away.
            let (_, window) = gray_and_window();
            // SAFETY: the test's own window.
            unsafe { DestroyWindow(window) };
            pump(LOST_MS as u64 + 600);
            assert!(!gray_up());
            assert_eq!(grays_left(), 0, "the window destroyed");

            // The window hidden: the same.
            let (_, window) = gray_and_window();
            // SAFETY: the test's own window.
            unsafe { ShowWindow(window, SW_HIDE) };
            pump(LOST_MS as u64 + 600);
            assert_eq!(grays_left(), 0, "the window hidden");
            // SAFETY: the test's own window (already gone with its owner: refused harmlessly).
            unsafe { DestroyWindow(window) };

            // WM_CLOSE (any program's), Alt+F4, Esc and a display change reaching the gray: the
            // power window is cancelled and the gray goes; its window goes with its owner.
            for (msg, wparam) in [(WM_CLOSE, 0), (WM_SYSCOMMAND, SC_CLOSE as usize), (WM_KEYDOWN, 0x1B), (WM_DISPLAYCHANGE, 32)] {
                let (gray, window) = gray_and_window();
                // SAFETY: a message to the test's own window.
                unsafe { PostMessageW(gray, msg, wparam, 0) };
                pump(200);
                assert_eq!(grays_left(), 0, "message {msg:#x}");
                // SAFETY: a plain query.
                assert_eq!(unsafe { IsWindow(window) }, 0, "its window went with it ({msg:#x})");
            }

            // The window that does not open: no gray at all.
            let gray = put_up(Rect::new(AWAY, AWAY, 50, 50), Framebuffer::new(50, 50, 0), None).expect("the gray");
            assert!(open_over_gray(Some(gray), |_| None).is_none());
            assert_eq!(grays_left(), 0, "a window that did not open");

            // About 20 times open and closed: nothing left (the windows and timers go each time).
            for _ in 0..20 {
                let _ = gray_and_window();
                close();
            }
            pump(100);
            assert_eq!(grays_left(), 0, "twenty times");
        }
    }

    /// XP's fade after its 16 steps: near what XP SP3 showed (white 239, pure red 21, 9, 9, pure
    /// blue 39, 39, 53), black stays black.
    #[test]
    fn the_fade_ends_near_xps_grays() {
        let end = |mut p: u32| {
            (0..FADE_STEPS).for_each(|_| p = toward_gray(p));
            [(p >> 16) & 0xFF, (p >> 8) & 0xFF, p & 0xFF]
        };
        let near = |p: u32, xp: [u32; 3]| end(p).iter().zip(xp).all(|(&a, b)| a.abs_diff(b) <= 2);
        // White and pure red end exactly as XP's (2026-12-08: white ended at 236 before).
        assert_eq!(end(0xFFFF_FFFF), [239, 239, 239]);
        assert_eq!(end(0xFFFF_0000), [21, 9, 9]);
        assert!(near(0xFF00_00FF, [39, 39, 53]), "{:?}", end(0xFF00_00FF));
        assert_eq!(end(0xFF00_0000), [0, 0, 0]);
    }
}
