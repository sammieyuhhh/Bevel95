use super::*;
use bevel_core::{
    desktop_icons::Arrange,
    folder::seven::{
        commands::menus::{
            Action, Row,
            context::{self, Choice},
        },
        context::Target,
        navigation::Role,
    },
    kit::Button,
    seven::{Dpi, popup},
};

fn right(f: &mut FolderWindow, x: i32, y: i32, part: Part) {
    assert!(f.button(Button::Right, true, x, y).is_empty());
    assert_eq!(f.button(Button::Right, false, x, y), [Effect::Activate(part)]);
    assert_eq!(f.menu_at, (x, y));
}
fn item(f: &mut FolderWindow, i: usize) {
    let cell = f.view.cell(i);
    right(f, cell.x + 300, cell.y + 8, Part::ItemMenu);
}
fn has(rows: &[Row], command: D) -> bool {
    rows.iter().any(|r| r.action(None) == Some(Action::Run(Command::Shared(command))))
}

#[test]
fn any_column_preserves_the_selection_and_empty_space_clears_it() {
    let mut f = folder(false);
    f.resize((800, 516), false);
    let ids = f.view.ids_of(&[3, 4]);
    assert!(f.view.select_ids(&ids));
    item(&mut f, 4);
    assert_eq!(f.seven_context().unwrap().target, Target::Items(ids.clone()));
    let rows = context::items(&f.menu_state(false), Default::default(), true);
    assert!(has(&rows, D::Copy) && has(&rows, D::Delete));
    assert!(!has(&rows, D::Rename));
    assert!(commands::popup(&rows, false).entries[0].bold);
    f.seven_end_context();
    item(&mut f, 0);
    assert_eq!(f.view.selection(), [0]);
    let rows = context::items(&f.menu_state(true), Default::default(), false);
    assert!(has(&rows, D::Rename) && has(&rows, D::Explore));
    assert!(rows.iter().any(|r| r.action(None) == Some(Action::Context(Choice::PasteInto))));
    right(&mut f, 420, 300, Part::BackgroundMenu);
    assert!(f.view.selection().is_empty());
    assert_eq!(f.seven_context().unwrap().target, Target::Background);
    let rows = context::background(&f.menu_state(false), (Arrange::Date, true));
    assert!(!has(&rows, D::Paste) && has(&rows, D::Refresh));
    assert_eq!(rows[1].action(Some(5)), Some(Action::Context(Choice::Sort(Arrange::Date, false))));
    let views = rows[0].submenu().unwrap();
    assert_eq!(views.entries.len(), 8);
    assert_eq!(views.entries.iter().filter(|e| e.choosable()).count(), 1);
    let new = rows.iter().find(|r| r.action(Some(0)) == Some(Action::Run(Command::Shared(D::NewFolder)))).unwrap();
    assert_eq!(new.submenu_at(true).unwrap().entries[0].icon.as_ref().unwrap().width, 64);
    assert_eq!(new.submenu().unwrap().entries[0].icon.as_ref().unwrap().width, 16);
}

#[test]
fn a_stale_or_unpaired_release_does_nothing() {
    let mut f = folder(true);
    let (x, y) = (f.view.cell(1).x + 40, f.view.cell(1).y + 8);
    assert!(f.button(Button::Right, false, x, y).is_empty());
    f.button(Button::Right, true, x, y);
    f.seven_place(Place::Desktop);
    assert!(f.button(Button::Right, false, x, y).is_empty());
    f.button(Button::Right, true, x, y);
    let mut fresh = sample();
    fresh.remove(1);
    f.set_items(fresh);
    assert!(f.button(Button::Right, false, x, y).is_empty());
    f.button(Button::Right, true, x, y);
    f.forget_passing();
    assert!(f.button(Button::Right, false, x, y).is_empty());
    f.button(Button::Right, true, x, y);
    assert!(f.button(Button::Right, false, 75, 157).is_empty());
    assert!(f.seven_context().is_none());
    f.menu_key();
    assert!(f.button(Button::Right, true, x, y).is_empty());
    assert!(f.button(Button::Right, false, x, y).is_empty());
    assert!(!f.seven_bar_visible());
}

#[test]
fn the_menu_key_and_shift_f10_follow_keyboard_focus() {
    let mut f = folder(true);
    f.view.select_only(Some(2));
    for (k, shift) in [(0x5d, false), (0x79, true)] {
        assert_eq!(
            f.key(Key::Other(k), Mods { shift, ..Mods::default() }),
            Some(vec![Effect::Activate(Part::ItemMenu)])
        );
        assert!(f.seven_context().unwrap().keyboard);
        f.seven_end_context();
    }
    f.view.select_only(None);
    assert_eq!(f.key(Key::Other(0x5d), Mods::default()), Some(vec![Effect::Activate(Part::BackgroundMenu)]));
    f.seven_end_context();
    right(&mut f, 75, 157, Part::TreeMenu);
    f.seven_end_context();
    assert_eq!(f.key(Key::Other(0x5d), Mods::default()), Some(vec![Effect::Activate(Part::TreeMenu)]));
}

#[test]
fn context_faces_have_the_reference_spacing_and_a_bold_default() {
    let mut f = folder(false);
    f.resize((800, 516), false);
    let out = std::env::var_os("SEVEN_CONTEXT_OUT").map(PathBuf::from);
    item(&mut f, 3);
    let file = context::items(&f.menu_state(false), Default::default(), true);
    item(&mut f, 0);
    let dir = context::items(&f.menu_state(false), Default::default(), false);
    let blank = context::background(&f.menu_state(false), f.view.sorted());
    f.view.select_ids(&f.view.ids_of(&[0, 3]));
    let many = context::items(&f.menu_state(false), Default::default(), false);
    right(&mut f, 75, 115, Part::TreeMenu);
    let nav = context::pane(f.seven_context().unwrap().pane().unwrap(), false, false);
    for (name, rows, width, height) in [
        ("file", file, 223, 302),
        ("folder", dir, 223, 310),
        ("blank", blank, 211, 266),
        ("mixed", many, 202, 236),
        ("favorites", nav, 263, 132),
    ] {
        let m = commands::popup(&rows, false);
        let l = popup::layout(&m, Dpi::P100);
        assert_eq!((l.width, l.height), (width, height), "{name}");
        assert_eq!(l.frame, 3);
        let mut plain = m.clone();
        plain.entries[0].bold = false;
        for q in [4, 6, 8, 15, 16] {
            let scale = Scale::from_quarters(q);
            let render = |menu| {
                if q > 4 {
                    bevel_core::seven4::popup::upscale_popup(menu, &l, Dpi::P100, scale, Default::default())
                } else {
                    let mut p = Framebuffer::new(l.width, l.height, 0);
                    popup::paint(&mut p, menu, &l, Dpi::P100);
                    p
                }
            };
            let picture = render(&m);
            assert_eq!((picture.width, picture.height), (scale.len(l.width), scale.len(l.height)));
            assert_eq!(picture.pixels != render(&plain).pixels, name != "blank");
            if name == "file" {
                let mut other = m.clone();
                other.explorer_bold = false;
                assert!(render(&other).pixels == render(&plain).pixels);
            }
            if let Some(dir) = &out {
                write_png(&dir.join(format!("context-{name}-{q}.png")), &picture);
            }
            // Basic and Aero use the same opaque popup above the two window frames.
            if name == "folder" && matches!(q, 4 | 6 | 8) {
                let path = Path::new(env!("CARGO_MANIFEST_DIR"))
                    .join("tests/golden")
                    .join(format!("win7-folder-menu-{}.png", 25 * q));
                let expected = read_png(&path);
                assert_eq!((picture.width, picture.height), (expected.width, expected.height));
                assert!(picture.pixels == expected.pixels, "{}", path.display());
            }
        }
    }
}

#[test]
fn favorite_links_do_not_offer_file_operations_on_the_destination() {
    let mut f = folder(true);
    f.resize((800, 516), false);
    f.view.select_only(Some(3));
    for (y, role) in [
        (115, Role::Favorites),
        (157, Role::Favorite),
        (178, Role::Recent),
        (220, Role::Libraries),
        (241, Role::Library),
        (346, Role::Computer),
        (388, Role::Network),
    ] {
        right(&mut f, 75, y, Part::TreeMenu);
        let t = f.seven_context().unwrap().pane().unwrap();
        assert_eq!(t.role, role);
        for row in context::pane(t, true, false) {
            assert!(!matches!(
                row.action(None),
                Some(Action::Run(_) | Action::Context(Choice::OnNode(D::Delete | D::Cut | D::Paste)))
            ));
        }
        assert_eq!(f.view.selection(), [3]);
        f.seven_end_context();
    }
}
