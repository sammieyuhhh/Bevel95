//! Windows 7 command menus. Keep Windows' message pump and selection guards
//! in the same places as for every other folder menu.
use super::*;
use bevel_core::folder::seven::commands::{
    Button as B, TITLES,
    menus::{self as band, Action},
    picker,
};
use bevel_core::{
    aero_controls,
    fb::Framebuffer,
    paint::{Menu, MenuLayout},
    scale::Scale,
    seven::{Dpi, popup},
    seven4,
};
use windows_sys::Win32::UI::{
    Input::KeyboardAndMouse::{GetKeyState, VK_LBUTTON},
    WindowsAndMessaging::WM_LBUTTONDOWN,
};

pub(super) fn popup_layout(menu: &Menu) -> MenuLayout {
    popup::layout(menu, Dpi::P100)
}

pub(super) fn popup_picture(menu: &Menu, l: &MenuLayout, scale: Scale) -> Framebuffer {
    if scale.quarters() > 4 && aero_controls::upscaled() {
        let letters = if aero_controls::smooth_letters(false) {
            seven4::bar::Letters::Smooth
        } else {
            seven4::bar::Letters::Original
        };
        return seven4::popup::upscale_popup(menu, l, Dpi::P100, scale, letters);
    }
    let mut fb = Framebuffer::new(l.width, l.height, 0);
    popup::paint(&mut fb, menu, l, Dpi::P100);
    scale.enlarge(&fb)
}

fn bounds(hwnd: HWND, rect: bevel_core::fb::Rect, scale: Scale) -> RECT {
    let (left, top) = to_screen(hwnd, (rect.x, rect.y), scale);
    let (right, bottom) = to_screen(hwnd, (rect.right(), rect.bottom()), scale);
    RECT { left, top, right, bottom }
}

pub(super) fn activate(hwnd: HWND, button: B) {
    if let Some(cmd) = button.action() {
        run(hwnd, cmd, false);
        return;
    }
    // SAFETY: a query of the button state for the current message.
    let mut keyboard = unsafe { GetKeyState(i32::from(VK_LBUTTON)) } >= 0 && button.title().is_some();
    let mut current = button;
    while let Some((next, by_key)) = track(hwnd, current, keyboard) {
        current = next;
        keyboard = by_key;
    }
}

fn track(hwnd: HWND, b: B, keys: bool) -> Option<(B, bool)> {
    let mut look = kit::look_of::<FolderHost>()?;
    let scale = look.scale;
    let views = matches!(b, B::View | B::Arrow);
    let undo = (!views).then(bevel_winkit::undo::last).flatten();
    let paste = !views && file_ops::clipboard_has_files();
    let (place, tab, anchor, rects, rows) = kit::with::<FolderHost, _>(|h| {
        if !h.form.is_seven() {
            return None;
        }
        let f = &mut h.form;
        let anchor = f.command_rect(b).or_else(|| {
            if views || b == B::Organize {
                f.command_rect(B::More)
            } else if b.title().is_some() {
                f.command_rect(B::Title(0))
            } else {
                None
            }
        })?;
        let rects = if b.title().is_some() {
            (0..TITLES.len()).filter_map(|i| f.command_rect(B::Title(i)).map(|r| (i, r))).collect::<Vec<_>>()
        } else {
            vec![]
        };
        let rows = if views {
            vec![]
        } else {
            f.undo = undo;
            h.form.seven_commands(b, &menu_state(h, paste))
        };
        Some((h.shows.clone(), h.tab, anchor, rects, rows))
    })??;
    let titles: Vec<_> =
        rects.iter().filter(|(i, _)| Some(*i) != b.title()).map(|&(i, r)| (i, bounds(hwnd, r, scale))).collect();
    let a = bounds(hwnd, anchor, scale);
    let drawing = if views {
        menu::Drawing { layout: |_| picker::layout(), paint: picker::picture }
    } else {
        menu::Drawing { layout: popup_layout, paint: popup_picture }
    };
    let mut m = if views { picker::menu() } else { band::popup(&rows, false) };
    if m.entries.is_empty() {
        return None;
    }
    if keys {
        m.show_keys = true;
        m.hover = Some(if views { picker::DETAILS } else { 0 });
    }
    // A menu may be taller than the monitor at 400%. Keep the bar at the
    // requested size. Only fit this popup and its submenus to that monitor.
    let layout = (drawing.layout)(&m);
    let room = menu::screen_size(hwnd);
    look.scale = scale.fitting((layout.width, layout.height), room, true);
    for child in rows.iter().filter_map(band::Row::submenu) {
        let size = popup_layout(&child);
        look.scale = look.scale.fitting((size.width, size.height), room, true);
    }
    if !views && look.scale.quarters() > 4 && aero_controls::upscaled() {
        m.entries = band::popup(&rows, true).entries;
    }
    let (at, above) = if views {
        (
            (
                a.left + (a.right - a.left) / 2 - look.scale.at(17),
                a.top + (a.bottom - a.top) / 2 - look.scale.at(picker::thumb_y()),
            ),
            None,
        )
    } else {
        ((a.left, a.bottom + if b.title().is_none() { scale.len(1) } else { 0 }), Some(a.top))
    };
    let request = Request { owner: hwnd, menu: m, style: MenuStyle::SevenPopup, at, above, titles: &titles };
    let held = held_selection();
    kit::update::<FolderHost>(|h| h.form.seven_open_button(b));
    let outcome =
        menu::track_cascade_in(&look, request, &|i| rows.get(i).and_then(band::Row::submenu), |_, _| {}, Some(drawing));
    let ended = outcome.ended;
    // A refresh can re-order items during the nested loop. A navigation,
    // tab switch or change of look must not redirect a pending command.
    let valid = kit::with::<FolderHost, _>(|h| h.form.is_seven() && h.tab == tab && h.shows == place).unwrap_or(false);
    if valid && let Some(i) = b.title() {
        let n = TITLES.len();
        match ended.outcome {
            Outcome::Title(next) => return Some((B::Title(next), false)),
            Outcome::Previous => return Some((B::Title((i + n - 1) % n), true)),
            Outcome::Next => return Some((B::Title((i + 1) % n), true)),
            Outcome::Escaped => {
                kit::update::<FolderHost>(|h| h.form.seven_menu_focus(Some(i)));
                return None;
            }
            _ => {}
        }
    }
    let mut dispatch = ended.pending;
    if valid
        && let Some(msg) = &dispatch
        && msg.hwnd == hwnd
        && msg.message == WM_LBUTTONDOWN
    {
        let (x, y) = point(msg.lParam);
        let (x, y) = (scale.old(x), scale.old(y));
        if let Some(&(i, _)) = rects.iter().find(|(_, r)| r.contains(x, y))
            && Some(i) != b.title()
        {
            return Some((B::Title(i), false));
        }
        // Dismissing the transient bar moves the items by 21 pixels. Never
        // replay this click on a different item, or reopen the same popup.
        if anchor.contains(x, y) || b.title().is_some() {
            dispatch = None;
        }
    }
    kit::update::<FolderHost>(|h| h.form.seven_menu_focus(None));
    if !valid {
        return None;
    }
    if let Some(msg) = dispatch {
        menu::dispatch(&msg);
        return None;
    }
    let (i, child) = outcome.chosen?;
    let action = if views { Action::Run(Command::View(picker::mode(i)?)) } else { rows.get(i)?.action(child)? };
    match action {
        Action::Run(cmd) if cmd.runs_after_menu(|| reselect(&held)) => run(hwnd, cmd, ended.keyboard),
        Action::Run(_) | Action::Context(_) => {}
        Action::PinMenu => kit::update::<FolderHost>(|h| h.form.seven_pin_menu()),
        Action::ToggleNavigation => kit::update::<FolderHost>(|h| h.form.seven_toggle_pane()),
        Action::Organize => return Some((B::Organize, ended.keyboard)),
        Action::Views => return Some((B::Arrow, ended.keyboard)),
    }
    None
}
