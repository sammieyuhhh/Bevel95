//! Menus and group titles in the Windows 3.1 look, at sizes 1, 1.5 and 2.

use super::window::{Part, ProgmanWindow};
use super::*;
use crate::kit::{Effect, Form, Key, Mods};
use crate::language::Language;
use crate::paint::{self, EntryKind, Menu, MenuStyle};
use crate::scale::Scale;
use crate::text::{Fonts, access_letter, extra::with_metrics};
use crate::win31::{desktop, menu};
use std::collections::HashSet;

const SIZES: [Scale; 3] = [Scale::ONE, Scale::from_quarters(6), Scale::whole(2)];

fn desk() -> Desk {
    let names = [MAIN, ACCESSORIES, GAMES, STARTUP, APPLICATIONS, notify::GROUP, "Tools & More"];
    first_desk(names.into_iter().map(|n| (n.to_owned(), vec![])).collect())
}

#[test]
fn the_same_titles_are_drawn_hit_and_opened_by_the_keyboard() {
    for lang in Language::TRANSLATED {
        with_metrics(lang, || {
            let mut w = ProgmanWindow::new(desk(), (FIRST_PLACE.w, FIRST_PLACE.h));
            let mut keys = HashSet::new();
            for (i, title) in menus::titles().into_iter().enumerate() {
                let key = access_letter(title).expect("menu title access key");
                assert!(keys.insert(key), "{lang:?} {title}");
                let open = vec![Effect::Activate(Part::Menu(i))];
                assert_eq!(w.access(key.to_uppercase().next().unwrap()), open);
                w.show_menu(None);
                w.menu_key();
                w.key(Key::Other(0x41), Mods::default());
                assert_eq!(w.typed(key), open);
                w.show_menu(None);
            }

            for child in [false, true] {
                w.desk.maximized = child;
                for width in [200, FIRST_PLACE.w] {
                    w.set_size((width, FIRST_PLACE.h), false);
                    let layout = main_layout(w.size(), &w.desk);
                    let bar = layout.frame.menu_bar.unwrap();
                    assert_eq!(bar.bottom() + 1, layout.client.y);
                    for (i, title) in menus::titles().into_iter().enumerate() {
                        let r = layout.titles[i];
                        let end = r.x + 8 + win31::label_width(win31::system(), title);
                        for s in SIZES {
                            assert!(s.at(end) <= s.at(r.right()), "{lang:?} {title}");
                            assert!(s.at(r.right()) <= s.at(bar.right()));
                            assert!(s.at(r.bottom()) <= s.at(bar.bottom()));
                            for x in [r.x, r.right() - 1] {
                                assert_eq!(w.hit(s.old(s.at(x)), s.old(s.at(r.y))), Some(Part::Menu(i)));
                            }
                        }
                    }
                }
            }
        });
    }
}

fn check_menu(menu: &Menu) {
    let font = win31::system();
    let fonts = Fonts { regular: font, bold: font };
    let layout = paint::layout_menu(&crate::theme::WIN95_16, &fonts, menu, MenuStyle::Win31, 480);
    let widest = menu.entries.iter().map(|e| font.measure_label(e.parts().0)).max().unwrap();
    let mut keys = HashSet::new();
    for (entry, r) in menu.entries.iter().zip(&layout.rects) {
        if entry.kind == EntryKind::Separator {
            continue;
        }
        let (label, shortcut) = entry.parts();
        assert!(keys.insert(access_letter(label).expect("access key")), "duplicate key in {label}");
        let end = match shortcut {
            Some(key) => menu::LEFT + widest + menu::GAP + font.measure(key),
            None => menu::LEFT + font.measure_label(label),
        };
        for s in SIZES {
            assert!(s.at(end) <= s.at(r.right()), "{label}");
            assert!(s.at(r.y + font.height) <= s.at(r.bottom()), "{label}");
        }
    }
}

#[test]
fn each_menu_has_distinct_access_keys_and_room_for_its_labels_and_shortcuts() {
    for lang in Language::TRANSLATED {
        with_metrics(lang, || {
            let desk = desk();
            for i in 0..menus::TITLES.len() {
                check_menu(&menus::menu(&desk, i));
            }
            check_menu(&menus::to_menu(&menus::main_system_menu(false, false).0));
            check_menu(&menus::to_menu(&menus::group_system_menu(false, false).0));
        });
    }
}

fn personal_groups() -> Vec<(String, Vec<Item>)> {
    use crate::programs::{self, Folder, Shown};
    let mut tree = Folder::default();
    for name in ["MAIN", APPLICATIONS, notify::GROUP, "Folder:Main"] {
        tree.add(&[name], programs::Item { name: "Tool".into(), target: "a".into() });
    }
    tree.add(&[], programs::Item { name: "Loose".into(), target: "b".into() });
    source::plan(&tree, vec![], vec![], vec![], Shown::Everything, None)
        .into_iter()
        .map(|(name, entries)| {
            let items = entries.iter().map(|e| Item::new(&e.name, &e.target, None)).collect();
            (name, items)
        })
        .collect()
}

#[test]
fn folder_names_that_match_built_in_groups_stay_as_the_person_named_them() {
    let desk = first_desk(personal_groups());
    let with_icons = notify::with_group(&desk, Some(&[]), None);
    let builtin = with_icons.by_name(notify::GROUP).unwrap();
    let without_icons = notify::with_group(&with_icons, None, None);
    assert_eq!(without_icons.all, desk.all);
    for lang in Language::TRANSLATED {
        with_metrics(lang, || {
            for d in [&desk, &with_icons, &without_icons] {
                let keys: HashSet<_> = d.all.iter().map(|g| g.name.to_ascii_lowercase()).collect();
                assert_eq!(keys.len(), d.all.len());
                for (i, name) in ["MAIN", APPLICATIONS, notify::GROUP, "Folder:Main"].into_iter().enumerate() {
                    assert_eq!(d.all[4 + i].display_name(), name);
                }
            }
            assert_eq!(with_icons.all[builtin].display_name(), tr("Notification Area"));
        });
    }
}

#[test]
fn a_folder_named_notification_area_keeps_its_own_place_even_when_the_bar_goes_away() {
    let mut d = first_desk(personal_groups());
    let folder = d.by_name("folder:Notification Area").unwrap();
    let own_rect = Rect::new(11, 20, 211, 130);
    d.all[folder].rect = own_rect;
    let entries = [notify::Entry { hwnd: 1, uid: 2, label: "Sync".into(), picture: None }];
    let mut shown = notify::with_group(&d, Some(&entries), None);
    let builtin = shown.by_name(notify::GROUP).unwrap();
    let bar_rect = Rect::new(70, 50, 310, 171);
    shown.all[builtin].rect = bar_rect;
    shown.restore(folder);
    shown.minimize(folder);
    shown.activate(builtin);
    let saved = state::parse(&state::to_text(&shown, FIRST_PLACE, false));
    let all = shown.all.iter().map(|g| (g.name.clone(), g.items.clone())).collect();
    let restored = state::apply(&saved, all);
    assert_eq!(restored.icons, shown.icons);
    assert_eq!(restored.z, shown.z);
    assert_eq!(restored.groups, shown.groups);
    assert_eq!(restored.all[folder].rect, own_rect);
    assert_eq!(restored.all[builtin].rect, bar_rect);

    shown.restore(builtin);
    let held = notify::remembered(&shown).unwrap();
    let hidden = notify::with_group(&shown, None, None);
    let saved = state::parse(&state::to_text_keeping(&hidden, FIRST_PLACE, false, Some(&held)));
    // At startup the bar sends its icons after Program Manager has restored its other groups.
    let kept = saved.groups.iter().find(|g| g.name == notify::GROUP);
    assert_eq!(kept, Some(&held));
    let started = state::apply(&saved, personal_groups());
    let back = notify::with_group(&started, Some(&entries), kept);
    assert_eq!(back.all[folder].rect, own_rect);
    assert!(back.all[folder].minimized);
    assert_eq!(back.all[builtin].rect, bar_rect);
    assert!(!back.all[builtin].minimized);
}

#[test]
fn groups_keep_their_saved_names_and_their_full_labels() {
    let mut d = desk();
    d.minimize(d.by_name(MAIN).unwrap());
    let saved = state::to_text(&d, FIRST_PLACE, false);
    for lang in Language::TRANSLATED {
        with_metrics(lang, || {
            let choices = menus::menu(&d, 2);
            assert_eq!(choices.entries[9].label, "&6 Tools && More");
            assert_eq!(state::to_text(&d, FIRST_PLACE, false), saved);
            let client = main_layout((FIRST_PLACE.w, FIRST_PLACE.h), &d).client;
            let picture_at = d.icon_positions();
            for (slot, &g) in d.icons.iter().enumerate() {
                let label = d.all[g].display_name();
                let (x, y) = picture_at(slot, client.w, client.h);
                let (lines, bounds) = desktop::label_box(win31::small(), label, x, y);
                assert_eq!(lines, desktop::shown_lines(win31::small(), label, false));
                assert!(lines.iter().all(|line| win31::small().measure(line) <= desktop::WRAP));
                let frame = group_frame(FIRST_MAIN, true, false);
                let room = frame.minimize.unwrap().x - frame.system_box.right() - 1;
                for s in SIZES {
                    assert!(s.at(win31::system().measure(label)) <= s.at(room), "{lang:?} {label}");
                    assert!(s.at(bounds.bottom()) <= s.at(client.h), "{lang:?} {label}");
                }
                assert_eq!(client_hit(&d, (client.w, client.h), x + 16, bounds.bottom() - 1), Some(ClientHit::Icon(g)));
            }
        });
    }
}
