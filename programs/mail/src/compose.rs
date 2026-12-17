//! The New Message windows (`bevel_core::mail::compose`): several may be open at once, each known by
//! its ticket; what one asks of the store goes through the main window's one queue (`crate::ask`).
//!
//! A message being written is a person's words: closing a changed one asks 98's question ("Do you
//! want to save changes to this message?": Yes keeps a draft first), Windows ending the session gets
//! "not yet" and the same question, and nothing about the words goes into the log.

use std::cell::{Cell, RefCell};

use bevel_core::mail::compose::{self, Answering, COMPOSE_MIN, COMPOSE_WINDOW, ComposeWindow, Part};
use bevel_core::mail::store::{Draft, Envelope, MessageId};
use bevel_core::mail::window::Request;
use bevel_core::paint_app::question::{Answer as QAnswer, Part as QPart, SaveQuestion};
use bevel_winkit::confirm::Place;
use bevel_winkit::kit::{self, Hosted, Kind};
use bevel_winkit::log::log;
use bevel_winkit::{clipboard, look, menu};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowRect, PostMessageW, SW_MINIMIZE, SetWindowTextW, ShowWindow, WM_CLOSE,
};

pub(crate) struct Compose {
    pub form: ComposeWindow,
    pub ticket: u64,
    hwnd: HWND,
    /// Yes to the question was answered: the window closes once its draft is kept.
    close_after_save: bool,
    /// A Save is with the store: the words it carries (the window waits for its answer before
    /// another Save, a Send or closing decides: the review of 2026-12-02, finding 6).
    saving: Option<Draft>,
    /// Send was pressed while a Save was with the store: it follows the Save's answer.
    send_after_save: bool,
}

thread_local! {
    static NEXT: Cell<u64> = const { Cell::new(1) };
    /// The window the open question is about.
    static ASKED: RefCell<Option<HWND>> = const { RefCell::new(None) };
}

impl Hosted for Compose {
    type F = ComposeWindow;

    fn form(&self) -> &ComposeWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut ComposeWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Minimize => {
                if let Some(hwnd) = kit::hwnd::<Compose>() {
                    // SAFETY: our own window.
                    unsafe { ShowWindow(hwnd, SW_MINIMIZE) };
                }
            }
            Part::Maximize => kit::toggle_maximize::<Compose>(),
            Part::Close => Self::request_close(),
            Part::Menu(first) => crate::menu_bar::<Compose>(first),
            Part::Icon => menu::track_window::<Compose>(Part::Icon, |f| f.era, false, false),
            Part::TitleMenu => menu::track_window::<Compose>(Part::Icon, |f| f.era, true, false),
            Part::KeyMenu => menu::track_window::<Compose>(Part::Icon, |f| f.era, false, true),
            Part::Ask(c) => run(c),
            _ => {}
        }
    }
    /// Alt+F4, the X, the window menu's Close, File > Close: a changed message asks first.
    fn request_close() {
        leave();
    }
    /// Windows is ending: with changed words the window says not yet and asks its question.
    fn query_end_session(&mut self) -> bool {
        if !self.form.modified() {
            return true;
        }
        if !self.hwnd.is_null() {
            // SAFETY: our own window; the question opens when the message comes back.
            unsafe { PostMessageW(self.hwnd, WM_CLOSE, 0, 0) };
        }
        log("Outlook Express: Windows asked to end with a message being written; the question was asked first");
        false
    }
    fn input_changed(&mut self) {
        self.form.clipboard_has_text = clipboard::has_text();
        retitle_soon(self.hwnd);
    }
    fn resized(&mut self, size: (i32, i32), maximized: bool) {
        self.form.set_size(size, maximized);
    }
    fn minimum_size(&self) -> (i32, i32) {
        COMPOSE_MIN
    }
    fn look_changed() {
        let (era, paints) = look::load();
        for hwnd in kit::windows::<Compose>() {
            kit::scope::<Compose, _>(hwnd, || {
                kit::with::<Compose, _>(|p| p.form.set_era(era));
                kit::retheme_with::<Compose>(paints.clone(), |w, h, old| crate::on_screen((old.left, old.top), w, h));
            });
        }
    }
}

thread_local! {
    static TITLES: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
}

/// The window's title follows the subject (the taskbar shows it): set after the input is handled.
fn retitle_soon(hwnd: HWND) {
    TITLES.with(|t| {
        let mut t = t.borrow_mut();
        if !t.contains(&hwnd) {
            t.push(hwnd);
        }
    });
}

/// Sets the titles waiting (called with nothing borrowed).
pub(crate) fn show_titles() {
    let waiting = TITLES.with(|t| std::mem::take(&mut *t.borrow_mut()));
    for hwnd in waiting {
        let title = kit::scope::<Compose, _>(hwnd, || {
            kit::with::<Compose, _>(|p| bevel_winkit::util::wide(bevel_core::kit::Form::title(&p.form)))
        });
        if let Some(title) = title {
            // SAFETY: our own window and a NUL-terminated title.
            unsafe { SetWindowTextW(hwnd, title.as_ptr()) };
        }
    }
}

/// Opens a New Message window with `start` (`draft`: the draft in Drafts it edits).
pub(crate) fn open(start: Draft, draft: Option<MessageId>) {
    let (era, paints) = look::load();
    let ticket = NEXT.with(|n| {
        let t = n.get();
        n.set(t + 1);
        t
    });
    let mut form = ComposeWindow::new(era, bevel_core::mail::compose_icon(16), start, draft);
    form.clipboard_has_text = clipboard::has_text();
    let kind = Kind::ResizableProgram {
        small: Some(bevel_core::mail::compose_icon(16)),
        big: Some(bevel_core::mail::compose_icon(32)),
    };
    // Cascaded from the main window's corner, 22 more for each one open (98's at (44, 44) over the
    // main window at (0, 0): `new-message`; PROVISIONAL).
    let open_now = kit::windows::<Compose>().len() as i32;
    let corner = kit::hwnd::<crate::Mail>().map(|h| {
        let mut r = RECT::default();
        // SAFETY: our own window and a local rectangle.
        unsafe { GetWindowRect(h, &mut r) };
        (r.left, r.top)
    });
    let place = move |w: i32, h: i32| {
        let (x, y) = corner.unwrap_or_else(|| {
            let work = look::main_screen().0;
            (work.left, work.top)
        });
        let d = 44 + 22 * (open_now % 8);
        crate::on_screen((x + d, y + d), w, h)
    };
    let _ = COMPOSE_WINDOW;
    match kit::open_another(
        kind,
        Compose { form, ticket, hwnd: std::ptr::null_mut(), close_after_save: false, saving: None, send_after_save: false },
        paints,
        place,
    ) {
        Some(hwnd) => {
            kit::scope::<Compose, _>(hwnd, || kit::with::<Compose, _>(|p| p.hwnd = hwnd));
            retitle_soon(hwnd);
            show_titles();
        }
        None => log("Outlook Express: a New Message window could not be made"),
    }
}

/// A reply or forward of `e` (its text `body`).
pub(crate) fn answer(how: Answering, e: &Envelope, body: &str) {
    open(compose::answer_draft(how, e, body), None);
}

/// The window with `ticket`, if it is still open.
fn by_ticket(ticket: u64) -> Option<HWND> {
    kit::windows::<Compose>()
        .into_iter()
        .find(|&h| kit::scope::<Compose, _>(h, || kit::with::<Compose, _>(|p| p.ticket)) == Some(ticket))
}

fn place_of(hwnd: HWND) -> Option<Place> {
    kit::scope::<Compose, _>(hwnd, || {
        let look = kit::look_of::<Compose>()?;
        let era = kit::with::<Compose, _>(|p| p.form.era)?;
        let mut r = RECT::default();
        // SAFETY: our own window and a local rectangle.
        unsafe { GetWindowRect(hwnd, &mut r) };
        Some(Place::plain(look, era, Kind::Dialog { owner: hwnd }, crate::work_area(&r)))
    })
}

/// A plain message over a New Message window.
fn tell(hwnd: HWND, text: &str) {
    if let Some(place) = place_of(hwnd) {
        bevel_winkit::confirm::show_message(place, "Outlook Express", text);
    }
}

/// Carries out a command of the window for the Windows side.
fn run(c: compose::Command) {
    use compose::Command;
    let Some(hwnd) = kit::hwnd::<Compose>() else { return };
    match c {
        Command::Close => leave(),
        Command::Save => save(hwnd, false),
        Command::Send => send(hwnd),
        Command::NewMessage => open(Draft::default(), None),
        Command::About => crate::message("About Outlook Express", crate::ABOUT),
        // Edit's entries: the clipboard is the person's own, read and written only for them.
        _ => {
            let mut copied = None;
            let mut paste = false;
            kit::update::<Compose>(|p| {
                let effects = p.form.command(c);
                if effects.contains(&bevel_core::kit::Effect::Copy) {
                    copied = bevel_core::kit::Form::take_copy(&mut p.form);
                }
                paste = effects.contains(&bevel_core::kit::Effect::Paste);
            });
            if let Some(text) = copied {
                clipboard::set_text(hwnd, &text);
            }
            if paste && let Some(text) = clipboard::text() {
                kit::update::<Compose>(|p| bevel_core::kit::Form::paste(&mut p.form, &text));
            }
        }
    }
}

/// Keeps the words of window `hwnd` in Drafts (and closes it after, `then_close`).
fn save(hwnd: HWND, then_close: bool) {
    let asked = kit::scope::<Compose, _>(hwnd, || {
        kit::with::<Compose, _>(|p| {
            p.close_after_save |= then_close;
            // A Save with the store already: its answer comes first (finding 6); a later Save then
            // replaces the draft it made.
            if p.saving.is_some() {
                return None;
            }
            let draft = p.form.current();
            p.saving = Some(draft.clone());
            Some(Request::SaveDraft { ticket: p.ticket, draft, replacing: p.form.draft.clone() })
        })
        .flatten()
    });
    if let Some(r) = asked {
        crate::ask(r);
    }
}

/// Send: the message goes into the Outbox, where it stays (nothing sends mail); the window waits.
/// The draft it came from goes (the store removes it while it is still the words it holds).
fn send(hwnd: HWND) {
    let asked = kit::scope::<Compose, _>(hwnd, || {
        let mut r = None;
        kit::update::<Compose>(|p| {
            if p.form.sending {
                return;
            }
            if p.saving.is_some() {
                // After the Save's answer, so that the draft it makes is the one Send removes.
                p.send_after_save = true;
                return;
            }
            p.form.sending = true;
            r = Some(Request::Queue { ticket: p.ticket, draft: p.form.current(), replacing: p.form.draft.clone() });
        });
        r
    });
    if let Some(r) = asked {
        crate::ask(r);
    }
}

/// A store call stopped inside (`crate::store_failed`): every window waiting for a Save or a Send
/// is given back with its words, and says so.
pub(crate) fn store_failed() {
    for hwnd in kit::windows::<Compose>() {
        let waiting = kit::scope::<Compose, _>(hwnd, || {
            kit::with::<Compose, _>(|p| {
                let waiting = p.saving.is_some() || p.form.sending;
                p.saving = None;
                p.send_after_save = false;
                p.close_after_save = false;
                p.form.sending = false;
                waiting
            })
        })
        .unwrap_or(false);
        if waiting {
            tell(hwnd, "The message could not be saved or sent just now. Your words are still here; try again.");
        }
    }
}

/// The store kept window `ticket`'s draft, or could not.
pub(crate) fn saved(ticket: u64, result: Result<(MessageId, Draft), bevel_core::mail::store::StoreError>) {
    let Some(hwnd) = by_ticket(ticket) else { return };
    match result {
        Ok((id, stored)) => {
            let (close, then_send) = kit::scope::<Compose, _>(hwnd, || {
                let mut out = (false, false);
                kit::update::<Compose>(|p| {
                    let typed = p.saving.take().unwrap_or_else(|| stored.clone());
                    p.form.saved(id, typed, stored);
                    out = (p.close_after_save && !p.form.modified(), std::mem::take(&mut p.send_after_save));
                });
                out
            });
            if close {
                kit::scope::<Compose, _>(hwnd, kit::close::<Compose>);
            } else if then_send {
                send(hwnd);
            }
        }
        Err(e) => {
            kit::scope::<Compose, _>(hwnd, || {
                kit::with::<Compose, _>(|p| {
                    p.close_after_save = false;
                    p.saving = None;
                    p.send_after_save = false;
                })
            });
            log("Outlook Express: a draft could not be kept");
            tell(hwnd, &format!("The message could not be saved in Drafts.\n\n{}", e.0));
        }
    }
}

/// The store put window `ticket`'s message in the Outbox, or could not.
pub(crate) fn queued(ticket: u64, result: Result<MessageId, bevel_core::mail::store::StoreError>) {
    let Some(hwnd) = by_ticket(ticket) else { return };
    match result {
        Ok(_) => {
            kit::scope::<Compose, _>(hwnd, kit::close::<Compose>);
            crate::told_outbox();
        }
        Err(e) => {
            kit::scope::<Compose, _>(hwnd, || kit::update::<Compose>(|p| p.form.sending = false));
            log("Outlook Express: a message could not be put in the Outbox");
            tell(hwnd, &format!("The message could not be put in the Outbox.\n\n{}", e.0));
        }
    }
}

/// The question's window.
pub(crate) struct Asking {
    form: SaveQuestion,
}

impl Hosted for Asking {
    type F = SaveQuestion;
    fn form(&self) -> &SaveQuestion {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SaveQuestion {
        &mut self.form
    }
    fn activate(part: QPart) {
        let about = ASKED.with(|a| a.borrow_mut().take());
        kit::close::<Asking>();
        let Some(hwnd) = about else { return };
        if !kit::windows::<Compose>().contains(&hwnd) {
            return;
        }
        match part.answer() {
            QAnswer::Yes => save(hwnd, true),
            QAnswer::No => kit::scope::<Compose, _>(hwnd, kit::close::<Compose>),
            QAnswer::Cancel => {}
        }
    }
    fn closed(&mut self) {
        ASKED.with(|a| a.borrow_mut().take());
    }
}

/// Closes the current New Message window: unchanged at once, changed after 98's question.
fn leave() {
    let Some(hwnd) = kit::hwnd::<Compose>() else { return };
    if !kit::windows::<Asking>().is_empty() {
        return;
    }
    let Some((modified, sending, saving)) = kit::with::<Compose, _>(|p| (p.form.modified(), p.form.sending, p.saving.is_some())) else { return };
    if sending {
        return;
    }
    if saving {
        // A Save is with the store: the window closes when it is answered, if nothing was typed
        // since; else it stays and a second X asks (finding 6).
        kit::with::<Compose, _>(|p| p.close_after_save = true);
        return;
    }
    if !modified {
        kit::close::<Compose>();
        return;
    }
    let Some(place) = place_of(hwnd) else { return };
    let form = SaveQuestion::new(place.era, compose::SAVE_QUESTION, true).titled("Outlook Express");
    let work = place.work;
    ASKED.with(|a| *a.borrow_mut() = Some(hwnd));
    let opened = kit::open_as(place.kind, Asking { form }, place.look, |w, h| {
        (work.left + (work.right - work.left - w) / 2, work.top + (work.bottom - work.top - h) / 2)
    });
    if opened.is_none() {
        log("Outlook Express: the question could not open; the message stays");
        ASKED.with(|a| a.borrow_mut().take());
    }
}
