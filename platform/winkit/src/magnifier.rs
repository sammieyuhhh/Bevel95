//! The private, thread-local Windows magnifier used by Aero's background workers.
//! Each process keeps its own filter list. No image is written out or sent between processes.
use std::cell::Cell;
use std::ptr::{null, null_mut};
use std::sync::{Mutex, atomic::{AtomicU32, Ordering}};
use std::time::{Duration, Instant};
use bevel_core::fb::{Framebuffer, Rect};
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::Graphics::Gdi::HRGN;
use windows_sys::Win32::System::LibraryLoader::GetModuleHandleW;
use windows_sys::Win32::UI::Magnification::{
    MAGIMAGEHEADER, MW_FILTERMODE_EXCLUDE, MagInitialize, MagSetImageScalingCallback, MagSetWindowFilterList,
    MagSetWindowSource, WC_MAGNIFIER,
};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateWindowExW, DestroyWindow, LWA_ALPHA, SetLayeredWindowAttributes,
    WS_CHILD, WS_EX_LAYERED, WS_EX_TOOLWINDOW, WS_POPUP, WS_VISIBLE,
};
use crate::util::wide;

/// Windows' magnifier refused (its log line, counted: `crate::log::counted`).
static MAG_FAILURES: AtomicU32 = AtomicU32::new(0);
/// Our other windows the glass never shows (Windows 7's previews and box of hidden icons, which
/// stand over the bar's top rows with their shadow: DWM's glass showed no window above it), and
/// how many times that list changed (every thread's magnifiers take it again).
static ALSO_OUT: Mutex<Vec<usize>> = Mutex::new(Vec::new());
static OUT_CHANGES: AtomicU32 = AtomicU32::new(0);

pub fn filter_generation() -> u32 { OUT_CHANGES.load(Ordering::SeqCst) }
pub fn host_handle() -> usize { MAGNIFIER.get().host as usize }
pub fn copy_time() -> Duration { COPYING.get() }
pub fn reset_time() { COPYING.set(Duration::ZERO); }

thread_local! {
    /// What the magnifier last showed (its callback runs inside `MagSetWindowSource`, on the
    /// reading thread: the bar's thread and the watcher read at the same time).
    static SHOWN: std::cell::RefCell<Option<Framebuffer>> = const { std::cell::RefCell::new(None) };
    /// The time spent copying the magnifier's pictures (the timings only: `Burst`).
    static COPYING: Cell<Duration> = const { Cell::new(Duration::ZERO) };
}
/// The magnifier's picture, kept as the screen's own pixels: 32-bit, blue first.
unsafe extern "system" fn shown(
    _: HWND,
    src: *mut core::ffi::c_void,
    head: MAGIMAGEHEADER,
    _: *mut core::ffi::c_void,
    _: MAGIMAGEHEADER,
    _: RECT,
    _: RECT,
    _: HRGN,
) -> windows_sys::core::BOOL {
    let (w, h, stride) = (head.width as usize, head.height as usize, head.stride as usize);
    // (A zero stride or size would panic below, inside Windows' call: a panic there aborts the
    // process without giving Windows' taskbar back.)
    if src.is_null() || stride == 0 || w == 0 || h == 0 || stride < 4 * w || head.cbSize < stride * h {
        return 0;
    }
    let began = Instant::now();
    // SAFETY: the magnifier hands `cbSize` bytes of picture at `src` for the call.
    let bytes = unsafe { std::slice::from_raw_parts(src.cast::<u8>(), head.cbSize) };
    let mut fb = Framebuffer::new(w as i32, h as i32, 0);
    // Row by row, each pixel its blue, green and red, opaque (a plain copy: 2026-12-15, a pixel
    // at a time it took a fifth of each read's processor time at size 4).
    for (line, row) in fb.pixels.chunks_exact_mut(w).zip(bytes.chunks_exact(stride)) {
        for (o, p) in line.iter_mut().zip(row.as_chunks::<4>().0) {
            *o = 0xFF00_0000 | u32::from_le_bytes(*p);
        }
    }
    SHOWN.set(Some(fb));
    COPYING.set(COPYING.get() + began.elapsed());
    1
}

/// One magnifier, made for the one size it reads and never resized: the bar it leaves out (null:
/// its filter is set at the next read) and `OUT_CHANGES` when it was set, and the read it last
/// served.
#[derive(Clone, Copy)]
struct Reader {
    mag: HWND,
    left_out: HWND,
    changes: u32,
    size: (i32, i32),
    used: u32,
}

const NO_READER: Reader = Reader { mag: null_mut(), left_out: null_mut(), changes: 0, size: (0, 0), used: 0 };

/// The magnifiers' host window (never shown) and one magnifier for each size read lately (the
/// bar's, the previews', a flyout's): making one costs about 90 ms, a read at its size about 5.
#[derive(Clone, Copy)]
struct Mag {
    host: HWND,
    readers: [Reader; 3],
    reads: u32,
}

thread_local! {
    /// Each thread's magnifiers (the bar's thread's, the watcher's); null until made.
    static MAGNIFIER: Cell<Mag> = const { Cell::new(Mag { host: null_mut(), readers: [NO_READER; 3], reads: 0 }) };
}

fn also_out() -> std::sync::MutexGuard<'static, Vec<usize>> {
    ALSO_OUT.lock().unwrap_or_else(|e| e.into_inner())
}

/// Leaves `hwnd` out of every glass read from now on, as the bar is.
pub fn leave_out(hwnd: HWND) {
    let mut out = also_out();
    if !out.contains(&(hwnd as usize)) {
        out.push(hwnd as usize);
        OUT_CHANGES.fetch_add(1, Ordering::SeqCst);
    }
}

/// Takes `hwnd` off the windows left out (before it is destroyed: the magnifier refuses a list
/// that names a window gone).
pub fn let_in(hwnd: HWND) {
    also_out().retain(|&w| w != hwnd as usize);
    OUT_CHANGES.fetch_add(1, Ordering::SeqCst);
}

/// The bar and the windows left out with it.
fn left_out(bar: HWND) -> Vec<HWND> {
    std::iter::once(bar).chain(also_out().iter().map(|&w| w as HWND)).collect()
}
/// `screen` with other windows left out, read by a magnifier made for it: one that has read takes
/// a new list of windows only later (100 ms later it had, at once it had not: 2026-12-10, Windows
/// 11), so it read them still there.
pub fn read_without(bar: HWND, r: Rect, out: &[usize]) -> Option<Framebuffer> {
    let host = MAGNIFIER.get().host;
    if host.is_null() || r.w <= 0 || r.h <= 0 {
        return None;
    }
    let mut left_out: Vec<HWND> = left_out(bar).into_iter().chain(out.iter().map(|&w| w as HWND)).collect();
    // SAFETY: our own magnifier, made, given its list and read once, then destroyed; `left_out` holds
    // that many windows; its picture comes back through `shown`, within the call.
    unsafe {
        let mag = CreateWindowExW(0, WC_MAGNIFIER, null(), WS_CHILD | WS_VISIBLE, 0, 0, r.w, r.h, host, null_mut(), GetModuleHandleW(null()), null());
        if mag.is_null() {
            return None;
        }
        let read = MagSetImageScalingCallback(mag, Some(shown)) != 0
            && MagSetWindowFilterList(mag, MW_FILTERMODE_EXCLUDE, left_out.len() as i32, left_out.as_mut_ptr()) != 0
            && MagSetWindowSource(mag, RECT { left: r.x, top: r.y, right: r.right(), bottom: r.bottom() }) != 0;
        DestroyWindow(mag);
        let fb = SHOWN.take();
        fb.filter(|f| read && f.width == r.w && f.height == r.h)
    }
}
/// Reads the screen behind `bar` at `r` (on the glass's thread). Nothing is read for an empty `r`.
pub fn read_behind(bar: HWND, r: Rect) -> Option<Framebuffer> {
    if r.w <= 0 || r.h <= 0 {
        return None;
    }
    let mut m = MAGNIFIER.get();
    // SAFETY: plain calls; the class names are valid null-terminated strings, the windows are ours.
    let k = unsafe {
        let module = GetModuleHandleW(null());
        if m.host.is_null() {
            let stat = wide("Static");
            if MagInitialize() != 0 {
                m.host = CreateWindowExW(
                    WS_EX_LAYERED | WS_EX_TOOLWINDOW,
                    stat.as_ptr(),
                    null(),
                    WS_POPUP,
                    0,
                    0,
                    0,
                    0,
                    null_mut(),
                    null_mut(),
                    module,
                    null(),
                );
            }
            if m.host.is_null() {
                crate::log::counted(&MAG_FAILURES, "Aero: Windows' magnifier could not be made; using a solid fallback");
                return None;
            }
            SetLayeredWindowAttributes(m.host, 0, 255, LWA_ALPHA);
        }
        // A magnifier whose window changes size after it read once fails inside Windows (an access
        // violation in magnification.dll, 2026-12-09: the bar's read, then a preview's): one is
        // made for each size read instead, in place of the one read least lately.
        m.reads = m.reads.wrapping_add(1);
        let k = match m.readers.iter().position(|x| !x.mag.is_null() && x.size == (r.w, r.h)) {
            Some(k) => k,
            None => {
                let k = (0..m.readers.len()).min_by_key(|&k| if m.readers[k].mag.is_null() { 0 } else { m.readers[k].used }).unwrap_or(0);
                if !m.readers[k].mag.is_null() {
                    DestroyWindow(m.readers[k].mag);
                }
                let mag = CreateWindowExW(0, WC_MAGNIFIER, null(), WS_CHILD | WS_VISIBLE, 0, 0, r.w, r.h, m.host, null_mut(), module, null());
                if mag.is_null() || MagSetImageScalingCallback(mag, Some(shown)) == 0 {
                    crate::log::counted(&MAG_FAILURES, "Aero: Windows' magnifier could not be made; using a solid fallback");
                    if !mag.is_null() {
                        DestroyWindow(mag);
                    }
                    m.readers[k] = NO_READER;
                    MAGNIFIER.set(m);
                    return None;
                }
                m.readers[k] = Reader { mag, left_out: null_mut(), changes: 0, size: (r.w, r.h), used: 0 };
                k
            }
        };
        m.readers[k].used = m.reads;
        k
    };
    let reader = &mut m.readers[k];
    let changes = OUT_CHANGES.load(Ordering::SeqCst);
    if reader.left_out != bar || reader.changes != changes {
        let mut out = left_out(bar);
        // SAFETY: `reader.mag` is our magnifier; `out` holds that many windows.
        if unsafe { MagSetWindowFilterList(reader.mag, MW_FILTERMODE_EXCLUDE, out.len() as i32, out.as_mut_ptr()) } == 0 {
            crate::log::counted(&MAG_FAILURES, "Aero: the magnifier would not leave the bar out");
            MAGNIFIER.set(m);
            return None;
        }
        reader.left_out = bar;
        reader.changes = changes;
    }
    let mag = reader.mag;
    MAGNIFIER.set(m);
    let source = RECT { left: r.x, top: r.y, right: r.right(), bottom: r.bottom() };
    // SAFETY: `mag` is our magnifier; its picture comes back through `shown`, within the call.
    let read = unsafe { MagSetWindowSource(mag, source) != 0 };
    let fb = SHOWN.take();
    fb.filter(|f| read && f.width == r.w && f.height == r.h)
}
/// This thread's magnifiers go, made again at their next read.
pub fn forget_readers() {
    let mut m = MAGNIFIER.get();
    for r in &mut m.readers {
        if !r.mag.is_null() {
            // SAFETY: this thread's own magnifier.
            unsafe { DestroyWindow(r.mag) };
        }
        *r = NO_READER;
    }
    MAGNIFIER.set(m);
}
