//! Program Manager's menus as 3.1 had them (captures 03 to 08, 21): File, Options, Window, Help,
//! and the system menus of the main window and of a group.

use crate::language::tr;
use crate::paint::{Mark, Menu, MenuEntry};
use crate::win31::menu::{self as m, Entry};

use super::Desk;

/// The menu bar's titles.
pub const TITLES: [&str; 4] = ["&File", "&Options", "&Window", "&Help"];

/// Paint, hit testing and the keyboard all use the same titles.
pub fn titles() -> [&'static str; TITLES.len()] {
    TITLES.map(tr)
}

/// What a menu entry does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Command {
    New,
    Open,
    Move,
    Copy,
    Delete,
    Properties,
    Run,
    ExitWindows,
    AutoArrange,
    MinimizeOnUse,
    SaveOnExit,
    Cascade,
    Tile,
    ArrangeIcons,
    /// Window > a group, by its place in `Desk::all`.
    Window(usize),
    Contents,
    Search,
    HowToUse,
    Tutorial,
    About,
}

/// A system menu's commands.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum SysCommand {
    Restore,
    Move,
    Size,
    Minimize,
    Maximize,
    Close,
    /// The main window's Switch To... (the Task List).
    SwitchTo,
    /// A group's Next (Ctrl+F6).
    Next,
}

/// Whether a Help book exists for Program Manager (none in version 1: Help's first four entries
/// are grayed, as 3.1 grayed what could not be done).
pub const HELP_BOOK: bool = false;

/// Menu `title`'s entries and what each does.
pub fn entries(desk: &Desk, title: usize) -> Vec<(Entry, Option<Command>)> {
    let grayed = |label: &str, key: &str, c: Command| (Entry::grayed(label, key), Some(c));
    let item = |label: &str, key: &str, c: Command| (Entry::item(label, key), Some(c));
    let action = |enabled, label: &str, key: &str, c| if enabled { item(label, key, c) } else { grayed(label, key, c) };
    let help = |label: &str, c: Command| action(HELP_BOOK, label, "", c);
    match title {
        0 => {
            // Read-only: what would change a group is grayed. Open needs something to open.
            vec![
                grayed(tr("&New..."), "", Command::New),
                action(desk.active().is_some(), tr("&Open"), "Enter", Command::Open),
                grayed(tr("&Move..."), "F7", Command::Move),
                grayed(tr("&Copy..."), "F8", Command::Copy),
                grayed(tr("&Delete"), "Del", Command::Delete),
                grayed(tr("&Properties..."), "Alt+Enter", Command::Properties),
                (Entry::Separator, None),
                item(tr("&Run..."), "", Command::Run),
                (Entry::Separator, None),
                action(desk.shell, tr("E&xit Windows..."), "", Command::ExitWindows),
            ]
        }
        1 => {
            let o = desk.options;
            vec![
                (Entry::checked(tr("&Auto Arrange"), o.auto_arrange), Some(Command::AutoArrange)),
                (Entry::checked(tr("&Minimize on Use"), o.minimize_on_use), Some(Command::MinimizeOnUse)),
                (Entry::checked(tr("&Save Settings on Exit"), o.save_on_exit), Some(Command::SaveOnExit)),
            ]
        }
        2 => {
            let mut v = vec![
                item(tr("&Cascade"), "Shift+F5", Command::Cascade),
                item(tr("&Tile"), "Shift+F4", Command::Tile),
                item(tr("&Arrange Icons"), "", Command::ArrangeIcons),
            ];
            if !desk.groups.is_empty() {
                v.push((Entry::Separator, None));
            }
            // The first nine groups by number, as 3.1's MDI listed them (a tenth on would come as
            // "More Windows...": not built, Bevel95 lists them all).
            for (k, &g) in desk.groups.iter().enumerate() {
                let name = escape(desk.all[g].display_name());
                let label = if k < 9 { format!("&{} {name}", k + 1) } else { name };
                let on = desk.active() == Some(g);
                v.push((Entry::Item { label, shortcut: String::new(), grayed: false, checked: on }, Some(Command::Window(g))));
            }
            v
        }
        _ => vec![
            help(tr("&Contents"), Command::Contents),
            help(tr("&Search for Help on..."), Command::Search),
            (Entry::Separator, None),
            help(tr("&How to Use Help"), Command::HowToUse),
            help(tr("&Windows Tutorial"), Command::Tutorial),
            (Entry::Separator, None),
            item(tr("&About Program Manager..."), "", Command::About),
        ],
    }
}

/// Whether closing Program Manager asks 3.1's Exit Windows question: only when the close comes from
/// its own command paths (Alt+F4 on it, its system menu's Close, a double-click on its system box,
/// File > Exit Windows), never for a WM_CLOSE from outside (Setup, install.ps1, End Task, the bar
/// leaving the style: closed quietly, saved when ticked), and only while it is the shell (the 3.1
/// style; otherwise it just closes).
pub fn close_asks(own_command: bool, shell: bool) -> bool {
    own_command && shell
}

/// A name in a menu: its "&" doubled, so it is not taken for an access key.
fn escape(name: &str) -> String {
    name.replace('&', "&&")
}

/// The command of menu `title`'s entry `row`.
pub fn command_at(desk: &Desk, title: usize, row: usize) -> Option<Command> {
    entries(desk, title).get(row).and_then(|(e, c)| e.enabled().then_some(*c).flatten())
}

/// 3.1's entries as a menu the platform's tracking shows (`paint::MenuStyle::Win31`).
pub fn to_menu(entries: &[Entry]) -> Menu {
    let list = entries
        .iter()
        .map(|e| match e {
            Entry::Separator => MenuEntry::separator(),
            Entry::Item { label, shortcut, grayed, checked } => {
                let text = if shortcut.is_empty() { label.clone() } else { format!("{label}\t{shortcut}") };
                let mut entry = MenuEntry::item(&text, None);
                entry.disabled = *grayed;
                entry.mark = checked.then_some(Mark::Check);
                entry
            }
        })
        .collect();
    let mut menu = Menu::new(list);
    menu.show_keys = true;
    menu
}

/// Menu `title` as the platform shows it.
pub fn menu(desk: &Desk, title: usize) -> Menu {
    let e: Vec<Entry> = entries(desk, title).into_iter().map(|(e, _)| e).collect();
    to_menu(&e)
}

/// The main window's system menu (capture 07) and its commands; `zoomed`: maximized on the
/// screen, `minimized`: an icon.
pub fn main_system_menu(zoomed: bool, minimized: bool) -> (Vec<Entry>, Vec<Option<SysCommand>>) {
    let e = m::system_menu(zoomed, minimized, false, true);
    let c = system_commands(false);
    (e, c)
}

/// A group's system menu (capture 08: Restore grayed, Close Ctrl+F4, Next Ctrl+F6).
pub fn group_system_menu(maximized: bool, minimized: bool) -> (Vec<Entry>, Vec<Option<SysCommand>>) {
    let e = m::system_menu(maximized, minimized, true, true);
    (e, system_commands(true))
}

fn system_commands(child: bool) -> Vec<Option<SysCommand>> {
    use SysCommand::*;
    vec![Some(Restore), Some(Move), Some(Size), Some(Minimize), Some(Maximize), None, Some(Close), None, Some(if child { Next } else { SwitchTo })]
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progman::{Item, first_desk};

    fn desk() -> Desk {
        first_desk(vec![("Main".into(), vec![Item::new("File Manager", "x", None)]), ("Games".into(), Vec::new())])
    }

    #[test]
    fn file_is_read_only_but_run_and_exit() {
        let d = desk();
        let e = entries(&d, 0);
        assert_eq!(e.len(), 10);
        assert!(!e[0].0.enabled() && e[1].0.enabled() && !e[2].0.enabled() && !e[5].0.enabled());
        assert_eq!(command_at(&d, 0, 7), Some(Command::Run));
        assert_eq!(command_at(&d, 0, 9), Some(Command::ExitWindows));
        assert_eq!(command_at(&d, 0, 4), None, "Delete is grayed");
    }

    /// The question only for its own close as the shell; Exit Windows grayed outside the 3.1 style
    /// (the review of the 3.1 commits, findings 7 and 8).
    #[test]
    fn only_its_own_close_as_the_shell_asks() {
        assert!(close_asks(true, true));
        assert!(!close_asks(false, true), "a WM_CLOSE from outside closes quietly");
        assert!(!close_asks(true, false), "outside the 3.1 style it just closes");
        let mut d = desk();
        assert_eq!(command_at(&d, 0, 9), Some(Command::ExitWindows));
        d.shell = false;
        assert_eq!(command_at(&d, 0, 9), None, "grayed outside the 3.1 style");
    }

    #[test]
    fn the_window_menu_numbers_the_groups_and_checks_the_active() {
        let d = desk();
        let e = entries(&d, 2);
        assert_eq!(e[4].0, Entry::Item { label: "&1 Games".into(), shortcut: String::new(), grayed: false, checked: false });
        assert_eq!(e[5].0, Entry::Item { label: "&2 Main".into(), shortcut: String::new(), grayed: false, checked: true });
        let m = menu(&d, 2);
        assert_eq!(m.entries[0].label, "&Cascade\tShift+F5");
    }

    #[test]
    fn the_options_show_their_checks() {
        let mut d = desk();
        d.options.auto_arrange = true;
        let m = menu(&d, 1);
        assert_eq!(m.entries[0].mark, Some(Mark::Check));
        assert_eq!(m.entries[1].mark, None);
        assert_eq!(m.entries[2].mark, Some(Mark::Check), "Save Settings on Exit is on by default");
    }

    #[test]
    fn the_system_menus_have_their_commands() {
        let (e, c) = group_system_menu(false, false);
        assert_eq!(e.len(), c.len());
        assert_eq!(c[8], Some(SysCommand::Next));
        let (e, c) = main_system_menu(false, false);
        assert_eq!(e.len(), c.len());
        assert_eq!(c[8], Some(SysCommand::SwitchTo));
    }
}
