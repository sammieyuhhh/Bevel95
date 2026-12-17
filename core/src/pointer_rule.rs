//! The look's mouse pointers: the rule that decides, at each look of the bar's tick, what is to be
//! done with the session's pointers (decisions.md, "The look's mouse pointers", "Repairs after the
//! review of 2026-12-08"). Pure: the state, what was seen and the clock go in; the next state and
//! one thing to do come out (`Action`). The Windows side (`platform/win`'s `pointers.rs`) makes only
//! the calls it is told to, and tells the rule how an apply went (`Rule::applied`).
//!
//! The one invariant: `Rule::ours` says at every moment whether the session may still carry ANY
//! pointer Bevel95 put there. Whenever Bevel95 stops being responsible for them the answer is
//! `GiveBack` (Windows loads its own again), never a silent forget: when it steps aside after its
//! pointers were replaced too often, when the person's settings keep their own, when a look's
//! pointers cannot be made (the previous look's never stay on under the new look), when the bar is
//! not the taskbar. That Windows' ARROW changed does not prove all fourteen are Windows' again
//! (another program may have replaced only the arrow): stepping aside therefore always gives back.
//!
//! Beside the rule, the session-wide mark (`Mark`, `MARK`): a global atom that says "an apply of
//! Bevel95's may have left pointers on in this session". It outlives a bar that was killed, needs no
//! file or registry, and every give-back path reloads Windows' pointers ONLY when the mark is there
//! (or the process itself knows its pointers are on): a reload when Bevel95 never put any on would
//! wipe another program's (a third-party magnifier's).

use crate::system_pointers::{Decision, Set};

/// Whose pointers at which grade (`system_pointers::grade`: the whole factor, or Windows 7's drawn
/// sharp at the size).
pub type Look = (Set, i32);

/// While the look's pointers are on, the arrow is looked at this often (milliseconds), and two
/// applies are at least this far apart.
pub const LOOK_EVERY: u64 = 1_000;
/// After Bevel95's pointers were replaced, it puts them back at most this many times within
/// `PUT_BACK_WINDOW`; at the next replacement it steps aside (the review of 2026-12-08, 3: never a
/// swap loop with another program that sets the pointers on purpose).
pub const PUT_BACKS: usize = 2;
/// Ten minutes, in milliseconds.
pub const PUT_BACK_WINDOW: u64 = 10 * 60 * 1_000;

/// Why Bevel95 stepped aside, leaving Windows' own pointers (Bevel95 Settings says so under its box).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Aside {
    /// Its pointers were replaced a third time within ten minutes.
    OtherProgram,
    /// This look's pointers could not be made, or Windows refused one of them.
    Unbuildable,
}

/// Why Windows' own pointers are loaded again (for the log).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Why {
    /// The bar is not the taskbar now (switched to Windows', the session ending, a panic).
    NotTaskbar,
    /// The person's setting or their pointer settings keep Windows' own.
    Decision(Decision),
    /// An earlier Bevel95 left its pointers on in this session (a bar that was killed).
    Leftover,
    /// Replaced a third time within ten minutes: stepped aside.
    OtherProgram,
    /// The new look's pointers could not be made: the previous look's must not stay on.
    Unbuildable,
    /// Windows refused one pointer after others were put on: all or none.
    Refused,
}

impl Why {
    pub fn words(self) -> &'static str {
        match self {
            Why::NotTaskbar => "the bar is not the taskbar now",
            Why::Decision(d) => d.word(),
            Why::Leftover => "an earlier Bevel95 left its pointers on in this session",
            Why::OtherProgram => "replaced a third time within ten minutes: Bevel95 stepped aside",
            Why::Unbuildable => "this look's pointers could not be made",
            Why::Refused => "one pointer was refused: all or none",
        }
    }
}

/// What kind of apply.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// The first apply of this look (or after a change of look, style, size or the setting).
    Fresh,
    /// Put back after they were replaced: the n-th time within ten minutes (1 or 2).
    PutBack(usize),
}

/// The one thing to do now.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Nothing,
    /// Make the look's fourteen pointers and put them on (all or none), then `Rule::applied`.
    Apply(Look, Kind),
    /// Ask Windows to load its own pointers again (`SPI_SETCURSORS`) and clear the mark.
    GiveBack(Why),
    /// Stepped aside with nothing of Bevel95's on: nothing to give back (logged once).
    Rest(Aside),
}

/// How an apply went (`Rule::applied`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// All fourteen on; the arrow's fingerprint just after (None: it could not be read).
    Done { arrow: Option<u64> },
    /// A pointer could not be made: none was handed to Windows.
    Unbuildable,
    /// Windows refused one after others were put on.
    Refused,
}

/// The arrow at this look.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Arrow {
    /// Not looked at this time (`Rule::wants_look` said no).
    NotLooked,
    /// Its fingerprint.
    Seen(u64),
    /// Looked at, but it could not be read.
    Unreadable,
}

/// What the Windows side saw at this look.
#[derive(Clone, Copy, Debug)]
pub struct Seen {
    /// The clock, in milliseconds (any fixed start).
    pub now: u64,
    /// The look the bar is in while it is the person's taskbar; None while it is not.
    pub want: Option<Look>,
    /// settings.txt's `pointers`.
    pub setting: Option<bool>,
    /// `system_pointers::decide` with the person's pointer settings as last read.
    pub decision: Decision,
    pub arrow: Arrow,
}

/// What resting belongs to: the look (style and size included) and the setting. A change of
/// either tries afresh; coming back to a look that rested earlier is a change too.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Situation {
    look: Look,
    setting: Option<bool>,
}

/// The rule's state.
#[derive(Clone, Debug, Default)]
pub struct Rule {
    /// The session may still carry pointers of Bevel95's.
    ours: bool,
    /// `ours` only because an earlier Bevel95 left them (the mark at the start).
    leftover: bool,
    /// What is on: the look and the arrow's fingerprint just after.
    on: Option<(Look, Option<u64>)>,
    /// Stepped aside, and in which situation.
    aside: Option<(Aside, Situation)>,
    /// The situation of the apply asked for last.
    trying: Option<Situation>,
    /// When Bevel95's pointers were put back after a replacement (within the window).
    put_backs: Vec<u64>,
    last_look: Option<u64>,
    last_apply: Option<u64>,
    /// Windows said it may have loaded its own pointers: look at once.
    reload: bool,
}

impl Rule {
    /// A bar's start: `leftover` when the session's mark says an earlier Bevel95 may have left its
    /// pointers on (cleared at the first step whatever this bar decides).
    pub fn new(leftover: bool) -> Rule {
        Rule { ours: leftover, leftover, ..Rule::default() }
    }

    /// The session may still carry pointers of Bevel95's.
    pub fn ours(&self) -> bool {
        self.ours
    }

    /// Stepped aside, and why (while the situation stays as it was).
    pub fn aside(&self) -> Option<Aside> {
        self.aside.map(|(a, _)| a)
    }

    /// The look whose pointers are on.
    pub fn on(&self) -> Option<Look> {
        self.on.map(|(l, _)| l)
    }

    /// Windows said something after which it may have loaded its own pointers: the arrow is looked
    /// at, at the next step.
    pub fn reloaded(&mut self) {
        self.reload = true;
    }

    /// The person's "put them back" (the box unticked and ticked again): rest ends, the count of
    /// put-backs starts afresh.
    pub fn retry(&mut self) {
        self.aside = None;
        self.put_backs.clear();
    }

    /// Whether the arrow is to be looked at now.
    pub fn wants_look(&self, now: u64) -> bool {
        self.on.is_some() && (self.reload || self.last_look.is_none_or(|t| now.saturating_sub(t) >= LOOK_EVERY))
    }

    /// Whether `arrow` shows that Bevel95's pointers were replaced (the person's settings are then
    /// read again before the step).
    pub fn replaced(&self, arrow: Arrow) -> bool {
        matches!((self.on, arrow), (Some((_, Some(fp))), Arrow::Seen(a)) if a != fp)
    }

    /// A give-back made outside `step` (Exit, Restart, switching to Windows' taskbar, the session
    /// ending, a panic): nothing of Bevel95's is on now.
    pub fn given_back(&mut self) {
        self.ours = false;
        self.leftover = false;
        self.on = None;
    }

    /// One look of the tick.
    pub fn step(&mut self, s: Seen) -> Action {
        let _ = std::mem::take(&mut self.reload);
        if s.arrow != Arrow::NotLooked {
            self.last_look = Some(s.now);
        }
        let Some(look) = s.want else { return self.give_back(Why::NotTaskbar) };
        let here = Situation { look, setting: s.setting };
        // Resting belongs to its situation: a change of look, style, size or the setting tries afresh.
        if self.aside.is_some_and(|(_, at)| at != here) {
            self.aside = None;
            self.put_backs.clear();
        }
        if !s.decision.is_on() {
            return self.give_back(Why::Decision(s.decision));
        }
        if let Some((aside, _)) = self.aside {
            // (Given back when it stepped aside; `ours` is false then.)
            return if self.ours {
                self.give_back(match aside {
                    Aside::OtherProgram => Why::OtherProgram,
                    Aside::Unbuildable => Why::Unbuildable,
                })
            } else {
                Action::Nothing
            };
        }
        let fingerprint = match self.on {
            Some((was, fp)) if was == look => fp,
            _ => {
                self.trying = Some(here);
                return Action::Apply(look, Kind::Fresh);
            }
        };
        let Arrow::Seen(arrow) = s.arrow else { return Action::Nothing };
        match fingerprint {
            // Not read just after the apply: the first reading is taken as the look's.
            None => {
                self.on = Some((look, Some(arrow)));
                return Action::Nothing;
            }
            Some(fp) if fp == arrow => return Action::Nothing,
            Some(_) => {}
        }
        // Replaced (by Windows reloading its own, or by another program). Never two applies within
        // a second: the arrow is looked at again a second later.
        if self.last_apply.is_some_and(|t| s.now.saturating_sub(t) < LOOK_EVERY) {
            return Action::Nothing;
        }
        self.put_backs.retain(|&t| s.now.saturating_sub(t) < PUT_BACK_WINDOW);
        if self.put_backs.len() >= PUT_BACKS {
            self.aside = Some((Aside::OtherProgram, here));
            return self.give_back(Why::OtherProgram);
        }
        self.put_backs.push(s.now);
        self.trying = Some(here);
        Action::Apply(look, Kind::PutBack(self.put_backs.len()))
    }

    /// How the apply asked for went; what to do next.
    pub fn applied(&mut self, outcome: Outcome, now: u64) -> Action {
        let here = self.trying.take();
        match outcome {
            Outcome::Done { arrow } => {
                self.ours = true;
                self.leftover = false;
                self.on = here.map(|h| (h.look, arrow));
                // A successful apply ends any resting.
                self.aside = None;
                self.last_apply = Some(now);
                self.last_look = Some(now);
                Action::Nothing
            }
            Outcome::Unbuildable => {
                if let Some(h) = here {
                    self.aside = Some((Aside::Unbuildable, h));
                }
                if self.ours {
                    // The previous look's (or a leftover) must not stay on under this look.
                    self.give_back(Why::Unbuildable)
                } else {
                    self.on = None;
                    Action::Rest(Aside::Unbuildable)
                }
            }
            Outcome::Refused => {
                // Some were put on before the refusal.
                self.ours = true;
                if let Some(h) = here {
                    self.aside = Some((Aside::Unbuildable, h));
                }
                self.give_back(Why::Refused)
            }
        }
    }

    fn give_back(&mut self, why: Why) -> Action {
        self.on = None;
        if !self.ours {
            return Action::Nothing;
        }
        let why = if self.leftover && matches!(why, Why::NotTaskbar | Why::Decision(_)) { Why::Leftover } else { why };
        self.ours = false;
        self.leftover = false;
        Action::GiveBack(why)
    }
}

/// The session-wide mark's name (a global atom: the table lives as long as the session).
pub const MARK: &str = "Bevel95.PointersOn";
/// At most this many deletes of the mark (an atom counts its adds; a cap against a table that does
/// not answer as it should).
pub const MARK_DELETES: usize = 16;

/// The session-wide mark (the Windows side: GlobalFindAtomW, GlobalAddAtomW, GlobalDeleteAtom).
pub trait Mark {
    fn present(&self) -> bool;
    /// Adds one reference.
    fn add(&self) -> bool;
    /// Takes one reference away.
    fn delete_one(&self) -> bool;
}

/// Before the first pointer of an apply is put on: the mark is there (added once per "on" state).
pub fn put_mark(m: &dyn Mark) -> bool {
    m.present() || m.add()
}

/// The mark taken away, every reference (at most `MARK_DELETES`). How many were taken.
pub fn clear_mark(m: &dyn Mark) -> usize {
    let mut n = 0;
    while n < MARK_DELETES && m.present() {
        if !m.delete_one() {
            break;
        }
        n += 1;
    }
    n
}

/// How a give-back went.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum GaveBack {
    /// Nothing of Bevel95's was on (no mark, not known): Windows was not asked (another program's
    /// pointers stay as they are).
    NothingOn,
    /// Windows loaded its own again; the mark is gone.
    Done,
    /// Windows refused: the mark stays, so a later give-back tries again.
    Failed,
}

/// The give-back every path shares (the bar's, `--restore`, restore-taskbar.exe in both modes):
/// Windows is asked to load its own pointers (`reload`) only when `known` (this process knows its
/// pointers are on) or the mark is there; after a reload that worked, the mark goes.
pub fn give_back_with(m: &dyn Mark, known: bool, reload: &mut dyn FnMut() -> bool) -> GaveBack {
    if !known && !m.present() {
        return GaveBack::NothingOn;
    }
    if reload() {
        clear_mark(m);
        GaveBack::Done
    } else {
        GaveBack::Failed
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};

    const A: Look = (Set::Win98, 2);
    const B: Look = (Set::Win2000, 2);

    fn seen(now: u64, want: Option<Look>, arrow: Arrow) -> Seen {
        Seen { now, want, setting: None, decision: Decision::On, arrow }
    }

    /// A rule with `look` on (applied at `now`, the arrow 7).
    fn on_at(look: Look, now: u64) -> Rule {
        let mut r = Rule::new(false);
        assert_eq!(r.step(seen(now, Some(look), Arrow::NotLooked)), Action::Apply(look, Kind::Fresh));
        assert_eq!(r.applied(Outcome::Done { arrow: Some(7) }, now), Action::Nothing);
        assert!(r.ours() && r.on() == Some(look));
        r
    }

    #[test]
    fn the_first_look_applies_and_then_rests_quiet() {
        let mut r = on_at(A, 0);
        assert!(!r.wants_look(500), "looked at once a second");
        assert!(r.wants_look(1_000));
        assert_eq!(r.step(seen(1_000, Some(A), Arrow::Seen(7))), Action::Nothing, "still ours");
        r.reloaded();
        assert!(r.wants_look(1_100), "a notification: looked at at once");
        assert_eq!(r.step(seen(1_100, Some(A), Arrow::Seen(7))), Action::Nothing);
        assert!(!r.wants_look(1_200));
        assert_eq!(r.step(seen(2_200, Some(A), Arrow::Unreadable)), Action::Nothing, "unreadable: no guess");
    }

    /// The stop rule: put back twice within ten minutes, the third time stepped aside with a reload
    /// (another program may have replaced only the arrow), no more applies until something changes.
    #[test]
    fn put_back_twice_then_step_aside_with_a_reload() {
        let mut r = on_at(A, 0);
        assert_eq!(r.step(seen(3_000, Some(A), Arrow::Seen(1))), Action::Apply(A, Kind::PutBack(1)));
        assert_eq!(r.applied(Outcome::Done { arrow: Some(7) }, 3_000), Action::Nothing);
        assert_eq!(r.step(seen(6_000, Some(A), Arrow::Seen(1))), Action::Apply(A, Kind::PutBack(2)));
        assert_eq!(r.applied(Outcome::Done { arrow: Some(7) }, 6_000), Action::Nothing);
        assert_eq!(r.step(seen(9_000, Some(A), Arrow::Seen(1))), Action::GiveBack(Why::OtherProgram));
        assert_eq!(r.aside(), Some(Aside::OtherProgram));
        assert!(!r.ours() && r.on().is_none());
        // For the rest of the run, whatever the pace: nothing, and nothing to log.
        for t in (10_000..4_000_000).step_by(997) {
            assert!(!r.wants_look(t));
            assert_eq!(r.step(seen(t, Some(A), Arrow::NotLooked)), Action::Nothing);
        }
        assert_eq!(r.aside(), Some(Aside::OtherProgram), "until the look, the setting or the person changes it");
    }

    #[test]
    fn the_window_is_ten_minutes() {
        let mut r = on_at(A, 0);
        let put_back = |r: &mut Rule, t: u64, n: usize| {
            assert_eq!(r.step(seen(t, Some(A), Arrow::Seen(1))), Action::Apply(A, Kind::PutBack(n)), "at {t}");
            r.applied(Outcome::Done { arrow: Some(7) }, t);
        };
        put_back(&mut r, 10_000, 1);
        put_back(&mut r, 20_000, 2);
        // Ten minutes after the first, it no longer counts.
        put_back(&mut r, 10_000 + PUT_BACK_WINDOW, 2);
        // One second short of ten minutes after the second: it still counts (two within the window).
        assert_eq!(
            r.step(seen(20_000 + PUT_BACK_WINDOW - 1_000, Some(A), Arrow::Seen(1))),
            Action::GiveBack(Why::OtherProgram)
        );
    }

    #[test]
    fn never_two_applies_within_a_second() {
        let mut r = on_at(A, 0);
        assert_eq!(r.step(seen(500, Some(A), Arrow::Seen(1))), Action::Nothing, "replaced 0.5 s after the apply: wait");
        assert_eq!(r.step(seen(1_000, Some(A), Arrow::Seen(1))), Action::Apply(A, Kind::PutBack(1)));
    }

    /// Resting belongs to a situation: a change of look, size or setting tries afresh; coming back
    /// to the look that rested is a change too; a successful apply ends it; the person's retry too.
    #[test]
    fn resting_belongs_to_its_situation() {
        let aside = || {
            let mut r = on_at(A, 0);
            for (t, n) in [(2_000, 1), (4_000, 2)] {
                assert_eq!(r.step(seen(t, Some(A), Arrow::Seen(1))), Action::Apply(A, Kind::PutBack(n)));
                r.applied(Outcome::Done { arrow: Some(7) }, t);
            }
            assert_eq!(r.step(seen(6_000, Some(A), Arrow::Seen(1))), Action::GiveBack(Why::OtherProgram));
            r
        };
        // Another look (or size): tried afresh.
        let mut r = aside();
        assert_eq!(r.step(seen(7_000, Some(B), Arrow::NotLooked)), Action::Apply(B, Kind::Fresh));
        assert_eq!(r.aside(), None);
        r.applied(Outcome::Done { arrow: Some(9) }, 7_000);
        // Back to A: afresh as well (not resting for ever).
        assert_eq!(r.step(seen(8_000, Some(A), Arrow::NotLooked)), Action::Apply(A, Kind::Fresh));
        // Another size of the same Windows.
        let mut r = aside();
        assert_eq!(
            r.step(seen(7_000, Some((Set::Win98, 3)), Arrow::NotLooked)),
            Action::Apply((Set::Win98, 3), Kind::Fresh)
        );
        // The setting changed (the person ticked "yes" where it was the default).
        let mut r = aside();
        let s = Seen { setting: Some(true), ..seen(7_000, Some(A), Arrow::NotLooked) };
        assert_eq!(r.step(s), Action::Apply(A, Kind::Fresh));
        // Unticked and ticked again (the setting the same as before): the person's retry.
        let mut r = aside();
        assert_eq!(r.step(seen(7_000, Some(A), Arrow::NotLooked)), Action::Nothing);
        r.retry();
        assert_eq!(r.step(seen(7_100, Some(A), Arrow::NotLooked)), Action::Apply(A, Kind::Fresh));
        r.applied(Outcome::Done { arrow: Some(7) }, 7_100);
        assert_eq!(
            r.step(seen(9_000, Some(A), Arrow::Seen(1))),
            Action::Apply(A, Kind::PutBack(1)),
            "the count starts afresh"
        );
        // Switched to Windows' taskbar and back: the same situation, still aside.
        let mut r = aside();
        assert_eq!(
            r.step(seen(7_000, None, Arrow::NotLooked)),
            Action::Nothing,
            "nothing of ours on: nothing to give back"
        );
        assert_eq!(r.step(seen(8_000, Some(A), Arrow::NotLooked)), Action::Nothing);
    }

    /// A look whose pointers cannot be made: the previous look's never stay on (given back), and
    /// that look rests (no retry every tick) until its situation changes.
    #[test]
    fn an_unbuildable_look_shows_windows_own_never_the_previous_looks() {
        let mut r = on_at(A, 0);
        assert_eq!(r.step(seen(1_000, Some(B), Arrow::NotLooked)), Action::Apply(B, Kind::Fresh));
        assert_eq!(r.applied(Outcome::Unbuildable, 1_000), Action::GiveBack(Why::Unbuildable));
        assert!(!r.ours() && r.on().is_none());
        assert_eq!(r.aside(), Some(Aside::Unbuildable));
        assert_eq!(r.step(seen(1_100, Some(B), Arrow::NotLooked)), Action::Nothing, "not tried every tick");
        // Back to A: tried afresh, and on again.
        assert_eq!(r.step(seen(2_000, Some(A), Arrow::NotLooked)), Action::Apply(A, Kind::Fresh));
        // With nothing of ours on: rest, nothing to give back.
        let mut r = Rule::new(false);
        assert_eq!(r.step(seen(0, Some(B), Arrow::NotLooked)), Action::Apply(B, Kind::Fresh));
        assert_eq!(r.applied(Outcome::Unbuildable, 0), Action::Rest(Aside::Unbuildable));
        assert!(!r.ours());
    }

    #[test]
    fn a_refusal_after_some_were_put_on_gives_back() {
        let mut r = Rule::new(false);
        assert_eq!(r.step(seen(0, Some(A), Arrow::NotLooked)), Action::Apply(A, Kind::Fresh));
        assert_eq!(r.applied(Outcome::Refused, 0), Action::GiveBack(Why::Refused));
        assert!(!r.ours());
        assert_eq!(r.aside(), Some(Aside::Unbuildable));
        assert_eq!(r.step(seen(500, Some(A), Arrow::NotLooked)), Action::Nothing);
    }

    /// The person's settings now keep Windows' own (their scheme, accessibility pointers, the
    /// setting off): given back, every time something of ours may be on.
    #[test]
    fn the_persons_settings_keeping_theirs_gives_back() {
        for d in [Decision::Off, Decision::OwnScheme, Decision::Accessibility] {
            let mut r = on_at(A, 0);
            let s = Seen { decision: d, ..seen(2_000, Some(A), Arrow::Seen(1)) };
            assert_eq!(r.step(s), Action::GiveBack(Why::Decision(d)), "{d:?}");
            assert!(!r.ours());
            assert_eq!(r.step(Seen { decision: d, ..seen(3_000, Some(A), Arrow::NotLooked) }), Action::Nothing, "once");
            // Put back by the person: on again.
            assert_eq!(r.step(seen(4_000, Some(A), Arrow::NotLooked)), Action::Apply(A, Kind::Fresh));
        }
    }

    #[test]
    fn not_the_taskbar_gives_back() {
        let mut r = on_at(A, 0);
        assert_eq!(r.step(seen(100, None, Arrow::NotLooked)), Action::GiveBack(Why::NotTaskbar));
        assert_eq!(r.step(seen(200, None, Arrow::NotLooked)), Action::Nothing);
        assert_eq!(r.step(seen(300, Some(A), Arrow::NotLooked)), Action::Apply(A, Kind::Fresh), "back with the bar");
        // A give-back made outside the rule (Exit, the session ending): applied afresh after.
        let mut r = on_at(A, 0);
        r.given_back();
        assert!(!r.ours());
        assert_eq!(
            r.step(seen(5_000, Some(A), Arrow::Seen(1))),
            Action::Apply(A, Kind::Fresh),
            "not counted as a replacement"
        );
    }

    /// Leftovers of a bar that was killed: cleared by a bar that decides off or keeps the person's,
    /// and by one that is not the taskbar; one that decides on simply puts its own over them; one
    /// whose look cannot be made gives back.
    #[test]
    fn leftovers_are_cleared_whatever_this_bar_decides() {
        for d in [Decision::Off, Decision::OwnScheme, Decision::Accessibility] {
            let mut r = Rule::new(true);
            assert!(r.ours());
            assert_eq!(
                r.step(Seen { decision: d, ..seen(0, Some(A), Arrow::NotLooked) }),
                Action::GiveBack(Why::Leftover)
            );
            assert!(!r.ours());
        }
        let mut r = Rule::new(true);
        assert_eq!(r.step(seen(0, None, Arrow::NotLooked)), Action::GiveBack(Why::Leftover));
        let mut r = Rule::new(true);
        assert_eq!(r.step(seen(0, Some(A), Arrow::NotLooked)), Action::Apply(A, Kind::Fresh));
        assert_eq!(r.applied(Outcome::Unbuildable, 0), Action::GiveBack(Why::Unbuildable));
        let mut r = Rule::new(false);
        assert_eq!(
            r.step(Seen { decision: Decision::Off, ..seen(0, Some(A), Arrow::NotLooked) }),
            Action::Nothing,
            "nothing left: Windows not asked"
        );
    }

    #[test]
    fn an_unread_fingerprint_is_taken_at_the_next_look() {
        let mut r = Rule::new(false);
        r.step(seen(0, Some(A), Arrow::NotLooked));
        r.applied(Outcome::Done { arrow: None }, 0);
        assert_eq!(r.step(seen(1_000, Some(A), Arrow::Seen(5))), Action::Nothing);
        assert!(!r.replaced(Arrow::Seen(5)) && r.replaced(Arrow::Seen(6)));
        assert_eq!(r.step(seen(2_000, Some(A), Arrow::Seen(6))), Action::Apply(A, Kind::PutBack(1)));
    }

    /// A mark of the session as the global atom table keeps it: counted adds.
    #[derive(Default)]
    struct FakeMark {
        count: Cell<u32>,
        calls: RefCell<Vec<&'static str>>,
        refuse_delete: bool,
    }

    impl Mark for FakeMark {
        fn present(&self) -> bool {
            self.count.get() > 0
        }
        fn add(&self) -> bool {
            self.calls.borrow_mut().push("add");
            self.count.set(self.count.get() + 1);
            true
        }
        fn delete_one(&self) -> bool {
            self.calls.borrow_mut().push("delete");
            if self.refuse_delete || self.count.get() == 0 {
                return false;
            }
            self.count.set(self.count.get() - 1);
            true
        }
    }

    #[test]
    fn the_mark_is_added_once_per_on_state_and_cleared_whole() {
        let m = FakeMark::default();
        assert!(put_mark(&m) && put_mark(&m) && put_mark(&m));
        assert_eq!(m.count.get(), 1, "added once, however many applies");
        // Two adds (a second copy's start before a leftover was cleared): all taken away.
        m.add();
        assert_eq!(clear_mark(&m), 2);
        assert!(!m.present());
        assert_eq!(clear_mark(&m), 0);
        // A table that does not take deletes: the loop is capped.
        let stuck = FakeMark { refuse_delete: true, ..FakeMark::default() };
        stuck.add();
        assert_eq!(clear_mark(&stuck), 0);
        assert!(stuck.calls.borrow().iter().filter(|c| **c == "delete").count() <= MARK_DELETES);
    }

    /// Every give-back path reloads only when the mark is there or the process knows, and the mark
    /// goes only after a reload that worked.
    #[test]
    fn a_give_back_reloads_only_when_marked_or_known() {
        let reloads = Cell::new(0);
        let mut ok = || {
            reloads.set(reloads.get() + 1);
            true
        };
        // Nothing of Bevel95's on (another program's pointers, a magnifier's): Windows not asked.
        let none = FakeMark::default();
        assert_eq!(give_back_with(&none, false, &mut ok), GaveBack::NothingOn);
        assert_eq!(reloads.get(), 0);
        // Marked (a killed bar's leftovers; `--restore`, restore-taskbar.exe, a new bar's start).
        let marked = FakeMark::default();
        put_mark(&marked);
        assert_eq!(give_back_with(&marked, false, &mut ok), GaveBack::Done);
        assert_eq!(reloads.get(), 1);
        assert!(!marked.present());
        // Known by the process though the atom could not be added: reloaded all the same.
        assert_eq!(give_back_with(&none, true, &mut ok), GaveBack::Done);
        assert_eq!(reloads.get(), 2);
        // Windows refuses: the mark stays for a later give-back.
        let kept = FakeMark::default();
        put_mark(&kept);
        assert_eq!(give_back_with(&kept, true, &mut || false), GaveBack::Failed);
        assert!(kept.present());
    }
}
