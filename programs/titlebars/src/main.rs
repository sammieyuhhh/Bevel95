//! Prototype: draws Bevel95's classic title bar over each window's own one.
//! No injection: every bar is a separate no-activate window that sits just above its window.
//! Usage: titlebars.exe [scale]   (whole number; without one, Bevel95's own size). Exit from Task Manager.
#![windows_subsystem = "windows"]
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ptr::{null, null_mut};

use bevel_core::fb::{Framebuffer, Icon, Rect};
use bevel_core::luna;
use bevel_core::text::Fonts;
use bevel_core::theme::Theme;
use bevel_core::window::{self, ButtonLook, CAPTION_H, FRAME, Frame, TitleButton};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Accessibility::{HWINEVENTHOOK, SetWinEventHook};
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::ReleaseCapture;
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// One window's bar.
struct Overlay {
    hwnd: HWND,
    fb: Option<Framebuffer>,
    scale: i32,
    shown: Vec<(TitleButton, bool)>,
    sizable: bool,
    maximized: bool,
    pressed: Option<TitleButton>,
    /// What the picture was made from; it is made again when this changes.
    key: String,
    /// XP's frame record, when the bar is in XP's style (its buttons are XP's, in XP's places).
    luna: Option<luna::Record>,
    /// Rows added above the classic caption to reach the window's own title bar's height.
    dy: i32,
    /// Where it was last put (left, top, width, height, the window it sits above).
    placed: (i32, i32, i32, i32, isize),
}

thread_local! {
    /// Bevel95's look, read once: loading it reads the art file, far too slow to do every tick.
    static LOOK: RefCell<Option<std::rc::Rc<(bevel_core::theme::Era, bevel_winkit::kit::Look)>>> = const { RefCell::new(None) };
    /// When settings.txt was last changed, as of the last look.
    static STAMP: Cell<Option<std::time::SystemTime>> = const { Cell::new(None) };
    /// The bars, by the window each belongs to.
    static OVERLAYS: RefCell<HashMap<isize, Overlay>> = RefCell::new(HashMap::new());
    /// The size asked for on the command line (0: Bevel95's own).
    static BASE: Cell<i32> = const { Cell::new(0) };
    static FOUND: RefCell<Vec<HWND>> = const { RefCell::new(Vec::new()) };
}

fn bounds(hwnd: HWND) -> Option<(RECT, i32)> {
    // SAFETY: plain queries with valid out-pointers; a dead handle makes them fail.
    unsafe {
        let style = GetWindowLongW(hwnd, GWL_STYLE) as u32;
        if IsWindowVisible(hwnd) == 0 || IsIconic(hwnd) != 0 || style & WS_CAPTION != WS_CAPTION {
            return None;
        }
        let mut r: RECT = std::mem::zeroed();
        let hr = DwmGetWindowAttribute(
            hwnd,
            DWMWA_EXTENDED_FRAME_BOUNDS as u32,
            (&raw mut r).cast(),
            size_of::<RECT>() as u32,
        );
        // The visible frame lies inside the window's own rectangle; if the two ever disagree (another DPI
        // setting, an odd window) the smaller one is right, so the bar is never wider than its window.
        let mut outer: RECT = std::mem::zeroed();
        if GetWindowRect(hwnd, &mut outer) == 0 {
            return None;
        }
        r.left = r.left.max(outer.left);
        r.top = r.top.max(outer.top);
        r.right = r.right.min(outer.right);
        r.bottom = r.bottom.min(outer.bottom);
        if r.right <= r.left || r.bottom <= r.top {
            return None;
        }
        let mut client = POINT { x: 0, y: 0 };
        // Apps that draw their own title bar (browsers, etc.) start their client area at the top.
        let mut cloaked = 0u32;
        DwmGetWindowAttribute(hwnd, DWMWA_CLOAKED as u32, (&raw mut cloaked).cast(), 4);
        if cloaked != 0 || hr != 0 || ClientToScreen(hwnd, &mut client) == 0 || client.y - r.top < 20 {
            return None;
        }
        Some((r, client.y - r.top))
    }
}

const MINIMIZEBOX: u32 = 0x2_0000;
const MAXIMIZEBOX: u32 = 0x1_0000;
const THICKFRAME: u32 = 0x4_0000;
const SYSMENU: u32 = 0x8_0000;
const EX_CONTEXTHELP: u32 = 0x400;
const EX_TOOLWINDOW: u32 = 0x80;
const SC_CONTEXTHELP: u32 = 0xF180;

/// Which buttons a window has: Minimize and Maximize together (the one it lacks grayed out),
/// else "?" for a dialog that asks for it, else only Close; none without a system menu.
fn buttons_for(style: u32, ex: u32) -> Vec<(TitleButton, bool)> {
    if style & SYSMENU == 0 {
        return Vec::new();
    }
    if style & (MINIMIZEBOX | MAXIMIZEBOX) != 0 {
        vec![
            (TitleButton::Minimize, style & MINIMIZEBOX != 0),
            (TitleButton::Maximize, style & MAXIMIZEBOX != 0),
            (TitleButton::Close, true),
        ]
    } else if ex & EX_CONTEXTHELP != 0 {
        vec![(TitleButton::Help, true), (TitleButton::Close, true)]
    } else {
        vec![(TitleButton::Close, true)]
    }
}

/// Where a button is in the overlay's picture.
fn button_rect(width: i32, sizable: bool, maximized: bool, b: TitleButton) -> Rect {
    if sizable { window::sizable_button_rect(width, maximized, b) } else { window::title_button_rect(width, b) }
}

#[allow(clippy::too_many_arguments)]
/// Bevel95's look, read once and again whenever its settings change.
fn look() -> std::rc::Rc<(bevel_core::theme::Era, bevel_winkit::kit::Look)> {
    LOOK.with(|l| l.borrow_mut().get_or_insert_with(|| std::rc::Rc::new(bevel_winkit::look::load())).clone())
}

/// Whether settings.txt changed since this was last asked.
fn settings_changed() -> bool {
    let now = std::fs::metadata(bevel_winkit::log::data_dir().join("settings.txt")).and_then(|m| m.modified()).ok();
    STAMP.replace(now) != now
}

#[allow(clippy::too_many_arguments)]
fn paint_caption(
    fb: &mut Framebuffer,
    theme: &Theme,
    fonts: &Fonts,
    era: bevel_core::theme::Era,
    title: &str,
    icon: Option<&Icon>,
    shown: &[(TitleButton, bool)],
    pressed: Option<TitleButton>,
    sizable: bool,
    maximized: bool,
    active: bool,
) {
    let c = &theme.colors;
    let frame = if !sizable { FRAME } else { window::sizable_border(maximized) };
    let outer = Rect::new(0, 0, fb.width, fb.height);
    fb.fill(outer, c.face);
    if !maximized {
        // Only the top and sides show: the bottom edge lies below the picture.
        let mut tall = Framebuffer::new(fb.width, fb.height + 4, c.face);
        let all = Rect::new(0, 0, tall.width, tall.height);
        tall.frame(all, c.light, c.dark_shadow);
        tall.frame(all.inset(1, 1, 1, 1), c.highlight, c.shadow);
        let len = fb.pixels.len();
        fb.pixels.copy_from_slice(&tall.pixels[..len]);
    }
    let width = fb.width - 2 * frame;
    if width <= 0 {
        return;
    }
    let mut strip = Framebuffer::new(width + 2 * FRAME, 24, c.face);
    let buttons: Vec<ButtonLook> = shown
        .iter()
        .map(|&(button, enabled)| ButtonLook {
            button,
            rect: window::title_button_rect(strip.width, button),
            pressed: pressed == Some(button) && enabled,
            enabled,
        })
        .collect();
    window::paint_frame(&mut strip, theme, fonts, &Frame { era, title, icon, active, buttons: &buttons });
    for y in 0..CAPTION_H.min(fb.height - frame) {
        let src = ((y + FRAME) * strip.width + FRAME) as usize;
        let dst = ((y + frame) * fb.width + frame) as usize;
        fb.pixels[dst..dst + width as usize].copy_from_slice(&strip.pixels[src..src + width as usize]);
    }
    if maximized && shown.iter().any(|&(b, _)| b == TitleButton::Maximize) {
        // The Restore picture: two overlapping squares.
        let r = button_rect(fb.width, sizable, true, TitleButton::Maximize);
        fb.fill(r.inset(2, 2, 2, 2), c.face);
        let offset = i32::from(pressed == Some(TitleButton::Maximize));
        for (dx, dy) in [(5, 2), (3, 5)] {
            let b = Rect::new(r.x + dx + offset, r.y + dy + offset, 6, 6);
            fb.fill(b, c.face);
            fb.frame(b, c.text, c.text);
            fb.hline(b.x, b.y + 1, b.w, c.text);
        }
    }
}

/// XP's frame: the classic one is painted and recorded, then XP's painter draws it as the window
/// host does; the top rows of that fill `fb`. `None` when XP's art is not there.
#[allow(clippy::too_many_arguments)]
fn paint_xp(
    fb: &mut Framebuffer,
    look: &bevel_winkit::kit::Look,
    fonts: &Fonts,
    era: bevel_core::theme::Era,
    title: &str,
    shown: &[(TitleButton, bool)],
    pressed: Option<TitleButton>,
    kind: luna::Kind,
    active: bool,
) -> Option<luna::Record> {
    let (w, h) = (fb.width, 40);
    let mut scratch = Framebuffer::new(w, h, look.theme.colors.face);
    let icon = bevel_core::icons::program_group(era);
    let ((), recs) = luna::record(|| {
        if kind == luna::Kind::Fixed {
            let buttons: Vec<ButtonLook> = shown
                .iter()
                .map(|&(button, enabled)| ButtonLook {
                    button,
                    rect: window::title_button_rect(w, button),
                    pressed: pressed == Some(button) && enabled,
                    enabled,
                })
                .collect();
            window::paint_frame(
                &mut scratch,
                look.theme,
                fonts,
                &Frame { era, title, icon: Some(&icon), active, buttons: &buttons },
            );
        } else {
            window::paint_sizable_frame(
                &mut scratch,
                look.theme,
                fonts,
                era,
                title,
                &icon,
                active,
                pressed,
                kind == luna::Kind::Maximized,
            );
        }
    });
    let rec = luna::window_frame(recs, (w, h))?;
    let mut framed = Framebuffer::new(w, h + rec.taller(), 0);
    framed.blit(&scratch, 0, rec.taller());
    let _ = luna::with_icons(1, || luna::paint(&mut framed, &rec, pressed, &look.regular));
    // The caption's rows; if the window's own is taller, the last row goes on down.
    let caption = kind.caption_h();
    for y in 0..fb.height {
        let from = y.min(caption - 1) * w;
        let to = y * w;
        for x in 0..w {
            fb.pixels[(to + x) as usize] = framed.pixels[(from + x) as usize];
        }
    }
    Some(rec)
}

unsafe extern "system" fn collect(hwnd: HWND, _: LPARAM) -> i32 {
    FOUND.with(|f| f.borrow_mut().push(hwnd));
    1
}

/// One pass: a bar for every window that can have one, none for the rest, each just above its window.
fn tick() {
    let lk = look();
    let (era, look) = (lk.0, &lk.1);
    let xp = look.theme.colors.luna;
    FOUND.with(|f| f.borrow_mut().clear());
    // SAFETY: plain queries and our own windows; a window that dies meanwhile makes them fail.
    unsafe {
        EnumWindows(Some(collect), 0);
        let front = GetForegroundWindow();
        let windows: Vec<HWND> = FOUND.with(|f| f.borrow().clone());
        let mut live = Vec::new();
        OVERLAYS.with(|o| {
            let mut o = o.borrow_mut();
            let ours: Vec<HWND> = o.values().map(|v| v.hwnd).collect();
            for target in windows {
                if ours.contains(&target) {
                    continue;
                }
                let ex = GetWindowLongW(target, GWL_EXSTYLE) as u32;
                let Some((r, real)) = bounds(target).filter(|_| ex & EX_TOOLWINDOW == 0) else { continue };
                live.push(target as isize);
                let entry = o.entry(target as isize).or_insert_with(|| Overlay {
                    hwnd: create_overlay(target),
                    fb: None,
                    scale: 1,
                    shown: Vec::new(),
                    sizable: true,
                    maximized: false,
                    pressed: None,
                    key: String::new(),
                    luna: None,
                    dy: 0,
                    placed: (0, 0, 0, 0, 0),
                });
                let style = GetWindowLongW(target, GWL_STYLE) as u32;
                let maximized = IsZoomed(target) != 0;
                let sizable = style & THICKFRAME != 0;
                let active = target == front;
                let frame = if sizable { window::sizable_border(maximized) } else { FRAME };
                // Cover exactly the window's own title bar: the biggest size that fits inside it,
                // and plain face color below the classic bar when that is shorter.
                let base = BASE.get();
                let base = if base > 0 { base } else { look.scale.ceil() };
                let kind = if maximized {
                    luna::Kind::Maximized
                } else if sizable {
                    luna::Kind::Sizable
                } else {
                    luna::Kind::Fixed
                };
                let tall = if xp { kind.caption_h() } else { frame + CAPTION_H };
                let s = base.min((real / tall).max(1));
                let mut text = [0u16; 256];
                let n = GetWindowTextW(target, text.as_mut_ptr(), 256).max(0) as usize;
                let title = String::from_utf16_lossy(&text[..n]);
                let key = format!(
                    "{} {} {} {} {title} {active} {maximized} {s} {style} {ex} {real} {xp} {:?}",
                    r.left, r.top, r.right, r.bottom, entry.pressed
                );
                if key != entry.key {
                    entry.key = key;
                    entry.scale = s;
                    entry.sizable = sizable;
                    entry.maximized = maximized;
                    entry.shown = buttons_for(style, ex);
                    let width = (r.right - r.left + s - 1) / s;
                    let height = ((real + s - 1) / s).max(tall);
                    let mut fb = Framebuffer::new(width, height, look.theme.colors.face);
                    let fonts = Fonts { regular: &look.regular, bold: &look.bold };
                    // 95 and 98 dialogs have no icon; so do windows without a system menu.
                    let plain = !entry.shown.iter().any(|&(b, _)| b == TitleButton::Minimize);
                    let icon = bevel_core::icons::program_group(era);
                    let icon = (!entry.shown.is_empty() && !(plain && era != bevel_core::theme::Era::Win2000))
                        .then_some(&icon);
                    entry.luna = None;
                    if xp {
                        entry.luna =
                            paint_xp(&mut fb, look, &fonts, era, &title, &entry.shown, entry.pressed, kind, active);
                    }
                    entry.dy = 0;
                    if entry.luna.is_none() {
                        // The classic bar at its own height, then as tall as the window's own title bar by
                        // repeating the plain rows of its caption above and below the text and buttons.
                        let base_h = frame + CAPTION_H;
                        let mut base = Framebuffer::new(width, base_h, look.theme.colors.face);
                        paint_caption(
                            &mut base,
                            look.theme,
                            &fonts,
                            era,
                            &title,
                            icon,
                            &entry.shown,
                            entry.pressed,
                            sizable,
                            maximized,
                            active,
                        );
                        let top_extra = (fb.height - base_h).max(0) / 2;
                        entry.dy = top_extra;
                        let w = width as usize;
                        for y in 0..fb.height {
                            let src = if y < frame {
                                y
                            } else if y < frame + top_extra {
                                frame
                            } else if y < frame + top_extra + CAPTION_H {
                                y - top_extra
                            } else {
                                base_h - 1
                            };
                            fb.pixels[y as usize * w..(y as usize + 1) * w]
                                .copy_from_slice(&base.pixels[src as usize * w..(src as usize + 1) * w]);
                        }
                    }
                    entry.fb = Some(fb);
                    InvalidateRect(entry.hwnd, null(), 0);
                }
                // Directly above its window, below whatever is in front of it.
                let above = GetWindow(target, GW_HWNDPREV);
                let after = if !above.is_null() {
                    above
                } else if ex & WS_EX_TOPMOST != 0 {
                    HWND_TOPMOST
                } else {
                    HWND_TOP
                };
                let height = entry.fb.as_ref().map_or(0, |f| f.height) * entry.scale;
                let placed = (r.left, r.top, r.right - r.left, height, after as isize);
                if placed != entry.placed {
                    entry.placed = placed;
                    SetWindowPos(
                        entry.hwnd,
                        after,
                        placed.0,
                        placed.1,
                        placed.2,
                        placed.3,
                        SWP_NOACTIVATE | SWP_SHOWWINDOW,
                    );
                }
            }
            o.retain(|&target, v| {
                let keep = live.contains(&target);
                if !keep {
                    DestroyWindow(v.hwnd);
                }
                keep
            });
        });
    }
}

const SOON: u32 = 16;
const SLOW: u32 = 1000;

thread_local! {
    static PENDING: Cell<bool> = const { Cell::new(false) };
}

/// Asks for one pass soon; many events in a row make one pass.
fn soon() {
    if !PENDING.replace(true) {
        // SAFETY: a thread timer with our callback.
        unsafe { SetTimer(null_mut(), 0, SOON, Some(once)) };
    }
}

unsafe extern "system" fn once(_: HWND, _: u32, id: usize, _: u32) {
    // SAFETY: the timer is ours.
    unsafe { KillTimer(null_mut(), id) };
    PENDING.set(false);
    run();
}

/// The slow timer: catches whatever an event missed.
unsafe extern "system" fn slow(_: HWND, _: u32, _: usize, _: u32) {
    if settings_changed() && OVERLAYS.with(|o| o.try_borrow_mut().is_ok()) {
        // The theme or size was changed in Bevel95: read it again and draw every bar again.
        LOOK.with(|l| *l.borrow_mut() = Some(std::rc::Rc::new(bevel_winkit::look::load())));
        OVERLAYS.with(|o| o.borrow_mut().values_mut().for_each(|v| v.key.clear()));
    }
    run();
}

fn run() {
    // A message from our own window can arrive while this runs; skip that pass.
    if OVERLAYS.with(|o| o.try_borrow_mut().is_ok()) {
        tick();
    }
}

/// A window changed somewhere: only top-level windows matter, and not our own bars.
unsafe extern "system" fn event(_: HWINEVENTHOOK, _: u32, hwnd: HWND, object: i32, child: i32, _: u32, _: u32) {
    if object != 0 || child != 0 || hwnd.is_null() {
        return;
    }
    // Only a real child window is of no interest. An owned dialog (the owner is not its parent here) is a
    // top-level window; a window being destroyed has no parent any more and still counts.
    // SAFETY: queries.
    let child_window = unsafe {
        let parent = GetAncestor(hwnd, GA_PARENT);
        !parent.is_null() && parent != GetDesktopWindow()
    };
    if child_window {
        return;
    }
    if OVERLAYS.with(|o| o.try_borrow().is_ok_and(|o| o.values().any(|v| v.hwnd == hwnd))) {
        return;
    }
    soon();
}

fn create_overlay(target: HWND) -> HWND {
    let name: Vec<u16> = "Bevel95Titlebar\0".encode_utf16().collect();
    // SAFETY: the strings outlive the call; the window is ours.
    unsafe {
        let hwnd = CreateWindowExW(
            WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE,
            name.as_ptr(),
            null(),
            WS_POPUP,
            0,
            0,
            0,
            0,
            null_mut(),
            null_mut(),
            GetModuleHandleW(null()),
            null(),
        );
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, target as isize);
        hwnd
    }
}

fn hit(o: &Overlay, lp: LPARAM) -> Option<TitleButton> {
    let x = i32::from(lp as u16 as i16) / o.scale;
    let y = i32::from((lp >> 16) as u16 as i16) / o.scale - o.dy;
    let width = o.fb.as_ref()?.width;
    if let Some(rec) = &o.luna {
        return luna::button_at(rec, width, x, y).filter(|b| b.enabled).map(|b| b.button);
    }
    o.shown.iter().filter(|&&(_, enabled)| enabled).map(|&(b, _)| b).find(|&b| {
        let r = button_rect(width, o.sizable, o.maximized, b);
        x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
    })
}

fn command(target: HWND, sc: u32) {
    // SAFETY: posting to another window; Windows refuses it for elevated targets.
    unsafe { PostMessageW(target, WM_SYSCOMMAND, sc as usize, 0) };
}

/// Sends `msg` for a caption click at the mouse, as the window's own title bar would.
fn forward(target: HWND, msg: u32) {
    // SAFETY: queries and a post to another window.
    unsafe {
        let mut p = POINT { x: 0, y: 0 };
        GetCursorPos(&mut p);
        let at = ((p.y as u16 as isize) << 16) | (p.x as u16 as isize);
        PostMessageW(target, msg, HTCAPTION as usize, at);
    }
}

fn zoom_command(target: HWND) -> u32 {
    // SAFETY: a query.
    if unsafe { IsZoomed(target) } != 0 { SC_RESTORE } else { SC_MAXIMIZE }
}

unsafe extern "system" fn proc(hwnd: HWND, msg: u32, wp: WPARAM, lp: LPARAM) -> LRESULT {
    // SAFETY: called by Windows for our own window.
    unsafe {
        let target = GetWindowLongPtrW(hwnd, GWLP_USERDATA) as HWND;
        let id = target as isize;
        match msg {
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_GETMINMAXINFO => {
                // Windows would otherwise keep a narrow window's bar at the system's minimum width.
                let info = lp as *mut MINMAXINFO;
                (*info).ptMinTrackSize = POINT { x: 1, y: 1 };
            }
            WM_LBUTTONDOWN => {
                let button = OVERLAYS.with(|o| {
                    let mut o = o.borrow_mut();
                    let v = o.get_mut(&id)?;
                    v.pressed = hit(v, lp);
                    v.key.clear();
                    v.pressed
                });
                if button.is_none() {
                    // The window gets what a click on its own caption sends: moving, snapping.
                    SetForegroundWindow(target);
                    ReleaseCapture();
                    forward(target, WM_NCLBUTTONDOWN);
                }
            }
            WM_LBUTTONDBLCLK => forward(target, WM_NCLBUTTONDBLCLK),
            WM_RBUTTONUP => forward(target, WM_NCRBUTTONUP),
            WM_LBUTTONUP => {
                let button = OVERLAYS.with(|o| {
                    let mut o = o.borrow_mut();
                    let v = o.get_mut(&id)?;
                    let down = v.pressed.take();
                    v.key.clear();
                    down.filter(|&b| hit(v, lp) == Some(b))
                });
                match button {
                    Some(TitleButton::Minimize) => command(target, SC_MINIMIZE),
                    Some(TitleButton::Maximize) => command(target, zoom_command(target)),
                    Some(TitleButton::Help) => command(target, SC_CONTEXTHELP),
                    Some(TitleButton::Close) => command(target, SC_CLOSE),
                    _ => {}
                }
            }
            WM_PAINT => {
                let mut ps: PAINTSTRUCT = std::mem::zeroed();
                let dc = BeginPaint(hwnd, &mut ps);
                OVERLAYS.with(|o| {
                    let o = o.borrow();
                    let Some(v) = o.get(&id) else { return };
                    let Some(fb) = &v.fb else { return };
                    let mut info: BITMAPINFO = std::mem::zeroed();
                    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                    info.bmiHeader.biWidth = fb.width;
                    info.bmiHeader.biHeight = -fb.height;
                    info.bmiHeader.biPlanes = 1;
                    info.bmiHeader.biBitCount = 32;
                    SetStretchBltMode(dc, COLORONCOLOR);
                    StretchDIBits(
                        dc,
                        0,
                        0,
                        fb.width * v.scale,
                        fb.height * v.scale,
                        0,
                        0,
                        fb.width,
                        fb.height,
                        fb.pixels.as_ptr().cast(),
                        &info,
                        DIB_RGB_COLORS,
                        SRCCOPY,
                    );
                });
                EndPaint(hwnd, &ps);
            }
            _ => return DefWindowProcW(hwnd, msg, wp, lp),
        }
        0
    }
}

fn say(text: &str) {
    let text: Vec<u16> = text.encode_utf16().chain([0]).collect();
    let title: Vec<u16> = "Bevel95 title bars\0".encode_utf16().collect();
    // SAFETY: both strings end in a zero and outlive the call.
    unsafe { MessageBoxW(null_mut(), text.as_ptr(), title.as_ptr(), MB_OK | MB_TOPMOST) };
}

fn main() {
    std::panic::set_hook(Box::new(|info| say(&format!("Stopped with an error:\n{info}"))));
    if let Some(n) = std::env::args().nth(1).and_then(|a| a.parse::<i32>().ok()) {
        BASE.set(n.clamp(1, 4));
    }
    let name: Vec<u16> = "Bevel95Titlebar\0".encode_utf16().collect();
    // SAFETY: the strings and structures outlive the calls that read them.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let mut class: WNDCLASSW = std::mem::zeroed();
        class.style = CS_DBLCLKS;
        class.lpfnWndProc = Some(proc);
        class.hInstance = GetModuleHandleW(null());
        class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        class.lpszClassName = name.as_ptr();
        RegisterClassW(&class);
        // The shared art file (bevel95.dat), as every Bevel95 program reads it before drawing.
        if let Err((problem, path)) = bevel_winkit::art_file::load_at_start() {
            say(&bevel_winkit::art_file::words(&problem, &path));
            return;
        }
        // Loads the look now, so a missing or wrong art file shows here and not as silence.
        look();
        settings_changed();
        // Told when windows are created, moved, shown, hidden, renamed, minimized or focused; the
        // calls come back through this thread's message loop, nothing is put into other programs.
        for (from, to) in [(0x0003, 0x0017), (0x8000, 0x800C), (0x8017, 0x8018)] {
            SetWinEventHook(from, to, null_mut(), Some(event), 0, 0, 0);
        }
        SetTimer(null_mut(), 1, SLOW, Some(slow));
        tick();
        say(
            "Title bars are on. Every window gets one; the window in front is the active one.\nClose this from Task Manager (titlebars.exe).",
        );
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
}
