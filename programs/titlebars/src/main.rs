//! Prototype: draws Bevel95's classic title bar over the foreground window's own one.
//! No injection: it is a separate no-activate window that follows the target.
//! Usage: titlebars.exe [scale]   (whole number; without one, Bevel95's own size). Exit from Task Manager.
#![windows_subsystem = "windows"]
use std::cell::RefCell;
use std::ptr::{null, null_mut};

use bevel_core::fb::Framebuffer;
use bevel_core::text::Fonts;
use bevel_core::fb::{Icon, Rect};
use bevel_core::theme::Theme;
use bevel_core::window::{self, ButtonLook, Frame, TitleButton, CAPTION_H, FRAME};
use windows_sys::Win32::Foundation::*;
use windows_sys::Win32::Graphics::Dwm::*;
use windows_sys::Win32::Graphics::Gdi::*;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::HiDpi::*;
use windows_sys::Win32::UI::WindowsAndMessaging::*;


struct State {
    target: HWND,
    fb: Option<Framebuffer>,
    scale: i32,
    /// The size asked for on the command line; `scale` is what fits the window in front.
    base: i32,
    pressed: Option<TitleButton>,
    /// The buttons this window has, left to right, and whether each works.
    shown: Vec<(TitleButton, bool)>,
    sizable: bool,
}

thread_local! {
    /// Bevel95's look, read once: loading it reads the art file, far too slow to do every tick.
    static LOOK: std::cell::OnceCell<(bevel_core::theme::Era, bevel_winkit::kit::Look)> = const { std::cell::OnceCell::new() };
    static STATE: RefCell<State> = const { RefCell::new(State { target: null_mut(), fb: None, scale: 2, base: 0, pressed: None, shown: Vec::new(), sizable: true }) };
}

/// The visible bounds of a window we can skin, or None.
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
        if hr != 0 || ClientToScreen(hwnd, &mut client) == 0 || client.y - r.top < 20 {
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

#[allow(clippy::too_many_arguments)]
fn paint_caption(fb: &mut Framebuffer, theme: &Theme, fonts: &Fonts, era: bevel_core::theme::Era, title: &str, icon: Option<&Icon>, shown: &[(TitleButton, bool)], pressed: Option<TitleButton>, sizable: bool, maximized: bool) {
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
        .map(|&(button, enabled)| ButtonLook { button, rect: window::title_button_rect(strip.width, button), pressed: pressed == Some(button) && enabled, enabled })
        .collect();
    window::paint_frame(&mut strip, theme, fonts, &Frame { era, title, icon, active: true, buttons: &buttons });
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

fn follow(overlay: HWND, state: &mut State) {
    let (era, look) = LOOK.with(|l| l.get_or_init(bevel_winkit::look::load).clone());
    // SAFETY: handles are only queried or are our own.
    unsafe {
        let front = GetForegroundWindow();
        if front != overlay {
            state.target = front;
        }
        let ex = GetWindowLongW(state.target, GWL_EXSTYLE) as u32;
        let Some((r, real)) = bounds(state.target).filter(|_| ex & EX_TOOLWINDOW == 0) else {
            ShowWindow(overlay, SW_HIDE);
            return;
        };
        let style = GetWindowLongW(state.target, GWL_STYLE) as u32;
        let maximized = IsZoomed(state.target) != 0;
        let sizable = style & THICKFRAME != 0;
        state.sizable = sizable;
        state.shown = buttons_for(style, ex);
        let frame = if sizable { window::sizable_border(maximized) } else { FRAME };
        // Cover exactly the window's own title bar: the biggest size that fits inside it, and
        // plain face color below the classic bar when that is shorter.
        // Without a size on the command line, Bevel95's own (Settings > Theme > Size).
        let base = if state.base > 0 { state.base } else { look.scale.ceil() };
        let s = base.min((real / (frame + CAPTION_H)).max(1));
        state.scale = s;
        let width = (r.right - r.left + s - 1) / s;
        let height = ((real + s - 1) / s).max(frame + CAPTION_H);
        let mut text = [0u16; 256];
        let n = GetWindowTextW(state.target, text.as_mut_ptr(), 256).max(0) as usize;
        let title = String::from_utf16_lossy(&text[..n]);
        let mut fb = Framebuffer::new(width, height, look.theme.colors.face);
        let fonts = Fonts { regular: &look.regular, bold: &look.bold };
        // 95 and 98 dialogs have no icon; so do windows without a system menu.
        let plain = !state.shown.iter().any(|&(b, _)| b == TitleButton::Minimize);
        let icon = bevel_core::icons::program_group(era);
        let icon = (!state.shown.is_empty() && !(plain && era != bevel_core::theme::Era::Win2000)).then_some(&icon);
        paint_caption(&mut fb, look.theme, &fonts, era, &title, icon, &state.shown, state.pressed, sizable, maximized);
        state.fb = Some(fb);
        SetWindowPos(overlay, HWND_TOPMOST, r.left, r.top, r.right - r.left, height * s, SWP_NOACTIVATE | SWP_SHOWWINDOW);
        InvalidateRect(overlay, null(), 0);
    }
}

fn hit(state: &State, lp: LPARAM) -> Option<TitleButton> {
    let x = i32::from(lp as u16 as i16) / state.scale;
    let y = i32::from((lp >> 16) as u16 as i16) / state.scale;
    let width = state.fb.as_ref()?.width;
    // SAFETY: a query.
    let maximized = unsafe { IsZoomed(state.target) } != 0;
    state.shown.iter().filter(|&&(_, enabled)| enabled).map(|&(b, _)| b).find(|&b| {
        let r = button_rect(width, state.sizable, maximized, b);
        x >= r.x && x < r.x + r.w && y >= r.y && y < r.y + r.h
    })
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
        match msg {
            WM_TIMER => STATE.with(|s| {
                if let Ok(mut s) = s.try_borrow_mut() {
                    follow(hwnd, &mut s);
                }
            }),
            WM_MOUSEACTIVATE => return MA_NOACTIVATE as LRESULT,
            WM_LBUTTONDOWN => {
                let (target, button) = STATE.with(|s| {
                    let mut s = s.borrow_mut();
                    s.pressed = hit(&s, lp);
                    (s.target, s.pressed)
                });
                if button.is_none() {
                    SetForegroundWindow(target);
                    command(target, SC_MOVE | HTCAPTION);
                }
            }
            WM_LBUTTONDBLCLK => command(STATE.with(|s| s.borrow().target), zoom_command(STATE.with(|s| s.borrow().target))),
            WM_LBUTTONUP => {
                let (target, button) = STATE.with(|s| {
                    let mut s = s.borrow_mut();
                    let down = s.pressed.take();
                    (s.target, down.filter(|&b| hit(&s, lp) == Some(b)))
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
                STATE.with(|s| {
                    let s = s.borrow();
                    let Some(fb) = &s.fb else { return };
                    let mut info: BITMAPINFO = std::mem::zeroed();
                    info.bmiHeader.biSize = size_of::<BITMAPINFOHEADER>() as u32;
                    info.bmiHeader.biWidth = fb.width;
                    info.bmiHeader.biHeight = -fb.height;
                    info.bmiHeader.biPlanes = 1;
                    info.bmiHeader.biBitCount = 32;
                    SetStretchBltMode(dc, COLORONCOLOR);
                    StretchDIBits(dc, 0, 0, fb.width * s.scale, fb.height * s.scale, 0, 0, fb.width, fb.height, fb.pixels.as_ptr().cast(), &info, DIB_RGB_COLORS, SRCCOPY);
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
        STATE.with(|s| {
            let mut s = s.borrow_mut();
            s.base = n.clamp(1, 4);
        });
    }
    let name: Vec<u16> = "Bevel95Titlebar\0".encode_utf16().collect();
    // SAFETY: the strings and structures outlive the calls that read them.
    unsafe {
        SetProcessDpiAwarenessContext(DPI_AWARENESS_CONTEXT_PER_MONITOR_AWARE_V2);
        let instance = GetModuleHandleW(null());
        let mut class: WNDCLASSW = std::mem::zeroed();
        class.style = CS_DBLCLKS;
        class.lpfnWndProc = Some(proc);
        class.hInstance = instance;
        class.hCursor = LoadCursorW(null_mut(), IDC_ARROW);
        class.lpszClassName = name.as_ptr();
        RegisterClassW(&class);
        let hwnd = CreateWindowExW(WS_EX_TOOLWINDOW | WS_EX_TOPMOST | WS_EX_NOACTIVATE, name.as_ptr(), null(), WS_POPUP, 0, 0, 0, 0, null_mut(), null_mut(), instance, null());
        SetTimer(hwnd, 1, 30, None);
        // Loads the look now, so a missing or wrong art file shows here and not as silence.
        LOOK.with(|l| {
            l.get_or_init(bevel_winkit::look::load);
        });
        say("Title bars are on. Click another window.\nClose this from Task Manager (titlebars.exe).");
        let mut msg: MSG = std::mem::zeroed();
        while GetMessageW(&mut msg, null_mut(), 0, 0) > 0 {
            DispatchMessageW(&msg);
        }
    }
}
