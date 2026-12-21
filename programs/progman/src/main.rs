//! Program Manager's Windows side (the Windows 3.1 look; decisions.md, "Windows 3.1 look"). The
//! window itself (its groups, painting, mouse and keys) is `bevel_core::progman`; the window host,
//! the menus and the look come from `bevel_winkit`.
//!
//! It always draws Windows 3.1's dress, whatever the bar's look (Bevel95's choice: it is 3.1's
//! shell; under another style it may still be started by hand). One runs for each copy. Its groups
//! are read off the window's thread (`groups`). It keeps its window, options and groups in
//! progman.txt, written when it closes while Options > Save Settings on Exit is ticked, as 3.1 did.
//! Closing it asks 3.1's Exit Windows question; OK asks the bar to switch to Windows' own taskbar
//! (the session goes on) and Program Manager closes.
#![windows_subsystem = "windows"]

mod groups;
mod instance;
mod notify;

use std::path::PathBuf;
use std::ptr::{null, null_mut};

use bevel_core::bar_menu::BarCommand;
use bevel_core::fb::Rect;
use bevel_core::paint::MenuStyle;
use bevel_core::progman::menus::{self, Command, SysCommand};
use bevel_core::progman::notify::Act;
use bevel_core::progman::window::{Part, ProgmanWindow};
use bevel_core::progman::{self, Desk, state};
use bevel_core::theme::Era;
use bevel_core::win31::msgbox::{Icon as BoxIcon, MessageBox};
use bevel_core::win31::run::{Part as RunPart, RunDialog};
use bevel_winkit::kit::{self, Hosted, Kind};
use bevel_winkit::log::{data_dir, log};
use bevel_winkit::look;
use bevel_winkit::menu::{self, Outcome, Request};
use bevel_winkit::state_file;
use bevel_winkit::util::wide;
use windows_sys::Win32::Foundation::{HWND, RECT};
use windows_sys::Win32::System::SystemInformation::{GlobalMemoryStatusEx, MEMORYSTATUSEX};
use windows_sys::Win32::UI::Controls::Dialogs::{GetOpenFileNameW, OFN_EXPLORER, OFN_FILEMUSTEXIST, OFN_HIDEREADONLY, OPENFILENAMEW};
use windows_sys::Win32::UI::WindowsAndMessaging::{
    GetWindowPlacement, GetWindowRect, IsIconic, IsZoomed, PostMessageW, SC_MAXIMIZE, SC_MINIMIZE, SC_MOVE, SC_RESTORE, SC_SIZE,
    SW_MINIMIZE, SW_SHOWNORMAL, ShowWindow, WINDOWPLACEMENT, WM_SYSCOMMAND,
};

/// Program Manager's window and what it remembers.
struct Pm {
    form: ProgmanWindow,
    /// progman.txt as read at the start (the groups are placed by it once they are read).
    saved: state::Saved,
    /// Leaving by Exit Windows' OK (the question is not asked again).
    leaving: bool,
    /// The size Bevel95 is set to (for the window's size in progman.txt).
    scale: bevel_core::scale::Scale,
    /// The Notification Area group's items as the bar of this copy last sent them (None: no such group
    /// now: no bar answers, or not under the 3.1 style), and the group's place while it is not shown.
    notify: Option<Vec<bevel_core::progman::notify::Entry>>,
    notify_kept: Option<bevel_core::progman::state::SavedGroup>,
}

impl Hosted for Pm {
    type F = ProgmanWindow;

    fn form(&self) -> &ProgmanWindow {
        &self.form
    }
    fn form_mut(&mut self) -> &mut ProgmanWindow {
        &mut self.form
    }
    fn activate(part: Part) {
        match part {
            Part::Minimize => minimize_self(),
            Part::Maximize => kit::toggle_maximize::<Pm>(),
            Part::SystemBox => main_system_menu(false),
            Part::KeyMenu => main_system_menu(true),
            Part::Menu(first) => menu_bar(first),
            Part::ChildSystemBox | Part::GroupSystemBox(_) | Part::ChildKeyMenu => group_system_menu(part),
            Part::Start => start_chosen(),
            Part::ItemMenu => item_right_click(),
            Part::Do(command) => run_command(command),
            Part::Client | Part::ChildRestore | Part::GroupMinimize(_) | Part::GroupMaximize(_) => {}
        }
    }
    /// Alt+F4 on it, a double-click on its system box: under the 3.1 style 3.1's Exit Windows question
    /// (Cancel keeps Program Manager open); under another style it just closes (`menus::close_asks`).
    fn request_close() {
        close_by(true);
    }
    /// A WM_CLOSE from outside (Setup, install.ps1, End Task, the bar leaving the 3.1 style): closed
    /// quietly, saved when Save Settings on Exit is ticked; never the question.
    fn close_from_outside() {
        close_by(false);
    }
    /// The session ends: progman.txt written now when Save Settings on Exit is ticked (nothing asked).
    fn session_ending(&mut self) {
        if self.form.desk.options.save_on_exit && self.form.loaded
            && let Some(h) = hwnd_now()
        {
            save(self, h);
        }
    }
    fn resized(&mut self, size: (i32, i32), maximized: bool) {
        self.form.set_size(size, maximized);
    }
    fn minimum_size(&self) -> (i32, i32) {
        (200, 120)
    }
    fn closing(&mut self, hwnd: HWND) {
        if self.form.desk.options.save_on_exit && self.form.loaded {
            save(self, hwnd);
        }
        kit::close::<RunBox>();
        kit::close::<BoxHost>();
    }
    /// The bar's size or language changed: the window follows (its dress stays 3.1's).
    fn look_changed() {
        look::load_language();
        let (_, paints) = look::load();
        let shell = look::bar_style().is_bar_less();
        kit::update::<Pm>(|pm| {
            pm.scale = paints.scale;
            pm.form.desk.shell = shell;
        });
        kit::retheme_with::<Pm>(paints, |_, _, now| (now.left, now.top));
        // Into the 3.1 style the bar sends the Notification Area list again (it is asked anew).
        notify::ask();
    }
}

/// A 3.1 message box above Program Manager: Exit Windows, About, Run's "Cannot find file".
struct BoxHost {
    form: MessageBox,
    kind: BoxKind,
}

#[derive(Clone, Copy, PartialEq, Eq)]
enum BoxKind {
    Exit,
    About,
    Notice,
}

impl Hosted for BoxHost {
    type F = MessageBox;

    fn form(&self) -> &MessageBox {
        &self.form
    }
    fn form_mut(&mut self) -> &mut MessageBox {
        &mut self.form
    }
    fn request_close() {
        kit::close::<BoxHost>();
    }
    fn activate(part: usize) {
        let kind = kit::with::<BoxHost, _>(|b| b.kind);
        kit::close::<BoxHost>();
        if kind == Some(BoxKind::Exit) && part == 0 {
            exit_windows();
        }
    }
}

/// 3.1's Run dialog.
struct RunBox {
    form: RunDialog,
}

impl Hosted for RunBox {
    type F = RunDialog;

    fn form(&self) -> &RunDialog {
        &self.form
    }
    fn form_mut(&mut self) -> &mut RunDialog {
        &mut self.form
    }
    fn request_close() {
        kit::close::<RunBox>();
    }
    fn activate(part: RunPart) {
        match part {
            RunPart::Ok => {
                let Some((text, minimized)) = kit::with::<RunBox, _>(|r| (r.form.text().to_string(), r.form.minimized)) else { return };
                if text.trim().is_empty() {
                    return;
                }
                kit::close::<RunBox>();
                if bevel_winkit::shell::run_typed(&text, minimized) {
                    minimize_on_use();
                } else {
                    // 3.1's PROGMAN said so in these words (PROVISIONAL: not captured).
                    open_box(
                        MessageBox::new("Program Manager", "Cannot find file; check to ensure the path\nand filename are correct.", BoxIcon::Exclamation, &["OK"], Some(0)),
                        BoxKind::Notice,
                    );
                }
            }
            RunPart::Cancel | RunPart::SystemBox => kit::close::<RunBox>(),
            RunPart::Browse => browse(),
            RunPart::Help | RunPart::Field | RunPart::RunMinimized => {}
        }
    }
}

/// progman.txt beside settings.txt.
fn state_path() -> PathBuf {
    data_dir().join("progman.txt")
}

/// Writes progman.txt: the window as it stands restored (its corner on the screen, its size in 1x
/// pixels), and the groups.
fn save(pm: &Pm, hwnd: HWND) {
    let mut placement = WINDOWPLACEMENT { length: size_of::<WINDOWPLACEMENT>() as u32, ..Default::default() };
    let mut now = RECT::default();
    // SAFETY: our own window and sized out-structs.
    let (zoomed, iconic) = unsafe {
        GetWindowPlacement(hwnd, &mut placement);
        GetWindowRect(hwnd, &mut now);
        (IsZoomed(hwnd) != 0, IsIconic(hwnd) != 0)
    };
    let r = if zoomed || iconic { placement.rcNormalPosition } else { now };
    let (w, h) = (pm.scale.old(r.right - r.left), pm.scale.old(r.bottom - r.top));
    let text = state::to_text_keeping(&pm.form.desk, Rect::new(r.left, r.top, w, h), zoomed, pm.notify_kept.as_ref());
    let path = state_path();
    if let Err(e) = state_file::save(&path, &text)
        && !state_file::is_read_only(&e)
    {
        log(&format!("Program Manager: could not save {}: {e}", bevel_winkit::log::path_kind(&path)));
    }
}

fn hwnd() -> Option<HWND> {
    kit::hwnd::<Pm>()
}

/// Program Manager's window, also while its state is borrowed (`session_ending`).
static WINDOW: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

fn hwnd_now() -> Option<HWND> {
    let w = WINDOW.load(std::sync::atomic::Ordering::SeqCst);
    (w != 0).then_some(w as HWND)
}

/// A close of Program Manager: by its own command (`own`) as the shell, 3.1's question; otherwise
/// it closes at once (saving when ticked, in `closing`).
fn close_by(own: bool) {
    let (leaving, shell) = kit::with::<Pm, _>(|pm| (pm.leaving, pm.form.desk.shell)).unwrap_or((true, false));
    if !leaving && menus::close_asks(own, shell) {
        ask_exit();
        return;
    }
    kit::close::<Pm>();
}

/// Starts this copy's restore-taskbar.exe, as the desktop's exit shortcut does (no arguments): it
/// ends the bar and gives Windows' taskbar back without needing the bar. False if it is missing or
/// did not start.
fn start_restore() -> bool {
    let Some(path) = groups::restore_program() else {
        log("Program Manager: restore-taskbar.exe is missing");
        return false;
    };
    let (verb, file) = (wide("open"), wide(&path.display().to_string()));
    // SAFETY: valid null-terminated strings that live through the call.
    let result = unsafe { windows_sys::Win32::UI::Shell::ShellExecuteW(null_mut(), verb.as_ptr(), file.as_ptr(), null(), null(), SW_SHOWNORMAL) };
    let ok = result as usize > 32;
    log(if ok { "Program Manager: restore-taskbar.exe started" } else { "Program Manager: restore-taskbar.exe could not be started" });
    ok
}

fn minimize_self() {
    if let Some(h) = hwnd() {
        // SAFETY: our own window.
        unsafe { ShowWindow(h, SW_MINIMIZE) };
    }
}

/// Options > Minimize on Use: Program Manager becomes an icon once it started something.
fn minimize_on_use() {
    if kit::with::<Pm, _>(|pm| pm.form.desk.options.minimize_on_use) == Some(true) {
        minimize_self();
    }
}

/// The screen position of a point of Program Manager's window (1x pixels).
fn screen_at(x: i32, y: i32) -> Option<(i32, i32)> {
    let h = hwnd()?;
    let look = kit::look_of::<Pm>()?;
    let mut r = RECT::default();
    // SAFETY: our own window and a valid out-pointer.
    unsafe { GetWindowRect(h, &mut r) };
    Some((r.left + look.scale.at(x), r.top + look.scale.at(y)))
}

/// Shows a 3.1 menu at (x, y) of the screen; the chosen entry's index.
fn track_31(entries: &[bevel_core::win31::menu::Entry], at: (i32, i32), keyboard: bool) -> Option<usize> {
    let (h, look) = (hwnd()?, kit::look_of::<Pm>()?);
    let mut m = menus::to_menu(entries);
    m.hover = keyboard.then_some(0);
    let ended = menu::track(&look, Request { owner: h, menu: m, style: MenuStyle::Win31, at, above: None, titles: &[] });
    match ended.outcome {
        Outcome::Chosen(i) => Some(i),
        _ => {
            if let Some(msg) = ended.pending {
                menu::dispatch(&msg);
            }
            None
        }
    }
}

/// The main window's system menu (capture 07), under its box.
fn main_system_menu(keyboard: bool) {
    let Some(h) = hwnd() else { return };
    // SAFETY: plain queries on our own window.
    let (zoomed, iconic) = unsafe { (IsZoomed(h) != 0, IsIconic(h) != 0) };
    let (entries, commands) = menus::main_system_menu(zoomed, iconic);
    let Some(at) = screen_at(4, 4 + 18) else { return };
    let Some(i) = track_31(&entries, at, keyboard) else { return };
    let code = match commands.get(i).copied().flatten() {
        Some(SysCommand::Restore) => SC_RESTORE,
        Some(SysCommand::Move) => SC_MOVE,
        Some(SysCommand::Size) => SC_SIZE,
        Some(SysCommand::Minimize) => SC_MINIMIZE,
        Some(SysCommand::Maximize) => SC_MAXIMIZE,
        Some(SysCommand::Close) => return close_by(true),
        // Switch To...: the bar's Task List (Ctrl+Esc under the 3.1 style).
        Some(SysCommand::SwitchTo) => {
            bevel_winkit::on_top::bar_command(BarCommand::TaskList.code());
            return;
        }
        Some(SysCommand::Next) | None => return,
    };
    // SAFETY: a standard system command posted to our own window.
    unsafe { PostMessageW(h, WM_SYSCOMMAND, code as usize, 0) };
}

/// A group's system menu (capture 08), under its box (an icon's above it; a maximized group's
/// under its box in the menu bar).
fn group_system_menu(part: Part) {
    let Some((g, maximized, minimized, at)) = kit::with::<Pm, _>(|pm| {
        let g = pm.form.group_of(part)?;
        let group = &pm.form.desk.all[g];
        Some((g, pm.form.desk.maximized_group() == Some(g), group.minimized, pm.form.group_menu_at(g)))
    })
    .flatten() else {
        return;
    };
    let (entries, commands) = menus::group_system_menu(maximized, minimized);
    let Some(screen) = screen_at(at.0, at.1) else { return };
    let Some(i) = track_31(&entries, screen, part == Part::ChildKeyMenu) else { return };
    if let Some(c) = commands.get(i).copied().flatten() {
        kit::update::<Pm>(|pm| pm.form.group_command(g, c));
    }
}

/// The menu bar from title `first` on, in 3.1's menus.
fn menu_bar(first: usize) {
    let bar = menu::MenuBar {
        count: menus::TITLES.len(),
        title_rect: ProgmanWindow::title_rect,
        menu: |form, title| (Era::Win95, form.menu(title)),
        show_menu: ProgmanWindow::show_menu,
        back_to_bar: ProgmanWindow::back_to_bar,
        reached_by_keyboard: ProgmanWindow::reached_by_keyboard,
        selection: None,
    };
    if let Some(choice) = menu::track_bar_in::<Pm>(first, bar, MenuStyle::Win31)
        && let Some(command) = kit::with::<Pm, _>(|pm| pm.form.command_at(choice.title, choice.row)).flatten()
    {
        run_command(command);
    }
}

/// Carries out a menu command.
fn run_command(command: Command) {
    let mut done = false;
    kit::update::<Pm>(|pm| done = pm.form.command(command));
    if done {
        return;
    }
    match command {
        Command::Open => {
            let icon = kit::with::<Pm, _>(|pm| pm.form.desk.active().filter(|&g| pm.form.desk.all[g].minimized)).flatten();
            match icon {
                Some(g) => kit::update::<Pm>(|pm| pm.form.desk.restore(g)),
                None => start_chosen(),
            }
        }
        Command::Run => open_run(),
        Command::ExitWindows => close_by(true),
        Command::About => open_about(),
        // Help: no Help book in version 1 (the entries are grayed).
        _ => {}
    }
}

/// Starts the active group's chosen item. An item of the Notification Area group is passed to the bar
/// for its icon instead: Enter as the icon's click, a double-click as its double-click.
fn start_chosen() {
    let Some((target, double)) = kit::with::<Pm, _>(|pm| pm.form.chosen_item().map(|i| (i.target.clone(), pm.form.started_by_double))).flatten() else { return };
    kit::update::<Pm>(|pm| pm.form.started_by_double = false);
    if notify::act(&target, if double { Act::DoubleClick } else { Act::Click }) {
        return;
    }
    start(&target);
    minimize_on_use();
}

/// A right click on an item of the Notification Area group: its icon's right click (the program's own
/// menu at the pointer).
fn item_right_click() {
    if let Some(target) = kit::with::<Pm, _>(|pm| pm.form.chosen_item().map(|i| i.target.clone())).flatten() {
        notify::act(&target, Act::RightClick);
    }
}

/// The Notification Area list arrived from the bar of this copy (None: the group goes).
fn notify_arrived(what: Option<Vec<bevel_core::progman::notify::Entry>>) {
    let n = what.as_ref().map(Vec::len);
    kit::update::<Pm>(|pm| {
        pm.notify = what;
        if pm.form.loaded {
            put_notify(pm);
        }
    });
    match n {
        Some(n) => log(&format!("Program Manager: the Notification Area group holds {n} item(s)")),
        None => log("Program Manager: the Notification Area group is taken out (no 3.1 notification area now)"),
    }
}

/// The Notification Area group put in, changed or taken out as `pm.notify` says (`notify::with_group`):
/// its place is kept while it is out.
fn put_notify(pm: &mut Pm) {
    if let Some(k) = bevel_core::progman::notify::remembered(&pm.form.desk) {
        pm.notify_kept = Some(k);
    }
    let desk = bevel_core::progman::notify::with_group(&pm.form.desk, pm.notify.as_deref(), pm.notify_kept.as_ref());
    if desk != pm.form.desk {
        pm.form.set_desk(desk);
    }
}

/// Starts an item: Bevel95 Settings through the bar, anything else as Explorer opens it
/// (`bevel_winkit::open`), off the window's thread.
fn start(target: &str) {
    if target == groups::EXIT_TARGET {
        start_restore();
        return;
    }
    if target == groups::SETTINGS_TARGET {
        if !bevel_winkit::on_top::bar_command(BarCommand::Settings.code()) {
            log("Program Manager: Bevel95 Settings could not be opened (no bar of this copy runs)");
        }
        return;
    }
    let target = target.to_string();
    let spawned = std::thread::Builder::new().name("start an item".into()).spawn(move || {
        // As the Start menu starts its shortcuts (the one way every start goes: a shortcut's "Start
        // in", else its target's folder; GitHub issue 82).
        let start = bevel_winkit::open::Open { args: bevel_winkit::log::flag_for(std::path::Path::new(&target)), wait: true, ..bevel_winkit::open::Open::new(&target) };
        if let Err(e) = bevel_winkit::open::open(&start) {
            log(&format!("Program Manager: an item could not be started (ShellExecuteEx error {e})"));
        }
    });
    if let Err(e) = spawned {
        log(&format!("Program Manager: could not start a thread to start an item: {e}"));
    }
}

/// Opens a 3.1 message box in the middle of the screen, above Program Manager.
fn open_box(form: MessageBox, kind: BoxKind) {
    let (Some(owner), Some(look)) = (hwnd(), kit::look_of::<Pm>()) else { return };
    kit::close::<BoxHost>();
    let place = |w: i32, h: i32| {
        let (work, _) = look::main_screen();
        (work.left + (work.right - work.left - w) / 2, work.top + (work.bottom - work.top - h) / 2)
    };
    if kit::open_as(Kind::Dialog { owner }, BoxHost { form, kind }, look, place).is_none() {
        log("Program Manager: a message box could not be shown");
    }
}

/// File > Exit Windows... (and closing Program Manager): 3.1's question.
fn ask_exit() {
    open_box(MessageBox::exit_windows(progman::source::EXIT_TEXT), BoxKind::Exit);
}

/// Exit Windows' OK: the bar switches to Windows' own taskbar (what Ctrl+Win+T does), and Program
/// Manager closes (saving its settings when that is ticked). When no bar of this copy answers, this
/// copy's restore-taskbar.exe gives Windows' taskbar back instead (the review's finding 1), and only
/// then does Program Manager close. Nothing logs off or shuts down.
fn exit_windows() {
    if bevel_winkit::on_top::bar_command(BarCommand::SwitchToWindowsTaskbar.code()) {
        log("Program Manager: Exit Windows: the bar switches to Windows' taskbar");
    } else {
        log("Program Manager: Exit Windows found no bar of this copy; restore-taskbar.exe is started");
        start_restore();
    }
    kit::update::<Pm>(|pm| pm.leaving = true);
    kit::close::<Pm>();
}

/// File > Run...: 3.1's Run dialog, where 3.1 put it (36 right of and 51 below Program Manager).
fn open_run() {
    let (Some(owner), Some(look)) = (hwnd(), kit::look_of::<Pm>()) else { return };
    if let Some(h) = kit::hwnd::<RunBox>() {
        bevel_winkit::util::take_focus(h);
        return;
    }
    let mut r = RECT::default();
    // SAFETY: our own window.
    unsafe { GetWindowRect(owner, &mut r) };
    let scale = look.scale;
    let at = (r.left + scale.at(bevel_core::win31::run::FROM_OWNER.0), r.top + scale.at(bevel_core::win31::run::FROM_OWNER.1));
    if kit::open_as(Kind::Dialog { owner }, RunBox { form: RunDialog::new() }, look, move |_, _| at).is_none() {
        log("Program Manager: Run could not be shown");
    }
}

/// Run's Browse...: Windows' own file window; the file chosen goes into the Command Line.
fn browse() {
    let Some(owner) = kit::hwnd::<RunBox>() else { return };
    let filter: Vec<u16> = "Programs\0*.exe;*.com;*.bat;*.pif;*.lnk\0All Files\0*.*\0\0".encode_utf16().collect();
    let mut file = [0u16; 1024];
    let mut ofn = OPENFILENAMEW {
        lStructSize: size_of::<OPENFILENAMEW>() as u32,
        hwndOwner: owner,
        lpstrFilter: filter.as_ptr(),
        lpstrFile: file.as_mut_ptr(),
        nMaxFile: file.len() as u32,
        Flags: OFN_EXPLORER | OFN_FILEMUSTEXIST | OFN_HIDEREADONLY,
        ..Default::default()
    };
    // SAFETY: a fully initialized struct whose buffers outlive the call.
    if unsafe { GetOpenFileNameW(&mut ofn) } == 0 {
        return;
    }
    let len = file.iter().position(|&c| c == 0).unwrap_or(0);
    let path = String::from_utf16_lossy(&file[..len]);
    let text = if path.contains(' ') { format!("\"{path}\"") } else { path };
    kit::update::<RunBox>(|r| r.form.set_text(&text));
}

/// Help > About Program Manager... (PROVISIONAL: `source::about_text`).
fn open_about() {
    let mut status = MEMORYSTATUSEX { dwLength: size_of::<MEMORYSTATUSEX>() as u32, ..Default::default() };
    // SAFETY: the structure's size is set and the buffer is writable.
    let free = (unsafe { GlobalMemoryStatusEx(&mut status) } != 0).then_some(status.ullAvailPhys / 1024);
    let text = progman::source::about_text(env!("CARGO_PKG_VERSION"), free);
    open_box(MessageBox::new("About Program Manager", &text, BoxIcon::Information, &["OK"], Some(0)), BoxKind::About);
}

/// The groups were read: placed as progman.txt remembers them.
fn groups_read(groups: Vec<(String, Vec<progman::Item>)>) {
    kit::update::<Pm>(|pm| {
        let mut desk: Desk = state::apply(&pm.saved, groups);
        if pm.saved.groups.is_empty() && pm.saved.options.is_none() {
            desk.options = progman::Options::default();
        }
        desk.shell = pm.form.desk.shell;
        pm.form.set_desk(desk);
        if pm.notify.is_some() {
            put_notify(pm);
        }
    });
    log("Program Manager: its groups are read");
    // The Notification Area group: the bar of this copy is asked for the list (it answers only under
    // the 3.1 style while it is in charge).
    notify::ask();
}

fn main() {
    // Where this run keeps its data, decided once, before anything is read or logged.
    if bevel_winkit::log::program_start().is_none() {
        return;
    }
    bevel_winkit::shell::start_in_profile();
    bevel_winkit::log::started();
    bevel_winkit::panic::install(bevel_winkit::panic::close_windows_after);
    bevel_winkit::font::extra::install();
    look::dpi_aware();
    // COM on the window's thread, as the bar's thread has it for its Run (addresses, shell: names
    // and shortcuts started from Run and the groups: the review's finding 12c).
    bevel_winkit::com::init();
    if instance::existing() {
        return;
    }
    look::load_language();
    let (_, paints) = look::load();
    let saved = state::parse(&state_file::load(&state_path()).text().unwrap_or_default());
    let (place, zoomed) = match saved.window {
        Some((r, z)) => (r, z),
        None => (progman::FIRST_PLACE, false),
    };
    let mut form = ProgmanWindow::new(progman::first_desk(Vec::new()), (place.w, place.h));
    if let Some(o) = saved.options {
        form.desk.options = o;
    }
    form.desk.shell = look::bar_style().is_bar_less();
    let big = bevel_core::win31::program_picture("program/progman");
    let small = big.as_ref().map(|b| bevel_core::win31::desktop::nearest_sixteen(&b.downscaled(16)));
    let kind = Kind::ResizableProgram { small, big };
    let scale = paints.scale;
    let first = saved.window.is_none();
    let at = move |w: i32, h: i32| {
        let (work, _) = look::main_screen();
        let (x, y) = if first { (work.left + scale.at(place.x), work.top + scale.at(place.y)) } else { (place.x, place.y) };
        // Kept on the screen.
        (x.min(work.right - w).max(work.left), y.min(work.bottom - h).max(work.top))
    };
    // The Notification Area group's place as progman.txt remembers it (it is put in once the bar sends
    // the list).
    let notify_kept = saved.groups.iter().find(|g| g.name == bevel_core::progman::notify::GROUP).cloned();
    let Some(window) = kit::open_as(kind, Pm { form, saved, leaving: false, scale, notify: None, notify_kept }, paints, at) else {
        log("Program Manager: its window could not be made");
        return;
    };
    WINDOW.store(window as usize, std::sync::atomic::Ordering::SeqCst);
    instance::ready(window);
    notify::start(notify_arrived);
    if zoomed {
        kit::toggle_maximize::<Pm>();
    }
    if !bevel_winkit::off_thread::run("program manager groups", groups::read, groups_read) {
        log("Program Manager: its groups could not be read");
    }
    kit::run_until_closed::<Pm>();
}
