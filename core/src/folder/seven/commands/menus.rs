//! The commands on the Windows 7 band and the temporary menu bar.
//! Command dispatch, including validation of the original selection, belongs
//! to the same folder host that handles shortcuts and the older menu bars.
use super::{Button, Command, D, FolderWindow, art7, picker};
use crate::desktop::item_entries;
use crate::folder::menus::State;
use crate::paint::{Mark, Menu, MenuEntry};

pub mod context;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Action {
    Run(Command),
    Context(context::Choice),
    PinMenu,
    ToggleNavigation,
    Organize,
    Views,
}

enum Picture {
    Organize(usize),
    New(usize),
}

pub struct Row {
    entry: MenuEntry,
    action: Option<Action>,
    children: Vec<Row>,
    picture: Option<Picture>,
}

fn item(name: &str, action: Option<Action>) -> Row {
    let mut entry = MenuEntry::item(name, None);
    entry.disabled = action.is_none();
    Row { entry, action, children: Vec::new(), picture: None }
}
fn run(name: &str, cmd: Command) -> Row {
    item(name, Some(Action::Run(cmd)))
}
fn disabled(name: &str) -> Row {
    item(name, None)
}
fn sep() -> Row {
    Row { entry: MenuEntry::separator(), action: None, children: Vec::new(), picture: None }
}
fn more(label: &str, children: Vec<Row>) -> Row {
    let mut entry = MenuEntry::submenu(label, None);
    entry.disabled = children.is_empty();
    Row { entry, action: None, children, picture: None }
}
impl Row {
    fn enabled(mut self, on: bool) -> Self {
        self.entry.disabled = !on;
        self
    }
    fn mark(mut self, m: Mark) -> Self {
        self.entry.mark = Some(m);
        self
    }
    fn icon(mut self, n: usize) -> Self {
        self.picture = Some(Picture::Organize(n));
        self
    }
    fn line(&self, large: bool) -> MenuEntry {
        let mut entry = self.entry.clone();
        let mut image = match self.picture {
            Some(Picture::Organize(n)) => art7::organize_icon(n, large),
            Some(Picture::New(n)) => art7::new_icon(n, large),
            None => return entry,
        };
        if entry.disabled {
            for p in &mut image.pixels {
                let grey = ((*p >> 16 & 255) + (*p >> 8 & 255) + (*p & 255)) / 3;
                *p = (*p & 0xff000000) | ((grey + 215) / 2 * 0x10101);
            }
        }
        entry.icon = Some(image);
        entry
    }
    pub fn submenu(&self) -> Option<Menu> {
        self.submenu_at(false)
    }
    pub fn submenu_at(&self, large: bool) -> Option<Menu> {
        (!self.children.is_empty()).then(|| popup(&self.children, large))
    }
    pub fn action(&self, child: Option<usize>) -> Option<Action> {
        if self.entry.disabled {
            return None;
        }
        let row = match child {
            Some(k) => self.children.get(k)?,
            None => self,
        };
        row.entry.choosable().then_some(row.action).flatten()
    }
}

pub fn popup(rows: &[Row], large: bool) -> Menu {
    let mut menu = Menu::new(rows.iter().map(|r| r.line(large)).collect());
    menu.explorer_bold = true;
    menu
}

fn command(b: Button) -> Row {
    match b {
        Button::Organize => item(b.label(), Some(Action::Organize)),
        Button::Include | Button::Share => more(b.label(), vec![]),
        _ => item(b.label(), b.action().map(Action::Run)),
    }
}

fn views(state: &State) -> Vec<Row> {
    picker::VIEWS.iter().enumerate().map(|(i, name)| {
        let Some(mode) = picker::mode(i) else { return disabled(name) };
        let r = run(name, Command::View(mode));
        if mode == state.mode { r.mark(Mark::Bullet) } else { r }
    }).collect()
}

impl FolderWindow {
    pub fn seven_commands(&self, button: Button, state: &State) -> Vec<Row> {
        let Some(s) = &self.seven else { return vec![] };
        let kinds = item_entries(&state.kinds);
        let selected = !state.kinds.is_empty();
        let normal = state.files && !state.bin;
        let on_selection = |name: &str, c: D| {
            run(name, Command::Shared(c)).enabled(if state.bin {
                selected && matches!(c, D::Delete | D::ItemProperties)
            } else {
                kinds.contains(&Some(c))
            })
        };
        let cut = || on_selection("Cu&t", D::Cut);
        let copy = || on_selection("&Copy", D::Copy);
        let paste = || run("&Paste", Command::Shared(D::Paste)).enabled(normal && state.can_paste);
        let undo = |suffix: &str| {
            let title =
                state.undo.as_ref().map_or("&Undo", |(label, _)| label.as_str()).split('\t').next().unwrap_or("&Undo");
            run(&format!("{title}{suffix}"), Command::Undo).enabled(state.undo.is_some() && !state.bin)
        };
        let all = || run("Select &all", Command::SelectAll).enabled(!self.view.items.is_empty());
        let delete = || on_selection("&Delete", D::Delete);
        let rename = || on_selection("Rena&me", D::Rename);
        let props = || on_selection("P&roperties", D::ItemProperties);
        let close = || run("&Close", Command::Close);
        let help = || run("View &help", Command::HelpAndSupport);
        match button {
            Button::Organize => {
                let mut pin = item("&Menu bar", Some(Action::PinMenu));
                if s.bar.pinned {
                    pin = pin.mark(Mark::Check);
                }
                let layout = more(
                    "&Layout",
                    vec![pin, sep(), disabled("&Details pane"), disabled("&Preview pane"), {
                        let pane = item("&Navigation pane", Some(Action::ToggleNavigation));
                        if self.seven_pane_visible() { pane.mark(Mark::Check) } else { pane }
                    }],
                )
                .icon(3);
                let properties = if selected { props() } else { run("P&roperties", Command::FolderProperties) };
                vec![
                    cut().icon(0),
                    copy().icon(1),
                    paste().icon(2),
                    undo(""),
                    disabled("&Redo"),
                    sep(),
                    all(),
                    sep(),
                    layout,
                    disabled("Folder and search &options"),
                    sep(),
                    delete().icon(4),
                    rename(),
                    disabled("Remove properties"),
                    properties,
                    sep(),
                    close(),
                ]
            }
            Button::More => {
                let mut rows: Vec<_> = self.band_layout(s).hidden.iter().copied().map(command).collect();
                if self.command_rect(Button::View).is_none() {
                    rows.push(item("Change your &view", Some(Action::Views)));
                }
                rows
            }
            Button::Title(0) => {
                let mut rows = vec![];
                if state.bin {
                    if selected {
                        rows.push(run("&Restore", Command::Restore));
                    }
                    rows.push(run("&Empty Recycle Bin", Command::Shared(D::EmptyRecycleBin)).enabled(state.bin_full));
                    rows.push(sep());
                } else {
                    if selected {
                        rows.extend([
                            on_selection("&Open", D::Open),
                            disabled("Open in new &window"),
                            disabled("Restore previous &versions"),
                            sep(),
                        ]);
                    }
                    if normal {
                        rows.extend([more("Share &with", vec![]), sep()]);
                        if selected {
                            rows.extend([more("Se&nd to", vec![]), sep()]);
                        }
                        rows.extend([
                            more(
                                "Ne&w",
                                vec![
                                    run("&Folder", Command::Shared(D::NewFolder)),
                                    run("&Text Document", Command::Shared(D::NewTextDocument)),
                                ],
                            ),
                            sep(),
                        ]);
                    }
                    rows.push(on_selection("Create &shortcut", D::CreateShortcut));
                }
                rows.extend([delete(), rename(), props(), sep(), close()]);
                rows
            }
            Button::Title(1) => vec![
                undo("\tCtrl+Z"),
                disabled("&Redo\tCtrl+Y"),
                sep(),
                on_selection("Cu&t\tCtrl+X", D::Cut),
                on_selection("&Copy\tCtrl+C", D::Copy),
                run("&Paste\tCtrl+V", Command::Shared(D::Paste)).enabled(normal && state.can_paste),
                run("Paste &shortcut", Command::Shared(D::PasteShortcut)).enabled(normal && state.can_paste),
                sep(),
                disabled("Copy to &folder..."),
                disabled("Move to fol&der..."),
                sep(),
                run("Select &all\tCtrl+A", Command::SelectAll).enabled(!self.view.items.is_empty()),
                run("&Invert selection", Command::InvertSelection).enabled(!self.view.items.is_empty()),
            ],
            Button::Title(2) => {
                let mut rows = vec![disabled("Status &bar"), sep()];
                rows.extend(views(state));
                rows.extend([
                    sep(),
                    more("Sort b&y", vec![]),
                    more("&Group by", vec![]),
                    sep(),
                    disabled("Choose &details..."),
                    more(
                        "&Go To",
                        vec![
                            run("&Back\tAlt+Left", Command::Back).enabled(state.nav.back),
                            run("&Forward\tAlt+Right", Command::Forward).enabled(state.nav.forward),
                            run("&Up one level\tAlt+Up", Command::Up).enabled(state.nav.up),
                            sep(),
                            run("&Computer", Command::GoMyComputer),
                        ],
                    ),
                    run("&Refresh", Command::Shared(D::Refresh)),
                ]);
                rows
            }
            Button::Title(3) => vec![
                disabled("&Map network drive..."),
                disabled("&Disconnect network drive..."),
                disabled("Open Sync &Center..."),
                sep(),
                disabled("Folder &options..."),
            ],
            Button::Title(4) => vec![
                help(),
                sep(),
                disabled("Is this copy of Windows &legal?"),
                run("&About Windows", Command::AboutWindows),
            ],
            _ => vec![],
        }
    }
}
