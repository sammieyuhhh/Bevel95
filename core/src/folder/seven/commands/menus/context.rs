//! Explorer's right-button menus, measured on Windows 7 Basic at 96 dpi.
//! A grey command has no action. A pane never borrows the list's selection.
use super::{Action, Command, D, Mark, Picture, Row, State, disabled, item, more, run, sep, views};
use crate::desktop::{ItemKind, item_entries_offering};
use crate::desktop_icons::Arrange;
use crate::elevate::Offer;
use crate::folder::seven::navigation::{PaneTarget, Role};

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    ToggleBranch,
    OpenWindow,
    OnNode(D),
    PasteInto,
    Sort(Arrange, bool),
}

fn choose(label: &str, choice: Choice) -> Row {
    item(label, Some(Action::Context(choice)))
}
fn primary(mut row: Row) -> Row {
    row.entry.bold = true;
    row
}
fn shared(label: &str, command: D) -> Row {
    run(label, Command::Shared(command))
}
fn branch(label: &str) -> Row {
    more(label, vec![])
}
fn send() -> Row {
    branch("Se&nd to")
}
fn previous() -> Row {
    disabled("Restore previous &versions")
}
fn share() -> Row {
    branch("Share &with")
}
fn include() -> Row {
    branch("Include in librar&y")
}

pub fn items(state: &State, offer: Offer, text: bool) -> Vec<Row> {
    use ItemKind::{Drive, File, Folder, LockedDrive};
    let kinds = state.kinds.as_slice();
    if kinds.is_empty() {
        return vec![];
    }
    if state.bin {
        return vec![
            primary(run("&Restore", Command::Restore)),
            sep(),
            shared("&Delete", D::Delete),
            sep(),
            shared("P&roperties", D::ItemProperties),
        ];
    }
    let commands = item_entries_offering(kinds, offer);
    let has = |c| commands.contains(&Some(c));
    let mut rows = vec![];
    if has(D::Open) {
        rows.push(primary(shared("&Open", D::Open)));
    }
    if has(D::Explore) || kinds.contains(&Folder) {
        rows.push(shared("Open in new &window", D::Explore).enabled(has(D::Explore)));
    }
    if has(D::UnlockDrive) {
        rows.push(shared(crate::bitlocker::UNLOCK_LABEL, D::UnlockDrive));
    }
    if has(D::RunAsAdmin) {
        rows.push(shared(crate::elevate::RUN_AS_ADMIN, D::RunAsAdmin));
    }
    if has(D::RunAsOtherUser) {
        rows.push(shared(crate::elevate::RUN_AS_OTHER_USER, D::RunAsOtherUser));
    }
    if has(D::EmptyRecycleBin) {
        rows.push(shared("Empty Recycle &Bin", D::EmptyRecycleBin).enabled(state.bin_full));
    }
    if text && kinds.iter().all(|&k| k == File) {
        rows.extend([disabled("&Print"), disabled("&Edit")]);
    }
    match kinds {
        [File] => {
            if !offer.admin {
                rows.push(branch("Open wit&h"));
            }
            rows.push(previous());
        }
        [Folder] => rows.extend([sep(), share(), previous(), include()]),
        [Drive] => rows.extend([sep(), share(), previous(), disabled("F&ormat...")]),
        _ => {}
    }
    if !kinds.contains(&LockedDrive) && kinds.iter().any(|k| matches!(k, File | Folder | Drive)) {
        rows.extend([sep(), send()]);
    }
    if has(D::Cut) && has(D::Copy) {
        rows.extend([sep(), shared("Cu&t", D::Cut), shared("&Copy", D::Copy)]);
        if kinds == [Folder] && state.can_paste {
            rows.push(choose("&Paste", Choice::PasteInto));
        }
    }
    if has(D::CreateShortcut) {
        rows.extend([sep(), shared("Create &shortcut", D::CreateShortcut)]);
    }
    if has(D::Delete) {
        rows.push(shared("&Delete", D::Delete));
        // Windows offered a batch rename. The shared editor handles one item.
        rows.push(shared("Rena&me", D::Rename).enabled(has(D::Rename)));
    }
    if has(D::ItemProperties) {
        rows.extend([sep(), shared("P&roperties", D::ItemProperties)]);
    }
    rows
}

fn sort_menu((current, descending): (Arrange, bool)) -> Row {
    let marked = |r: Row, on| if on { r.mark(Mark::Bullet) } else { r };
    let mut rows = vec![];
    for (name, by) in [
        ("&Name", Arrange::Name),
        ("Date &modified", Arrange::Date),
        ("&Type", Arrange::Type),
        ("&Size", Arrange::Size),
    ] {
        rows.push(marked(choose(name, Choice::Sort(by, false)), current == by));
    }
    rows.extend([
        sep(),
        marked(choose("&Ascending", Choice::Sort(current, false)), !descending),
        marked(choose("&Descending", Choice::Sort(current, true)), descending),
        sep(),
        disabled("Mo&re..."),
    ]);
    more("Sort b&y", rows)
}

fn new_menu(pane: bool) -> Row {
    let new = |name, cmd, picture: Option<usize>| {
        let mut row = if pane { choose(name, Choice::OnNode(cmd)) } else { shared(name, cmd) };
        row.picture = picture.map(Picture::New);
        row
    };
    more(
        "Ne&w",
        vec![
            new("&Folder", D::NewFolder, Some(1)),
            new("&Shortcut", D::NewShortcut, None),
            sep(),
            new("&Text Document", D::NewTextDocument, Some(5)),
        ],
    )
}

pub fn background(state: &State, order: (Arrange, bool)) -> Vec<Row> {
    let files = state.files && !state.bin;
    let mut rows = vec![
        more("&View", views(state)),
        if files { sort_menu(order) } else { branch("Sort b&y") },
        branch("Grou&p by"),
        shared("R&efresh", D::Refresh),
    ];
    if files {
        rows.extend([
            sep(),
            disabled("Customize this &folder..."),
            sep(),
            shared("&Paste", D::Paste).enabled(state.can_paste),
            shared("Paste &shortcut", D::PasteShortcut).enabled(state.can_paste),
        ]);
        if let Some((text, _)) = &state.undo {
            rows.push(run(text, Command::Undo));
        }
        rows.extend([sep(), share(), sep(), new_menu(false)]);
    } else if state.bin {
        rows.extend([sep(), shared("&Empty Recycle Bin", D::EmptyRecycleBin).enabled(state.bin_full)]);
    }
    rows.extend([sep(), run("P&roperties", Command::FolderProperties)]);
    rows
}

pub fn pane(t: &PaneTarget, paste: bool, locked: bool) -> Vec<Row> {
    use Role::*;
    let mut rows = vec![];
    let window = || choose("Open in new &window", Choice::OpenWindow).enabled(t.place.is_some() && !locked);
    let on = |name, cmd| choose(name, Choice::OnNode(cmd));
    let props = || on("P&roperties", D::ItemProperties);
    if t.expandable && !locked {
        rows.push(primary(choose(if t.open { "&Collapse" } else { "E&xpand" }, Choice::ToggleBranch)));
        if t.role != Favorites {
            rows.push(sep());
        }
    }
    match t.role {
        Favorites => rows.extend([
            disabled("Sort by &name"),
            sep(),
            disabled("Restore favorite links"),
            window(),
            sep(),
            disabled("Add current location to Favorites"),
        ]),
        Favorite | Recent => {
            // The reference menu acts on the .lnk in Favorites. Never forward
            // its Remove, Cut or Rename to the physical folder at the other end.
            rows.extend([
                previous(),
                disabled("Open folder &location"),
                if t.role == Recent { disabled("Clear recent items list") } else { include() },
                window(),
                sep(),
                send(),
                sep(),
                disabled("Cu&t"),
                disabled("&Copy"),
                sep(),
                disabled("Remo&ve"),
                disabled("Rena&me"),
                sep(),
                disabled("P&roperties"),
            ]);
        }
        Libraries => rows.extend([
            disabled("Restore default libraries"),
            sep(),
            window(),
            sep(),
            disabled("&Copy"),
            sep(),
            branch("Ne&w"),
        ]),
        Library => rows.extend([
            window(),
            sep(),
            share(),
            disabled("Don't show in navigation pane"),
            sep(),
            send(),
            sep(),
            disabled("&Copy"),
            sep(),
            disabled("&Delete"),
            disabled("Rena&me"),
            sep(),
            branch("Ne&w"),
            sep(),
            disabled("P&roperties"),
        ]),
        Computer | Network => {
            if t.role == Computer {
                rows.push(disabled("&Manage"));
            }
            rows.extend([window(), sep(), disabled("Map network &drive..."), disabled("Dis&connect network drive...")]);
            if t.role == Computer {
                rows.extend([sep(), disabled("Add a network location")]);
            }
            rows.extend([sep(), disabled("&Delete")]);
            if t.role == Computer {
                rows.push(disabled("Rena&me"));
            }
            rows.extend([sep(), props().enabled(t.role == Computer)]);
        }
        Drive if locked => rows.extend([on(crate::bitlocker::UNLOCK_LABEL, D::UnlockDrive), sep(), props()]),
        Drive | Folder | Member => {
            let folder = t.role == Folder;
            let drive = t.role == Drive;
            rows.extend([window(), sep(), share(), previous()]);
            if drive {
                rows.push(disabled("F&ormat..."));
            } else {
                rows.extend([include(), sep(), send()]);
            }
            rows.push(sep());
            if folder {
                rows.push(on("Cu&t", D::Cut));
            }
            rows.push(on("&Copy", D::Copy).enabled(folder));
            if paste && (drive || folder) {
                rows.push(on("&Paste", D::Paste));
            }
            rows.push(sep());
            if !drive {
                rows.push(on("&Delete", D::Delete).enabled(folder));
            }
            rows.extend([disabled("Rena&me"), sep()]);
            if folder || drive {
                rows.extend([new_menu(true), sep()]);
            }
            rows.push(props().enabled(folder || drive));
        }
    }
    rows
}
