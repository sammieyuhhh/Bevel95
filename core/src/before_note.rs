//! The short honest note shown before anything else (the person's decision of 2026-12-11: people are
//! wary of installing Bevel95, firewalls report its check for a new version and antivirus programs
//! flag it). Its words are in ONE place, here: the installer's first page shows the same text from
//! `tools/installer/before-you-install.txt` (Inno Setup needs a file of its own; the test
//! `the_installer_shows_these_very_words` compares the two), and a portable copy's first start shows
//! it in a small window before anything else (`NoteWindow`, `platform/win/src/before_note.rs`).
//!
//! When the portable copy's note shows is a pure decision over the start's facts (`shows`); "seen"
//! is the line `start_note = seen` in the copy's settings.txt, written at Continue (`with_seen`).

use crate::config;
use crate::dialog;
use crate::fb::{Framebuffer, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::{Era, Theme};
use crate::window::{self, ButtonLook, Frame, TitleButton};

/// The installer's page title.
pub const INSTALL_TITLE: &str = "Before you install";
/// The portable copy's window title.
pub const START_TITLE: &str = "Before you start";

/// The paragraphs both say (the person approved these words on 2026-12-11, the Internet paragraph
/// in its second wording the same day: the check for a new version stays on by default; keep them
/// exactly).
pub const PARAGRAPHS: [&str; 4] = [
    concat!(crate::product_name!(), " is free and open source. Anyone can read its code."),
    concat!(
        "Internet: ",
        crate::product_name!(),
        " checks github.com once a day for a new version. You can switch this off in the Welcome window when ",
        crate::product_name!(),
        " first starts, before it has connected at all, or later in ",
        crate::product_name!(),
        " Settings. It also loads web pages when you use its classic Internet Explorer. A firewall program may alert you about either. ",
        crate::product_name!(),
        " sends nothing about you or your PC."
    ),
    concat!(
        "Antivirus: some antivirus programs wrongly flag ",
        crate::product_name!(),
        ", because it is new and it replaces the taskbar. You may have to allow it in your antivirus program yourself."
    ),
    concat!("No warranty: ", crate::product_name!(), " comes as it is, without warranty, under the GPL licence."),
];

/// The installer's last paragraph.
pub const INSTALL_LAST: &str = "If you would rather not, click Cancel and nothing is installed.";
/// The portable copy's last paragraph.
pub const START_LAST: &str = "If you would rather not, click Cancel and nothing is changed.";

/// The installer's text: the paragraphs and its last one, an empty line between each.
pub fn install_text() -> String {
    text_with(INSTALL_LAST)
}

/// The portable copy's text.
pub fn start_text() -> String {
    text_with(START_LAST)
}

fn text_with(last: &str) -> String {
    let mut parts: Vec<&str> = PARAGRAPHS.to_vec();
    parts.push(last);
    parts.join("\n\n")
}

// ---- When the portable copy's note shows ----

/// The settings.txt line that remembers the note was seen (written at Continue).
pub const SEEN_KEY: &str = "start_note";
const SEEN_VALUE: &str = "seen";

/// What is known at a start of bevel95.exe, before anything is written.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// The start has no argument: the person's own start of the bar (`--setup`, `--restore`,
    /// `--uninstall`, `--after`, the watcher's, the installer's and every other job have one).
    pub plain_start: bool,
    /// Started by a program of the copy itself (`--portable-copy`): the copy has run before.
    pub flagged: bool,
    /// The run keeps its data in a portable copy's folder (`log::is_portable_run`); an installed
    /// copy never shows the note (its note was the installer's page).
    pub portable: bool,
    /// The copy's settings.txt asks for the first-launch welcome (`welcome::wanted`): a fresh
    /// portable copy, as the zip brings it (`welcome = show`). A file that cannot be read is no
    /// first start.
    pub first_start: bool,
    /// The settings.txt already says the note was seen (`seen`).
    pub seen: bool,
    /// `BEVEL95_NO_SETUP` (the tests' and the self-test's bars).
    pub no_setup: bool,
    /// `BEVEL95_SETUP_TEST` (Setup's and the installer's trials).
    pub setup_test: bool,
}

/// Whether the portable copy's note shows at this start.
pub fn shows(f: &Facts) -> bool {
    f.plain_start && !f.flagged && f.portable && f.first_start && !f.seen && !f.no_setup && !f.setup_test
}

/// Whether the settings text `text` says the note was seen.
pub fn seen(text: &str) -> bool {
    text.lines().any(|line| {
        let setting = line.split('#').next().unwrap_or("");
        setting.split_once('=').is_some_and(|(k, v)| k.trim().eq_ignore_ascii_case(SEEN_KEY) && v.trim().eq_ignore_ascii_case(SEEN_VALUE))
    })
}

/// `text` with the line that remembers the note was seen.
pub fn with_seen(text: &str) -> String {
    config::with_setting(text, SEEN_KEY, SEEN_VALUE)
}

// ---- The portable copy's window ----

/// The window's parts.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    Continue,
    Cancel,
    /// The title bar's X: as Cancel.
    Close,
}

/// The text's left edge and the room on its right.
const TEXT_X: i32 = 12;
/// The width the text is wrapped to (1x pixels).
pub const TEXT_W: i32 = 360;
/// The text's first row (under the title bar, as in Windows' message boxes).
const TEXT_Y: i32 = 33;
const LINE_H: i32 = 13;
const BUTTON: (i32, i32) = (75, 23);
const BUTTON_GAP: i32 = 6;
/// Under the text, above the buttons; under the buttons.
const ABOVE_BUTTONS: i32 = 17;
const BELOW_BUTTONS: i32 = 14;
const WIDTH: i32 = TEXT_X + TEXT_W + TEXT_X;

/// The note before a portable copy's first start: a title bar with its X, the text, Continue (the
/// default) and Cancel centered under it, in the look given (the welcome's look at a first start:
/// Windows 98, `welcome::START_ERA`).
#[derive(Clone, Debug)]
pub struct NoteWindow {
    pub era: Era,
    title: String,
    text: String,
    lines: Vec<String>,
    focus: Part,
    pressed: Option<Part>,
    active: bool,
    keys: bool,
}

impl NoteWindow {
    /// The portable copy's note in `era`'s look.
    pub fn new(era: Era) -> NoteWindow {
        NoteWindow::with_text(era, START_TITLE, &start_text())
    }

    /// A note titled `title` saying `text` (paragraphs split by an empty line).
    pub fn with_text(era: Era, title: &str, text: &str) -> NoteWindow {
        NoteWindow {
            era,
            title: title.to_string(),
            text: text.to_string(),
            lines: Vec::new(),
            focus: Part::Continue,
            pressed: None,
            active: true,
            keys: era.always_shows_keys(),
        }
    }

    /// The lines as laid out (after `layout`).
    pub fn lines(&self) -> &[String] {
        &self.lines
    }

    fn buttons_y(&self) -> i32 {
        TEXT_Y + LINE_H * self.lines.len() as i32 + ABOVE_BUTTONS
    }
}

impl Form for NoteWindow {
    type Part = Part;

    fn title(&self) -> &str {
        &self.title
    }
    fn size(&self) -> (i32, i32) {
        (WIDTH, self.buttons_y() + BUTTON.1 + BELOW_BUTTONS)
    }
    fn layout(&mut self, fonts: &Fonts) {
        self.lines = self.text.split('\n').flat_map(|part| if part.is_empty() { vec![String::new()] } else { dialog::wrap(fonts.regular, part, TEXT_W) }).map(|l| l.trim().to_string()).collect();
    }
    fn paint(&self, fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts) {
        let close = ButtonLook {
            button: TitleButton::Close,
            rect: window::title_button_rect(self.size().0, TitleButton::Close),
            pressed: self.pressed == Some(Part::Close),
            enabled: true,
        };
        window::paint_frame(fb, theme, fonts, &Frame { era: self.era, title: &self.title, active: self.active, icon: None, buttons: &[close] });
        for (n, line) in self.lines.iter().enumerate() {
            fonts.regular.draw(fb, TEXT_X, TEXT_Y + LINE_H * n as i32, line, theme.colors.text);
        }
        for part in [Part::Continue, Part::Cancel] {
            let label = if part == Part::Continue { "&Continue" } else { "Cancel" };
            let focused = self.focus == part;
            let r = self.rect(part).unwrap_or_default();
            dialog::push_button(fb, theme, fonts.regular, r, label, focused, self.pressed == Some(part), self.active && self.keys && focused, true, self.keys);
        }
    }
    fn rect(&self, part: Part) -> Option<Rect> {
        let left = (WIDTH - 2 * BUTTON.0 - BUTTON_GAP) / 2;
        Some(match part {
            Part::Close => window::title_button_rect(WIDTH, TitleButton::Close),
            Part::Continue => Rect::new(left, self.buttons_y(), BUTTON.0, BUTTON.1),
            Part::Cancel => Rect::new(left + BUTTON.0 + BUTTON_GAP, self.buttons_y(), BUTTON.0, BUTTON.1),
        })
    }
    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        [Part::Continue, Part::Cancel, Part::Close].into_iter().find(|&p| self.rect(p).is_some_and(|r| r.contains(x, y)))
    }
    fn enabled(&self, _part: Part) -> bool {
        true
    }
    fn escape(&self) -> Part {
        Part::Cancel
    }
    fn focus(&self) -> Part {
        self.focus
    }
    fn set_focus(&mut self, part: Part) {
        if part != Part::Close {
            self.focus = part;
        }
    }
    fn tab_stops(&self) -> Vec<Part> {
        vec![Part::Continue, Part::Cancel]
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn set_active(&mut self, active: bool) {
        self.active = active;
    }
    fn show_keys(&mut self) {
        self.keys = true;
    }
    fn enter(&self) -> Part {
        self.focus
    }
    fn key(&mut self, key: Key, _: Mods) -> Option<Vec<Effect<Part>>> {
        if matches!(key, Key::Left | Key::Right | Key::Up | Key::Down) {
            self.focus = if self.focus == Part::Continue { Part::Cancel } else { Part::Continue };
            return Some(Vec::new());
        }
        None
    }
    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        match ch.to_ascii_lowercase() {
            'c' => vec![Effect::Activate(Part::Continue)],
            _ => Vec::new(),
        }
    }
    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        self.access(ch)
    }
    fn space(&mut self) -> Vec<Effect<Part>> {
        vec![Effect::Activate(self.focus)]
    }
    fn press(&mut self, part: Option<Part>, _: i32, _: i32) -> Press<Part> {
        match part {
            Some(part) => {
                self.set_focus(part);
                Press::Hold(part)
            }
            None => Press::Nothing,
        }
    }
}

/// The largest whole size, at most `wanted` (the screen's DPI's), at which a window of `size` (1x)
/// fits whole into a work area `work_w` x `work_h` (screen pixels); 1x always.
pub fn size_that_fits(size: (i32, i32), wanted: i32, work_w: i32, work_h: i32) -> i32 {
    (1..=wanted.max(1)).rev().find(|n| size.0 * n <= work_w && size.1 * n <= work_h).unwrap_or(1)
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::text::Font;

    fn ms_sans_serif() -> (Font, Font) {
        let regular = Font::parse(include_str!("../tests/fixtures/ms-sans-serif-11px.font")).unwrap();
        let bold = Font::parse(include_str!("../tests/fixtures/ms-sans-serif-11px-bold.font")).unwrap();
        (regular, bold)
    }

    /// The person's words, exactly (2026-12-11).
    #[test]
    fn the_words_are_the_approved_ones() {
        assert_eq!(
            start_text(),
            "Bevel95 is free and open source. Anyone can read its code.\n\n\
             Internet: Bevel95 checks github.com once a day for a new version. You can switch this off in the Welcome window when Bevel95 first starts, before it has connected at all, or later in Bevel95 Settings. It also loads web pages when you use its classic Internet Explorer. A firewall program may alert you about either. Bevel95 sends nothing about you or your PC.\n\n\
             Antivirus: some antivirus programs wrongly flag Bevel95, because it is new and it replaces the taskbar. You may have to allow it in your antivirus program yourself.\n\n\
             No warranty: Bevel95 comes as it is, without warranty, under the GPL licence.\n\n\
             If you would rather not, click Cancel and nothing is changed."
        );
        assert!(install_text().ends_with("\n\nIf you would rather not, click Cancel and nothing is installed."));
        assert_eq!(install_text().replace(INSTALL_LAST, ""), start_text().replace(START_LAST, ""), "the same paragraphs");
        assert_eq!((INSTALL_TITLE, START_TITLE), ("Before you install", "Before you start"));
    }

    /// The installer's page shows this very text (its own file, which Inno Setup reads), and the
    /// script puts that page first, skips it for an update and ends at its Cancel without Inno's
    /// question.
    #[test]
    fn the_installer_shows_these_very_words() {
        let file = include_str!("../../tools/installer/before-you-install.txt").replace("\r\n", "\n");
        assert_eq!(file.trim_end(), install_text(), "tools/installer/before-you-install.txt differs from before_note's words");
        let iss = include_str!("../../tools/installer/bevel95.iss").replace("\r\n", "\n");
        let setting = |line: &str| iss.lines().any(|l| l.trim() == line);
        assert!(setting("InfoBeforeFile={#SourcePath}before-you-install.txt"), "the page's text");
        assert!(setting("DisableWelcomePage=yes"), "so that the note is the first page");
        assert!(setting(&format!("WizardInfoBefore={INSTALL_TITLE}")), "its title");
        // Its two lines above the note as plain as possible (the person, 2026-12-11): one short line,
        // no "click Next" line, and the note's box moved up into that line's place.
        assert!(setting("InfoBeforeLabel=A few things to know first."), "the line under the title");
        assert!(setting("InfoBeforeClickLabel="), "no 'click Next' line");
        assert!(iss.contains("WizardForm.InfoBeforeMemo.Top := WizardForm.InfoBeforeClickLabel.Top;"), "no empty band above the note");
        assert!(iss.contains("function ShouldSkipPage(PageID: Integer): Boolean;"), "an update skips it");
        assert!(iss.contains("procedure CancelButtonClick(CurPageID: Integer; var Cancel, Confirm: Boolean);"), "Cancel ends at once");
        // No page of Inno's own before it: the licence, password and user pages are not used.
        for unused in ["LicenseFile=", "Password=", "UserInfoPage=yes", "InfoAfterFile="] {
            assert!(!iss.lines().any(|l| l.trim_start().starts_with(unused)), "{unused}");
        }
    }

    /// Every fact that keeps the note away, alone; and the one start that shows it.
    #[test]
    fn the_note_shows_only_at_a_fresh_portable_copys_own_first_start() {
        let fresh = Facts { plain_start: true, portable: true, first_start: true, ..Facts::default() };
        assert!(shows(&fresh));
        let without: [(&str, Facts); 7] = [
            ("a job's argument (--setup, --restore, --uninstall, --after, the watcher's, the installer's)", Facts { plain_start: false, ..fresh }),
            ("started by the copy's own program", Facts { flagged: true, ..fresh }),
            ("an installed copy", Facts { portable: false, ..fresh }),
            ("not a first start (the welcome was answered)", Facts { first_start: false, ..fresh }),
            ("seen before", Facts { seen: true, ..fresh }),
            ("BEVEL95_NO_SETUP", Facts { no_setup: true, ..fresh }),
            ("BEVEL95_SETUP_TEST", Facts { setup_test: true, ..fresh }),
        ];
        for (what, facts) in without {
            assert!(!shows(&facts), "{what}");
        }
    }

    #[test]
    fn seen_is_one_line_in_the_settings() {
        let zip = crate::welcome::portable_file();
        assert!(!seen(&zip));
        let after = with_seen(&zip);
        assert!(seen(&after) && after.starts_with(&zip), "added at the end, the rest as it was");
        assert!(crate::welcome::wanted(Some(&after)), "the welcome still shows");
        assert_eq!(config::parse(&after).1, Vec::<String>::new(), "no warning for the line");
        assert!(seen("start_note = SEEN # by hand\n") && !seen("# start_note = seen\n") && !seen("start_note = no\n"));
        // The welcome's OK keeps it (the note is never shown again for this copy either way).
        let ok = crate::welcome::settings_text(&crate::welcome::Answers::default(), &after);
        assert!(seen(&ok) && !crate::welcome::wanted(Some(&ok)));
    }

    /// The window: Continue first and the default, Cancel beside it; Enter is Continue, Esc and the
    /// title's X Cancel, Tab and the arrows go between the two, C is Continue.
    #[test]
    fn the_keyboard_and_the_buttons() {
        let (regular, bold) = ms_sans_serif();
        let fonts = Fonts { regular: &regular, bold: &bold };
        let mut w = NoteWindow::new(Era::Win98);
        w.layout(&fonts);
        assert_eq!((w.focus(), w.enter(), w.escape()), (Part::Continue, Part::Continue, Part::Cancel));
        assert_eq!(w.tab_stops(), [Part::Continue, Part::Cancel]);
        assert_eq!(w.access('C'), vec![Effect::Activate(Part::Continue)]);
        let (c, x) = (w.rect(Part::Continue).unwrap(), w.rect(Part::Cancel).unwrap());
        assert!(c.right() < x.x && c.y == x.y, "side by side");
        assert_eq!(w.hit(c.x + 2, c.y + 2), Some(Part::Continue));
        let close = w.rect(Part::Close).unwrap();
        assert_eq!(w.hit(close.x + 2, close.y + 2), Some(Part::Close));
        w.key(Key::Right, Mods::default());
        assert_eq!(w.focus(), Part::Cancel);
        assert_eq!(w.enter(), Part::Cancel, "Enter carries out the focused button");
    }

    /// Every word laid out, nothing past the window's right edge, and the window fits at every
    /// whole size from 1x to 3x on the narrowest screen Windows 10 and 11 run on (800 x 600, a
    /// 40-row taskbar: 560 rows of work area), at each size's own screen (that screen's pixels
    /// times the size, as a high-DPI screen is).
    #[test]
    fn the_window_fits_from_100_to_300_percent() {
        let (regular, bold) = ms_sans_serif();
        let tahoma = Font::parse(include_str!("../tests/fixtures/tahoma-11px.font")).unwrap();
        let tahoma_bold = Font::parse(include_str!("../tests/fixtures/tahoma-11px-bold.font")).unwrap();
        for (era, fonts) in [(Era::Win98, Fonts { regular: &regular, bold: &bold }), (Era::Win2000, Fonts { regular: &tahoma, bold: &tahoma_bold })] {
            let mut w = NoteWindow::new(era);
            w.layout(&fonts);
            let words: String = w.lines().concat().chars().filter(|c| !c.is_whitespace()).collect();
            assert_eq!(words, start_text().chars().filter(|c| !c.is_whitespace()).collect::<String>(), "{era:?}: every word");
            assert!(w.lines().iter().all(|l| fonts.regular.measure(l) <= TEXT_W), "{era:?}: inside the text's width");
            let (width, height) = w.size();
            for n in 1..=3 {
                assert!(width * n <= 800 * n && height * n <= 560 * n, "{era:?} {n}x: {width} x {height}");
                assert_eq!(size_that_fits((width, height), n, 800 * n, 560 * n), n, "{era:?} {n}x keeps its size");
            }
            // A screen smaller than its DPI asks for (a 1366 x 768 at 300%): a smaller size.
            assert!(size_that_fits((width, height), 3, 1366, 728) < 3);
            assert_eq!(size_that_fits((width, height), 3, 100, 100), 1, "1x always");
        }
    }
}
