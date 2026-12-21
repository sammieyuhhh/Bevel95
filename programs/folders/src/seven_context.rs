//! Windows 7 Explorer's right-button menus. Track them with the same pump
//! and final-size painting as the command bar. The folder host owns all I/O.
use super::seven_commands::{popup_layout, popup_picture};
use super::*;
use bevel_core::aero_controls;
use bevel_core::folder::seven::{
    commands::menus::{
        self as band, Action,
        context::{self, Choice},
    },
    context::Target as Subject,
    navigation::PaneTarget,
};

pub(super) fn show(hwnd: HWND) {
    let picked = track(hwnd);
    kit::update::<FolderHost>(|h| h.form.seven_end_context());
    let Some((subject, pick)) = picked else { return };
    if let Some(msg) = pick.ended.pending {
        menu::dispatch(&msg);
        return;
    }
    let Some(action) = pick.action else { return };
    let keyboard = pick.ended.keyboard;
    match (subject, action) {
        // Even a command such as Unlock Drive, which can also be issued
        // outside the list, belongs to the items this menu was opened for.
        (Subject::Items(ids), Action::Run(cmd)) if reselect(&ids) => run(hwnd, cmd, keyboard),
        (Subject::Items(ids), Action::Context(Choice::PasteInto)) if ids.len() == 1 && reselect(&ids) => {
            if let [target] = targets().as_slice()
                && target.kind == ItemKind::Folder
            {
                file_ops::paste(hwnd, PathBuf::from(&target.id));
                reread_soon(Some(target.id.clone()));
            }
        }
        (Subject::Background, Action::Run(cmd))
            if !cmd.acts_on_selection() || cmd == Command::Shared(D::EmptyRecycleBin) =>
        {
            run(hwnd, cmd, keyboard);
        }
        (Subject::Background, Action::Context(Choice::Sort(by, reverse))) => {
            kit::update::<FolderHost>(|h| h.form.seven_sort(by, reverse));
        }
        (Subject::Pane(t), Action::Context(choice)) => pane_command(hwnd, &t, choice, keyboard),
        _ => {}
    }
}

struct Pick {
    ended: menu::Ended,
    action: Option<Action>,
}

fn track(hwnd: HWND) -> Option<(Subject, Pick)> {
    let mut look = kit::look_of::<FolderHost>()?;
    let (request, place, tab, at) = kit::with::<FolderHost, _>(|h| {
        Some((h.form.seven_context()?.clone(), h.shows.clone(), h.tab, h.form.menu_at))
    })??;
    let paste = file_ops::clipboard_has_files();
    let rows = match &request.target {
        Subject::Items(ids) => {
            let chosen = targets();
            if !ids.iter().eq(chosen.iter().map(|target| &target.id)) {
                return None;
            }
            let offer = match chosen.as_slice() {
                [one] if one.kind == ItemKind::File => bevel_winkit::elevate::offer_for(&[(one.id.clone(), one.kind)]),
                _ => Default::default(),
            };
            let text =
                ids.iter().all(|id| Path::new(id).extension().is_some_and(|ext| ext.eq_ignore_ascii_case("txt")));
            kit::with::<FolderHost, _>(|h| context::items(&menu_state(h, paste), offer, text))?
        }
        Subject::Background => {
            let undo = bevel_winkit::undo::last();
            kit::with::<FolderHost, _>(|h| {
                h.form.undo = undo;
                context::background(&menu_state(h, paste), h.form.view.sorted())
            })?
        }
        Subject::Pane(t) => {
            let node = kit::with::<FolderHost, _>(|h| h.form.seven_context_node(t))??;
            context::pane(t, paste, node_locked(&node))
        }
    };
    if rows.is_empty() {
        return None;
    }
    let at = to_screen(hwnd, at, look.scale);
    let room = menu::screen_size(hwnd);
    let mut m = band::popup(&rows, false);
    for menu in std::iter::once(m.clone()).chain(rows.iter().filter_map(band::Row::submenu)) {
        let layout = popup_layout(&menu);
        look.scale = look.scale.fitting((layout.width, layout.height), room, true);
    }
    let large = look.scale.quarters() > 4 && aero_controls::upscaled();
    m.show_keys = request.keyboard;
    let drawing = menu::Drawing { layout: popup_layout, paint: popup_picture };
    let req = Request { owner: hwnd, menu: m, style: MenuStyle::SevenPopup, at, above: None, titles: &[] };
    let result = menu::track_cascade_in(&look, req, &|i| rows.get(i)?.submenu_at(large), |_, _| {}, Some(drawing));
    // Window messages continue during tracking. A tab switch, dress change
    // or navigation cannot pass a command on to the new occupant.
    if !kit::with::<FolderHost, _>(|h| h.form.is_seven() && h.tab == tab && h.shows == place)? {
        return None;
    }
    let action = result.chosen.and_then(|(i, child)| rows.get(i)?.action(child));
    Some((request.target, Pick { ended: result.ended, action }))
}

fn pane_command(hwnd: HWND, target: &PaneTarget, choice: Choice, keyboard: bool) {
    let Some(node) = kit::with::<FolderHost, _>(|h| h.form.seven_context_node(target)).flatten() else { return };
    match choice {
        Choice::ToggleBranch => kit::update::<FolderHost>(|h| h.form.seven_toggle_branch(target)),
        Choice::OpenWindow => {
            if !node_locked(&node)
                && let Some(p) = &target.place
            {
                open_explorer(Shows::of_place(p));
            }
        }
        Choice::OnNode(_) if node.id.starts_with("::") && node.kind != NodeKind::MyComputer => {}
        Choice::OnNode(c @ (D::NewFolder | D::NewTextDocument | D::NewShortcut)) => {
            if node_locked(&node) || !matches!(node.kind, NodeKind::Drive(_) | NodeKind::Folder) {
                return;
            }
            let Some(dir) = node_folder(&node) else { return };
            if folder().as_ref() == Some(&dir) {
                run(hwnd, Command::Shared(c), keyboard);
            } else if c == D::NewShortcut {
                shortcut_wizard::new_shortcut_in(&dir);
            } else {
                make_item(&dir, c == D::NewFolder);
            }
            if c == D::NewFolder {
                reread_soon(Some(node.id));
            }
        }
        Choice::OnNode(c) if matches!(node.kind, NodeKind::Drive(_) | NodeKind::Folder | NodeKind::MyComputer) => {
            let parent = Path::new(&node.id).parent().map(|p| p.to_string_lossy().into_owned());
            run_tree_command(hwnd, node, parent, c, keyboard);
        }
        _ => {}
    }
}
