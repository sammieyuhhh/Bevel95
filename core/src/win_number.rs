//! Windows key + a number (GitHub issue 78, 2026-12-19): the keys Windows 7 and Windows Vista gave
//! their taskbars, in those two looks as those Windows had them; in the others (3.1, 95, 98, 2000,
//! XP, whose Windows had no such keys) as an invisible convenience the person asked for (2026-12-19):
//!
//! - 95, 98, 2000 and XP: Win+1 ... Win+0 act on the task buttons in the bar's order (the order the
//!   person dragged them into; with scroll arrows or rows the whole list's, not the part shown): the
//!   button's window in front is minimized, otherwise it comes forward (restored); a grouped button
//!   brings its next window forward at each press, round its own order, and never opens its list.
//!   With Shift, Ctrl or Alt the keys stay Windows' own. Quick Launch's icons do not count.
//! - 3.1 (no taskbar): the same on the windows the Task List lists, every window its own number, in
//!   the bar's steady order (the Task List itself puts the window in front first).
//!
//! - Windows 7: Win+1 ... Win+9 and Win+0 (the tenth) act on the bar's slots in their order, pinned
//!   and running alike, across the whole bar (also when small icons page it): not running, it starts;
//!   one window, it comes forward, or is minimized when it is already in front; several windows, each
//!   press brings the next of them forward (Windows 7 showed the slot's previews and switched on the
//!   Windows key's release; Bevel95 switches at each press: PROVISIONAL). Win+Shift+number starts a
//!   new copy, Win+Ctrl+Shift+number one as administrator, Win+Ctrl+number brings the slot's last
//!   active window forward (again: the one before it), Win+Alt+number opens its Jump List.
//! - Windows Vista: Win+1 ... Win+0 start Quick Launch's icons in the band's order (its two built-in
//!   icons first, as shown); with Shift, Ctrl or Alt nothing (Vista had nothing there).
//!
//! While the bar shows, every plain Windows key + number press is taken in every look (in 7's and
//! Vista's with Shift, Ctrl or Alt too), also for a number with nothing behind it: Windows' own hidden
//! taskbar never acts on its own pinned programs behind the bar for the plain keys. (In 3.1 to XP the
//! keys with Shift, Ctrl or Alt stay Windows' own, the person's choice: Windows' hidden taskbar may act
//! on them as before.) Switched to Windows' own taskbar, the keys are Windows' again. The keyboard
//! hook's part is `decide`; the bar's is `seven`, `vista` and `buttons`.

/// Which Windows key + number presses a look takes (`Press::numbers`).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Taken {
    /// None (the bar not showing).
    #[default]
    None,
    /// Only with no other key held (3.1, 95, 98, 2000, XP).
    Plain,
    /// With Shift, Ctrl and Alt too (7, Vista).
    All,
}

impl Taken {
    /// A number for the hook's atomic, and back.
    pub fn code(self) -> u8 {
        self as u8
    }

    pub fn from_code(c: u8) -> Taken {
        match c {
            1 => Taken::Plain,
            2 => Taken::All,
            _ => Taken::None,
        }
    }
}

/// Which of the keys held with the Windows key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Mods {
    Plain,
    Shift,
    Ctrl,
    Alt,
    CtrlShift,
    /// Any other combination (Ctrl+Alt, Alt+Shift, all three): nothing.
    Other,
}

impl Mods {
    /// The keys held, as the hook read them.
    pub fn of(shift: bool, ctrl: bool, alt: bool) -> Mods {
        match (shift, ctrl, alt) {
            (false, false, false) => Mods::Plain,
            (true, false, false) => Mods::Shift,
            (false, true, false) => Mods::Ctrl,
            (false, false, true) => Mods::Alt,
            (true, true, false) => Mods::CtrlShift,
            _ => Mods::Other,
        }
    }

    /// Its bits in the message the hook posts (`pack`).
    fn bits(self) -> usize {
        match self {
            Mods::Plain => 0,
            Mods::Shift => 1,
            Mods::Ctrl => 2,
            Mods::Alt => 3,
            Mods::CtrlShift => 4,
            Mods::Other => 5,
        }
    }

    fn from_bits(bits: usize) -> Mods {
        match bits {
            0 => Mods::Plain,
            1 => Mods::Shift,
            2 => Mods::Ctrl,
            3 => Mods::Alt,
            4 => Mods::CtrlShift,
            _ => Mods::Other,
        }
    }
}

/// The slot a number key stands for: 1 the first ... 9 the ninth, 0 the tenth. `None` for a key
/// that is no number (the top row's virtual keys 0x30 to 0x39 only, as Windows 7's).
pub fn slot_of_key(vk: u32) -> Option<usize> {
    match vk {
        0x30 => Some(9),
        0x31..=0x39 => Some((vk - 0x31) as usize),
        _ => None,
    }
}

/// The hook's message to the bar: the slot and the keys held, in one number.
pub fn pack(slot: usize, mods: Mods) -> usize {
    (slot & 0xFF) | (mods.bits() << 8)
}

/// `pack`'s slot and keys again (a slot past the tenth is none).
pub fn unpack(w: usize) -> (usize, Mods) {
    (w & 0xFF, Mods::from_bits((w >> 8) & 0xFF))
}

/// One number key's event as the keyboard hook sees it.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Press {
    /// The bar shows (the hook's `ACTIVE`).
    pub active: bool,
    /// What the look takes (the bar says so on every tick).
    pub numbers: Taken,
    /// No Shift, Ctrl or Alt held with it.
    pub plain: bool,
    /// Sent by a program, not typed.
    pub injected: bool,
    /// The key's release.
    pub up: bool,
    /// A Windows key is REALLY held now (pressed while the bar showed, and down).
    pub win: bool,
    /// The key was already down before this event: an auto-repeat of a press the program in front had.
    pub was_down: bool,
    /// An earlier press of this key was taken and its release has not come yet.
    pub taken: bool,
}

/// What the hook does with a number key's event.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    /// Windows and the program in front get it untouched.
    Pass,
    /// Bevel95's: swallowed, the mask key sent (so the Windows key's release opens no Start menu),
    /// the bar told.
    Take,
    /// The repeat or the release of a taken press: swallowed, nothing else.
    Swallow,
    /// A taken mark whose release was never seen (the lock screen, an elevated window took the
    /// front): cleared, the key goes on untouched.
    Stale,
}

/// The hook's rule, as Win+E's (`keys::decide_e`): a typed, fresh press of a number key with a Windows
/// key really held, while the bar shows, is taken (with Shift, Ctrl or Alt held only where the look
/// takes those: `Taken::All`); a taken press keeps its repeats while the Windows key is held, and its
/// release always.
pub fn decide(p: Press) -> Decision {
    if p.taken {
        return match (p.up, p.win && !p.was_down) {
            (true, _) | (false, true) => Decision::Swallow,
            (false, false) => Decision::Stale,
        };
    }
    let look_takes = match p.numbers {
        Taken::None => false,
        Taken::Plain => p.plain,
        Taken::All => true,
    };
    if p.up || p.injected || p.was_down || !p.active || !look_takes || !p.win {
        return Decision::Pass;
    }
    Decision::Take
}

/// What a press does on the task buttons of 95, 98, 2000 and XP (and the Task List's windows of 3.1):
/// `button` the windows of button `slot`'s (`None`: no such button), `front` the window in front if
/// it is not minimized. One window: minimized when in front, else forward; several: the next after
/// the one in front, round the button's own order, else the button's first (its list never opens).
pub fn buttons(button: Option<&[u64]>, front: Option<u64>) -> Act {
    match button {
        None | Some([]) => Act::Nothing,
        Some([only]) if front == Some(*only) => Act::Minimize(*only),
        Some([only]) => Act::Activate(*only),
        Some(windows) => match front.and_then(|f| windows.iter().position(|&w| w == f)) {
            Some(i) => Act::Activate(windows[(i + 1) % windows.len()]),
            None => Act::Activate(windows[0]),
        },
    }
}

/// What each look takes while the bar shows (`Taken`).
pub fn numbers_for(style: crate::theme::BarStyle) -> Taken {
    use crate::theme::BarStyle;
    match style {
        BarStyle::Seven | BarStyle::Vista => Taken::All,
        BarStyle::Classic | BarStyle::Xp | BarStyle::Win31 => Taken::Plain,
    }
}

/// A Windows 7 slot as the bar sees it at the press.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Slot {
    /// Its windows in the slot's own order (as its previews list them).
    pub windows: Vec<u64>,
    /// The same windows, the most recently active first (Windows' order of the windows).
    pub recent: Vec<u64>,
    /// The window in front, if it is one of them and not minimized.
    pub front: Option<u64>,
    /// It has something to start (a pinned shortcut, or a running program's file).
    pub startable: bool,
}

/// What a Windows 7 number key does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    Nothing,
    /// The slot's program starts (its shortcut, or a new copy of its program).
    Start,
    /// The same as administrator (Windows' own prompt).
    StartAsAdmin,
    Activate(u64),
    Minimize(u64),
    /// Its Jump List opens.
    JumpList,
}

/// Windows 7's rule for the slot (`None`: no slot of that number, nothing happens).
pub fn seven(mods: Mods, slot: Option<&Slot>) -> Act {
    let Some(s) = slot else { return Act::Nothing };
    let start = if s.startable { Act::Start } else { Act::Nothing };
    match mods {
        Mods::Shift => start,
        Mods::CtrlShift if s.startable => Act::StartAsAdmin,
        Mods::Alt => Act::JumpList,
        Mods::Plain | Mods::Ctrl if s.windows.is_empty() => start,
        Mods::Plain => match s.windows.as_slice() {
            [only] if s.front == Some(*only) => Act::Minimize(*only),
            [only] => Act::Activate(*only),
            // Several: the next after the one in front, round; none in front: the last active.
            _ => match s.front.and_then(|f| s.windows.iter().position(|&w| w == f)) {
                Some(i) => Act::Activate(s.windows[(i + 1) % s.windows.len()]),
                None => s.recent.first().map_or(Act::Activate(s.windows[0]), |&w| Act::Activate(w)),
            },
        },
        // The last active; when it is the one in front, the one active before it.
        Mods::Ctrl => match s.recent.as_slice() {
            [first, second, ..] if s.front == Some(*first) => Act::Activate(*second),
            [first, ..] => Act::Activate(*first),
            [] => Act::Activate(s.windows[0]),
        },
        Mods::CtrlShift | Mods::Other => Act::Nothing,
    }
}

/// Windows Vista's rule: the band's icon to start for `slot` (`icons`: how many the band has).
pub fn vista(mods: Mods, slot: usize, icons: usize) -> Option<usize> {
    (mods == Mods::Plain && slot < icons).then_some(slot)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn fresh() -> Press {
        Press { active: true, numbers: Taken::All, plain: true, win: true, ..Press::default() }
    }

    /// Every look takes the plain keys; only 7 and Vista take them with Shift, Ctrl or Alt.
    #[test]
    fn what_each_look_takes() {
        use crate::theme::BarStyle;
        for style in [BarStyle::Classic, BarStyle::Xp, BarStyle::Win31] {
            let p = Press { numbers: numbers_for(style), ..fresh() };
            assert_eq!(decide(p), Decision::Take, "{style:?}: plain");
            assert_eq!(decide(Press { plain: false, ..p }), Decision::Pass, "{style:?}: with Shift, Ctrl or Alt: Windows' own");
        }
        for style in [BarStyle::Seven, BarStyle::Vista] {
            let p = Press { numbers: numbers_for(style), ..fresh() };
            assert_eq!(decide(p), Decision::Take, "{style:?}: plain");
            assert_eq!(decide(Press { plain: false, ..p }), Decision::Take, "{style:?}: with modifiers too");
        }
        assert_eq!(decide(Press { numbers: Taken::None, ..fresh() }), Decision::Pass);
        for t in [Taken::None, Taken::Plain, Taken::All] {
            assert_eq!(Taken::from_code(t.code()), t);
        }
    }

    /// The task buttons of 95, 98, 2000 and XP and 3.1's Task List: the four states, the group round.
    #[test]
    fn the_task_buttons() {
        assert_eq!(buttons(None, None), Act::Nothing, "no button of that number");
        assert_eq!(buttons(Some(&[]), None), Act::Nothing);
        assert_eq!(buttons(Some(&[5]), Some(5)), Act::Minimize(5), "in front: minimized");
        assert_eq!(buttons(Some(&[5]), None), Act::Activate(5), "minimized or behind: forward");
        assert_eq!(buttons(Some(&[5]), Some(9)), Act::Activate(5));
        let group = [1, 2, 3];
        assert_eq!(buttons(Some(&group), None), Act::Activate(1), "a group, none in front: its first");
        assert_eq!(buttons(Some(&group), Some(1)), Act::Activate(2), "then the next");
        assert_eq!(buttons(Some(&group), Some(3)), Act::Activate(1), "round");
    }

    #[test]
    fn keys_and_slots() {
        assert_eq!(slot_of_key(0x31), Some(0), "1 is the first");
        assert_eq!(slot_of_key(0x39), Some(8));
        assert_eq!(slot_of_key(0x30), Some(9), "0 is the tenth");
        assert_eq!(slot_of_key(0x60), None, "the number pad's 0 is not Windows 7's");
        assert_eq!(slot_of_key(0x41), None);
        for slot in 0..10 {
            for mods in [Mods::Plain, Mods::Shift, Mods::Ctrl, Mods::Alt, Mods::CtrlShift, Mods::Other] {
                assert_eq!(unpack(pack(slot, mods)), (slot, mods));
            }
        }
        assert_eq!(Mods::of(false, false, false), Mods::Plain);
        assert_eq!(Mods::of(true, true, false), Mods::CtrlShift);
        assert_eq!(Mods::of(false, true, true), Mods::Other);
        assert_eq!(Mods::of(true, true, true), Mods::Other);
    }

    /// The hook's state machine, by simulated events: a press taken, its repeats and release
    /// swallowed; every other number key event passes.
    #[test]
    fn the_hook_takes_a_press_and_keeps_its_release() {
        assert_eq!(decide(fresh()), Decision::Take);
        let taken = Press { taken: true, ..fresh() };
        assert_eq!(decide(taken), Decision::Swallow, "a repeat while the Windows key is held");
        assert_eq!(decide(Press { up: true, ..taken }), Decision::Swallow, "its release");
        assert_eq!(decide(Press { up: true, win: false, ..taken }), Decision::Swallow, "released after the Windows key");
        assert_eq!(decide(Press { up: true, active: false, numbers: Taken::None, ..taken }), Decision::Swallow, "released after the look changed");
        assert_eq!(decide(Press { up: true, ..fresh() }), Decision::Pass, "a release of a press not taken");
    }

    #[test]
    fn everything_else_passes() {
        assert_eq!(decide(Press { win: false, ..fresh() }), Decision::Pass, "a number typed");
        assert_eq!(decide(Press { injected: true, ..fresh() }), Decision::Pass, "sent by a program");
        assert_eq!(decide(Press { numbers: Taken::None, ..fresh() }), Decision::Pass, "nothing taken");
        assert_eq!(decide(Press { active: false, ..fresh() }), Decision::Pass, "the bar not showing");
        assert_eq!(decide(Press { was_down: true, ..fresh() }), Decision::Pass, "a number already held before the Windows key");
    }

    #[test]
    fn a_stale_mark_lets_the_next_number_through() {
        let taken = Press { taken: true, ..fresh() };
        assert_eq!(decide(Press { win: false, ..taken }), Decision::Stale, "a plain 1 after a lost release");
        assert_eq!(decide(Press { was_down: true, ..taken }), Decision::Stale);
    }

    fn slot(windows: &[u64], recent: &[u64], front: Option<u64>) -> Slot {
        Slot { windows: windows.to_vec(), recent: recent.to_vec(), front, startable: true }
    }

    /// The four states of a slot with the plain key.
    #[test]
    fn windows_sevens_four_states() {
        assert_eq!(seven(Mods::Plain, Some(&slot(&[], &[], None))), Act::Start, "not running: it starts");
        assert_eq!(seven(Mods::Plain, Some(&Slot { startable: false, ..slot(&[], &[], None) })), Act::Nothing);
        assert_eq!(seven(Mods::Plain, Some(&slot(&[7], &[7], Some(7)))), Act::Minimize(7), "its one window in front: minimized");
        assert_eq!(seven(Mods::Plain, Some(&slot(&[7], &[7], None))), Act::Activate(7), "minimized or behind: forward");
        // Several: the last active first, then round the slot's order at each press.
        let s = slot(&[1, 2, 3], &[2, 3, 1], None);
        assert_eq!(seven(Mods::Plain, Some(&s)), Act::Activate(2));
        assert_eq!(seven(Mods::Plain, Some(&Slot { front: Some(2), ..s.clone() })), Act::Activate(3));
        assert_eq!(seven(Mods::Plain, Some(&Slot { front: Some(3), ..s.clone() })), Act::Activate(1), "round");
    }

    #[test]
    fn with_shift_ctrl_and_alt() {
        let s = slot(&[1, 2], &[2, 1], Some(2));
        assert_eq!(seven(Mods::Shift, Some(&s)), Act::Start, "a new copy");
        assert_eq!(seven(Mods::CtrlShift, Some(&s)), Act::StartAsAdmin);
        assert_eq!(seven(Mods::Alt, Some(&s)), Act::JumpList);
        assert_eq!(seven(Mods::Alt, Some(&slot(&[], &[], None))), Act::JumpList, "a pinned program has its list too");
        assert_eq!(seven(Mods::Ctrl, Some(&s)), Act::Activate(1), "the last active is in front: the one before");
        assert_eq!(seven(Mods::Ctrl, Some(&Slot { front: None, ..s.clone() })), Act::Activate(2), "the last active");
        assert_eq!(seven(Mods::Ctrl, Some(&slot(&[], &[], None))), Act::Start);
        assert_eq!(seven(Mods::Other, Some(&s)), Act::Nothing);
        assert_eq!(seven(Mods::CtrlShift, Some(&Slot { startable: false, ..s })), Act::Nothing);
    }

    /// A number with no slot (fewer than ten, or past the bar's last) does nothing; the hook took the
    /// key all the same (`decide` does not know the slots).
    #[test]
    fn an_empty_number_does_nothing_and_is_still_taken() {
        assert_eq!(seven(Mods::Plain, None), Act::Nothing);
        assert_eq!(decide(fresh()), Decision::Take);
        assert_eq!(vista(Mods::Plain, 9, 4), None);
    }

    #[test]
    fn vistas_quick_launch() {
        assert_eq!(vista(Mods::Plain, 0, 5), Some(0), "the first icon (Show desktop)");
        assert_eq!(vista(Mods::Plain, 4, 5), Some(4));
        assert_eq!(vista(Mods::Plain, 9, 12), Some(9), "0 is the tenth");
        for mods in [Mods::Shift, Mods::Ctrl, Mods::Alt, Mods::CtrlShift, Mods::Other] {
            assert_eq!(vista(mods, 0, 5), None, "{mods:?}: Vista had nothing");
        }
    }
}
