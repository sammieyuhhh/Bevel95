//! The look's mouse pointers for the whole screen while the bar runs (decisions.md, "The look's
//! mouse pointers" and its "Repairs after the review of 2026-12-08"; the pictures are
//! `bevel_core::system_pointers`, what to do when is `bevel_core::pointer_rule`).
//!
//! Put on with `SetSystemCursor` for each of the fourteen roles (it takes the pointer it is given
//! and destroys it later: each apply makes new ones), all or none: every pointer is made first, and
//! if one cannot be made none is put on. Given back with `SystemParametersInfoW(SPI_SETCURSORS)`,
//! which makes Windows load the person's own pointers again from their settings. Nothing is ever
//! written: no registry value, no scheme, no file; a pointer setting of the person's is only read.
//!
//! This file only makes the calls: `sync` (the bar's tick) gathers what is seen (the look, the
//! person's settings, the arrow once a second while the look's are on), asks the rule
//! (`pointer_rule::Rule::step`) and does what it says. Before the first pointer of an apply goes on,
//! the session's mark (a global atom, `pointer_rule::MARK`) is added; every give-back (this bar's,
//! `--restore`, restore-taskbar.exe) reloads Windows' pointers only when that mark is there or this
//! process knows its pointers are on, and takes the mark away after.

use std::ptr::null_mut;
use std::sync::atomic::{AtomicBool, AtomicU8, Ordering};
use std::sync::{Mutex, OnceLock};
use std::time::Instant;

use bevel_core::pointer_rule::{self as rule, Action, Arrow, Aside, GaveBack, Kind, Look, Mark, Outcome, Rule, Seen};
use bevel_core::system_pointers::{self as sp, Decision, Facts, Role, Scheme, Set};
use bevel_winkit::log::{log, log_win32};
use bevel_winkit::util::wide;
use windows_sys::Win32::Foundation::{ERROR_MORE_DATA, ERROR_SUCCESS, GetLastError};
use windows_sys::Win32::Graphics::Gdi::{BITMAP, DeleteObject, GetBitmapBits, GetObjectW, HBITMAP};
use windows_sys::Win32::System::DataExchange::{GlobalAddAtomW, GlobalDeleteAtom, GlobalFindAtomW};
use windows_sys::Win32::System::Registry::{
    HKEY, HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE, KEY_READ, REG_EXPAND_SZ, REG_SZ, RRF_RT_REG_DWORD, RegCloseKey,
    RegEnumValueW, RegGetValueW, RegOpenKeyExW,
};
use windows_sys::Win32::System::SystemInformation::GetWindowsDirectoryW;
use windows_sys::Win32::UI::WindowsAndMessaging::{
    CreateIconFromResourceEx, DestroyCursor, GetIconInfo, HCURSOR, ICONINFO, IDC_ARROW, LR_DEFAULTCOLOR, LoadCursorW,
    SPI_SETCURSORS, SetSystemCursor, SystemParametersInfoW,
};

/// This process may have pointers of Bevel95's on (any thread may give them back: the panic hook).
/// Set before the first SetSystemCursor of an apply, cleared by a give-back that worked.
static MAYBE_OURS: AtomicBool = AtomicBool::new(false);
/// settings.txt's `pointers` (None: the default).
static SETTING: Mutex<Option<bool>> = Mutex::new(None);
/// Why the bar stepped aside (0 not, 1 another program, 2 a look that could not be made): read by
/// Bevel95 Settings.
static ASIDE: AtomicU8 = AtomicU8::new(0);
/// The clock the rule is given (milliseconds since the first look).
static START: OnceLock<Instant> = OnceLock::new();

/// How often the person's pointer settings are read while they keep Windows' own (milliseconds).
const READ_EVERY: u64 = 2_000;

#[derive(Default)]
struct State {
    /// Made at the first look, with the session's mark as it is then (an earlier bar's leftovers).
    rule: Option<Rule>,
    /// The person's pointer settings as last read (at the start, on every notification, while they
    /// keep Windows' own every `READ_EVERY`, and when the arrow was replaced).
    facts: Option<Facts>,
    facts_read: Option<u64>,
    /// Read the facts again at the next look (a notification, a change of the setting).
    read_facts: bool,
    /// The decision last logged.
    logged: Option<(Decision, Look)>,
}

thread_local! {
    static STATE: std::cell::RefCell<State> = std::cell::RefCell::new(State::default());
}

fn now() -> u64 {
    START.get_or_init(Instant::now).elapsed().as_millis() as u64
}

/// The session's mark: a global atom (the table lives as long as the session; nothing on disk).
pub struct Atom {
    name: Vec<u16>,
}

impl Atom {
    pub fn named(name: &str) -> Atom {
        Atom { name: wide(name) }
    }

    pub fn session() -> Atom {
        Atom::named(rule::MARK)
    }
}

impl Mark for Atom {
    fn present(&self) -> bool {
        // SAFETY: a null-terminated name.
        unsafe { GlobalFindAtomW(self.name.as_ptr()) != 0 }
    }
    fn add(&self) -> bool {
        // SAFETY: a null-terminated name.
        unsafe { GlobalAddAtomW(self.name.as_ptr()) != 0 }
    }
    fn delete_one(&self) -> bool {
        // SAFETY: a null-terminated name; the atom just found.
        unsafe {
            let atom = GlobalFindAtomW(self.name.as_ptr());
            if atom == 0 {
                return false;
            }
            GlobalDeleteAtom(atom);
        }
        true
    }
}

/// settings.txt's `pointers`, at the start and whenever Bevel95 Settings or the welcome set it (a
/// change of it is a new situation for the rule: a resting look is tried afresh).
pub fn set_setting(setting: Option<bool>) {
    if let Ok(mut s) = SETTING.lock() {
        *s = setting;
    }
    STATE.with(|s| s.borrow_mut().read_facts = true);
}

pub fn setting() -> Option<bool> {
    SETTING.lock().map(|s| *s).unwrap_or(None)
}

/// The person's "put them back" (the box unticked and ticked again, OK or Apply): the rule tries
/// afresh at the next look.
pub fn retry() {
    let was = STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.read_facts = true;
        s.rule.as_mut().and_then(|r| {
            let was = r.aside();
            r.retry();
            was
        })
    });
    ASIDE.store(0, Ordering::SeqCst);
    if was.is_some() {
        log("pointers: the box was ticked again: Bevel95 tries the look's pointers afresh");
    }
}

/// Why the bar stepped aside now, for Bevel95 Settings' line.
pub fn aside() -> Option<Aside> {
    match ASIDE.load(Ordering::SeqCst) {
        1 => Some(Aside::OtherProgram),
        2 => Some(Aside::Unbuildable),
        _ => None,
    }
}

fn publish_aside(a: Option<Aside>) {
    ASIDE.store(
        match a {
            None => 0,
            Some(Aside::OtherProgram) => 1,
            Some(Aside::Unbuildable) => 2,
        },
        Ordering::SeqCst,
    );
}

/// What Windows' pointer settings are now (read only).
pub fn facts() -> Facts {
    let size = read_dword("Software\\Microsoft\\Accessibility", "CursorSize");
    let kind = read_dword("Software\\Microsoft\\Accessibility", "CursorType");
    let base = read_dword("Control Panel\\Cursors", "CursorBaseSize");
    let scheme = sp::scheme(&cursor_values(), &windows_dir(), windows_files());
    Facts {
        accessibility: sp::accessibility(size, kind, base) || scheme == Scheme::Accessibility,
        own_scheme: scheme == Scheme::Own,
    }
}

/// The files of Windows' registered pointer schemes other than the standard ones (read once).
fn windows_files() -> &'static [String] {
    static FILES: OnceLock<Vec<String>> = OnceLock::new();
    FILES.get_or_init(|| {
        let schemes: Vec<String> = text_values(
            HKEY_LOCAL_MACHINE,
            "SOFTWARE\\Microsoft\\Windows\\CurrentVersion\\Control Panel\\Cursors\\Schemes",
            8192,
        )
        .into_iter()
        .map(|(_, v)| v)
        .collect();
        sp::windows_scheme_files(&schemes, &windows_dir())
    })
}

/// Windows told the bar something after which it may have loaded its own pointers again
/// (WM_SETTINGCHANGE for the pointers, a display or DPI change, a session coming back, a theme).
pub fn windows_reloaded(why: &str) {
    let ours = STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.read_facts = true;
        s.rule.as_mut().is_some_and(|r| {
            r.reloaded();
            r.on().is_some()
        })
    });
    if ours {
        log(&format!("pointers: Windows may have loaded its own pointers again ({why}): looking"));
    }
}

/// Keeps what shows equal to what should: `look` is whose pointers at which factor while the bar is
/// the person's taskbar, `None` while it is not (switched to Windows' taskbar, the session ending, a
/// panic). Cheap when nothing changed; called by the bar's tick and after every change of look,
/// style, size or the setting.
pub fn sync(look: Option<Look>) {
    let now = now();
    start_once();
    // The person's settings: read at a notification, and every `READ_EVERY` while they keep
    // Windows' own (no message says when they change back).
    let read = STATE.with(|s| {
        let mut s = s.borrow_mut();
        let asked = std::mem::take(&mut s.read_facts);
        let keeping = s.facts.is_some_and(|f| matches!(sp::decide(setting(), f), Decision::Accessibility | Decision::OwnScheme));
        asked || s.facts.is_none() || (keeping && s.facts_read.is_none_or(|t| now.saturating_sub(t) >= READ_EVERY))
    });
    if read {
        store_facts(now);
    }
    let wants = look.is_some() && STATE.with(|s| s.borrow().rule.as_ref().is_some_and(|r| r.wants_look(now)));
    let arrow = if wants { arrow_fingerprint().map_or(Arrow::Unreadable, Arrow::Seen) } else { Arrow::NotLooked };
    // Replaced: read the person's settings again first (they may have chosen their own meanwhile).
    if STATE.with(|s| s.borrow().rule.as_ref().is_some_and(|r| r.replaced(arrow))) {
        store_facts(now);
    }
    let setting = setting();
    let facts = STATE.with(|s| s.borrow().facts).unwrap_or_default();
    let decision = sp::decide(setting, facts);
    if let Some(look) = look {
        let changed = STATE.with(|s| s.borrow_mut().logged.replace((decision, look)) != Some((decision, look)));
        if changed {
            log(&format!("pointers: {} for {} at {}", decision.word(), look.0.title(), grade_words(look.1)));
        }
    }
    let action =
        STATE.with(|s| s.borrow_mut().rule.as_mut().map_or(Action::Nothing, |r| r.step(Seen { now, want: look, setting, decision, arrow })));
    act(action);
}

fn store_facts(now: u64) {
    let f = facts();
    STATE.with(|s| {
        let mut s = s.borrow_mut();
        s.facts = Some(f);
        s.facts_read = Some(now);
    });
}

/// The rule made at the first look, with the session's mark as it is then: an earlier Bevel95 that
/// was killed may have left its pointers on (cleared at this first look whatever this bar decides).
fn start_once() {
    let started = STATE.with(|s| s.borrow().rule.is_some());
    if started {
        return;
    }
    let leftover = Atom::session().present();
    if leftover {
        log("pointers: an earlier Bevel95 left its pointers on in this session (its mark is there): cleared or replaced now");
    }
    STATE.with(|s| s.borrow_mut().rule = Some(Rule::new(leftover)));
}

/// Does what the rule says (no borrow of the state is held meanwhile: a give-back tells the rule).
fn act(action: Action) {
    match action {
        Action::Nothing => {}
        Action::Apply(look, kind) => {
            if let Kind::PutBack(n) = kind {
                log(&format!(
                    "pointers: the look's pointers were replaced (by Windows or another program): put back ({n} of {} within ten minutes)",
                    rule::PUT_BACKS
                ));
            }
            let outcome = apply(look);
            let next = STATE.with(|s| s.borrow_mut().rule.as_mut().map_or(Action::Nothing, |r| r.applied(outcome, now())));
            act(next);
        }
        Action::GiveBack(why) => {
            if why == rule::Why::OtherProgram {
                log(
                    "pointers: the look's pointers were replaced a third time within ten minutes (another program sets them): Bevel95 steps aside until the look, style, size or setting changes, or the box is unticked and ticked",
                );
            }
            give_back(why.words());
        }
        Action::Rest(_) => {
            log("pointers: this look's pointers could not be made: Windows' own are shown until the look, style, size or setting changes");
        }
    }
    publish_aside(STATE.with(|s| s.borrow().rule.as_ref().and_then(Rule::aside)));
}

/// The Windows calls of an apply (`apply_with`), a seam for the tests.
trait Session {
    type Pointer: Copy;
    /// Makes the role's pointer of `set` at `factor` (Err: Windows' error number).
    fn make(&mut self, set: Set, role: Role, factor: i32) -> Result<Self::Pointer, u32>;
    /// A pointer made and not handed to Windows.
    fn destroy(&mut self, p: Self::Pointer);
    /// `SetSystemCursor`: true when Windows took it (it owns it from then on).
    fn hand_over(&mut self, p: Self::Pointer, role: Role) -> bool;
    /// Before the first pointer is handed over: the session's mark, and this process's flag.
    fn mark(&mut self);
}

/// How an apply went, with what the log says.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Applied {
    Done,
    /// Pointer `index` (0 to 13) could not be made: every one made before it destroyed, none handed.
    NotMade { index: usize, error: u32 },
    /// Windows refused pointer `index` after `index` others were put on: it and the rest destroyed.
    Refused { index: usize },
}

/// All or none: every pointer made first; the mark before the first is handed over; one refused
/// destroys itself and every one not yet handed over (the rule then gives back the ones handed).
fn apply_with<S: Session>(s: &mut S, (set, factor): Look) -> Applied {
    let mut made = Vec::with_capacity(Role::ALL.len());
    for (index, role) in Role::ALL.into_iter().enumerate() {
        match s.make(set, role, factor) {
            Ok(p) => made.push((role, p)),
            Err(error) => {
                for (_, p) in made {
                    s.destroy(p);
                }
                return Applied::NotMade { index, error };
            }
        }
    }
    s.mark();
    let mut left = made.into_iter();
    let mut refused = None;
    for (index, (role, p)) in left.by_ref().enumerate() {
        if !s.hand_over(p, role) {
            s.destroy(p);
            refused = Some(index);
            break;
        }
    }
    match refused {
        Some(index) => {
            for (_, p) in left {
                s.destroy(p);
            }
            Applied::Refused { index }
        }
        None => Applied::Done,
    }
}

/// The pointer's bytes as Windows makes a pointer of them.
fn make_pointer(set: Set, role: Role, factor: i32) -> Result<HCURSOR, u32> {
    let p = sp::picture(set, role, factor);
    let side = sp::canvas(&p);
    let bytes = if p.is_animated() { sp::ani_bytes(&p) } else { sp::resource_bytes(&p, 0) };
    // SAFETY: a buffer of the length given, holding a cursor resource or an animated cursor.
    let c = unsafe { CreateIconFromResourceEx(bytes.as_ptr(), bytes.len() as u32, 0, 0x0003_0000, side, side, LR_DEFAULTCOLOR) };
    if c.is_null() {
        // SAFETY: a plain query.
        Err(unsafe { GetLastError() })
    } else {
        Ok(c)
    }
}

/// The session itself.
struct Live;

impl Session for Live {
    type Pointer = HCURSOR;
    fn make(&mut self, set: Set, role: Role, factor: i32) -> Result<HCURSOR, u32> {
        make_pointer(set, role, factor)
    }
    fn destroy(&mut self, p: HCURSOR) {
        // SAFETY: a pointer made here and not handed to Windows.
        unsafe { DestroyCursor(p) };
    }
    fn hand_over(&mut self, p: HCURSOR, role: Role) -> bool {
        // SAFETY: a pointer made here; Windows owns it from here on when it takes it.
        let ok = unsafe { SetSystemCursor(p, role.ocr()) } != 0;
        if !ok {
            log_win32(&format!("SetSystemCursor ({})", role.name()));
        }
        ok
    }
    fn mark(&mut self) {
        MAYBE_OURS.store(true, Ordering::SeqCst);
        if !rule::put_mark(&Atom::session()) {
            log_win32("GlobalAddAtomW (the pointers' mark; this bar still gives them back itself)");
        }
    }
}

/// A pointer grade in the log's words: "factor 2", or "size 1.5 drawn sharp" (`sp::grade`).
fn grade_words(grade: i32) -> String {
    if grade >= sp::SHARP {
        let q = grade - sp::SHARP;
        format!("size {} drawn sharp ({} px)", f64::from(q) / 4.0, 8 * q)
    } else {
        format!("factor {grade}")
    }
}

/// Puts the look's pointers on, all or none, and says how it went.
fn apply(look: Look) -> Outcome {
    let (set, factor) = look;
    let started = Instant::now();
    match apply_with(&mut Live, look) {
        Applied::Done => {
            let arrow = arrow_fingerprint();
            log(&format!(
                "pointers: {}'s 14 pointers put on at {} ({} ms; the arrow now {})",
                set.title(),
                grade_words(factor),
                started.elapsed().as_millis(),
                arrow_size().map_or_else(|| "not read".to_string(), |(w, h)| format!("{w}x{h}"))
            ));
            Outcome::Done { arrow }
        }
        Applied::NotMade { index, error } => {
            log(&format!("pointers: pointer {} of 14 could not be made (error {error}); none put on", index + 1));
            Outcome::Unbuildable
        }
        Applied::Refused { index } => {
            log(&format!("pointers: Windows refused pointer {} of 14 after {index} were put on: all or none", index + 1));
            Outcome::Refused
        }
    }
}

/// Asks Windows to load its own pointers again (from the person's settings; nothing written, no
/// message sent).
fn reload() -> bool {
    // SAFETY: a plain request with no buffer.
    unsafe { SystemParametersInfoW(SPI_SETCURSORS, 0, null_mut(), 0) != 0 }
}

/// The give-back of every path of this process: `known` as this process's flag says, the mark,
/// `reload`; how it went.
fn give_back_on(mark: &dyn Mark, flag: &AtomicBool, reload: &mut dyn FnMut() -> bool) -> GaveBack {
    let known = flag.swap(false, Ordering::SeqCst);
    let out = rule::give_back_with(mark, known, reload);
    if out == GaveBack::Failed {
        flag.store(true, Ordering::SeqCst);
    }
    out
}

/// Gives the person's own pointers back if Bevel95's may be on (any thread: Exit, Restart,
/// switching to Windows' taskbar, the session ending, the panic hook, and the rule's give-backs).
pub fn give_back(why: &str) {
    match give_back_on(&Atom::session(), &MAYBE_OURS, &mut reload) {
        GaveBack::NothingOn => {}
        GaveBack::Done => log(&format!("pointers: Windows' own pointers loaded again ({why})")),
        GaveBack::Failed => log_win32(&format!("SystemParametersInfoW SPI_SETCURSORS (Windows' own pointers could not be loaded again: {why})")),
    }
    // `try_with`: from the panic hook on another thread, or while the thread ends.
    let _ = STATE.try_with(|s| {
        if let Ok(mut s) = s.try_borrow_mut()
            && let Some(r) = s.rule.as_mut()
        {
            r.given_back();
        }
    });
}

/// `--restore`: Windows' own pointers back when the session's mark says Bevel95's may be on (a bar
/// ended by force could not give them back); nothing when it is not there (another program's
/// pointers, a magnifier's, stay as they are).
pub fn give_back_always() {
    match rule::give_back_with(&Atom::session(), false, &mut reload) {
        GaveBack::NothingOn => {}
        GaveBack::Done => log("--restore: Windows' own pointers loaded again (Bevel95's mark was there)"),
        GaveBack::Failed => log_win32("SystemParametersInfoW SPI_SETCURSORS (--restore)"),
    }
}

/// A fingerprint of the arrow Windows shows now (its hot spot, mask and color bits): what tells
/// whether Windows loaded its own pointers again.
fn arrow_fingerprint() -> Option<u64> {
    // SAFETY: the shared system arrow (never destroyed).
    fingerprint_of(unsafe { LoadCursorW(null_mut(), IDC_ARROW) })
}

/// The fingerprint of any pointer (its hot spot, mask and color bits).
fn fingerprint_of(cursor: HCURSOR) -> Option<u64> {
    with_cursor(cursor, |info| {
        let mut h: u64 = 0xcbf2_9ce4_8422_2325;
        let mut eat = |bytes: &[u8]| {
            for b in bytes {
                h = (h ^ u64::from(*b)).wrapping_mul(0x100_0000_01b3);
            }
        };
        eat(&info.xHotspot.to_le_bytes());
        eat(&info.yHotspot.to_le_bytes());
        for bitmap in [info.hbmMask, info.hbmColor] {
            eat(&bitmap_bits(bitmap));
        }
        h
    })
}

/// The arrow's size now (its mask's width and the height of one picture), for the log.
fn arrow_size() -> Option<(i32, i32)> {
    with_arrow(|info| {
        let b = bitmap_info(info.hbmMask).unwrap_or(BITMAP {
            bmType: 0,
            bmWidth: 0,
            bmHeight: 0,
            bmWidthBytes: 0,
            bmPlanes: 0,
            bmBitsPixel: 0,
            bmBits: null_mut(),
        });
        let h = if info.hbmColor.is_null() { b.bmHeight / 2 } else { b.bmHeight };
        (b.bmWidth, h)
    })
}

/// `f` with the arrow's ICONINFO; its two bitmaps are deleted after.
fn with_arrow<T>(f: impl FnOnce(&ICONINFO) -> T) -> Option<T> {
    // SAFETY: the shared system arrow (never destroyed).
    with_cursor(unsafe { LoadCursorW(null_mut(), IDC_ARROW) }, f)
}

/// `f` with the ICONINFO of `cursor` (null: None); its two bitmaps are deleted after.
fn with_cursor<T>(cursor: HCURSOR, f: impl FnOnce(&ICONINFO) -> T) -> Option<T> {
    // SAFETY: a pointer handle; GetIconInfo's bitmaps are ours to delete.
    unsafe {
        if cursor.is_null() {
            return None;
        }
        let mut info: ICONINFO = std::mem::zeroed();
        if GetIconInfo(cursor, &mut info) == 0 {
            return None;
        }
        let out = f(&info);
        for b in [info.hbmMask, info.hbmColor] {
            if !b.is_null() {
                DeleteObject(b);
            }
        }
        Some(out)
    }
}

fn bitmap_info(bitmap: HBITMAP) -> Option<BITMAP> {
    if bitmap.is_null() {
        return None;
    }
    // SAFETY: a bitmap handle and a buffer of the size given.
    unsafe {
        let mut b: BITMAP = std::mem::zeroed();
        (GetObjectW(bitmap, size_of::<BITMAP>() as i32, (&mut b as *mut BITMAP).cast()) != 0).then_some(b)
    }
}

fn bitmap_bits(bitmap: HBITMAP) -> Vec<u8> {
    let Some(b) = bitmap_info(bitmap) else { return Vec::new() };
    let len = (b.bmWidthBytes * b.bmHeight).clamp(0, 1 << 20) as usize;
    let mut bits = vec![0u8; len];
    // SAFETY: a buffer of the length given.
    let n = unsafe { GetBitmapBits(bitmap, len as i32, bits.as_mut_ptr().cast()) };
    bits.truncate(n.max(0) as usize);
    bits
}

fn read_dword(key: &str, value: &str) -> Option<u32> {
    let (key, value) = (wide(key), wide(value));
    let mut data = 0u32;
    let mut size = 4u32;
    // SAFETY: valid strings and a DWORD buffer of the size given.
    let status = unsafe {
        RegGetValueW(
            HKEY_CURRENT_USER,
            key.as_ptr(),
            value.as_ptr(),
            RRF_RT_REG_DWORD,
            null_mut(),
            (&mut data as *mut u32).cast(),
            &mut size,
        )
    };
    (status == ERROR_SUCCESS).then_some(data)
}

/// The text values under HKCU\Control Panel\Cursors (name, text as stored), read only.
fn cursor_values() -> Vec<(String, String)> {
    text_values(HKEY_CURRENT_USER, "Control Panel\\Cursors", 1024)
}

/// The text values of `key` under `root` (name, text as stored, unexpanded), read only; a value
/// longer than `chars` is listed as "(long)".
fn text_values(root: HKEY, key: &str, chars: usize) -> Vec<(String, String)> {
    let mut out = Vec::new();
    let key = wide(key);
    // SAFETY: a key opened for reading and closed; buffers of the sizes given.
    unsafe {
        let mut handle: HKEY = null_mut();
        if RegOpenKeyExW(root, key.as_ptr(), 0, KEY_READ, &mut handle) != ERROR_SUCCESS {
            return out;
        }
        let mut data = vec![0u16; chars];
        for i in 0..256u32 {
            let mut name = [0u16; 256];
            let mut name_len = name.len() as u32;
            let mut kind = 0u32;
            let mut data_len = (data.len() * 2) as u32;
            let status = RegEnumValueW(
                handle,
                i,
                name.as_mut_ptr(),
                &mut name_len,
                null_mut(),
                &mut kind,
                data.as_mut_ptr().cast(),
                &mut data_len,
            );
            if status != ERROR_SUCCESS {
                // ERROR_MORE_DATA for a value too long to be a pointer's file: counted as a scheme of
                // the person's own only if it is a role's (its name is known).
                if status == ERROR_MORE_DATA {
                    out.push((String::from_utf16_lossy(&name[..name_len as usize]), "(long)".to_string()));
                    continue;
                }
                break;
            }
            if kind == REG_SZ || kind == REG_EXPAND_SZ {
                let n = (data_len as usize / 2).min(data.len());
                let text = String::from_utf16_lossy(&data[..n]).trim_end_matches('\0').to_string();
                out.push((String::from_utf16_lossy(&name[..name_len as usize]), text));
            }
        }
        RegCloseKey(handle);
    }
    out
}

fn windows_dir() -> String {
    let mut buf = [0u16; 260];
    // SAFETY: a buffer of the size given.
    let n = unsafe { GetWindowsDirectoryW(buf.as_mut_ptr(), buf.len() as u32) } as usize;
    if n == 0 || n > buf.len() { "C:\\Windows".to_string() } else { String::from_utf16_lossy(&buf[..n]) }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::cell::{Cell, RefCell};
    use windows_sys::Win32::Graphics::Gdi::{CreateCompatibleDC, DeleteDC, GetDC, ReleaseDC};

    /// Every pointer of every look at factors 1 to 4 is made by Windows from the bytes the core
    /// writes (nothing is handed to Windows' pointer roles: the session's pointers are untouched),
    /// with its size and hot spot, and an animation keeps its frames (frame 0 and 5 draw differently).
    /// Windows 7's drawn sharp from the masters too (2026-12-17), at 1.25 to 5.
    #[test]
    fn windows_makes_every_pointer_from_the_cores_bytes() {
        for set in Set::ALL {
            let sharp = if set == Set::Win7 { [5, 6, 7, 8, 10, 12, 16, 20].map(|q| sp::SHARP + q).to_vec() } else { Vec::new() };
            for factor in (1..=4).chain(sharp) {
                for role in Role::ALL {
                    let p = sp::picture(set, role, factor);
                    let side = sp::canvas(&p);
                    let c = make_pointer(set, role, factor).unwrap_or_else(|e| panic!("{set:?} {role:?} x{factor}: {e}"));
                    // SAFETY: the pointer made above; its bitmaps deleted.
                    unsafe {
                        let mut info: ICONINFO = std::mem::zeroed();
                        assert!(GetIconInfo(c, &mut info) != 0);
                        assert_eq!((info.xHotspot as i32, info.yHotspot as i32), p.hot, "{set:?} {role:?} x{factor}");
                        let b = bitmap_info(info.hbmMask).unwrap();
                        assert_eq!(b.bmWidth, side, "{set:?} {role:?} x{factor}");
                        assert_eq!(info.hbmColor.is_null(), p.is_one_bit(), "one bit stays one bit (inverted pixels kept)");
                        for bm in [info.hbmMask, info.hbmColor] {
                            if !bm.is_null() {
                                DeleteObject(bm);
                            }
                        }
                        if p.is_animated() {
                            assert_ne!(drawn(c, side, 0), drawn(c, side, 5), "{set:?} {role:?}: animated");
                        }
                        DestroyCursor(c);
                    }
                }
            }
        }
    }

    /// Frame `step` of `c` drawn on white.
    fn drawn(c: HCURSOR, side: i32, step: u32) -> Vec<u8> {
        use windows_sys::Win32::Graphics::Gdi::{
            BI_RGB, BITMAPINFO, BITMAPINFOHEADER, CreateDIBSection, DIB_RGB_COLORS, PatBlt, SelectObject, WHITENESS,
        };
        use windows_sys::Win32::UI::WindowsAndMessaging::{DI_NORMAL, DrawIconEx};
        // SAFETY: a memory DC with a DIB section of side x side, freed after.
        unsafe {
            let screen = GetDC(null_mut());
            let dc = CreateCompatibleDC(screen);
            ReleaseDC(null_mut(), screen);
            let mut info: BITMAPINFO = std::mem::zeroed();
            info.bmiHeader = BITMAPINFOHEADER {
                biSize: size_of::<BITMAPINFOHEADER>() as u32,
                biWidth: side,
                biHeight: -side,
                biPlanes: 1,
                biBitCount: 32,
                biCompression: BI_RGB,
                ..std::mem::zeroed()
            };
            let mut bits = null_mut();
            let dib = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, null_mut(), 0);
            let old = SelectObject(dc, dib);
            PatBlt(dc, 0, 0, side, side, WHITENESS);
            DrawIconEx(dc, 0, 0, c, side, side, step, null_mut(), DI_NORMAL);
            let out = std::slice::from_raw_parts(bits as *const u8, (side * side * 4) as usize).to_vec();
            SelectObject(dc, old);
            DeleteObject(dib);
            DeleteDC(dc);
            out
        }
    }

    /// An apply's Windows calls recorded, with a refusal or a failure where asked.
    #[derive(Default)]
    struct Fake {
        calls: Vec<String>,
        fail_make_at: Option<usize>,
        refuse_at: Option<usize>,
        made: usize,
        handed: usize,
        alive: Vec<usize>,
    }

    impl Session for Fake {
        type Pointer = usize;
        fn make(&mut self, _: Set, _: Role, _: i32) -> Result<usize, u32> {
            if self.fail_make_at == Some(self.made) {
                self.calls.push(format!("make {} failed", self.made));
                return Err(8);
            }
            let p = self.made;
            self.made += 1;
            self.alive.push(p);
            self.calls.push(format!("make {p}"));
            Ok(p)
        }
        fn destroy(&mut self, p: usize) {
            self.alive.retain(|&a| a != p);
            self.calls.push(format!("destroy {p}"));
        }
        fn hand_over(&mut self, p: usize, _: Role) -> bool {
            if self.refuse_at == Some(self.handed) {
                self.calls.push(format!("refused {p}"));
                return false;
            }
            self.handed += 1;
            // Windows owns it now.
            self.alive.retain(|&a| a != p);
            self.calls.push(format!("hand {p}"));
            true
        }
        fn mark(&mut self) {
            self.calls.push("mark".into());
        }
    }

    /// All or none, as calls: every pointer made before any is handed over; the mark before the
    /// first; a failure to make destroys what was made and hands over nothing (no mark); a refusal
    /// destroys itself and the rest; nothing made is ever left alive.
    #[test]
    fn an_apply_is_all_or_none() {
        let mut ok = Fake::default();
        assert_eq!(apply_with(&mut ok, (Set::Win98, 1)), Applied::Done);
        assert_eq!(ok.calls[14], "mark");
        assert!(ok.calls[..14].iter().all(|c| c.starts_with("make")) && ok.calls[15..].iter().all(|c| c.starts_with("hand")));
        assert!(ok.alive.is_empty());
        let mut not_made = Fake { fail_make_at: Some(6), ..Fake::default() };
        assert_eq!(apply_with(&mut not_made, (Set::Win7, 2)), Applied::NotMade { index: 6, error: 8 });
        assert!(!not_made.calls.iter().any(|c| c == "mark" || c.starts_with("hand")), "nothing handed, no mark");
        assert_eq!(not_made.calls.iter().filter(|c| c.starts_with("destroy")).count(), 6);
        assert!(not_made.alive.is_empty());
        for at in [0, 5, 13] {
            let mut refused = Fake { refuse_at: Some(at), ..Fake::default() };
            assert_eq!(apply_with(&mut refused, (Set::Win2000, 3)), Applied::Refused { index: at });
            let mark = refused.calls.iter().position(|c| c == "mark").unwrap();
            let first_hand = refused.calls.iter().position(|c| c.starts_with("hand") || c.starts_with("refused")).unwrap();
            assert!(mark < first_hand, "the mark before the first pointer goes on");
            assert_eq!(refused.handed, at);
            assert_eq!(refused.calls.iter().filter(|c| c.starts_with("destroy")).count(), 14 - at, "the refused one and the rest");
            assert!(refused.alive.is_empty());
        }
    }

    /// The rule and the apply together: a partial refusal rolled back with a reload (mark cleared); a
    /// creation failure with the previous look's pointers on rolled back with a reload; with nothing
    /// on, a creation failure asks Windows nothing.
    #[test]
    fn failures_are_rolled_back_with_a_reload() {
        struct FakeMark(Cell<u32>);
        impl Mark for FakeMark {
            fn present(&self) -> bool {
                self.0.get() > 0
            }
            fn add(&self) -> bool {
                self.0.set(self.0.get() + 1);
                true
            }
            fn delete_one(&self) -> bool {
                self.0.set(self.0.get().saturating_sub(1));
                true
            }
        }
        let a = (Set::Win98, 1);
        let b = (Set::Win2000, 1);
        let seen = |now, want| Seen { now, want: Some(want), setting: None, decision: Decision::On, arrow: Arrow::NotLooked };
        let to_outcome = |applied| match applied {
            Applied::Done => Outcome::Done { arrow: Some(1) },
            Applied::NotMade { .. } => Outcome::Unbuildable,
            Applied::Refused { .. } => Outcome::Refused,
        };
        let mark = FakeMark(Cell::new(0));
        let flag = AtomicBool::new(false);
        let reloads = Cell::new(0);
        let mut reload = || {
            reloads.set(reloads.get() + 1);
            true
        };
        // A partial refusal.
        let mut r = Rule::new(false);
        assert_eq!(r.step(seen(0, a)), Action::Apply(a, Kind::Fresh));
        let mut refused = Fake { refuse_at: Some(4), ..Fake::default() };
        let applied = apply_with(&mut refused, a);
        rule::put_mark(&mark);
        flag.store(true, Ordering::SeqCst);
        assert_eq!(r.applied(to_outcome(applied), 0), Action::GiveBack(rule::Why::Refused));
        assert_eq!(give_back_on(&mark, &flag, &mut reload), GaveBack::Done);
        assert_eq!(reloads.get(), 1);
        assert!(!mark.present() && !flag.load(Ordering::SeqCst));
        // A look that cannot be made while the previous look's are on.
        let mut r = Rule::new(false);
        r.step(seen(0, a));
        r.applied(Outcome::Done { arrow: Some(1) }, 0);
        rule::put_mark(&mark);
        flag.store(true, Ordering::SeqCst);
        assert_eq!(r.step(seen(2_000, b)), Action::Apply(b, Kind::Fresh));
        let mut not_made = Fake { fail_make_at: Some(3), ..Fake::default() };
        assert_eq!(r.applied(to_outcome(apply_with(&mut not_made, b)), 2_000), Action::GiveBack(rule::Why::Unbuildable));
        assert_eq!(give_back_on(&mark, &flag, &mut reload), GaveBack::Done);
        assert_eq!(reloads.get(), 2);
        // Nothing on: Windows is not asked.
        let mut r = Rule::new(false);
        r.step(seen(0, b));
        let mut not_made = Fake { fail_make_at: Some(0), ..Fake::default() };
        assert_eq!(r.applied(to_outcome(apply_with(&mut not_made, b)), 0), Action::Rest(Aside::Unbuildable));
        assert_eq!(give_back_on(&mark, &flag, &mut reload), GaveBack::NothingOn);
        assert_eq!(reloads.get(), 2);
    }

    /// Each end path's give-back, as calls recorded by a fake: with this process's pointers on (or
    /// only the mark of a killed bar), one reload and the mark gone; with neither, Windows not asked;
    /// a refused reload keeps the mark and the flag for the next path. And each end path in the code
    /// goes through `give_back` (or `give_back_always`), the only place that reloads.
    #[test]
    fn every_end_path_gives_back_only_what_is_ours() {
        struct Rec<'a>(&'a RefCell<Vec<&'static str>>, Cell<u32>);
        impl Mark for Rec<'_> {
            fn present(&self) -> bool {
                self.1.get() > 0
            }
            fn add(&self) -> bool {
                self.0.borrow_mut().push("add");
                self.1.set(self.1.get() + 1);
                true
            }
            fn delete_one(&self) -> bool {
                self.0.borrow_mut().push("delete");
                self.1.set(self.1.get() - 1);
                true
            }
        }
        for path in ["Exit", "Restart", "switching to Windows' taskbar", "the session may end", "a panic", "--restore", "restore-taskbar.exe"] {
            for (known, marked) in [(true, true), (false, true), (true, false), (false, false)] {
                let calls = RefCell::new(Vec::new());
                let mark = Rec(&calls, Cell::new(u32::from(marked)));
                let flag = AtomicBool::new(known);
                let mut reload = || {
                    calls.borrow_mut().push("reload");
                    true
                };
                let out = give_back_on(&mark, &flag, &mut reload);
                if known || marked {
                    assert_eq!(out, GaveBack::Done, "{path}");
                    assert_eq!(calls.borrow()[0], "reload", "{path}");
                    assert!(!mark.present(), "{path}");
                } else {
                    assert_eq!(out, GaveBack::NothingOn, "{path}");
                    assert!(calls.borrow().is_empty(), "{path}: Windows not asked");
                }
            }
        }
        let calls = RefCell::new(Vec::new());
        let mark = Rec(&calls, Cell::new(1));
        let flag = AtomicBool::new(true);
        assert_eq!(give_back_on(&mark, &flag, &mut || false), GaveBack::Failed);
        assert!(mark.present() && flag.load(Ordering::SeqCst), "kept for the next path");
        // In the code: the end paths, and SPI_SETCURSORS only in `reload`.
        let bar = include_str!("bar.rs");
        let main = include_str!("main.rs");
        let me = include_str!("pointers.rs");
        let on_destroy = &bar[bar.find("fn on_destroy(").unwrap()..];
        assert!(on_destroy[..on_destroy.find("\n}\n").unwrap()].contains("crate::pointers::give_back(\"the bar ends\")"));
        let switch = &bar[bar.find("fn show_windows_taskbar(").unwrap()..];
        assert!(switch[..switch.find("\n}\n").unwrap()].contains("crate::pointers::give_back(\"switched to Windows' taskbar\")"));
        assert!(bar.contains("crate::pointers::give_back(\"the session may end\")"));
        assert!(main.contains("pointers::give_back(\"a panic\")"));
        let restore = &main[main.find("fn restore_command(").unwrap()..];
        assert!(restore[..restore.find("\n}\n").unwrap()].contains("pointers::give_back_always()"));
        assert_eq!(me.matches(&["SystemParametersInfoW(SPI_SET", "CURSORS, 0"].concat()).count(), 1, "one reload, in `reload`");
        assert!(!bar.contains(&["SPI_SETCURSORS, 0", ","].concat()) && !main.contains("SPI_SETCURSORS"));
    }

    /// The real global atom table, under a name of this test's own: added once per "on" state,
    /// found, taken away whole (two adds, two deletes).
    #[test]
    fn a_scratch_atom_is_added_once_and_cleared_whole() {
        let name = format!("Bevel95.Test.PointersOn.{}.{}", std::process::id(), now());
        let atom = Atom::named(&name);
        assert!(!atom.present());
        assert!(rule::put_mark(&atom) && atom.present());
        assert!(rule::put_mark(&atom), "already there: not added again");
        assert!(atom.add(), "a second reference (as a second copy could)");
        assert_eq!(rule::clear_mark(&atom), 2, "every reference taken away");
        assert!(!atom.present());
        assert!(!Atom::named(rule::MARK).name.is_empty());
    }

    /// The handles test runs alone in a process of its own (the other tests of this program make
    /// windows and pictures of their own beside it: the counts are the process's).
    #[test]
    fn making_pointers_and_looking_at_the_arrow_leak_nothing() {
        let me = std::env::current_exe().unwrap();
        let out = bevel_winkit::quiet::command(me)
            .args(["--ignored", "--exact", "pointers::tests::making_pointers_and_looking_at_the_arrow_leak_nothing_alone", "--test-threads=1"])
            .output()
            .unwrap();
        let text = String::from_utf8_lossy(&out.stdout);
        assert!(out.status.success() && text.contains("1 passed"), "{text}{}", String::from_utf8_lossy(&out.stderr));
    }

    /// Makes real pointers; "hands over" by destroying them (as Windows would own and later destroy
    /// them: nothing is handed to the session's roles), refusing from `refuse_at` on; fails to make
    /// at `fail_at` without making anything.
    struct LeakSession {
        refuse_at: Option<usize>,
        fail_at: Option<usize>,
        made: usize,
        handed: usize,
    }

    impl Session for LeakSession {
        type Pointer = HCURSOR;
        fn make(&mut self, set: Set, role: Role, factor: i32) -> Result<HCURSOR, u32> {
            if self.fail_at == Some(self.made) {
                return Err(8);
            }
            self.made += 1;
            make_pointer(set, role, factor)
        }
        fn destroy(&mut self, p: HCURSOR) {
            // SAFETY: made above.
            unsafe { DestroyCursor(p) };
        }
        fn hand_over(&mut self, p: HCURSOR, _: Role) -> bool {
            if self.refuse_at.is_some_and(|r| self.handed >= r) {
                return false;
            }
            self.handed += 1;
            // SAFETY: made above; destroyed as Windows would destroy what it took.
            unsafe { DestroyCursor(p) };
            true
        }
        fn mark(&mut self) {}
    }

    /// Twenty rounds of every way an apply can go (all made and taken, all made and one refused at
    /// the start, the middle or the end, one that cannot be made in the middle: build all, then
    /// destroy), for a one-bit look and Windows 7's coloured and animated one, and twenty looks at the
    /// arrow (`arrow_fingerprint`, whose bitmaps are deleted), leave no GDI or USER object behind.
    #[test]
    #[ignore = "run alone by making_pointers_and_looking_at_the_arrow_leak_nothing"]
    fn making_pointers_and_looking_at_the_arrow_leak_nothing_alone() {
        use windows_sys::Win32::System::Threading::{GR_GDIOBJECTS, GR_USEROBJECTS, GetCurrentProcess, GetGuiResources};
        // SAFETY: plain queries on this process.
        let count = || unsafe {
            (GetGuiResources(GetCurrentProcess(), GR_GDIOBJECTS), GetGuiResources(GetCurrentProcess(), GR_USEROBJECTS))
        };
        let rows: [(Option<usize>, Option<usize>, Applied); 5] = [
            (None, None, Applied::Done),
            (Some(0), None, Applied::Refused { index: 0 }),
            (Some(7), None, Applied::Refused { index: 7 }),
            (Some(13), None, Applied::Refused { index: 13 }),
            (None, Some(7), Applied::NotMade { index: 7, error: 8 }),
        ];
        let round = || {
            for set in [Set::Win98, Set::Win7] {
                for (refuse_at, fail_at, expected) in rows {
                    let mut s = LeakSession { refuse_at, fail_at, made: 0, handed: 0 };
                    assert_eq!(apply_with(&mut s, (set, 2)), expected);
                }
            }
            let _ = arrow_fingerprint();
            let _ = arrow_size();
        };
        round();
        let before = count();
        for _ in 0..20 {
            round();
        }
        let after = count();
        // A leak of one object a round shows as 20 or more.
        assert!(after.0 <= before.0 + 2 && after.1 <= before.1 + 2, "GDI and USER objects before {before:?}, after 20 rounds {after:?}");
    }

    /// Could a reload of Windows' own pointers go unnoticed under the 7 look at factor 1, because
    /// Windows 11's arrow is the same picture as 7's? Both fingerprints computed as the bar does, from
    /// pointers made here and never handed to the session: the 7 look's arrow from the core's bytes,
    /// Windows' own from its standard file read as data at Windows' pointer size. This PC only (its
    /// Windows folder), so run by hand: `cargo test -p bevel95 -- --ignored sevens_arrow`.
    #[test]
    #[ignore = "reads this PC's Windows' own arrow file; run by hand"]
    fn sevens_arrow_differs_from_windows_own() {
        use windows_sys::Win32::UI::WindowsAndMessaging::{IMAGE_CURSOR, LR_LOADFROMFILE, LoadImageW};
        let seven = make_pointer(Set::Win7, Role::Arrow, 1).unwrap();
        let file = wide(&format!("{}\\Cursors\\aero_arrow.cur", windows_dir()));
        // SAFETY: a null-terminated path; the pointer made is destroyed below (never handed over).
        let own = unsafe { LoadImageW(null_mut(), file.as_ptr(), IMAGE_CURSOR, 0, 0, LR_LOADFROMFILE | LR_DEFAULTCOLOR) } as HCURSOR;
        assert!(!own.is_null(), "Windows' own arrow file read");
        let (a, b) = (fingerprint_of(seven), fingerprint_of(own));
        // SAFETY: both made here.
        unsafe {
            DestroyCursor(seven);
            DestroyCursor(own);
        }
        println!("7's arrow at factor 1: {a:x?}; Windows' own arrow file: {b:x?}");
        assert!(a.is_some() && b.is_some() && a != b, "a reload under the 7 look at factor 1 is seen");
    }

    /// Reading the person's pointer settings writes nothing and gives an answer; this PC's
    /// registered schemes are read (an accessibility file of each is known).
    #[test]
    fn the_persons_settings_are_read() {
        let f = facts();
        let _ = f.accessibility || f.own_scheme;
        assert!(!windows_dir().is_empty());
        let files = windows_files();
        assert!(files.iter().all(|f| !f.contains('\\')));
    }
}
