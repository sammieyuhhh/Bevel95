//! Windows 7 folder dress. Windows and file work still go through FolderHost.
use super::*;
use bevel_core::aero_controls::Glass;
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::folder::seven::{self, Destination, Hit};
use bevel_core::scale::Scale;
use bevel_core::seven::glass::{self, Colorization};
use bevel_winkit::magnifier;
use std::sync::{OnceLock, mpsc};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    DispatchMessageW, GetWindowRect, IsIconic, IsWindowVisible, MSG, PM_REMOVE, PeekMessageW, WM_TIMER,
};

#[derive(Clone, Copy, PartialEq)]
struct Style {
    color: Colorization,
    aero: bool,
    transparent: bool,
}
thread_local! {
 static STYLE: Cell<Option<Style>>=const{Cell::new(None)};
}

pub(super) fn settings() -> (Era, Look, Option<look::FolderTabs>) {
    let (era, mut look, tabs, style) = look::folder_settings();
    let Some((color, aero, transparent)) = style else {
        STYLE.set(None);
        return (era, look, tabs);
    };
    STYLE.set(Some(Style { color, aero, transparent }));
    look.theme = &bevel_core::theme::WIN7_DIALOGS;
    look.regular = bevel_core::text::segoe(12, false).clone();
    look.bold = bevel_core::text::segoe(12, true).clone();
    (Era::Win2000, look, Some((tabs::Place::Off, tabs::CloseAt::End)))
}

pub(super) fn dress(form: &mut FolderWindow, place: Place) {
    let frame = STYLE.get().map(|st| {
        let (w, h) = form.size_now();
        Glass {
            glass: Framebuffer::new(w, h, st.color.opaque()),
            at: (0, 0),
            screen: (w, h),
            basic: !st.aero,
            vista: false,
            active: true,
        }
    });
    form.set_seven(frame, place);
}

pub(super) fn click(hwnd: HWND, hit: Hit) {
    if hit == Hit::Refresh {
        run(hwnd, Command::Shared(D::Refresh), false);
        return;
    }
    let mut dest = None;
    let mut read = None;
    kit::update::<FolderHost>(|h| {
        dest = h.form.seven_destination(hit, &h.history);
        if let Some(path) = h.form.seven_waiting() {
            read = Some((h.form.era, path.to_owned()));
        }
    });
    if let Some((era, path)) = read {
        read_tree_rows(hwnd, era, vec![path], OpenedBy::Breadcrumb);
    }
    match dest {
        Some(Destination::Place(p)) => navigate(hwnd, Some(Shows::of_place(&p)), Go::New),
        Some(Destination::Back(steps)) => navigate(hwnd, None, Go::Back(steps)),
        Some(Destination::Forward(steps)) => navigate(hwnd, None, Go::Forward(steps)),
        None => {}
    }
}

pub(super) fn children(h: &mut FolderHost, id: &str, rows: Option<Vec<NodeSpec>>) {
    if h.form.seven_waiting() != Some(id) {
        return;
    }
    let folders = rows
        .unwrap_or_default()
        .into_iter()
        .filter_map(|node| {
            let place = match node.kind {
                NodeKind::Folder | NodeKind::Drive(_) | NodeKind::PlaceFolder => Place::Folder(node.id),
                NodeKind::MyComputer => Place::MyComputer,
                NodeKind::RecycleBin => Place::RecycleBin,
                _ => return None,
            };
            Some((node.name, place))
        })
        .collect();
    h.form.seven_children(id, folders);
}

pub(super) const ARROWS: usize = 0x752;

/// Called only by the existing tree reader, off the window thread. Known
/// folders can be redirected to a server. The list of targets is read once
/// per pane, and no drive is queried until its section is opened.
pub(super) fn pane_rows(era: Era, id: &str) -> Option<Vec<NodeSpec>> {
    use bevel_core::folder::seven::navigation::{LINKS, NET, PC, TARGETS};
    use windows_sys::Win32::UI::Shell::{
        FOLDERID_Documents, FOLDERID_Downloads, FOLDERID_Links, FOLDERID_Music, FOLDERID_Pictures,
        FOLDERID_PublicDocuments, FOLDERID_PublicMusic, FOLDERID_PublicPictures, FOLDERID_PublicVideos, FOLDERID_Videos,
    };
    if id == LINKS {
        let folders = [
            FOLDERID_Links, FOLDERID_Downloads, FOLDERID_Documents, FOLDERID_Music, FOLDERID_Pictures,
            FOLDERID_Videos, FOLDERID_PublicDocuments, FOLDERID_PublicMusic, FOLDERID_PublicPictures, FOLDERID_PublicVideos,
        ];
        return Some(TARGETS.into_iter().zip(folders).filter_map(|(key, guid)| {
            let path = shell::known_folder(&guid)?;
            Some(NodeSpec { id: path.to_string_lossy().into_owned(), name: key.into(),
                kind: NodeKind::PlaceFolder, has_rows: false, hidden: false })
        }).collect());
    }
    if !matches!(id, PC | NET) {
        return tree_rows(era, id);
    }
    let snapshot = read_my_computer(era, true);
    // Network can show known mappings without running network discovery.
    // Its links have distinct ids from the same drives under Computer.
    Some(snapshot.items.into_iter().filter_map(|item| {
        let Picture::Art(Art::Drive(kind)) = item.picture else { return None };
        if id == NET && kind != DriveKind::Network { return None; }
        if matches!(kind, DriveKind::Floppy | DriveKind::Floppy525 | DriveKind::CdRom | DriveKind::Removable)
            && !snapshot.spaces.contains_key(&item.id) { return None; }
        let path = if id == NET { format!("::7-share:{}", item.id) } else { item.id };
        Some(NodeSpec { id: path, name: item.name, kind: NodeKind::Drive(kind), has_rows: id == PC, hidden: false })
    }).collect())
}

// One worker for the process. Keep at most the latest request per live window,
// and deliver only a matching generation, including when an HWND is reused.
pub(super) const READY: usize = 0x751;
#[derive(Clone, Copy)]
struct Request {
    epoch: u64,
    at: Rect,
    monitor: Rect,
    scale: Scale,
    style: Style,
    size: (i32, i32),
    /// Asked because another window moved, showed, hid or came forward (`followed`): read at the
    /// slow pace (`BEHIND_GAP`), and given to the window only when the glass changed.
    behind: bool,
}
struct Work {
    hwnd: usize,
    epoch: u64,
    want: Option<Request>,
    queued: bool,
    done: Option<Glass>,
    /// What the last glass given to the window was made from (`signature`).
    made_from: Option<u64>,
}

/// The least time between two reads asked by another window's event (the person, 2026-12-20:
/// "windows don't often change under you ... more commonly you move a window yourself").
const BEHIND_GAP: Duration = Duration::from_millis(250);
/// The least time between two reads while the window itself moves (`kit::glass_gap` slows it to
/// what the reads and the remade glass cost).
const OWN_GAP: Duration = Duration::from_millis(50);

/// The request that stands after `old` when another is asked (`new`): always the latest place, and
/// asked by the window's own move if either was (latest wins; an own move's quick pace is kept).
fn latest(old: Option<Request>, new: Request) -> Request {
    Request { behind: new.behind && old.is_none_or(|o| o.behind), ..new }
}

/// Whether a read is given to the window: always for its own move or size, for another window's
/// event only when what the glass is made from changed.
fn worth_giving(behind: bool, before: Option<u64>, now: u64) -> bool {
    !behind || before != Some(now)
}

/// What a glass is made from: its pixels and where the window stood.
fn signature(g: &Glass) -> u64 {
    use std::hash::{Hash, Hasher};
    let mut h = std::collections::hash_map::DefaultHasher::new();
    g.glass.pixels.hash(&mut h);
    g.at.hash(&mut h);
    h.finish()
}
static WORK: Mutex<Vec<Work>> = Mutex::new(Vec::new());
static NEXT: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(1);
static READER: OnceLock<mpsc::Sender<usize>> = OnceLock::new();

pub(super) fn forget(hwnd: HWND) {
    if let Ok(mut work) = WORK.lock() {
        work.retain(|w| w.hwnd != hwnd as usize);
    }
}

pub(super) fn refresh(hwnd: HWND) {
    ask(hwnd, false);
}

/// Has the glass of `hwnd` read again: for its own move or size (`behind` false), or because
/// another window changed what is behind it (`followed`).
fn ask(hwnd: HWND, behind: bool) {
    let Some(st) = STYLE.get().filter(|s| s.aero && s.transparent) else {
        forget(hwnd);
        return;
    };
    follow_others();
    let Some(look) = kit::look_of::<FolderHost>() else {
        return;
    };
    let Some(size) = kit::with::<FolderHost, _>(|h| h.form.size_now()) else {
        return;
    };
    let mut r = RECT::default();
    // SAFETY: a live folder window, its current monitor, and initialized output structures.
    let monitor = unsafe {
        if IsIconic(hwnd) != 0 || GetWindowRect(hwnd, &mut r) == 0 {
            return;
        }
        let mut m = MONITORINFO { cbSize: size_of::<MONITORINFO>() as u32, ..Default::default() };
        if GetMonitorInfoW(MonitorFromWindow(hwnd, MONITOR_DEFAULTTONEAREST), &mut m) == 0 {
            return;
        }
        m.rcMonitor
    };
    let rect = |r: RECT| Rect::new(r.left, r.top, rect_w(&r), rect_h(&r));
    let at = rect(r);
    if at.w <= 0 || at.h <= 0 {
        return;
    }
    let id = hwnd as usize;
    let Ok(mut all) = WORK.lock() else {
        return;
    };
    let k = all.iter().position(|w| w.hwnd == id).unwrap_or_else(|| {
        all.push(Work { hwnd: id, epoch: NEXT.fetch_add(1, Ordering::Relaxed), want: None, queued: false, done: None, made_from: None });
        all.len() - 1
    });
    let w = &mut all[k];
    w.want = Some(latest(w.want, Request { epoch: w.epoch, at, monitor: rect(monitor), style: st, scale: look.scale, size, behind }));
    if !w.queued {
        let tx = READER.get_or_init(|| {
            let (tx, rx) = mpsc::channel();
            if bevel_winkit::worker::spawn("folder glass", move || reader(rx)).is_err() {
                log("folders: could not start Aero glass");
            }
            tx
        });
        w.queued = tx.send(id).is_ok();
    }
}

thread_local! {
    /// The window events' hooks of this thread (`follow_others`): set once, kept while it runs.
    static FOLLOWING: Cell<bool> = const { Cell::new(false) };
}

/// Hears other programs' windows move, show, hide or come forward (as the bar's glass and Quick
/// Search's do, `glass::follow` in the bar): each 7 window with clear glass then has its glass read at
/// the slow pace (`BEHIND_GAP`), given to it only when it changed. Set once, on the windows' thread
/// (which pumps messages), the first time a glass is read.
fn follow_others() {
    use windows_sys::Win32::UI::Accessibility::SetWinEventHook;
    use windows_sys::Win32::UI::WindowsAndMessaging::{
        EVENT_OBJECT_HIDE, EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_SHOW, EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_MINIMIZEEND,
        EVENT_SYSTEM_MINIMIZESTART, WINEVENT_OUTOFCONTEXT, WINEVENT_SKIPOWNPROCESS,
    };
    if FOLLOWING.replace(true) {
        return;
    }
    // (only the events that change what lies behind: a window shown, hidden, moved, brought forward,
    // minimized or brought back; not focus, selection or menus: the review of 2026-12-20)
    for (first, last) in [
        (EVENT_OBJECT_SHOW, EVENT_OBJECT_HIDE),
        (EVENT_OBJECT_LOCATIONCHANGE, EVENT_OBJECT_LOCATIONCHANGE),
        (EVENT_SYSTEM_FOREGROUND, EVENT_SYSTEM_FOREGROUND),
        (EVENT_SYSTEM_MINIMIZESTART, EVENT_SYSTEM_MINIMIZEEND),
    ] {
        // SAFETY: a hook of this thread, which pumps messages; `heard` only asks for reads.
        let h = unsafe { SetWinEventHook(first, last, null_mut(), Some(heard), 0, 0, WINEVENT_OUTOFCONTEXT | WINEVENT_SKIPOWNPROCESS) };
        if h.is_null() {
            log("folders: the 7 glass could not hear other windows move; it follows only its own moves");
        }
    }
}

/// Another program's window moved, showed, hid or came forward: every 7 folder window with clear
/// glass reads it again at the slow pace.
unsafe extern "system" fn heard(
    _: windows_sys::Win32::UI::Accessibility::HWINEVENTHOOK,
    _: u32,
    _: HWND,
    object: i32,
    child: i32,
    _: u32,
    _: u32,
) {
    use windows_sys::Win32::UI::WindowsAndMessaging::{CHILDID_SELF, OBJID_WINDOW};
    if object != OBJID_WINDOW || child != CHILDID_SELF as i32 || !STYLE.get().is_some_and(|s| s.aero && s.transparent) {
        return;
    }
    for hwnd in kit::windows::<FolderHost>() {
        // (a window that is moving reads at its own pace: an own request stays one, `latest`)
        kit::scope::<FolderHost, _>(hwnd, || {
            if kit::with::<FolderHost, _>(|h| h.form.is_seven()).unwrap_or(false) {
                ask(hwnd, true);
            }
        });
    }
}

pub(super) fn take(host: &mut FolderHost) -> bool {
    let Some(hwnd) = kit::hwnd::<FolderHost>() else {
        return false;
    };
    let Some(g) = WORK.lock().ok().and_then(|mut all| all.iter_mut().find(|w| w.hwnd == hwnd as usize)?.done.take())
    else {
        return false;
    };
    if host.form.size_now() != (g.glass.width, g.glass.height) || !host.form.is_seven() {
        return false;
    }
    host.form.seven_glass(g);
    true
}

fn reader(rx: mpsc::Receiver<usize>) {
    let mut last: Option<std::time::Instant> = None;
    let mut previous = 0;
    let mut cost = Duration::ZERO;
    while let Ok(id) = rx.recv() {
        let for_others = WORK.lock().ok().and_then(|all| all.iter().find(|w| w.hwnd == id)?.want.map(|r| r.behind)).unwrap_or(false);
        if let Some(at) = last {
            // (the window's own move: as often as the reads and the remade glass allow, `kit::glass_gap`;
            // another window's event: four times a second at most)
            let gap = if for_others { BEHIND_GAP.max(kit::glass_gap(OWN_GAP, cost)) } else { kit::glass_gap(OWN_GAP, cost) };
            std::thread::sleep(gap.saturating_sub(std::time::Instant::now().duration_since(at)));
        }
        let Some(job) = WORK.lock().ok().and_then(|mut all| {
            let w = all.iter_mut().find(|w| w.hwnd == id)?;
            w.queued = false;
            w.want.take()
        }) else {
            continue;
        };
        last = Some(std::time::Instant::now());
        // SAFETY: dispatch only the magnifier worker's own messages. No reads of hidden windows.
        unsafe {
            let mut msg = MSG::default();
            while PeekMessageW(&mut msg, null_mut(), 0, 0, PM_REMOVE) != 0 {
                DispatchMessageW(&msg);
            }
            if IsIconic(id as HWND) != 0 || IsWindowVisible(id as HWND) == 0 {
                continue;
            }
        }
        // A reused magnifier can show the previous exclusion list briefly.
        if previous != job.epoch {
            magnifier::forget_readers();
            previous = job.epoch;
        }
        let read_at = std::time::Instant::now();
        let made = behind(id as HWND, job);
        cost = read_at.elapsed();
        let Some(g) = made else {
            continue;
        };
        let Ok(mut all) = WORK.lock() else {
            continue;
        };
        if let Some(w) = all.iter_mut().find(|w| w.hwnd == id && w.epoch == job.epoch) {
            let sig = signature(&g);
            if !worth_giving(job.behind, w.made_from, sig) {
                // (nothing new behind a still window: the reads stop until something changes again)
                continue;
            }
            w.made_from = Some(sig);
            w.done = Some(g);
            // SAFETY: a notification without pointers, consumed by this same window only.
            unsafe {
                PostMessageW(id as HWND, WM_TIMER, READY, 0);
            }
        }
    }
}


fn behind(hwnd: HWND, job: Request) -> Option<Glass> {
    let Request { at, monitor, scale: s, style, size: (w, h), .. } = job;
    let color = style.color;
    let mut out = Framebuffer::new(w, h, color.opaque());
    // Restrict each read to a strip plus the blur radius. Even on a maximized window
    // the worker never copies a screenful of files to get at eight pixels on each side.
    let top = seven::TOP.min(h);
    let edge = 8.min(w / 2).min((h - top).max(0));
    let pad = s.len(glass::REACH_X.max(glass::REACH_Y)) + 4;
    for r in [
        Rect::new(0, 0, w, top),
        Rect::new(0, h - edge, w, edge),
        Rect::new(0, top, edge, h - top - edge),
        Rect::new(w - edge, top, edge, h - top - edge),
    ] {
        if r.w <= 0 || r.h <= 0 {
            continue;
        }
        let (x, y) = (at.x + s.at(r.x), at.y + s.at(r.y));
        let (left, t) = ((x - pad).max(monitor.x), (y - pad).max(monitor.y));
        let read = Rect::new(
            left,
            t,
            (x + s.len(r.w) + pad).min(monitor.right()) - left,
            (y + s.len(r.h) + pad).min(monitor.bottom()) - t,
        );
        if read.w <= 0 || read.h <= 0 {
            continue;
        }
        let source = magnifier::read_behind(hwnd, read)?;
        let piece = glass::glass_enlarged(&source, (x - left, y - t), r.w, r.h, s, &color);
        out.blit(&piece, r.x, r.y);
    }
    Some(Glass {
        glass: out,
        at: (s.old(at.x - monitor.x), s.old(at.y - monitor.y)),
        screen: (s.old(monitor.w), s.old(monitor.h)),
        active: true,
        basic: false,
        vista: false,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    fn request(x: i32, behind: bool) -> Request {
        let style = Style { color: Colorization::default(), aero: true, transparent: true };
        Request { epoch: 1, at: Rect::new(x, 0, 10, 10), monitor: Rect::new(0, 0, 100, 100), scale: Scale::ONE, style, size: (10, 10), behind }
    }

    /// 2026-12-20: the latest place always wins; a request of the window's own move stays one (its
    /// quick pace) when another window's event asks meanwhile, and the other way round.
    #[test]
    fn the_latest_request_wins_and_an_own_move_keeps_its_pace() {
        let r = latest(None, request(5, true));
        assert!(r.behind && r.at.x == 5);
        let r = latest(Some(request(1, false)), request(7, true));
        assert!(!r.behind && r.at.x == 7, "an own move asked before: still quick, the newest place");
        let r = latest(Some(request(1, true)), request(9, false));
        assert!(!r.behind && r.at.x == 9);
        let r = latest(Some(request(1, true)), request(3, true));
        assert!(r.behind && r.at.x == 3);
    }

    /// A read for another window's event is given only when the glass changed; an own move's always.
    #[test]
    fn a_still_window_takes_only_a_changed_glass() {
        assert!(!worth_giving(true, Some(4), 4));
        assert!(worth_giving(true, Some(4), 5));
        assert!(worth_giving(true, None, 4));
        assert!(worth_giving(false, Some(4), 4));
        let g = |p: u32| Glass { glass: Framebuffer::new(2, 2, p), at: (0, 0), screen: (10, 10), basic: false, vista: false, active: true };
        assert_eq!(signature(&g(1)), signature(&g(1)));
        assert_ne!(signature(&g(1)), signature(&g(2)));
    }
}
