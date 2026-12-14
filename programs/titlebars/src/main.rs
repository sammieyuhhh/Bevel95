//! Prototype: draws Bevel95's title bar over each window's own one.
//! No injection: every bar is a separate no-activate window that sits just above its window.
//! Usage: titlebars.exe [scale]   (whole number; without one, Bevel95's own size). Exit from Task Manager.
#![windows_subsystem = "windows"]
use std::cell::{Cell, RefCell};
use std::collections::HashMap;
use std::ptr::{null, null_mut};

use bevel_core::fb::{Framebuffer, Icon, Rect};
use bevel_core::text::Fonts;
use bevel_core::theme::Theme;
use bevel_core::window::{self, ButtonLook, Frame, TitleButton, CAPTION_H, FRAME};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::Input::KeyboardAndMouse::{ReleaseCapture, SetCapture};
use windows_sys::Win32::UI::WindowsAndMessaging::*;

/// One window's bar.
struct Overlay {
    hwnd: HWND,
    fb: Option<Framebuffer>,
    scale: i32,
    shown: Vec<(TitleButton, bool)>,
    xp: bool,
    sizable: bool,
    maximized: bool,
    pressed: Option<TitleButton>,
    /// Delay caption dragging until the pointer crosses the system threshold, preserving double-clicks.
    drag_origin: Option<POINT>,
    /// What the picture was made from; it is made again when this changes.
    key: String,
}

thread_local! {
    /// Bevel95's look, read once: loading it reads the art file, far too slow to do every tick.
    static LOOK: std::cell::OnceCell<(bevel_core::theme::Era, bevel_winkit::kit::Look)> = const { std::cell::OnceCell::new() };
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
        let hr = DwmGetWindowAttribute(hwnd, DWMWA_EXTENDED_FRAME_BOUNDS as u32, (&raw mut r).cast(), size_of::<RECT>() as u32);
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
        vec![(TitleButton::Minimize, style & MINIMIZEBOX != 0), (TitleButton::Maximize, style & MAXIMIZEBOX != 0), (TitleButton::Close, true)]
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

fn luna_kind(sizable: bool, maximized: bool) -> bevel_core::luna::Kind {
    if maximized {
        bevel_core::luna::Kind::Maximized
    } else if sizable {
        bevel_core::luna::Kind::Sizable
    } else {
        bevel_core::luna::Kind::Fixed
    }
}

#[allow(clippy::too_many_arguments)]
fn paint_caption(fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts, era: bevel_core::theme::Era, title: &str, icon: Option<&Icon>, shown: &[(TitleButton, bool)], pressed: Option<TitleButton>, sizable: bool, maximized: bool, active: bool) {
    let c = &theme.colors;
    let frame = if !sizable { FRAME } else { window::sizable_border(maximized) };
    if theme.bar_style == bevel_core::theme::BarStyle::Xp {
        let kind = luna_kind(sizable, maximized);
        let buttons = shown
            .iter()
            .map(|&(button, enabled)| ButtonLook {
                button,
                rect: window::title_button_rect(fb.width, button),
                pressed: pressed == Some(button) && enabled,
                enabled,
            })
            .collect();
        let icon = bevel_core::icons::program_group(era);
        fb.fill(Rect::new(0, 0, fb.width, fb.height), c.face);
        let record = bevel_core::luna::Record {
            kind,
            title: title.to_string(),
            icon: (!shown.is_empty()).then_some(icon),
            active,
            buttons,
            size: (fb.width, fb.height),
            menu_bar: None,
        };
        bevel_core::luna::paint(fb, &record, None, &fonts.regular);
        return;
    }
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
        .map(|&(button, enabled)| ButtonLook { button, rect: window::title_button_rect(strip.width, button), pressed: pressed == Some(button) && enabled, enabled })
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


unsafe extern "system" fn collect(hwnd: HWND, _: LPARAM) -> i32 {
    FOUND.with(|f| f.borrow_mut().push(hwnd));
    1
}

/// One pass: a bar for every window that can have one, none for the rest, each just above its window.
fn tick() {
    let (era, look) = LOOK.with(|l| l.get_or_init(bevel_winkit::look::load).clone());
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
                    xp: false,
                    sizable: true,
                    maximized: false,
                    pressed: None,
                    drag_origin: None,
                    key: String::new(),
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
                let caption_h = if look.theme.bar_style == bevel_core::theme::BarStyle::Xp {
                    luna_kind(sizable, maximized).caption_h()
                } else {
                    frame + CAPTION_H
                };
                let s = base.min((real / caption_h).max(1));
                let mut text = [0u16; 256];
                let n = GetWindowTextW(target, text.as_mut_ptr(), 256).max(0) as usize;
                let title = String::from_utf16_lossy(&text[..n]);
                let key = format!("{} {} {} {} {title} {active} {maximized} {s} {style} {ex} {real} {:?}", r.left, r.top, r.right, r.bottom, entry.pressed);
                if key != entry.key {
                    entry.key = key;
                    entry.scale = s;
                    entry.sizable = sizable;
                    entry.maximized = maximized;
                    entry.xp = look.theme.bar_style == bevel_core::theme::BarStyle::Xp;
                    entry.shown = buttons_for(style, ex);
                    let width = (r.right - r.left + s - 1) / s;
                    let height = ((real + s - 1) / s).max(caption_h);
                    let mut fb = Framebuffer::new(width, height, look.theme.colors.face);
                    let fonts = Fonts { regular: &look.regular, bold: &look.bold };
                    // 95 and 98 dialogs have no icon; so do windows without a system menu.
                    let plain = !entry.shown.iter().any(|&(b, _)| b == TitleButton::Minimize);
                    let icon = bevel_core::icons::program_group(era);
                    let icon = (!entry.shown.is_empty() && !(plain && era != bevel_core::theme::Era::Win2000)).then_some(&icon);
                    paint_caption(&mut fb, look.theme, &fonts, era, &title, icon, &entry.shown, entry.pressed, sizable, maximized, active);
                    entry.fb = Some(fb);
                    InvalidateRect(entry.hwnd, null(), 0);
                }
                // Directly above its window, below whatever is in front of it.
                let above = GetWindow(target, GW_HWNDPREV);
                let mut above = above;
                while ours.contains(&above) {
                    above = GetWindow(above, GW_HWNDPREV);
                }
                let after = if !above.is_null() {
                    above
                } else if ex & WS_EX_TOPMOST != 0 {
                    HWND_TOPMOST
                } else {
                    HWND_TOP
                };
                SetWindowPos(entry.hwnd, after, r.left, r.top, r.right - r.left, real, SWP_NOACTIVATE | SWP_SHOWWINDOW);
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

unsafe extern "system" fn timer(_: HWND, _: u32, _: usize, _: u32) {
    // A message from our own window can arrive while this runs; skip that pass.
    if OVERLAYS.with(|o| o.try_borrow_mut().is_ok()) {
        tick();
    }
}

fn create_overlay(target: HWND) -> HWND {
    let name: Vec<u16> = "Bevel95Titlebar\0".encode_utf16().collect();
    // SAFETY: the strings outlive the call; the window is ours.
    unsafe {
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_NOACTIVATE, name.as_ptr(), null(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), GetModuleHandleW(null()), null());
        SetWindowLongPtrW(hwnd, GWLP_USERDATA, target as isize);
        hwnd
    }
}

fn hit(o: &Overlay, lp: LPARAM) -> Option<TitleButton> {
    let x = i32::from(lp as u16 as i16) / o.scale;
    let y = i32::from((lp >> 16) as u16 as i16) / o.scale;
    let width = o.fb.as_ref()?.width;
    o.shown.iter().enumerate().find_map(|(index, &(b, _))| {
        let r = if o.xp {
            let kind = luna_kind(o.sizable, o.maximized);
            bevel_core::luna::button_rect(kind, width, o.shown.len() as i32 - 1 - index as i32)
        } else {
            button_rect(width, o.sizable, o.maximized, b)
        };
        (x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h).then_some(b)
    })
}

fn hit_enabled(o: &Overlay, lp: LPARAM) -> Option<TitleButton> {
    let button = hit(o, lp)?;
    o.shown.iter().any(|&(b, enabled)| b == button && enabled).then_some(button)
}

fn command(target: HWND, sc: u32) {
    // SAFETY: posting to another window; Windows refuses it for elevated targets.
    unsafe { PostMessageW(target, WM_SYSCOMMAND, sc as usize, 0) };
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
            WM_LBUTTONDOWN => {
                let occupied = OVERLAYS.with(|o| {
                    let mut o = o.borrow_mut();
                    let Some(v) = o.get_mut(&id) else {
                    return false;
                    };
                    let occupied = hit(v, lp).is_some();
                    v.pressed = hit_enabled(v, lp);
                    v.drag_origin = if occupied {
                        None
                    } else {
                        let mut point = POINT { x: 0, y: 0 };
                        (GetCursorPos(&mut point) != 0).then_some(point)
                    };
                    v.key.clear();
                    occupied
                });
                SetCapture(hwnd);
                if !occupied {
                    SetForegroundWindow(target);
                }
            }
            WM_LBUTTONDBLCLK => {
                let occupied = OVERLAYS.with(|o| o.borrow().get(&id).and_then(|v| hit(v, lp)).is_some());
                if !occupied {
                    OVERLAYS.with(|o| {
                        if let Some(v) = o.borrow_mut().get_mut(&id) {
                            v.drag_origin = None;
                        }
                    });
                    ReleaseCapture();
                    command(target, zoom_command(target));
                }
            }
            WM_MOUSEMOVE => {
                let origin = OVERLAYS.with(|o| o.borrow().get(&id).and_then(|v| v.drag_origin));
                if let Some(origin) = origin {
                    let mut point = POINT { x: 0, y: 0 };
                    if GetCursorPos(&mut point) != 0
                        && ((point.x - origin.x).abs() >= GetSystemMetrics(SM_CXDRAG)
                            || (point.y - origin.y).abs() >= GetSystemMetrics(SM_CYDRAG))
                    {
                        OVERLAYS.with(|o| {
                            if let Some(v) = o.borrow_mut().get_mut(&id) {
                                v.drag_origin = None;
                            }
                        });
                        ReleaseCapture();
                        SetForegroundWindow(target);
                        command(target, SC_MOVE | HTCAPTION);
                    }
                }
            }
            WM_LBUTTONUP => {
                let button = OVERLAYS.with(|o| {
                    let mut o = o.borrow_mut();
                    let v = o.get_mut(&id)?;
                    let down = v.pressed.take();
                    v.drag_origin = None;
                    v.key.clear();
                    down.filter(|&b| hit_enabled(v, lp) == Some(b))
                });
                ReleaseCapture();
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
                    let mut client: RECT = std::mem::zeroed();
                    GetClientRect(hwnd, &mut client);
                    let mut info: BITMAPINFO = std::mem::zeroed();
                    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                    info.bmiHeader.biWidth = fb.width;
                    info.bmiHeader.biHeight = -fb.height;
                    info.bmiHeader.biPlanes = 1;
                    info.bmiHeader.biBitCount = 32;
                    SetStretchBltMode(dc, COLORONCOLOR);
                    StretchDIBits(dc, 0, 0, client.right, client.bottom, 0, 0, fb.width, fb.height, fb.pixels.as_ptr().cast(), &info, DIB_RGB_COLORS, SRCCOPY);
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
        // Loads the look now, so a missing or wrong art file shows here and not as silence.
        LOOK.with(|l| {
            l.get_or_init(bevel_winkit::look::load);
        });
        SetTimer(null_mut(), 1, 30, Some(timer));
        say("Title bars are on. Every window gets one; the window in front is the active one.\nClose this from Task Manager (titlebars.exe).");
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
}
