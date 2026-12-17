//! The 7 and Vista styles above size 1: what an outside review of 2026-12-16 found when the 100%
//! layout is laid times the size (menus placed, lists fitted to the screen, letters and lines
//! within their room). All inputs are made up: no window, file or network of anyone's.

use bevel_core::bar_menu;
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::layout;
use bevel_core::paint::{Menu, MenuStyle};
use bevel_core::scale::Scale;
use bevel_core::seven::{Dpi, flyout, jump, network, overflow, popup};
use bevel_core::seven_start;
use bevel_core::start;
use bevel_core::text::{self, Fonts};
use bevel_core::theme::{BarStyle, Era, WIN2000};

fn fonts() -> Fonts<'static> {
    Fonts { regular: text::segoe(12, false), bold: text::segoe_bold(12) }
}

/// The Bevel95 submenu as the bar's menu opens it under `style`.
fn own_menu(style: BarStyle) -> Menu {
    let mut child = bar_menu::own_menu_in(bar_menu::Own::default(), style);
    child.seven_dpi = Some(Dpi::P100);
    child.vista = style == BarStyle::Vista;
    child
}

/// The bar's right-click menu opened at `at` on `screen`, then its Bevel95 submenu: the two
/// windows' rectangles as the platform makes them (the size times the 1x layout).
fn bar_menu_and_submenu(style: BarStyle, s: Scale, screen: Rect, at: (i32, i32)) -> (Rect, Rect) {
    let era = Era::Win2000;
    let seven = (style == BarStyle::Seven).then_some(bar_menu::Seven::default());
    let mut root = bar_menu::menu_in(era, false, false, seven);
    root.seven_dpi = Some(Dpi::P100);
    root.vista = style == BarStyle::Vista;
    let p = popup::layout(&root, Dpi::P100);
    let (pw, ph) = (s.len(p.width), s.len(p.height));
    let (px, py) = layout::place_popup(at.0, at.1, pw, ph, screen);
    let parent = Rect::new(px, py, pw, ph);
    let index = (0..root.entries.len())
        .find(|&i| bar_menu::entry_in(era, false, false, seven, i) == Some(bar_menu::BarEntry::Bevel95))
        .expect("the Bevel95 entry");
    let r = s.rect(p.rects[index]);
    let entry = Rect::new(px + r.x, py + r.y, r.w, r.h);
    let long = start::long_rule(era, start::LongKind::Other, false);
    let (c, x, y) =
        start::place_cascade(&WIN2000, &fonts(), era, &own_menu(style), MenuStyle::SevenPopup, long, 0, s, screen, parent, entry, false);
    (parent, Rect::new(x, y, s.len(c.width), s.len(c.height)))
}

/// Point 2 of the review: right-click the bar near the bottom right and open Bevel95. At every
/// size (quarter sizes too), under 7 and Vista, on a screen at 0,0 and on screens whose origin is
/// elsewhere, opened near either end and at the top: the submenu is wholly on the screen and
/// beside its parent (its border over the parent's at most) wherever one side has room.
#[test]
fn the_bevel95_submenu_stays_on_the_screen_beside_its_parent_at_every_size() {
    let screens = [Rect::new(0, 0, 1920, 1080), Rect::new(-1920, 0, 1920, 1080), Rect::new(2560, -360, 1920, 1080), Rect::new(0, 0, 1024, 768)];
    for style in [BarStyle::Seven, BarStyle::Vista] {
        for q in 4..=16 {
            let s = Scale::from_quarters(q);
            for screen in screens {
                for at in [(screen.right() - 210, screen.bottom() - 30), (screen.x + 10, screen.bottom() - 30), (screen.x + screen.w / 2, screen.y + 20)] {
                    let (parent, child) = bar_menu_and_submenu(style, s, screen, at);
                    let case = format!("{style:?} at {s} on {screen:?} from {at:?}: parent {parent:?} child {child:?}");
                    if child.h > screen.h || child.w > screen.w {
                        // (larger than the screen itself, e.g. 2.75 on 1024 x 768: no place fits it)
                        continue;
                    }
                    assert!(
                        child.x >= screen.x && child.right() <= screen.right() && child.y >= screen.y && child.bottom() <= screen.bottom(),
                        "{case}: off the screen"
                    );
                    // Beside its parent wherever one side has room (else, as every Windows menu,
                    // over it at the screen's edge).
                    let b = s.at(3);
                    let room = parent.right() - b + child.w <= screen.right() || parent.x + b - child.w >= screen.x;
                    let overlap = child.right().min(parent.right()) - child.x.max(parent.x);
                    assert!(!room || overlap <= s.len(3), "{case}: over its parent by {overlap}");
                }
            }
        }
    }
    // The review's case exactly: 7 at 2 on 1920 x 1080, near the bottom right: was 786..1374.
    let (parent, child) = bar_menu_and_submenu(BarStyle::Seven, Scale::whole(2), Rect::new(0, 0, 1920, 1080), (1710, 1050));
    assert!(child.bottom() <= 1080 && child.right() <= parent.x + Scale::whole(2).len(3), "{parent:?} {child:?}");
}

/// Point 3 of the review: Explorer's Jump List under Aero with many pinned and frequent folders on
/// a 1080-row screen. The list keeps what fits above the bar (`jump::fitted`, as the platform's
/// `jump_list::build` calls it): its top and its first pinned folder on the screen; the frequent
/// folders leave first, then pinned ones from the last; a press on row k is on the k-th place kept.
#[test]
fn explorers_jump_list_fits_above_the_bar_with_its_first_pins() {
    let dpi = Dpi::P100;
    let edge = flyout::border(dpi);
    let tasks = ["File Explorer", jump::UNPIN, jump::CLOSE_ONE];
    let screen = Rect::new(0, -200, 1920, 1080);
    for (s, pinned, frequent) in [(Scale::whole(2), 8, 10), (Scale::whole(2), 30, 10), (Scale::from_quarters(6), 8, 10), (Scale::whole(4), 8, 10), (Scale::ONE, 8, 10)] {
        let names: Vec<String> = (0..pinned).map(|i| format!("Pinned {i}")).chain((0..frequent).map(|i| format!("Frequent {i}"))).collect();
        let places: Vec<jump::Listed> =
            names.iter().enumerate().map(|(i, n)| (if i < pinned { "Pinned" } else { "Frequent" }, n.as_str(), Some(i < pinned))).collect();
        let bar_top = screen.bottom() - s.len(40);
        let bottom = bar_top - s.len(overflow::aero_gap(dpi));
        let room = s.old_fit(bottom - screen.y);
        let kept = jump::fitted(dpi, &places, &tasks, edge, room);
        let listed: Vec<jump::Listed> = kept.iter().map(|&i| places[i]).collect();
        let l = jump::layout_with(dpi, &listed, &tasks, edge);
        let (_, y) = overflow::place(800, bottom, s.len(l.width), s.len(l.height), screen);
        let case = format!("{s} with {pinned} pinned: {} kept, top {y}", kept.len());
        assert!(y >= screen.y, "{case}");
        assert!(kept.first() == Some(&0) && y + s.rect(l.rows[0]).y >= screen.y, "{case}: the first pin");
        // The frequent leave before any pinned one; pinned ones from the last.
        let pins_kept = kept.iter().filter(|&&i| i < pinned).count();
        assert!(kept.iter().take(pins_kept).copied().eq(0..pins_kept), "{case}: the first pins, in order");
        assert!(pins_kept == pinned || kept.len() == pins_kept, "{case}: a frequent kept while a pin went");
        // Nothing left out that would have fitted: one more place makes it too tall.
        if kept.len() < places.len() {
            let mut more = listed.clone();
            more.push(places[*kept.last().unwrap_or(&0) + usize::from(!kept.is_empty())]);
            assert!(jump::layout_with(dpi, &more, &tasks, edge).height > room, "{case}: one more would fit");
        }
        if s == Scale::ONE || (s == Scale::whole(2) && pinned == 8) {
            // At 1 nothing goes; the review's case at 2 keeps every pin.
            assert!(pins_kept == pinned, "{case}");
        }
        // A press on row k acts on the k-th place kept (its name), the tasks after them.
        for (k, r) in l.rows.iter().enumerate().filter(|(_, r)| r.h > 0) {
            assert_eq!(jump::entry_at(&l, r.x + 2, r.y + r.h / 2), Some(k));
            if k < kept.len() {
                assert_eq!(listed[k].1, names[kept[k]], "{case}: row {k}");
            }
        }
    }
}

/// Point 4 of the review: the network flyout at 2 on a 1080-row screen with one connected network
/// and ten Wi-Fi networks in range. Selecting any of them (the tenth, which needs the room of the
/// opened row) keeps it selected, in sight and opened with its Connect button; a press on the
/// button is on the network chosen; a reading that brings the list in another order keeps the
/// choice by its name (`network::list_read`) and the button still acts on that network.
#[test]
fn a_chosen_wifi_network_keeps_its_connect_button() {
    let s = Scale::whole(2);
    let dpi = Dpi::P100;
    let edge = flyout::border(dpi);
    let room = s.old(1080 - s.len(40) - s.len(overflow::aero_gap(dpi))) - 2 * edge;
    let networks: Vec<network::InRange> =
        (0..10).map(|i| network::InRange { name: format!("Network {i}"), bars: 4, secured: true, connected: false }).collect();
    let lay = |networks: &[network::InRange], selected| {
        let list = network::WifiList { networks, selected, ..Default::default() };
        network::layout(dpi, edge, 1, Some(list), room)
    };
    assert_eq!(lay(&networks, None).wifi.unwrap().shown, 10, "the review's case: all ten fit unselected");
    for chosen in 0..networks.len() {
        let l = lay(&networks, Some(chosen));
        let w = l.wifi.unwrap();
        assert_eq!(w.selected, Some(chosen), "chosen {chosen}: still selected");
        assert!(network::shown_rows(&w).contains(&chosen), "chosen {chosen}: in sight");
        assert!(l.height <= room + 2 * edge, "chosen {chosen}: within the room");
        let b = w.button;
        assert_eq!(network::part_at(&l, b.x + 2, b.y + 2), Some(network::Part::Connect), "chosen {chosen}: its button");
        // Its row is the one a press on it reaches.
        let r = network::wifi_row(&l, &w, chosen);
        assert_eq!(network::part_at(&l, r.x + 4, r.y + 4), Some(network::Part::Wifi(chosen)));
    }
    // A reading in another order: the choice follows its name, and is laid in sight there.
    let mut again = networks.clone();
    again.reverse();
    let (_, kept) = network::list_read(&networks, (false, false), Some(9), &again, (false, false));
    assert_eq!(kept.map(|k| again[k].name.as_str()), Some("Network 9"));
    let l = lay(&again, kept);
    let w = l.wifi.unwrap();
    assert_eq!(w.selected.map(|k| again[k].name.as_str()), Some("Network 9"), "the button acts on the network chosen");
}

/// A Start menu (7's or Vista's) painted at 1x and drawn from its masters at `s` (Windows 7's own
/// letters), as the platform draws it: the 1x painting recorded, then drawn again at the size.
fn start_menu_at(m: &Menu, s: Scale) -> (Framebuffer, Framebuffer, Vec<u8>) {
    use bevel_core::seven4::{self, bar::Letters};
    let l = seven_start::layout(m);
    let size = (l.width, l.height);
    let mut fb = Framebuffer::new(l.width, l.height, 0);
    let (up, shares) = if m.seven.as_ref().is_some_and(|x| x.vista) {
        let (_, rec) = bevel_core::vista4::menu::record(|| seven_start::paint(&mut fb, &fonts(), m, &l));
        bevel_core::vista4::menu::upscale(&rec.expect("recorded"), s, Letters::Smooth, size, &[])
    } else {
        let (_, rec) = seven4::menu::record(|| seven_start::paint(&mut fb, &fonts(), m, &l));
        seven4::menu::upscale(&rec.expect("recorded"), s, Letters::Smooth, size, &[], None)
    };
    (fb, up, shares)
}

/// Point 5 of the review: Down from All Programs chooses the search box; its keyboard frame shows
/// at 1x and in the picture drawn at 1.5, 2 and 3, in 7's menu and in Vista's.
#[test]
fn the_search_box_chosen_by_the_keys_shows_at_every_size() {
    for vista in [false, true] {
        let menu = || if vista { seven_start::vista_menu("User", &[], 900, false) } else { seven_start::menu("User", &[], 900, Dpi::P100) };
        let mut chosen = menu();
        chosen.hover = (0..chosen.entries.len()).find(|&i| seven_start::item_at(&chosen, i) == Some(seven_start::Item::Search));
        assert!(chosen.hover.is_some());
        for q in [6, 8, 12] {
            let s = Scale::from_quarters(q);
            let (one, big, _) = start_menu_at(&menu(), s);
            let (one_chosen, big_chosen, _) = start_menu_at(&chosen, s);
            assert!(one.pixels != one_chosen.pixels, "vista {vista}: the frame at 1x");
            assert!(big.pixels != big_chosen.pixels, "vista {vista} at {s}: the frame in the final picture");
            // It is the frame's colour, on the search box's edge times the size.
            let r = s.rect(seven_start::layout(&chosen).rects[chosen.hover.unwrap()]);
            assert_eq!(big_chosen.get(r.x + r.w / 2, r.y) & 0xFF_FFFF, seven_start::HOT_FRAME & 0xFF_FFFF, "vista {vista} at {s}");
        }
    }
}

/// Point 6 of the review: the 7 Start menu searching, drawn from its masters with Windows 7's own
/// letters at 1.5, 2 and 3 (Basic): the caret stands after the last character as drawn. Two texts
/// that differ only in their last digit differ only left of the caret, and the caret is never more
/// than a pixel times the size past the letters.
#[test]
fn the_search_caret_stands_after_the_last_letter() {
    use bevel_core::seven::{menu as sm, search::Search};
    use bevel_core::seven4::{self, bar::Letters};
    for q in [6, 8, 12] {
        let scale = Scale::from_quarters(q);
        let draw = |query: &str| {
            // (the caret at the text's end, showing: as after typing)
            let caret = bevel_core::seven::search::Caret { shown: true, ..Default::default() };
            let menu = sm::SevenMenu { user: "User".into(), aero: false, search: Some(Search { text: query.into(), ..Search::default() }), caret, ..sm::SevenMenu::default() };
            let l = sm::layout(&menu, 2000);
            let size = (l.geo.width, menu.height + l.geo.top);
            let mut fb = Framebuffer::new(size.0, size.1, 0);
            let (_, rec) = seven4::menu::record(|| sm::paint(&mut fb, &menu, &l));
            let (big, _) = seven4::menu::upscale(&rec.expect("recorded"), scale, Letters::Smooth, size, &[], None);
            (big, scale.rect(l.search_box))
        };
        let (a, r) = draw("1234567890123456");
        let (b, _) = draw("1234567890123457");
        // The caret: the first column of the box's text area that is dark from 7 rows below its top
        // to 9 above its bottom (the frame and the clear button left out).
        let xs = (r.x + 8)..(r.right() - 48);
        let dark = |x: i32| ((r.y + scale.len(4))..(r.bottom() - scale.len(5))).all(|y| a.get(x, y) & 0xFF_FFFF == 0);
        let caret = xs.clone().find(|&x| dark(x)).expect("the caret");
        let last = xs.clone().filter(|&x| (r.y..r.bottom()).any(|y| a.get(x, y) != b.get(x, y))).max().expect("the last digit");
        assert!(last < caret, "at {scale}: the last digit's ink to {last}, the caret at {caret}");
        let ink = xs.filter(|&x| x < caret && ((r.y + scale.len(4))..(r.bottom() - scale.len(5))).any(|y| a.get(x, y) & 0xFF_FFFF != 0xFF_FFFF)).max().unwrap();
        assert!(caret - ink <= scale.len(2), "at {scale}: the caret {caret} close after the letters' ink {ink}");
    }
}

/// The rightmost column in which `a` and `b` differ.
fn last_difference(a: &Framebuffer, b: &Framebuffer) -> Option<i32> {
    a.pixels.iter().zip(&b.pixels).enumerate().filter(|(_, (x, y))| x != y).map(|(i, _)| i as i32 % a.width).max()
}

/// Point 7 of the review: in Vista's Start menu a program's name and the account's name that fit
/// their rows at 1x stay within them drawn from the masters at 1.25 to 4 (cut there with "..."
/// where Vista's letters at the size are wider); never into the next pane.
#[test]
fn vista_names_stay_within_their_rows_at_every_size() {
    let long = "Backup 2024 12 31 23 59 59 1234567890";
    let menu = |program: &str, user: &str| seven_start::vista_menu(user, &[(program.into(), None)], 900, false);
    let l = seven_start::layout(&menu(long, "User"));
    let program_row = l.rects[0];
    let (one, _, _) = start_menu_at(&menu(long, "User"), Scale::whole(2));
    let (empty, _, _) = start_menu_at(&menu("", "User"), Scale::whole(2));
    assert!(last_difference(&one, &empty).unwrap() < program_row.right(), "the case fits its row at 1x");
    for q in 5..=16 {
        let s = Scale::from_quarters(q);
        let (_, big, _) = start_menu_at(&menu(long, "User"), s);
        let (_, big_empty, _) = start_menu_at(&menu("", "User"), s);
        let last = last_difference(&big, &big_empty).unwrap();
        assert!(last < s.at(program_row.right()), "at {s}: the program's name ends at {last}, its row at {}", s.at(program_row.right()));
        // The account's name, as long, in the right column: within the window's face.
        let (_, named, _) = start_menu_at(&menu("", "Administrator account of a long name here"), s);
        if let Some(last) = last_difference(&named, &big_empty) {
            assert!(last < s.at(l.width - 3), "at {s}: the account's name ends at {last}");
        }
    }
}

/// Point 8 of the review: a connected Wi-Fi network's bold name that fits before "Connected" at 1x
/// never draws over the status or the signal at 1.5, 2 and 3 (cut at the final size instead).
#[test]
fn a_wifi_name_leaves_connected_alone() {
    use bevel_core::seven4::{self, bar::Letters};
    for q in [6, 8, 12] {
        let s = Scale::from_quarters(q);
        let row = |name: &str| {
            let wifi = [network::InRange { name: name.into(), bars: 3, secured: true, connected: true }];
            let list = network::WifiList { networks: &wifi, ..Default::default() };
            let l = network::layout(Dpi::P100, 1, 1, Some(list), 490);
            let r = s.rect(network::wifi_row(&l, &l.wifi.unwrap(), 0));
            (seven4::network::paint(&l, &[], &wifi, &network::State::default(), s, Letters::Smooth, None).0, r)
        };
        let (base, r) = row("");
        let (named, _) = row("Public Class Broadband WiFi");
        let mut over = 0;
        for x in r.x..r.right() {
            for y in r.y..r.bottom() {
                // Only the status and the signal are drawn in the empty name's row (not white).
                if base.get(x, y) != 0xFFFF_FFFF && base.get(x, y) != named.get(x, y) {
                    over += 1;
                }
            }
        }
        assert_eq!(over, 0, "at {s}: pixels of the status or the signal drawn over");
        assert!(named.pixels != base.pixels, "at {s}: the name is drawn");
    }
}

/// Point 9 of the review: a window drawn from the masters is as large as `Scale::len` makes it, and
/// its outer edge is drawn to its last column and row at every quarter size from 1.25 to 8 (between
/// whole numbers `Scale::at` of its 1x width can be a pixel short): the popup menus (7's and Vista's),
/// the stacks' lists, the tooltips (their coverage), the Basic box of hidden icons, Jump List,
/// volume and network flyouts (their one-pixel frame), and both Start menus (no see-through column
/// or row at their right and bottom edges).
#[test]
fn windows_drawn_from_the_masters_reach_their_last_pixel() {
    use bevel_core::seven::volume;
    use bevel_core::seven4::{self, bar::Letters};
    let corners = |fb: &Framebuffer| (fb.get(0, 0), fb.get(fb.width - 1, fb.height - 1));
    let mut list = Menu::new(vec![bevel_core::paint::MenuEntry::item("Window one", None), bevel_core::paint::MenuEntry::item("Window two", None)]);
    list.seven_dpi = Some(Dpi::P100);
    for q in 5..=32 {
        let s = Scale::from_quarters(q);
        for style in [BarStyle::Seven, BarStyle::Vista] {
            let m = own_menu(style);
            let l = popup::layout(&m, Dpi::P100);
            let fb = seven4::popup::upscale_popup(&m, &l, Dpi::P100, s, Letters::Smooth);
            assert_eq!((fb.width, fb.height), (s.len(l.width), s.len(l.height)));
            let (a, b) = corners(&fb);
            assert_eq!(a, b, "{style:?} popup at {s}");
            list.vista = style == BarStyle::Vista;
            let ll = popup::list_layout(&list, Dpi::P100);
            let fb = seven4::popup::upscale_list(&list, &ll, Dpi::P100, s, Letters::Smooth, &[]);
            let (a, b) = corners(&fb);
            assert_eq!(a, b, "{style:?} list at {s}");
        }
        for (shares, w, h) in [
            (seven4::popup::tip("A tooltip", (80, 21), Dpi::P100, s, Letters::Smooth).1, 80, 21),
            (seven4::popup::vista_tip("A tooltip", (80, 21), s, Letters::Smooth).1, 80, 21),
        ] {
            let (fw, fh) = (s.len(w), s.len(h));
            let at = |x: i32, y: i32| shares[(y * fw + x) as usize];
            assert_eq!((at(0, fh / 2), at(fw / 2, 0)), (at(fw - 1, fh / 2), at(fw / 2, fh - 1)), "tooltip's edges at {s}");
        }
        let bx = overflow::layout(Dpi::P100, 2, false);
        let (a, b) = corners(&seven4::flyout::tray_box(&bx, s, Letters::Smooth, &[], &[], None).0);
        assert_eq!(a, b, "Basic's box at {s}");
        let jl = jump::layout(Dpi::P100, &["Notepad", jump::PIN], 1);
        let (a, b) = corners(&seven4::flyout::jump(&jl, s, Letters::Smooth, &[(None, "Notepad".into()), (None, jump::PIN.into())], None, false, None).0);
        assert_eq!(a, b, "Basic's Jump List at {s}");
        let vl = volume::layout(Dpi::P100, 1);
        let (a, b) = corners(&seven4::volume::paint(&vl, &volume::State::default(), s, Letters::Smooth, None).0);
        assert_eq!(a, b, "Basic's volume flyout at {s}");
        let nl = network::layout(Dpi::P100, 1, 1, None, 490);
        let (a, b) = corners(&seven4::network::paint(&nl, &[], &[], &network::State::default(), s, Letters::Smooth, None).0);
        assert_eq!(a, b, "Basic's network flyout at {s}");
        // (the Start menus up to 3: each drawing above takes seconds in a debug build)
        for vista in [false, true].into_iter().filter(|_| q <= 12) {
            let m = if vista { seven_start::vista_menu("User", &[], 900, false) } else { seven_start::menu("User", &[], 900, Dpi::P100) };
            let (one, _, shares) = start_menu_at(&m, s);
            let (w, h) = (s.len(one.width), s.len(one.height));
            let at = |x: i32, y: i32| shares[(y * w + x) as usize];
            assert!(at(w - 1, h / 2) > 0 && at(w / 2, h - 1) > 0, "vista {vista}: the Start menu's last column and row at {s}");
        }
    }
}

/// Point 14 of the review: Vista's bar at 2 drawn from its masters, the first of two wide task
/// buttons dragged 80 screen pixels right, over the second's picture. Each program's picture at its
/// final size is drawn with its own button, the dragged one last: where the dragged button draws
/// opaquely (its label), the neighbour's picture beneath does not show (the same pixels whatever
/// colour that picture has; Vista's button glass lets it show through elsewhere, as at size 1).
/// Laid over the whole bar afterwards (the fault), the neighbour's picture covered all of its box.
#[test]
fn vistas_dragged_button_hides_its_neighbours_picture() {
    use bevel_core::fb::Icon;
    use bevel_core::paint::{self, LiveIcon, Task};
    use bevel_core::seven4::bar::Letters;
    let theme = &bevel_core::theme::WINVISTA;
    let s = Scale::whole(2);
    let width = 640;
    let solid = |side: i32, c: u32| Icon { width: side, height: side, pixels: vec![c; (side * side) as usize] };
    let (red, blue) = (0xFFE0_1010, 0xFF10_20E0);
    let task = |title: &str, c: u32| Task { title: title.into(), icon: Some(solid(16, c)), state: paint::TaskState::Normal };
    let mut bar = paint::Bar { tasks: vec![task("The first window, dragged", red), task("The second window", blue)], clock: "3:45 PM".into(), ..paint::Bar::default() };
    let layout = paint::bar_layout(theme, &fonts(), width, &bar);
    let (first, second) = (layout.tasks[0], layout.tasks[1]);
    bar.task_x = vec![first.x + s.old(80), second.x];
    bar.task_on_top = Some(0);
    bar.drawn_later = vec![LiveIcon::Task(0), LiveIcon::Task(1)];
    let green = 0xFF10_C020;
    let finals_in = |neighbour: u32| -> Vec<(Rect, Icon)> {
        paint::live_icon_boxes(theme, &fonts(), width, &bar)
            .into_iter()
            .map(|(which, r)| (r, solid(s.len(16), if which == LiveIcon::Task(0) { red } else { neighbour })))
            .collect()
    };
    let (blue_finals, green_finals) = (finals_in(blue), finals_in(green));
    assert_eq!(blue_finals.len(), 2);
    let mut fb = Framebuffer::new(width, bevel_core::vista::H, 0);
    let (_, rec) = bevel_core::vista4::bar::record(|| paint::paint_bar(&mut fb, theme, &fonts(), &bar));
    let rec = rec.expect("recorded");
    let dragged = s.rect(Rect::new(bar.task_x[0], 0, first.w, bevel_core::vista::H));
    let b = s.rect(blue_finals[1].0);
    assert!(dragged.x <= b.x && b.right() <= dragged.right() && second.x < bar.task_x[0] + first.w, "the case: the neighbour's picture under the dragged button");
    // The pixels of the neighbour's box that do not change with its picture's colour: covered by
    // what is drawn after it.
    let covered = |a: &Framebuffer, c: &Framebuffer| (b.x..b.right()).flat_map(|x| (b.y..b.bottom()).map(move |y| (x, y))).filter(|&(x, y)| a.get(x, y) == c.get(x, y)).count();
    let now = |f: &[(Rect, Icon)]| bevel_core::vista4::bar::upscale_with(&rec, s, Letters::Smooth, f);
    let (now_blue, now_green) = (now(&blue_finals), now(&green_finals));
    assert!(covered(&now_blue, &now_green) > 0, "the dragged button's label lies over the neighbour's picture");
    assert!(now_blue.pixels.contains(&red), "the dragged button's own picture is drawn");
    // The fault: every picture laid over the whole bar afterwards, the neighbour's over everything.
    let before = |f: &[(Rect, Icon)]| {
        let mut pic = bevel_core::vista4::bar::upscale(&rec, s, Letters::Smooth);
        for (r, icon) in f {
            paint::draw_final_icon(&mut pic, s, *r, icon);
        }
        pic
    };
    assert_eq!(covered(&before(&blue_finals), &before(&green_finals)), 0, "what the review found");
}
