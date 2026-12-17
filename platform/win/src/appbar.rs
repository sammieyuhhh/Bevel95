//! Reserving the bottom of the screen the official way: an "appbar" (SHAppBarMessage), so
//! maximized windows stop above the bar, as they do with the real taskbar.
//!
//! Every SHAppBarMessage is a SendMessage to the first "Shell_TrayWnd" Windows finds (Bevel95's
//! stand-in, Explorer's taskbar, another program's), with no time limit of its own. So each call
//! here is made only right after that window answered; one that does not answer is not called, the
//! call is OWED (`owed`), and the bar's tick makes it again once the window answers
//! (`bar::settle_owed`; an outside review of 2026-12-12, fifth round, item 4: the strip given back
//! on the switch to Windows' taskbar, the reservation at the start and on the way back, and the
//! moves while the bar runs could each hold the bar's thread for as long as Explorer stalled).
//!
//! The proof before a reservation (ABM_NEW, ABM_QUERYPOS, ABM_SETPOS) or the strip given back
//! (ABM_REMOVE) is the restore's (`RESTORE_WAITS`: Windows' hung count at once, then a WM_NULL
//! within 1 s for a stand-in, 5 s for Explorer): those calls are made when Explorer is busy (auto-hide
//! just switched, a sign-in, a restart), and a reservation skipped at the start or on the way back
//! was asked again only through the stand-in, which after an ABM_REMOVE left the whole screen as the
//! work area (the 3.1 strip, 2026-12-10). Only the move's call (ABM_WINDOWPOSCHANGED, many and never
//! owed) keeps a look's 200 ms (`LOOK_WAITS`; the sixth round, item 1). A thread silent for 5 s is
//! counted as hung by Windows, so after one proof run out the next ones return at once.
//!
//! The reservation (ABM_NEW, and ABM_QUERYPOS with ABM_SETPOS as one pair after one proof) goes to
//! Explorer's own taskbar window, the notification area's stand-in stepped behind it for the moment
//! (`to_explorer`, `tray::step_aside`): passed on by the stand-in, a reservation made in Bevel95's own
//! process never took, so every change of the bar's height left the old strip in force, the look at
//! the work area gave the strip back and asked for it again, and for that moment the work area was
//! the whole screen and maximized windows grew over the bar (the person's report of 2026-12-15). A
//! change of height is now the pair alone on the registration Windows has (`reserve`).
//!
//! The stand-in steps aside only for the calls themselves, and only when they are needed (a review
//! of 2026-12-15, item 2): Explorer's own taskbar window is proven to answer BEFORE it steps aside
//! (`explorer::own_taskbar_answers`, up to 5 s), and `reserve` sends the pair only when the strip
//! asked for differs from the one last sent and taken, something is owed, or the caller asks afresh
//! (`reposition_anew`, the look's Reassert). Every moment aside lets programs' icon messages go to
//! Explorer's hidden taskbar and the bar wait on Explorer: `reposition` runs at every
//! WM_SETTINGCHANGE, ABN_POSCHANGED, change of colours and of the look's details, and those with
//! nothing changed send nothing now (as 0.2.0's never took).

use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};

use bevel_core::taskbar_record::{LOOK_WAITS, RESTORE_WAITS, Waits};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::Shell::{
    ABE_BOTTOM, ABM_NEW, ABM_QUERYPOS, ABM_REMOVE, ABM_SETPOS, ABM_WINDOWPOSCHANGED, APPBARDATA, SHAppBarMessage,
};

fn data(hwnd: HWND) -> APPBARDATA {
    APPBARDATA { cbSize: size_of::<APPBARDATA>() as u32, hWnd: hwnd, ..Default::default() }
}

/// What a call skipped for want of an answer left to do (the sixth round, item 3: one flag served
/// both, and a later call that succeeded never cleared it). The latest wish wins: the strip given
/// back (sent) leaves nothing owed, also a reservation (the bar no longer wants one); a reservation
/// made whole (registered, then placed) leaves nothing owed, also a strip to give back (the bar wants
/// it again).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Owed {
    Nothing,
    /// ABM_NEW, ABM_QUERYPOS or ABM_SETPOS skipped: the reservation is to be asked again.
    Reservation,
    /// ABM_REMOVE skipped: the strip is to be given back.
    GiveBack,
}

static OWED: AtomicU8 = AtomicU8::new(0);
/// ABM_NEW went out since the last ABM_REMOVE (a skipped ABM_NEW makes it unknown: false), so that a
/// placing alone does not count as a whole reservation.
static REGISTERED: AtomicBool = AtomicBool::new(false);
/// The skip was logged in this run (once).
static SKIP_SAID: AtomicBool = AtomicBool::new(false);

fn set_owed(owed: Owed) {
    OWED.store(owed as u8, Ordering::SeqCst);
}

/// What is owed now (`bar::settle_owed`).
pub fn owed_now() -> Owed {
    match OWED.load(Ordering::SeqCst) {
        1 => Owed::Reservation,
        2 => Owed::GiveBack,
        _ => Owed::Nothing,
    }
}

/// Whether a call skipped for want of an answer is still to be made (`bar::settle_owed`).
pub fn owed() -> bool {
    owed_now() != Owed::Nothing
}

/// What a reservation asked for: the screen, the edge and the strip (screen pixels).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Asked {
    monitor: [i32; 4],
    edge: u32,
    strip: [i32; 4],
}

fn corners(r: RECT) -> [i32; 4] {
    [r.left, r.top, r.right, r.bottom]
}

fn rect_of(c: [i32; 4]) -> RECT {
    RECT { left: c[0], top: c[1], right: c[2], bottom: c[3] }
}

thread_local! {
    /// The strip last sent AND taken (both calls of the pair answered, the bar registered), and where
    /// Windows put the window (`reserve` sends nothing while it is asked for again unchanged).
    static TAKEN: std::cell::Cell<Option<(Asked, [i32; 4])>> = const { std::cell::Cell::new(None) };
    /// The strip whose pair is on its way now: the work area's WM_SETTINGCHANGE arrives during the
    /// pair's ABM_SETPOS, and the bar places itself again inside it.
    static IN_FLIGHT: std::cell::Cell<Option<Asked>> = const { std::cell::Cell::new(None) };
}

/// The tests start from nothing owed, nothing registered and nothing taken.
#[cfg(test)]
fn clear_owed() {
    REGISTERED.store(false, Ordering::SeqCst);
    set_owed(Owed::Nothing);
    TAKEN.with(|t| t.set(None));
    IN_FLIGHT.with(|t| t.set(None));
}

/// The strip went back (ABM_REMOVE sent): nothing is owed, no registration is known, no strip taken.
fn given_back() {
    REGISTERED.store(false, Ordering::SeqCst);
    set_owed(Owed::Nothing);
    TAKEN.with(|t| t.set(None));
}

/// What this module asks of Windows: the probes, the call, and the notification area's stand-in
/// stepping behind Explorer's taskbar window and back (the tests put their own in place).
#[derive(Clone, Copy)]
struct Shell {
    /// The first taskbar window (as SHAppBarMessage finds it) answers within the waits.
    answers: fn(Waits) -> bool,
    /// Explorer's own taskbar window answers within the waits; None when there is none
    /// (`explorer::own_taskbar_answers`).
    explorer: fn(Waits) -> Option<bool>,
    send: fn(u32, &mut APPBARDATA) -> usize,
    /// True when the first taskbar window is not Bevel95's stand-in now (`tray::step_aside`).
    aside: fn() -> bool,
    back: fn(),
}

fn windows_answers(waits: Waits) -> bool {
    crate::explorer::first_window_answers_within(waits)
}

fn windows_send(message: u32, abd: &mut APPBARDATA) -> usize {
    // SAFETY: a correctly sized APPBARDATA.
    unsafe { SHAppBarMessage(message, abd) }
}

const WINDOWS: Shell = Shell {
    answers: windows_answers,
    explorer: crate::explorer::own_taskbar_answers,
    send: windows_send,
    aside: crate::tray::step_aside,
    back: crate::tray::step_back,
};

thread_local! {
    static SHELL: std::cell::Cell<Shell> = const { std::cell::Cell::new(WINDOWS) };
}

/// The stand-in could not step aside was logged in this run.
static ASIDE_SAID: AtomicBool = AtomicBool::new(false);
/// No Explorer taskbar window to reach was logged in this run.
static ABSENT_SAID: AtomicBool = AtomicBool::new(false);

/// The skip of a call for want of an answer, logged once a run.
fn say_skipped(what: &str, owes: bool) {
    // True on every path that comes here: an owed call is asked again by the bar's tick while it
    // runs (`bar::settle_owed`); the give-back paths at the end never come here (`remove_proven`).
    if !SKIP_SAID.swap(true, Ordering::SeqCst) {
        let again = if owes { "it is asked again once it answers" } else { "the next move tells it" };
        crate::log::log(&format!("appbar: Windows' taskbar did not answer in time; {what} is not asked of it now ({again})"));
    }
}

/// `calls` made with the notification area's stand-in behind Explorer's taskbar window, so that the
/// bar's reservation reaches Explorer itself (`tray::step_aside`: passed on by the stand-in, a
/// reservation made in Bevel95's own process never took, 2026-12-15); the stand-in first again
/// afterwards whatever happened. Explorer's own taskbar window is proven to answer FIRST, with the
/// stand-in still in front (the restore's waits: up to 5 s), so the stand-in is aside only for the
/// calls (a review of 2026-12-15, item 2). Not proven, or the stand-in could not step aside: nothing
/// is sent and the reservation is owed (the tick asks it again with the stand-in down:
/// `bar::settle_owed`). No Explorer taskbar window at all (Explorer ended or restarting): nothing to
/// reach, so nothing is sent, nothing stands aside and no reservation is owed (owed, the tick would
/// stop and restart the stand-in for it, clearing the icons, at every placing meanwhile); Explorer's
/// TaskbarCreated makes the reservation once it is back (item 3).
fn to_explorer<R>(shell: Shell, calls: impl FnOnce() -> R) -> Option<R> {
    match (shell.explorer)(RESTORE_WAITS) {
        Some(true) => {}
        Some(false) => {
            set_owed(Owed::Reservation);
            say_skipped("the bar's reservation", true);
            return None;
        }
        None => {
            if owed_now() == Owed::Reservation {
                set_owed(Owed::Nothing);
            }
            if !ABSENT_SAID.swap(true, Ordering::SeqCst) {
                crate::log::log("appbar: Windows' taskbar window is not there; the bar's reservation waits for it to come back");
            }
            return None;
        }
    }
    if !(shell.aside)() {
        (shell.back)();
        set_owed(Owed::Reservation);
        if !ASIDE_SAID.swap(true, Ordering::SeqCst) {
            crate::log::log("appbar: the notification area's stand-in could not step behind Windows' taskbar window; the bar's reservation is asked again soon");
        }
        return None;
    }
    let answer = calls();
    (shell.back)();
    Some(answer)
}

/// `message` sent only right after the first taskbar window answered; None (and `owes` owed, when
/// given) when it did not. An owed call is proven with the restore's waits, a move's with a look's
/// (see the top of this file).
fn send(message: u32, abd: &mut APPBARDATA, what: &str, owes: Option<Owed>) -> Option<usize> {
    let shell = SHELL.with(std::cell::Cell::get);
    if !(shell.answers)(if owes.is_some() { RESTORE_WAITS } else { LOOK_WAITS }) {
        if let Some(owed) = owes {
            set_owed(owed);
        }
        say_skipped(what, owes.is_some());
        return None;
    }
    Some((shell.send)(message, abd))
}

/// Registers `hwnd` as an appbar; the shell will send it `callback` messages. False if it
/// was already registered, or when Explorer's taskbar window did not answer (then owed).
pub fn register(hwnd: HWND, callback: u32) -> bool {
    let mut abd = data(hwnd);
    abd.uCallbackMessage = callback;
    let shell = SHELL.with(std::cell::Cell::get);
    let sent = to_explorer(shell, || (shell.send)(ABM_NEW, &mut abd));
    let Some(answer) = sent else {
        REGISTERED.store(false, Ordering::SeqCst);
        return false;
    };
    // Registered (FALSE: it already was). A strip owed back is not wanted any more; an owed
    // reservation stays owed until the placing goes out. Newly registered: Windows holds no strip of
    // the bar's, whatever was taken before.
    REGISTERED.store(true, Ordering::SeqCst);
    if owed_now() == Owed::GiveBack {
        set_owed(Owed::Nothing);
    }
    if answer != 0 {
        TAKEN.with(|t| t.set(None));
    }
    answer != 0
}

/// Gives the reserved space back: true when it was asked of Windows (harmless if `hwnd` is not
/// registered, or no longer exists: that is how the watchdog cleans up after a killed bar); false
/// when the first taskbar window did not answer (then owed).
pub fn remove(hwnd: HWND) -> bool {
    let mut abd = data(hwnd);
    let sent = send(ABM_REMOVE, &mut abd, "giving the bar's strip back", Some(Owed::GiveBack)).is_some();
    if sent {
        given_back();
    }
    sent
}

/// Gives the reserved space back right after the CALLER proved the first taskbar window answers (the
/// give-back's `answers`: `explorer::first_window_answers`, 5 s for Explorer): no probe of its own.
/// The bar's end, the could-not-start box and the panic hook use it (the sixth round, item 2: a
/// second, 200 ms probe right after `show_trays` had made Explorer busy skipped ABM_REMOVE at Exit,
/// with nothing left to ask it again).
pub fn remove_proven(hwnd: HWND) {
    let mut abd = data(hwnd);
    let shell = SHELL.with(std::cell::Cell::get);
    let _ = (shell.send)(ABM_REMOVE, &mut abd);
    given_back();
}

/// The bar's strip `height` pixels tall at the bottom of `monitor`, reserved in one step: registered
/// first only when it is not (`REGISTERED`: the start, after the strip was given back), then
/// `place`. A change of the bar's height is ABM_QUERYPOS and ABM_SETPOS on the registration Windows
/// has, never the strip given back and asked for again (2026-12-15: giving it back made the work area
/// the whole screen for a moment, and maximized windows grew over the bar). Returns where the window
/// goes.
///
/// Sent only when needed (a review of 2026-12-15, item 2): the strip asked for (screen, edge,
/// rectangle) differs from the one last sent and taken, or something is owed, or the bar is not
/// registered, or the caller asks `afresh` (`bar::reposition_anew`, the look's Reassert). Otherwise
/// nothing is sent and the window goes where Windows put it then; while the same strip's pair is on
/// its way (the work area's WM_SETTINGCHANGE inside its ABM_SETPOS), to the strip asked for.
pub fn reserve(hwnd: HWND, callback: u32, monitor: RECT, height: i32, afresh: bool) -> RECT {
    let registered = REGISTERED.load(Ordering::SeqCst);
    if !afresh && registered && !owed() {
        let asked = asked_for(monitor, height);
        if let Some((_, got)) = TAKEN.with(std::cell::Cell::get).filter(|(taken, _)| *taken == asked) {
            return rect_of(got);
        }
        if IN_FLIGHT.with(std::cell::Cell::get) == Some(asked) {
            return rect_of(asked.strip);
        }
    }
    if !registered {
        register(hwnd, callback);
    }
    place(hwnd, monitor, height)
}

/// Windows told the bar that the appbars' places changed (ABN_POSCHANGED: another program's appbar
/// came, went or moved, or Windows' taskbar changed): whether the bar's strip is asked of Windows
/// afresh (`reserve`'s `afresh`). Always, except inside the bar's own pair (`IN_FLIGHT`), where the
/// notice is its own reservation's. An outside review of 2026-12-16: placed by the strip last taken,
/// a bar moved up by a dock below it stayed up after the dock went (nothing asked, and the look at
/// the work area leaves a bar above the screen's bottom alone).
pub fn asked_afresh_on_notice() -> bool {
    IN_FLIGHT.with(std::cell::Cell::get).is_none()
}

/// A notice that asks the strip afresh (`asked_afresh_on_notice`) heard since the bar's last tick.
static NOTICE_OWED: AtomicBool = AtomicBool::new(false);

/// Windows' ABN_POSCHANGED heard: the strip is asked afresh ONCE at the bar's next tick (`take_notice`),
/// however many notices come meanwhile (Windows sends a burst of them as its own taskbar hides at the
/// bar's start: one pair each made nine moments aside in a quarter of a second, 2026-12-16); none for
/// the bar's own pair's notice.
pub fn noticed() {
    if asked_afresh_on_notice() {
        NOTICE_OWED.store(true, Ordering::SeqCst);
    }
}

/// Whether a notice asked the strip afresh since the last call (`noticed`); cleared by asking.
pub fn take_notice() -> bool {
    NOTICE_OWED.swap(false, Ordering::SeqCst)
}

/// The strip `height` pixels tall at the bottom of `monitor`, as asked of Windows.
fn asked_for(monitor: RECT, height: i32) -> Asked {
    let edges = bevel_core::start_failure::Edges { left: monitor.left, top: monitor.top, right: monitor.right, bottom: monitor.bottom };
    let s = bevel_core::bar_place::strip(edges, height);
    Asked { monitor: corners(monitor), edge: ABE_BOTTOM, strip: [s.left, s.top, s.right, s.bottom] }
}

/// Reserves a strip `height` pixels tall along the bottom of `monitor` and returns where the
/// window should go. The shell may move the strip up (e.g. above another appbar) but only
/// fixes its bottom edge, so the top is recomputed from it, as ManagedShell does. The strip is
/// `bevel_core::bar_place::strip`'s, the one computation for the request and the window; whether
/// Windows really took it is looked at afterwards (`bar::check_place`). ABM_QUERYPOS and ABM_SETPOS
/// go as a pair, to Explorer itself (`to_explorer`), after ONE proof made before the stand-in steps
/// aside: never a query without its setting. When Explorer's taskbar window does not answer or the
/// stand-in cannot step aside, neither goes out (Windows keeps the strip it has), the pair is owed,
/// and the strip asked for is returned.
pub fn place(hwnd: HWND, monitor: RECT, height: i32) -> RECT {
    let mut abd = data(hwnd);
    abd.uEdge = ABE_BOTTOM;
    let asked = asked_for(monitor, height);
    abd.rc = rect_of(asked.strip);
    let shell = SHELL.with(std::cell::Cell::get);
    // Until the pair is back, this strip is on its way (an inner placing asks it again).
    let outer = IN_FLIGHT.with(|f| f.replace(Some(asked)));
    let pair = to_explorer(shell, || {
        let queried = (shell.send)(ABM_QUERYPOS, &mut abd);
        abd.rc.top = abd.rc.bottom - height;
        let set = (shell.send)(ABM_SETPOS, &mut abd);
        (queried, set)
    });
    IN_FLIGHT.with(|f| f.set(outer));
    let Some((queried, set)) = pair else {
        TAKEN.with(|t| t.set(None));
        abd.rc.top = abd.rc.bottom - height;
        return abd.rc;
    };
    // Both went out: the reservation is whole when the bar is registered; else (its ABM_NEW skipped)
    // it is still owed. Taken when Windows answered both on a registration it has.
    let registered = REGISTERED.load(Ordering::SeqCst);
    set_owed(if registered { Owed::Nothing } else { Owed::Reservation });
    TAKEN.with(|t| t.set((registered && queried != 0 && set != 0).then_some((asked, corners(abd.rc)))));
    // Windows always answers TRUE to both; 0 comes back only when the call never reached Explorer
    // (Bevel95's stand-in passes it on with a time limit). Said once per run: the look at the work
    // area puts it right.
    if !(queried != 0 && set != 0) && !SAID.swap(true, Ordering::SeqCst) {
        crate::log::log(&format!(
            "appbar: Windows did not answer the bar's reservation (query {}, set {}); the work area is looked at again soon",
            u8::from(queried != 0),
            u8::from(set != 0)
        ));
    }
    abd.rc
}

/// The unanswered reservation was logged in this run.
static SAID: AtomicBool = AtomicBool::new(false);

/// Appbars tell the shell when they have moved (WM_WINDOWPOSCHANGED), per the docs. Not owed when
/// skipped: the next move tells it again, and the look at the work area follows the strip.
pub fn window_pos_changed(hwnd: HWND) {
    let mut abd = data(hwnd);
    let _ = send(ABM_WINDOWPOSCHANGED, &mut abd, "the bar's move", None);
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::RefCell;

    thread_local! {
        static SENT: RefCell<Vec<u32>> = const { RefCell::new(Vec::new()) };
        static ANSWERS: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
        static WAITS: RefCell<Vec<Waits>> = const { RefCell::new(Vec::new()) };
    }

    /// The owed state is the process's: the tests that read it take turns.
    static TURNS: std::sync::Mutex<()> = std::sync::Mutex::new(());

    fn turn() -> std::sync::MutexGuard<'static, ()> {
        TURNS.lock().unwrap_or_else(std::sync::PoisonError::into_inner)
    }

    fn fake_answers(waits: Waits) -> bool {
        WAITS.with(|w| w.borrow_mut().push(waits));
        ANSWERS.with(std::cell::Cell::get)
    }

    fn fake_send(message: u32, _abd: &mut APPBARDATA) -> usize {
        SENT.with(|s| s.borrow_mut().push(message));
        1
    }

    fn sent() -> Vec<u32> {
        SENT.with(|s| std::mem::take(&mut *s.borrow_mut()))
    }

    thread_local! {
        /// Everything the fake shell was asked, in order: "aside", "back", "probe", and each message.
        static EVENTS: RefCell<Vec<String>> = const { RefCell::new(Vec::new()) };
        static ASIDE_OK: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    }

    fn event(e: &str) {
        EVENTS.with(|v| v.borrow_mut().push(e.to_string()));
    }

    fn events() -> Vec<String> {
        EVENTS.with(|v| std::mem::take(&mut *v.borrow_mut()))
    }

    fn fake_aside() -> bool {
        event("aside");
        ASIDE_OK.with(std::cell::Cell::get)
    }

    fn fake_back() {
        event("back");
    }

    /// The fake shell that also notes the order of everything (`EVENTS`).
    fn noting_answers(waits: Waits) -> bool {
        event("probe");
        fake_answers(waits)
    }

    fn noting_send(message: u32, abd: &mut APPBARDATA) -> usize {
        event(match message {
            ABM_NEW => "NEW",
            ABM_REMOVE => "REMOVE",
            ABM_QUERYPOS => "QUERYPOS",
            ABM_SETPOS => "SETPOS",
            ABM_WINDOWPOSCHANGED => "WINDOWPOSCHANGED",
            _ => "other",
        });
        // The work area's WM_SETTINGCHANGE arriving inside ABM_SETPOS: the bar places itself again.
        if message == ABM_SETPOS
            && let Some((monitor, height)) = NESTED.with(|n| n.take())
        {
            let rc = reserve(abd.hWnd, 0x8000, monitor, height, false);
            NESTED_GOT.with(|g| g.set(Some(rc)));
        }
        fake_send(message, abd)
    }

    thread_local! {
        /// A placing to make inside the next ABM_SETPOS (`noting_send`), and where it put the window.
        static NESTED: std::cell::Cell<Option<(RECT, i32)>> = const { std::cell::Cell::new(None) };
        static NESTED_GOT: std::cell::Cell<Option<RECT>> = const { std::cell::Cell::new(None) };
        /// Whether Explorer's own taskbar window is there at all (`fake_explorer`).
        static EXPLORER_THERE: std::cell::Cell<bool> = const { std::cell::Cell::new(true) };
    }

    /// Explorer's own taskbar window asked (as `fake_answers`, noted as "proof").
    fn fake_explorer(waits: Waits) -> Option<bool> {
        event("proof");
        WAITS.with(|w| w.borrow_mut().push(waits));
        EXPLORER_THERE.with(std::cell::Cell::get).then(|| ANSWERS.with(std::cell::Cell::get))
    }

    const FAKE: Shell = Shell { answers: fake_answers, explorer: fake_explorer, send: fake_send, aside: fake_aside, back: fake_back };
    const NOTING: Shell = Shell { answers: noting_answers, explorer: fake_explorer, send: noting_send, aside: fake_aside, back: fake_back };

    /// The person's report of 2026-12-15 ("Something is wrong with 7"): a change of the bar's height
    /// (the classic bar 56 rows at size 2, 7's 72, size 3's 84 on a 2560x1440 screen) is ONE step:
    /// Explorer's window proven, the stand-in steps behind it, ABM_QUERYPOS and ABM_SETPOS, the
    /// stand-in first again. The strip is never given back nor registered again (ABM_REMOVE, ABM_NEW),
    /// which made the work area the whole screen for a moment. Only the first reservation registers.
    #[test]
    fn a_height_change_sends_one_setpos_pair_and_no_remove_or_new() {
        let _turn = turn();
        SHELL.with(|s| s.set(NOTING));
        ANSWERS.with(|a| a.set(true));
        ASIDE_OK.with(|a| a.set(true));
        clear_owed();
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 2560, bottom: 1440 };
        let rc = reserve(bar, 0x8000, monitor, 56, false);
        assert_eq!((rc.top, rc.bottom), (1384, 1440));
        assert_eq!(events(), ["proof", "aside", "NEW", "back", "proof", "aside", "QUERYPOS", "SETPOS", "back"], "the first: registered, then placed");
        for (height, top) in [(72, 1368), (56, 1384), (72, 1368), (84, 1356)] {
            let rc = reserve(bar, 0x8000, monitor, height, false);
            assert_eq!((rc.top, rc.bottom), (top, 1440));
            assert_eq!(events(), ["proof", "aside", "QUERYPOS", "SETPOS", "back"], "to {height}: one pair, nothing else");
            assert!(!owed());
        }
        let _ = sent();
        let _ = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        SHELL.with(|s| s.set(WINDOWS));
    }

    /// A review of 2026-12-15, item 2: `reposition` runs at every WM_SETTINGCHANGE, ABN_POSCHANGED,
    /// change of colours and of the look's details, and each pair sends the notification area's
    /// stand-in aside. Ten placings of the same strip send ONE pair (the first); a changed height
    /// sends one more; asked afresh (a new situation, the look's Reassert) or with something owed, the
    /// pair goes again. Explorer's window is proven BEFORE the stand-in steps aside, and the same
    /// strip placed again inside the pair's own ABM_SETPOS (the work area's WM_SETTINGCHANGE) sends
    /// nothing more and puts the window at the strip asked for.
    #[test]
    fn ten_identical_placings_send_one_pair_and_a_new_height_one_more() {
        let _turn = turn();
        SHELL.with(|s| s.set(NOTING));
        ANSWERS.with(|a| a.set(true));
        ASIDE_OK.with(|a| a.set(true));
        clear_owed();
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 2560, bottom: 1440 };
        let count = |e: &[String]| e.iter().filter(|x| *x == "SETPOS").count();
        let mut pairs = 0;
        for _ in 0..10 {
            let rc = reserve(bar, 0x8000, monitor, 56, false);
            assert_eq!((rc.top, rc.bottom), (1384, 1440));
            pairs += count(&events());
        }
        assert_eq!(pairs, 1, "ten identical placings: one pair");
        let rc = reserve(bar, 0x8000, monitor, 72, false);
        assert_eq!((rc.top, rc.bottom), (1368, 1440));
        let e = events();
        assert_eq!(e, ["proof", "aside", "QUERYPOS", "SETPOS", "back"], "a changed height: the proof before the aside, then the pair");
        pairs += count(&e);
        assert_eq!(pairs, 2, "a changed height: one more");
        let _ = reserve(bar, 0x8000, monitor, 72, false);
        assert!(events().is_empty(), "the same again: nothing");

        // Asked afresh: the pair again, unchanged as the strip is.
        let _ = reserve(bar, 0x8000, monitor, 72, true);
        assert_eq!(events(), ["proof", "aside", "QUERYPOS", "SETPOS", "back"]);
        // Owed (a skipped call): the pair again.
        set_owed(Owed::Reservation);
        let _ = reserve(bar, 0x8000, monitor, 72, false);
        assert_eq!(events(), ["proof", "aside", "QUERYPOS", "SETPOS", "back"]);
        assert!(!owed());
        // Another screen size: the pair again.
        let wider = RECT { right: 3840, bottom: 2160, ..monitor };
        let _ = reserve(bar, 0x8000, wider, 72, false);
        assert_eq!(events(), ["proof", "aside", "QUERYPOS", "SETPOS", "back"]);
        let _ = reserve(bar, 0x8000, wider, 72, false);
        assert!(events().is_empty());

        // The same strip asked inside its own pair's ABM_SETPOS: nothing more, the strip asked for.
        NESTED.with(|n| n.set(Some((wider, 56))));
        let _ = reserve(bar, 0x8000, wider, 56, false);
        assert_eq!(events(), ["proof", "aside", "QUERYPOS", "SETPOS", "back"], "one pair, the inner placing sends nothing");
        let inner = NESTED_GOT.with(|g| g.take()).expect("the inner placing ran");
        assert_eq!((inner.top, inner.bottom), (2104, 2160));
        // The strip given back: the next placing sends again (registered anew).
        assert!(remove(bar));
        let _ = events();
        let _ = reserve(bar, 0x8000, wider, 56, false);
        assert_eq!(events(), ["proof", "aside", "NEW", "back", "proof", "aside", "QUERYPOS", "SETPOS", "back"]);
        let _ = sent();
        let _ = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        SHELL.with(|s| s.set(WINDOWS));
    }

    thread_local! {
        /// Another program's appbar at the screen's bottom, this many rows tall (`dock_send`).
        static DOCK: std::cell::Cell<i32> = const { std::cell::Cell::new(0) };
        /// A notice heard inside the pair: whether it asked afresh, and whether it owed a tick's ask (`dock_send`).
        static NOTICE_INSIDE: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
        static NOTICE_INSIDE_OWED: std::cell::Cell<Option<bool>> = const { std::cell::Cell::new(None) };
    }

    /// The shell with another appbar below the bar: ABM_QUERYPOS moves the strip up above it, as
    /// Windows does; inside ABM_SETPOS the notice the bar hears is asked about.
    fn dock_send(message: u32, abd: &mut APPBARDATA) -> usize {
        if message == ABM_QUERYPOS {
            let dock = DOCK.with(std::cell::Cell::get);
            abd.rc.bottom -= dock;
            abd.rc.top -= dock;
        }
        if message == ABM_SETPOS {
            NOTICE_INSIDE.with(|n| n.set(Some(asked_afresh_on_notice())));
            // (heard inside the pair: owes nothing)
            let _ = take_notice();
            noticed();
            NOTICE_INSIDE_OWED.with(|n| n.set(Some(take_notice())));
        }
        noting_send(message, abd)
    }

    /// An outside review of 2026-12-16: another program's appbar (a dock 48 rows tall) at the screen's
    /// bottom when the bar reserved its strip moves the bar up above it; the dock is then removed and
    /// Windows tells the bar (ABN_POSCHANGED). Placed by the strip last taken (the fault), the bar
    /// stays up; asked afresh on the notice it comes down to the screen's bottom, one pair. A notice
    /// heard inside the bar's own pair is not asked afresh (its own reservation's callback).
    #[test]
    fn a_dock_removed_meanwhile_brings_the_bar_back_down() {
        let _turn = turn();
        SHELL.with(|s| s.set(Shell { send: dock_send, ..NOTING }));
        ANSWERS.with(|a| a.set(true));
        ASIDE_OK.with(|a| a.set(true));
        clear_owed();
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        DOCK.with(|d| d.set(48));
        let rc = reserve(bar, 0x8000, monitor, 80, false);
        assert_eq!((rc.top, rc.bottom), (952, 1032), "above the dock");
        assert_eq!(NOTICE_INSIDE.with(|n| n.take()), Some(false), "a notice inside the pair is the bar's own");
        assert_eq!(NOTICE_INSIDE_OWED.with(|n| n.take()), Some(false), "and owes nothing");
        let _ = events();
        // The dock goes; Windows tells the bar.
        DOCK.with(|d| d.set(0));
        let cached = reserve(bar, 0x8000, monitor, 80, false);
        assert_eq!((cached.top, cached.bottom), (952, 1032), "the fault: by the strip last taken, still up");
        assert!(events().is_empty(), "and nothing asked");
        assert!(asked_afresh_on_notice(), "outside the pair a notice asks afresh");
        // A burst of notices (as Windows sends them) asks once, at the bar's next tick.
        let _ = take_notice();
        for _ in 0..9 {
            noticed();
        }
        assert!(take_notice(), "owed once");
        assert!(!take_notice(), "and only once");
        let rc = reserve(bar, 0x8000, monitor, 80, true);
        assert_eq!((rc.top, rc.bottom), (1000, 1080), "down at the screen's bottom");
        assert_eq!(events(), ["proof", "aside", "QUERYPOS", "SETPOS", "back"], "one pair");
        let _ = sent();
        let _ = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        SHELL.with(|s| s.set(WINDOWS));
    }

    /// A review of 2026-12-15, item 3 (c): with no Explorer taskbar window at all (Explorer ended or
    /// restarting) there is nothing to reach: no call, no moment aside for the stand-in, and nothing
    /// owed (an owed reservation is dropped), so the tick never stops and restarts the stand-in for it.
    /// Once Explorer is back, its TaskbarCreated registers and places afresh, and every call goes out.
    #[test]
    fn with_no_explorer_window_nothing_is_sent_nor_owed() {
        let _turn = turn();
        SHELL.with(|s| s.set(NOTING));
        ANSWERS.with(|a| a.set(true));
        ASIDE_OK.with(|a| a.set(true));
        clear_owed();
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 2560, bottom: 1440 };
        let _ = reserve(bar, 0x8000, monitor, 56, false);
        let _ = events();

        EXPLORER_THERE.with(|e| e.set(false));
        set_owed(Owed::Reservation);
        let rc = reserve(bar, 0x8000, monitor, 72, false);
        assert_eq!((rc.top, rc.bottom), (1368, 1440), "the strip asked for, for the window");
        assert_eq!(events(), ["proof"], "nothing sent, the stand-in never aside");
        assert_eq!(owed_now(), Owed::Nothing, "nothing owed");
        let _ = reserve(bar, 0x8000, monitor, 72, true);
        assert_eq!(events(), ["proof"]);
        assert!(!owed());
        assert!(!register(bar, 0x8000));
        assert_eq!(events(), ["proof"]);
        assert!(!owed(), "a registration with nothing to reach is not owed either");

        // Explorer back (its TaskbarCreated): registered and placed afresh.
        EXPLORER_THERE.with(|e| e.set(true));
        assert!(register(bar, 0x8000));
        let _ = reserve(bar, 0x8000, monitor, 72, true);
        assert_eq!(events(), ["proof", "aside", "NEW", "back", "proof", "aside", "QUERYPOS", "SETPOS", "back"]);
        assert!(!owed());
        let _ = sent();
        let _ = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        SHELL.with(|s| s.set(WINDOWS));
    }

    /// A height change whose proof fails sends neither call of the pair (Windows keeps the strip it
    /// has: no query left without its setting) and owes the reservation; so does one whose stand-in
    /// could not step aside. The stand-in is first again either way. Once the taskbar answers, the
    /// next reservation sends the pair and nothing is owed.
    #[test]
    fn a_failed_probe_leaves_the_pair_owed_and_the_old_strip_in_force() {
        let _turn = turn();
        SHELL.with(|s| s.set(NOTING));
        ASIDE_OK.with(|a| a.set(true));
        ANSWERS.with(|a| a.set(true));
        clear_owed();
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 2560, bottom: 1440 };
        let _ = reserve(bar, 0x8000, monitor, 56, false);
        let _ = events();

        ANSWERS.with(|a| a.set(false));
        let rc = reserve(bar, 0x8000, monitor, 72, false);
        assert_eq!((rc.top, rc.bottom), (1368, 1440), "the strip asked for, for the window");
        assert_eq!(events(), ["proof"], "neither call of the pair went out, and the stand-in never stepped aside");
        assert_eq!(owed_now(), Owed::Reservation, "the pair owed");

        ANSWERS.with(|a| a.set(true));
        ASIDE_OK.with(|a| a.set(false));
        let _ = reserve(bar, 0x8000, monitor, 72, false);
        assert_eq!(events(), ["proof", "aside", "back"], "the stand-in could not step aside: nothing sent");
        assert_eq!(owed_now(), Owed::Reservation);

        ASIDE_OK.with(|a| a.set(true));
        let _ = reserve(bar, 0x8000, monitor, 72, false);
        assert_eq!(events(), ["proof", "aside", "QUERYPOS", "SETPOS", "back"]);
        assert_eq!(owed_now(), Owed::Nothing, "settled by the pair");
        let _ = sent();
        let _ = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        SHELL.with(|s| s.set(WINDOWS));
    }

    /// The fifth round's item 4: no SHAppBarMessage reaches a first taskbar window that did not
    /// answer just before (it would wait on it without a limit): register, remove, the placing's
    /// two calls and the move's call are each skipped then; the strip asked for is still given for
    /// the window, the call is owed (not for a move), and with an answering window every call goes
    /// out in its order. A fake shell stands in: no message reaches Windows here.
    #[test]
    fn no_appbar_call_reaches_a_taskbar_that_does_not_answer() {
        let _turn = turn();
        SHELL.with(|s| s.set(FAKE));
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };

        ANSWERS.with(|a| a.set(false));
        clear_owed();
        assert!(!remove(bar), "not given back");
        assert!(owed(), "owed");
        clear_owed();
        assert!(!register(bar, 0x8000));
        assert!(owed());
        clear_owed();
        let rc = place(bar, monitor, 30);
        assert_eq!((rc.top, rc.bottom), (1050, 1080), "the strip asked for, for the window");
        assert!(owed());
        clear_owed();
        window_pos_changed(bar);
        assert!(!owed(), "a move is not owed");
        assert!(sent().is_empty(), "nothing was sent to a taskbar that did not answer");
        let waits = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        assert_eq!(waits, [RESTORE_WAITS, RESTORE_WAITS, RESTORE_WAITS, LOOK_WAITS], "the placing stops at its first skip");

        ANSWERS.with(|a| a.set(true));
        assert!(remove(bar));
        assert!(register(bar, 0x8000));
        let _ = place(bar, monitor, 30);
        window_pos_changed(bar);
        assert_eq!(sent(), vec![ABM_REMOVE, ABM_NEW, ABM_QUERYPOS, ABM_SETPOS, ABM_WINDOWPOSCHANGED]);
        assert!(!owed());
        // The sixth round, item 1: every call but the move's proven with the restore's waits; the
        // placing's pair with one proof (2026-12-15).
        let waits = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        assert_eq!(waits, [RESTORE_WAITS, RESTORE_WAITS, RESTORE_WAITS, LOOK_WAITS]);
        let _ = events();
        SHELL.with(|s| s.set(WINDOWS));
    }

    /// The sixth round, item 2: at the give-back the caller has just proven the taskbar (5 s for
    /// Explorer); `remove_proven` sends ABM_REMOVE straight away and asks no probe of its own, so a
    /// busy moment right after `show_trays` can no longer skip it. The probe here would say no: it is
    /// never asked.
    #[test]
    fn the_strip_given_back_after_the_callers_proof_asks_no_second_probe() {
        let _turn = turn();
        SHELL.with(|s| s.set(FAKE));
        ANSWERS.with(|a| a.set(false));
        clear_owed();
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        remove_proven(bar);
        assert_eq!(sent(), vec![ABM_REMOVE]);
        assert!(WAITS.with(|w| w.borrow().is_empty()), "no probe asked");
        assert!(!owed());
        ANSWERS.with(|a| a.set(true));
        SHELL.with(|s| s.set(WINDOWS));
    }

    /// The sixth round, item 3: what is owed is the reservation or the strip given back, apart, and
    /// a later call that goes out clears it: the latest wish wins. A reservation is whole only when
    /// the bar is registered and the placing went out; a move's skip changes nothing.
    #[test]
    fn what_is_owed_is_told_apart_and_cleared_by_the_call_that_goes_out() {
        let _turn = turn();
        SHELL.with(|s| s.set(FAKE));
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        let answering = |yes: bool| ANSWERS.with(|a| a.set(yes));
        clear_owed();

        // The registration skipped: the reservation owed; registered later, still owed until placed.
        answering(false);
        register(bar, 0x8000);
        assert_eq!(owed_now(), Owed::Reservation);
        answering(true);
        register(bar, 0x8000);
        assert_eq!(owed_now(), Owed::Reservation, "registered, not yet placed");
        let _ = place(bar, monitor, 30);
        assert_eq!(owed_now(), Owed::Nothing, "the reservation whole");

        // The placing skipped after a registration: owed; then the strip given back: nothing owed
        // (the bar no longer wants a reservation).
        answering(false);
        let _ = place(bar, monitor, 30);
        assert_eq!(owed_now(), Owed::Reservation);
        window_pos_changed(bar);
        assert_eq!(owed_now(), Owed::Reservation, "a move's skip changes nothing");
        answering(true);
        assert!(remove(bar));
        assert_eq!(owed_now(), Owed::Nothing);

        // The strip given back skipped: owed back; asked again and sent: cleared.
        answering(false);
        assert!(!remove(bar));
        assert_eq!(owed_now(), Owed::GiveBack);
        answering(true);
        assert!(remove(bar));
        assert_eq!(owed_now(), Owed::Nothing);

        // Owed back, then the bar reserves again (the way back from Windows' taskbar): the
        // registration clears it.
        answering(false);
        remove(bar);
        assert_eq!(owed_now(), Owed::GiveBack);
        answering(true);
        register(bar, 0x8000);
        assert_eq!(owed_now(), Owed::Nothing);

        // A placing that goes out without the bar registered (its ABM_NEW skipped, the strip given
        // back since): still owed. remove_proven clears as remove does.
        assert!(remove(bar));
        let _ = place(bar, monitor, 30);
        assert_eq!(owed_now(), Owed::Reservation, "placed, never registered");
        remove_proven(bar);
        assert_eq!(owed_now(), Owed::Nothing);
        let _ = sent();
        let _ = WAITS.with(|w| std::mem::take(&mut *w.borrow_mut()));
        SHELL.with(|s| s.set(WINDOWS));
    }

    thread_local! {
        /// The made-up class the real probe asks in `real_probe` (never "Shell_TrayWnd").
        static CLASS: RefCell<String> = const { RefCell::new(String::new()) };
    }

    fn real_probe(waits: Waits) -> bool {
        CLASS.with(|c| crate::explorer::first_of_class_answers(&c.borrow(), waits))
    }

    /// The same real probe standing for Explorer's own window (the made-up class's window is there).
    fn real_explorer_probe(waits: Waits) -> Option<bool> {
        Some(real_probe(waits))
    }

    /// A window procedure that takes 300 ms over each WM_NULL (a busy taskbar that still answers).
    unsafe extern "system" fn slow_window(hwnd: HWND, msg: u32, wparam: usize, lparam: isize) -> isize {
        use windows_sys::Win32::UI::WindowsAndMessaging::{DefWindowProcW, WM_NULL};
        if msg == WM_NULL {
            std::thread::sleep(std::time::Duration::from_millis(300));
        }
        // SAFETY: the default handling of this test's own window.
        unsafe { DefWindowProcW(hwnd, msg, wparam, lparam) }
    }

    /// A never-shown window of `class` on a thread of its own: `pumps` whether its thread takes its
    /// messages (through `slow_window`) or never takes one. Returns the thread's id, a sender that ends
    /// a silent thread, and the thread.
    fn test_window(class: String, pumps: bool) -> (u32, std::sync::mpsc::Sender<()>, std::thread::JoinHandle<()>) {
        use crate::util::wide;
        use std::ptr::{null, null_mut};
        use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
        use windows_sys::Win32::UI::WindowsAndMessaging::{
            CreateWindowExW, DispatchMessageW, GetMessageW, MSG, PM_NOREMOVE, PeekMessageW, RegisterClassW, WNDCLASSW, WS_POPUP,
        };
        let (ready, wait) = std::sync::mpsc::channel();
        let (stop, stopped) = std::sync::mpsc::channel::<()>();
        let thread = std::thread::spawn(move || {
            let name = wide(&class);
            // SAFETY: a class of this test's own; a window never shown; the strings live through the
            // calls; the window goes with this thread.
            unsafe {
                let instance = GetModuleHandleW(null());
                let wc = WNDCLASSW { lpfnWndProc: Some(slow_window), hInstance: instance, lpszClassName: name.as_ptr(), ..Default::default() };
                RegisterClassW(&wc);
                let w = CreateWindowExW(0, name.as_ptr(), null(), WS_POPUP, 0, 0, 1, 1, null_mut(), null_mut(), instance, null());
                assert!(!w.is_null());
                let mut msg = MSG::default();
                PeekMessageW(&mut msg, null_mut(), 0, 0, PM_NOREMOVE);
                ready.send(windows_sys::Win32::System::Threading::GetCurrentThreadId()).unwrap();
                if pumps {
                    while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
                        DispatchMessageW(&msg);
                    }
                } else {
                    let _ = stopped.recv();
                }
            }
        });
        (wait.recv().unwrap(), stop, thread)
    }

    /// The sixth round, item 1, through the seam with the REAL probe on windows of made-up classes
    /// (never the taskbar; no message reaches Windows' shell: the send is the fake). A taskbar that
    /// answers after 300 ms gets the reservation and the strip given back (proven with the restore's
    /// waits), nothing is owed, and only the move's call (a look's 200 ms) is skipped. One that never
    /// answers is waited on only up to the bound (5 s for Explorer), the reservation is owed, and the
    /// placing's two calls after it cost nothing more (Windows counts the silent thread as hung by
    /// then).
    #[test]
    fn the_reservation_waits_for_a_busy_taskbar_up_to_the_bound() {
        use std::time::{Duration, Instant};
        use windows_sys::Win32::UI::WindowsAndMessaging::{PostThreadMessageW, WM_QUIT};
        let _turn = turn();
        let pid = std::process::id();
        let bar = std::ptr::dangling_mut::<std::ffi::c_void>();
        let monitor = RECT { left: 0, top: 0, right: 1920, bottom: 1080 };
        SHELL.with(|s| s.set(Shell { answers: real_probe, explorer: real_explorer_probe, send: fake_send, aside: fake_aside, back: fake_back }));
        clear_owed();

        // Busy: answers each WM_NULL after 300 ms.
        CLASS.with(|c| *c.borrow_mut() = format!("Bevel95TestSlowTray{pid}"));
        let (id, _stop, slow) = test_window(format!("Bevel95TestSlowTray{pid}"), true);
        let started = Instant::now();
        assert!(register(bar, 0x8000), "registered with a taskbar that answers after 300 ms");
        assert!(started.elapsed() >= Duration::from_millis(280), "{:?}", started.elapsed());
        assert!(!owed(), "not owed");
        let rc = place(bar, monitor, 30);
        assert_eq!((rc.top, rc.bottom), (1050, 1080));
        assert!(remove(bar));
        assert!(!owed());
        window_pos_changed(bar);
        assert!(!owed(), "a move is never owed");
        assert_eq!(sent(), vec![ABM_NEW, ABM_QUERYPOS, ABM_SETPOS, ABM_REMOVE], "the move's call skipped: a look's 200 ms is less than 300");
        // SAFETY: a message to a thread of this test.
        unsafe { PostThreadMessageW(id, WM_QUIT, 0, 0) };
        slow.join().unwrap();

        // Never answers: waited on up to Explorer's 5 s, owed.
        CLASS.with(|c| *c.borrow_mut() = format!("Bevel95TestSilentTray{pid}"));
        let (_, stop_silent, silent) = test_window(format!("Bevel95TestSilentTray{pid}"), false);
        let started = Instant::now();
        assert!(!register(bar, 0x8000));
        let took = started.elapsed();
        assert!(owed(), "owed");
        assert!(took >= Duration::from_millis(4500), "the bound waited for: {took:?}");
        let _ = place(bar, monitor, 30);
        let all = started.elapsed();
        assert!(sent().is_empty(), "nothing sent to a taskbar that never answered");
        if std::env::var_os("BEVEL95_TIMED").is_some() {
            assert!(took < Duration::from_millis(5800), "not beyond the bound: {took:?}");
            assert!(all < Duration::from_millis(7000), "the placing after it: {all:?}");
        }
        stop_silent.send(()).unwrap();
        silent.join().unwrap();
        clear_owed();
        SHELL.with(|s| s.set(WINDOWS));
    }
}
