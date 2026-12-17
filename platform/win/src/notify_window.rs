//! The windows that choose which notification icons show (GitHub issue 13): Bevel95's own
//! Notification Icons (`bevel_core::notify_icons`), opened by Bevel95 Settings' Customize... in the
//! classic looks and under the 7 style (and by the 7 box's "Customize..." line, over Bevel95
//! Settings opened on its Taskbar page). Each row is an icon now present or one remembered whose
//! program is not running (`tray_choice::listed`); OK and Apply hand the changed rows to
//! `tray_choice::set`, which keeps them and paints the bar again at once.

use bevel_core::notify_icons::{NotifyIconsWindow, Part, Row};
use bevel_core::seven::framed::SevenFramed;
use bevel_core::tray_choice::{Choice, Identity, Rule};
use bevel_core::xp_notify::{Part as XpPart, Row as XpRow, XpNotifyWindow};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::UI::WindowsAndMessaging::GetWindowRect;

use crate::bar::with_app;
use crate::kit::{self, Hosted};
use crate::log::log;
use crate::properties_window::SheetHost;

/// The window, while it is open (one at a time), with each row's icon and program's name. Under the
/// 7 and Vista styles (2026-12-16) in that style's frame and controls (`seven::framed`), as Bevel95
/// Settings over it: never 2000's or XP's dress there.
pub struct NotifyHost {
    form: SevenFramed<NotifyIconsWindow>,
    who: Vec<(Identity, String)>,
    rule: Rule,
}

impl Hosted for NotifyHost {
    type F = SevenFramed<NotifyIconsWindow>;
    fn form(&self) -> &SevenFramed<NotifyIconsWindow> {
        &self.form
    }
    fn form_mut(&mut self) -> &mut SevenFramed<NotifyIconsWindow> {
        &mut self.form
    }
    fn activate(part: Part) {
        activate(part);
    }
}

/// XP's Customize Notifications, while it is open, with each row's icon and program's name.
pub struct XpNotifyHost {
    form: XpNotifyWindow,
    who: Vec<(Identity, String)>,
}

impl Hosted for XpNotifyHost {
    type F = XpNotifyWindow;
    fn form(&self) -> &XpNotifyWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut XpNotifyWindow {
        &mut self.form
    }
    fn activate(part: XpPart) {
        match part {
            XpPart::Ok => {
                let changes = kit::with::<XpNotifyHost, _>(|h| {
                    h.form.changes().into_iter().filter_map(|(i, c)| h.who.get(i).map(|(who, name)| (who.clone(), name.clone(), c))).collect::<Vec<_>>()
                });
                if let Some(changes) = changes.filter(|c| !c.is_empty()) {
                    crate::tray_choice::set(&changes);
                }
                kit::close::<XpNotifyHost>();
            }
            XpPart::RestoreDefaults => kit::update::<XpNotifyHost>(|h| h.form.restore_defaults()),
            XpPart::TitleHelp => crate::window_list::launch("https://support.microsoft.com/windows"),
            XpPart::Cancel | XpPart::TitleClose => kit::close::<XpNotifyHost>(),
            _ => {}
        }
    }
}

/// Opens the window over Taskbar Properties (`OWN` false) or Bevel95 Settings (`OWN` true), which
/// waits until it is closed: under the XP style XP's own Customize Notifications.
pub fn open<const OWN: bool>() {
    let Some(owner) = kit::hwnd::<SheetHost<OWN>>() else {
        return;
    };
    let Some((era, rule)) = with_app(|app| (app.era, app.tray_rule())) else {
        return;
    };
    let rule = rule.unwrap_or(Rule::Classic);
    let (listed, unlisted) = crate::tray_choice::listed(era);
    // Under the 7 and Vista styles the frame and controls of that style (Vista keeps XP's rule for
    // which icons hide, but never XP's window: Bevel95's own list in Vista's dress).
    let seven = kit::seven_glass();
    if matches!(rule, Rule::Xp { .. }) && seven.is_none() {
        // XP named each icon by its tooltip (Bevel95's list keeps the program's name for the file).
        let rows: Vec<(XpRow, Choice)> = listed
            .iter()
            .map(|l| {
                let name = if l.tip.trim().is_empty() { l.shown_name() } else { l.tip.lines().next().unwrap_or("").to_string() };
                (XpRow { picture: l.picture.clone(), name, current: l.running }, l.choice)
            })
            .collect();
        let count = rows.len();
        let who = listed.into_iter().map(|l| (l.who, l.name)).collect();
        let form = XpNotifyWindow::new(era, rows);
        if kit::open_dialog(owner, XpNotifyHost { form, who }, |w, h| place(owner, w, h)).is_some() {
            log(&format!("opened Customize Notifications ({count} icons)"));
        }
        return;
    }
    let rows: Vec<(Row, bool)> = listed
        .iter()
        .map(|l| (Row { picture: l.picture.clone(), name: l.shown_name(), running: l.running }, rule.ticked(l.choice)))
        .collect();
    let who = listed.into_iter().map(|l| (l.who, l.name)).collect();
    let count = rows.len();
    let mut form = NotifyIconsWindow::new(era, rule == Rule::Seven, rows, false);
    form.unlisted = unlisted;
    let framed = seven.is_some();
    let form = SevenFramed::new(form, seven);
    if kit::open_dialog_framed(owner, NotifyHost { form, who, rule }, framed, |w, h| place(owner, w, h)).is_some() {
        log(&format!("opened Notification Icons ({count} icons)"));
    }
}

/// Where the window goes: as Desktop Icons over Bevel95 Settings, 33 to the right of and 50 below
/// the owner's top-left corner (PROVISIONAL), kept on the screen.
fn place(owner: HWND, w: i32, h: i32) -> (i32, i32) {
    let mut at = RECT { left: 0, top: 0, right: 0, bottom: 0 };
    // SAFETY: a valid place for the answer; the window is our own.
    if unsafe { GetWindowRect(owner, &mut at) } == 0 {
        log("Notification Icons: GetWindowRect of its owner failed");
    }
    with_app(|app| {
        let (s, m) = (app.scale, app.monitor);
        let x = (at.left + s.len(33)).min(m.right - w).max(m.left);
        let y = (at.top + s.len(50)).min(m.bottom - h).max(m.top);
        (x, y)
    })
    .unwrap_or((at.left, at.top))
}

/// Closes the window.
pub fn close() {
    kit::close::<NotifyHost>();
}

/// The bar's look or size changed: the window, if open, closes (its words belong to the old style).
pub fn look_changed() {
    if kit::hwnd::<NotifyHost>().is_some() || kit::hwnd::<XpNotifyHost>().is_some() {
        log("Notification Icons closed: the look or size changed");
        close();
        kit::close::<XpNotifyHost>();
    }
}

/// Hands the boxes changed since the last Apply to the remembered list.
fn apply() {
    let changes = kit::with::<NotifyHost, _>(|h| {
        h.form.changes().into_iter().filter_map(|(i, ticked)| h.who.get(i).map(|(who, name)| (who.clone(), name.clone(), h.rule.choice_for(ticked)))).collect::<Vec<_>>()
    });
    let Some(changes) = changes.filter(|c| !c.is_empty()) else {
        return;
    };
    crate::tray_choice::set(&changes);
    kit::update::<NotifyHost>(|h| h.form.applied_now());
}

fn activate(part: Part) {
    match part {
        Part::Ok => {
            apply();
            close();
        }
        Part::Apply => apply(),
        Part::Cancel | Part::TitleClose => close(),
        _ => {}
    }
}
