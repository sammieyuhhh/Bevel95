//! The 7 Start menu's search box as Windows 7's (2026-12-16, the person's report "Clicking in the
//! search bar does nothing before typing"): the caret shows as the menu opens and blinks, a click in
//! the box places it (in an empty box at its start, in typed text at the nearer edge of the
//! character clicked), the keys move it and edit at it, Esc clears first and closes second; at 1x
//! and drawn sharp above it, the caret's place taken from the line as drawn there.

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::paint::Menu;
use bevel_core::scale::Scale;
use bevel_core::seven::Dpi;
use bevel_core::seven::search::{self, Caret, Edit, Escape, Search};
use bevel_core::seven_start::{self, Item};
use bevel_core::seven4::bar::Letters;
use bevel_core::text::{self, Fonts};

fn fonts() -> Fonts<'static> {
    Fonts { regular: text::segoe(12, false), bold: text::segoe_bold(12) }
}

fn seven(aero: bool) -> Menu {
    let mut m = seven_start::menu("User", &[], 900, Dpi::P100);
    if let Some(s) = m.seven.as_mut() {
        s.aero = aero;
    }
    m
}

/// The menu searching for `text` (no results), the caret at `at`.
fn searching(aero: bool, text: &str, at: usize) -> Menu {
    let mut m = seven(aero);
    seven_start::set_search(&mut m, Some(Search { text: text.into(), ..Search::default() }));
    seven_start::set_caret(&mut m, at);
    m
}

/// The search box (with its 1-pixel border) in the menu window's 1x pixels.
fn search_box(m: &Menu) -> Rect {
    let i = (0..m.entries.len()).find(|&i| seven_start::item_at(m, i) == Some(Item::Search)).expect("the search box");
    seven_start::layout(m).rects[i]
}

/// The menu painted at 1x, and drawn from its masters at `s` (as the platform does above size 1).
fn drawn(m: &Menu, s: Scale, how: Letters) -> (Framebuffer, Framebuffer) {
    use bevel_core::seven4;
    let l = seven_start::layout(m);
    let mut fb = Framebuffer::new(l.width, l.height, 0);
    let (_, rec) = seven4::menu::record(|| seven_start::paint(&mut fb, &fonts(), m, &l));
    if s.quarters() == 4 {
        return (fb.clone(), fb);
    }
    let (big, _) = seven4::menu::upscale(&rec.expect("recorded"), s, how, (l.width, l.height), &[], None);
    (fb, big)
}

/// The leftmost column where `a` and `b` differ inside `r`.
fn first_difference(a: &Framebuffer, b: &Framebuffer, r: Rect) -> Option<i32> {
    (r.x..r.right()).find(|&x| (r.y..r.bottom()).any(|y| a.get(x, y) != b.get(x, y)))
}

fn hidden(m: &Menu) -> Menu {
    let mut m = m.clone();
    m.seven_caret.shown = false;
    m
}

/// The keys at the caret, as an edit box: typing inserts, Backspace and Delete take the character
/// before and after, Left/Right/Home/End move; nothing past either end or past 259 characters.
#[test]
fn the_keys_edit_at_the_caret() {
    assert_eq!(search::edit("", 0, Edit::Type('a')), ("a".into(), 1));
    assert_eq!(search::edit("ab", 1, Edit::Type('c')), ("acb".into(), 2));
    assert_eq!(search::edit("acb", 2, Edit::Back), ("ab".into(), 1));
    assert_eq!(search::edit("acb", 1, Edit::Delete), ("ab".into(), 1));
    assert_eq!(search::edit("ab", 0, Edit::Back), ("ab".into(), 0));
    assert_eq!(search::edit("ab", 2, Edit::Delete), ("ab".into(), 2));
    assert_eq!(search::edit("ab", 1, Edit::Left), ("ab".into(), 0));
    assert_eq!(search::edit("ab", 0, Edit::Left), ("ab".into(), 0));
    assert_eq!(search::edit("ab", 1, Edit::Right), ("ab".into(), 2));
    assert_eq!(search::edit("ab", 2, Edit::Right), ("ab".into(), 2));
    assert_eq!(search::edit("abc", 2, Edit::Home), ("abc".into(), 0));
    assert_eq!(search::edit("abc", 0, Edit::End), ("abc".into(), 3));
    // (a caret past the end stands at it)
    assert_eq!(search::edit("ab", usize::MAX, Edit::Type('c')), ("abc".into(), 3));
    // Letters beyond one byte are characters too.
    assert_eq!(search::edit("é€", 2, Edit::Back), ("é".into(), 1));
    let full: String = "x".repeat(search::MOST_CHARS);
    assert_eq!(search::edit(&full, 0, Edit::Type('y')), (full.clone(), 0), "no character past the limit");
}

/// Esc: with text in the box it clears it and the menu stays (the menu itself again); a second Esc,
/// the box empty, closes it.
#[test]
fn esc_clears_first_and_closes_second() {
    let mut m = searching(true, "ab", 2);
    assert_eq!(search::escape(seven_start::box_text(&m)), Escape::Clear);
    seven_start::set_search(&mut m, None);
    assert!(m.seven_search.is_none() && m.seven.is_some(), "the menu itself again");
    assert_eq!(m.seven_caret, Caret { at: 0, shown: true }, "the caret at the empty box's start");
    assert_eq!(search::escape(seven_start::box_text(&m)), Escape::Close);
}

/// A click inside the box is the box's (its border included), not one beside it, nor the clear
/// button while searching; Vista's box is not (it opens Quick Search).
#[test]
fn a_click_in_the_box_is_found() {
    for aero in [false, true] {
        let m = seven(aero);
        let b = search_box(&m);
        assert!(seven_start::on_search_box(&m, b.x + 5, b.y + b.h / 2));
        assert!(
            seven_start::on_search_box(&m, b.x, b.y) && seven_start::on_search_box(&m, b.right() - 1, b.bottom() - 1)
        );
        assert!(
            !seven_start::on_search_box(&m, b.x - 1, b.y + 5) && !seven_start::on_search_box(&m, b.x + 5, b.bottom())
        );
        let s = searching(aero, "ab", 2);
        let clear = seven_start::search_layout(&s).unwrap().clear;
        assert!(!seven_start::on_search_box(&s, clear.x + 7, clear.y + 7), "the clear button");
        assert!(seven_start::on_search_box(&s, b.x + 5, b.y + b.h / 2));
    }
    // Vista's box too since 2026-12-16 (it searches in the menu), not its clear cross while searching.
    let vista = seven_start::vista_menu("User", &[], 900, false);
    let b = search_box(&vista);
    assert!(seven_start::on_search_box(&vista, b.x + 5, b.y + b.h / 2));
    let mut s = vista.clone();
    seven_start::set_search(&mut s, Some(Search { text: "ab".into(), ..Search::default() }));
    let clear = seven_start::search_layout(&s).unwrap().clear;
    assert!(!seven_start::on_search_box(&s, clear.x + 7, clear.y + 7), "Vista's clear cross");
}

/// As the menu opens the caret stands at the empty box's start, before the hint (6 in from the
/// box's left edge, rows 3 to 4 above its bottom), at 1x and drawn sharp above it; between blinks
/// (and as every stored capture caught the menu) none is drawn. A click there keeps it at the start.
#[test]
fn the_caret_shows_at_rest_and_blinks() {
    for aero in [false, true] {
        let mut m = seven(aero);
        assert!(!m.seven_caret.shown, "a menu as the captures show it: no caret");
        seven_start::set_caret(&mut m, 0);
        assert!(m.seven_caret.shown);
        let b = search_box(&m);
        for q in [4, 5, 6, 8, 12] {
            let s = Scale::from_quarters(q);
            let (one, big) = drawn(&m, s, Letters::Smooth);
            let (one_off, big_off) = drawn(&hidden(&m), s, Letters::Smooth);
            if q == 4 {
                let x = b.x + search::TEXT_IN;
                for y in 0..one.height {
                    let caret = (b.y + 3..b.bottom() - 4).contains(&y);
                    assert_eq!(one.get(x, y) == search::BOX_TEXT && caret, caret, "row {y}");
                }
                assert_eq!(first_difference(&one, &one_off, b), Some(x));
            }
            if q > 4 {
                assert_eq!(first_difference(&big, &big_off, s.rect(b)), Some(s.at(b.x + search::TEXT_IN)), "at {s}");
            }
            assert_eq!(
                seven_start::caret_at(&m, s.at(b.x + 40), s, Some(Letters::Smooth)),
                0,
                "an empty box: its start"
            );
        }
        seven_start::blink(&mut m);
        assert!(!m.seven_caret.shown);
        seven_start::blink(&mut m);
        assert!(m.seven_caret.shown);
    }
}

/// A click in typed text puts the caret at the nearer edge of the character clicked: at 1x from the
/// 1x letters; drawn sharp above size 1 from the line as DRAWN there (each place found in the final
/// picture where the caret is drawn, and a click on that column gives that place back), Windows 7's
/// own letters and the 1x letters enlarged alike.
#[test]
fn a_click_places_the_caret_where_the_letters_are_drawn() {
    let text = "1234567890123456";
    let n = text.chars().count();
    let at_1x = |m: &Menu| {
        let b = search_box(m);
        let (one, _) = drawn(m, Scale::ONE, Letters::Smooth);
        let (off, _) = drawn(&hidden(m), Scale::ONE, Letters::Smooth);
        first_difference(&one, &off, b).expect("the caret at 1x")
    };
    // 1x: the places are the 1x letters' own.
    let font = Dpi::P100.letters(false);
    let m = searching(false, text, 0);
    let b = search_box(&m);
    let places = search::stops(font, b.x + search::TEXT_IN, text);
    assert_eq!(places.len(), n + 1);
    for (k, &p) in places.iter().enumerate() {
        let mk = searching(false, text, k);
        assert_eq!(at_1x(&mk), p, "1x, place {k}");
        assert_eq!(seven_start::caret_at(&m, p, Scale::ONE, None), k);
    }
    // A click on a character's left half: before it; its right half: after it.
    let w = places[1] - places[0];
    assert_eq!(seven_start::caret_at(&m, places[0] + w / 2 - 1, Scale::ONE, None), 0);
    assert_eq!(seven_start::caret_at(&m, places[0] + w / 2 + 1, Scale::ONE, None), 1);
    assert_eq!(seven_start::caret_at(&m, b.right() + 50, Scale::ONE, None), n);
    // Above size 1, drawn sharp.
    let mut moved = 0;
    for q in [5, 6, 8, 12] {
        let s = Scale::from_quarters(q);
        for how in [Letters::Smooth, Letters::Original] {
            for (k, &p) in places.iter().enumerate() {
                let mk = searching(true, text, k);
                let (_, big) = drawn(&mk, s, how);
                let (_, off) = drawn(&hidden(&mk), s, how);
                // (Aero's box: its own layout, the user tile standing above the menu)
                let x = first_difference(&big, &off, s.rect(search_box(&mk))).expect("the caret drawn");
                assert_eq!(seven_start::caret_at(&mk, x, s, Some(how)), k, "at {s} {how:?}, place {k}");
                // (where it is not the 1x place enlarged, the final run decided it)
                moved += i32::from(x != s.at(p));
            }
        }
    }
    assert!(moved > 0, "Windows 7's own letters place some carets off the 1x places enlarged");
    // Enlarged exactly (no masters): the 1x places times the size.
    let s = Scale::whole(2);
    assert_eq!(seven_start::caret_at(&m, s.at(places[3]), s, None), 3);
}

/// A new text puts the caret at its end, showing; the same text dealt again (the files came) leaves
/// it where it stands; the caret never stands past the text; a long text shows the caret's part.
#[test]
fn the_caret_follows_the_text() {
    let mut m = searching(false, "abc", 1);
    assert_eq!(m.seven_caret, Caret { at: 1, shown: true });
    seven_start::blink(&mut m);
    seven_start::set_search(&mut m, Some(Search { text: "abc".into(), ..Search::default() }));
    assert_eq!(m.seven_caret, Caret { at: 1, shown: false }, "the files came: nothing moved");
    seven_start::set_search(&mut m, Some(Search { text: "abcd".into(), ..Search::default() }));
    assert_eq!(m.seven_caret, Caret { at: 4, shown: true });
    seven_start::set_caret(&mut m, 99);
    assert_eq!(m.seven_caret.at, 4);
    // A text longer than the box: its end in sight, unless the caret stands before that.
    let font = Dpi::P100.letters(false);
    let long = "abcdefghijklmnopqrstuvwxyz0123456789abcdefghijklmnopqrstuvwxyz";
    let (first, shown) = search::box_view(font, long, long.len(), 150);
    assert!(first > 0 && long.ends_with(shown) && font.measure(shown) <= 150);
    let (first, shown) = search::box_view(font, long, 2, 150);
    assert_eq!(first, 2);
    assert!(long[2..].starts_with(shown) && font.measure(shown) <= 150 && shown.len() > 10);
}

/// Since 2026-12-16 Vista's box has its caret too (it searches in the menu): set, blinking, drawn at
/// the empty box's start (7 in from its ring: its text's rule); only 7's and Vista's Start menus
/// have a caret that blinks (no other menu runs its timer).
#[test]
fn only_the_start_menus_blink() {
    let mut vista = seven_start::vista_menu("User", &[], 900, false);
    assert!(seven_start::caret_blinks(&vista));
    seven_start::set_caret(&mut vista, 0);
    assert!(vista.seven_caret.shown);
    let (one, _) = drawn_vista(&vista);
    let mut off = vista.clone();
    seven_start::blink(&mut off);
    assert!(!off.seven_caret.shown);
    let (one_off, _) = drawn_vista(&off);
    let b = search_box(&vista);
    assert_eq!(first_difference(&one, &one_off, b), Some(b.x + 1 + search::TEXT_IN), "Vista: the caret drawn at its box's start");
    assert!(seven_start::caret_blinks(&seven(true)) && seven_start::caret_blinks(&seven(false)));
    assert!(!seven_start::caret_blinks(&Menu::default()), "a menu that is no Start menu");
}

/// Vista's Start menu searches in itself (2026-12-16): typed text replaces the programs with the
/// results in the left pane, "See all results" and "Search the Internet" at its foot, the first
/// result chosen; the right column stays.
#[test]
fn vistas_menu_searches_in_itself() {
    use bevel_core::seven::search::{Group, Hit, Kind, Spot};
    let mut vista = seven_start::vista_menu("User", &[("Paint".into(), None)], 900, false);
    let hits = vec![Hit { name: "Notepad".into(), icon: None, target: "notepad".into() }];
    seven_start::set_search(&mut vista, Some(Search { text: "no".into(), groups: vec![Group { kind: Kind::Programs, total: 1, hits }], pointer: false }));
    let l = seven_start::search_layout(&vista).unwrap();
    let spots: Vec<Spot> = l.spots.iter().map(|(s, _)| *s).collect();
    assert_eq!(spots, [Spot::Header(0), Spot::Row(0, 0), Spot::More, Spot::Internet]);
    assert_eq!(vista.hover, Some(1), "the first result chosen");
    assert_eq!(seven_start::item_at(&vista, 1), Some(seven_start::Item::Result(1)));
    for (_, r) in &l.spots {
        assert!(r.right() <= bevel_core::vista_start::LEFT_W, "in the left pane: {r:?}");
    }
    let (one, _) = drawn_vista(&vista);
    assert_eq!(one.width, bevel_core::vista_start::W);
    // A second group starts at the foot of the last row's box above it (the Vista PC: "Favorites
    // and History" after six Programs rows).
    let hit = |n: &str| Hit { name: n.into(), icon: None, target: n.into() };
    let groups = vec![
        Group { kind: Kind::Programs, total: 6, hits: (0..6).map(|i| hit(&format!("p{i}"))).collect() },
        Group { kind: Kind::Documents, total: 1, hits: vec![hit("d")] },
    ];
    let mut two = seven_start::vista_menu("User", &[], 900, false);
    seven_start::set_search(&mut two, Some(Search { text: "n".into(), groups, pointer: false }));
    let l = seven_start::search_layout(&two).unwrap();
    let at = |s: Spot| l.spots.iter().find(|(p, _)| *p == s).map(|(_, r)| *r).unwrap();
    assert_eq!(at(Spot::Row(0, 5)).bottom(), 34 + 5 * 20 + 19);
    assert_eq!(at(Spot::Row(1, 0)).y, at(Spot::Row(0, 5)).bottom() + 25, "the second block from the last row's foot");
}

/// Enter in the 7 and Vista search box (the outside review of 2026-12-16: under Vista, with no
/// local result and nothing chosen, Enter took the last spot, "Search the Internet"). One pure rule
/// decides (`search::on_enter`); the cases: nothing typed that matches, results still pending,
/// the first local row, results arriving late, and the Internet chosen on purpose.
#[test]
fn enter_never_searches_the_internet_unless_it_was_chosen() {
    use bevel_core::seven::search::{Group, Hit, Kind, Spot, on_enter};
    let spot = |m: &Menu, at: Option<usize>| {
        let l = seven_start::search_layout(m).unwrap();
        at.map(|i| l.spots[i].0)
    };
    // What the platform asks: the spot lit (if it is one of the results) and whether the keys lit it.
    let enter = |m: &Menu| {
        let l = seven_start::search_layout(m).unwrap();
        let by_keys = m.seven_search.as_ref().is_some_and(|s| !s.pointer);
        spot(m, on_enter(&l, m.hover.filter(|&h| h < l.spots.len()), by_keys))
    };
    let hit = |n: &str| Hit { name: n.into(), icon: None, target: n.into() };
    for vista in [true, false] {
        let menu = || if vista { seven_start::vista_menu("User", &[], 900, false) } else { seven(true) };
        // Typed, nothing found (or the files still being searched: no group yet): See more / all results.
        let mut m = menu();
        seven_start::set_search(&mut m, Some(Search { text: "zzqx".into(), groups: Vec::new(), pointer: false }));
        assert_eq!(enter(&m), Some(Spot::More), "vista {vista}: empty or pending");
        // The pointer resting on "Search the Internet" does not make Enter take it.
        if vista {
            let l = seven_start::search_layout(&m).unwrap();
            m.hover = l.spots.iter().position(|(s, _)| *s == Spot::Internet);
            m.seven_search.as_mut().unwrap().pointer = true;
            assert_eq!(enter(&m), Some(Spot::More), "the pointer alone never chooses the Internet");
            // The keys moved to it: Enter searches the Internet, as asked.
            m.seven_search.as_mut().unwrap().pointer = false;
            assert_eq!(enter(&m), Some(Spot::Internet), "chosen with the keys");
            // So does Up from nothing (the keys reach the last spot).
            m.hover = None;
            let l = seven_start::search_layout(&m).unwrap();
            assert_eq!(bevel_core::seven::search::step(&l, None, false).map(|i| l.spots[i].0), Some(Spot::Internet));
        }
        // The first local row.
        let mut m = menu();
        let groups = vec![Group { kind: Kind::Programs, total: 2, hits: vec![hit("Notepad"), hit("Paint")] }];
        seven_start::set_search(&mut m, Some(Search { text: "p".into(), groups, pointer: false }));
        assert_eq!(enter(&m), Some(Spot::Row(0, 0)), "vista {vista}: the first result");
        m.hover = None;
        assert_eq!(enter(&m), Some(Spot::Row(0, 0)), "vista {vista}: nothing lit: the first result");
        // Results arriving late: first nothing, then the files' group.
        let mut m = menu();
        seven_start::set_search(&mut m, Some(Search { text: "rep".into(), groups: Vec::new(), pointer: false }));
        assert_eq!(enter(&m), Some(Spot::More));
        let groups = vec![Group { kind: Kind::Documents, total: 1, hits: vec![hit("report.txt")] }];
        seven_start::set_search(&mut m, Some(Search { text: "rep".into(), groups, pointer: false }));
        assert_eq!(enter(&m), Some(Spot::Row(0, 0)), "vista {vista}: the late result");
    }
}

/// The outside review of 2026-12-16: Vista's search results at size 2 drew a picture read at the
/// final size (32 x 32) into its 16 x 16 box at 1x and enlarged it again with the menu (5,796 pixels
/// outside the slots). At 1x a larger picture now stands in its box made smaller, and the host lays
/// it once at the final size (`vista_start::search_pictures`): nothing of it outside its box.
#[test]
fn vistas_search_pictures_stay_in_their_boxes() {
    use bevel_core::fb::Icon;
    use bevel_core::seven::search::{Group, Hit, Kind};
    const RED: u32 = 0xFFFF_0000;
    let big = Icon { width: 32, height: 32, pixels: vec![RED; 32 * 32] };
    let hits: Vec<Hit> = ["Notepad", "Paint", "Photos"].iter().map(|n| Hit { name: (*n).into(), icon: Some(big.clone()), target: (*n).into() }).collect();
    let mut m = seven_start::vista_menu("User", &[], 900, false);
    seven_start::set_search(&mut m, Some(Search { text: "p".into(), groups: vec![Group { kind: Kind::Programs, total: 3, hits }], pointer: true }));
    m.hover = None;
    let pictures = bevel_core::vista_start::search_pictures(&m);
    assert_eq!(pictures.len(), 3);
    let (one, _) = drawn_vista(&m);
    let reds = |fb: &Framebuffer, boxes: &[Rect]| {
        let mut outside = 0;
        for y in 0..fb.height {
            for x in 0..fb.width {
                if fb.get(x, y) == RED && !boxes.iter().any(|b| b.contains(x, y)) {
                    outside += 1;
                }
            }
        }
        outside
    };
    let boxes: Vec<Rect> = pictures.iter().map(|p| p.0).collect();
    assert_eq!(reds(&one, &boxes), 0, "at 1x within the 16 x 16 boxes");
    // The host at 2: the menu enlarged, each picture laid once in its box times the size.
    let s = Scale::from_quarters(8);
    let mut two = s.enlarge(&one);
    for (r, icon) in &pictures {
        let at = s.rect(*r);
        two.draw_icon(icon, at.x + (at.w - icon.width) / 2, at.y + (at.h - icon.height) / 2);
    }
    let boxes: Vec<Rect> = pictures.iter().map(|p| s.rect(p.0)).collect();
    assert_eq!(reds(&two, &boxes), 0, "at 2 within the boxes times the size");
}

/// The outside review of 2026-12-16: while Vista's Start menu searches it still draws the user's
/// name and the right column (Documents, Computer, ...), but they had no places to point at. They
/// keep their places now, the same as at rest (7's search covers the menu whole: unchanged).
#[test]
fn vistas_right_column_answers_while_searching() {
    use bevel_core::seven::search::{Group, Hit, Kind};
    let hits = vec![Hit { name: "Paint".into(), icon: None, target: "paint".into() }];
    let search = || Some(Search { text: "p".into(), groups: vec![Group { kind: Kind::Programs, total: 1, hits: hits.clone() }], pointer: false });
    let mut m = seven_start::vista_menu("User", &[("Paint".into(), None)], 900, false);
    let rest = seven_start::layout(&m).rects;
    seven_start::set_search(&mut m, search());
    let searching = seven_start::layout(&m).rects;
    // The last entries (the user, the right column, the three buttons), counted from the end: the
    // results before them are as many as there are spots.
    let k = 8.min(rest.len()).min(searching.len());
    let (a, b) = (&rest[rest.len() - k..], &searching[searching.len() - k..]);
    let shown: Vec<usize> = (0..k).filter(|&i| a[i].w > 0).collect();
    assert!(shown.len() >= 6, "{a:?}");
    for &i in &shown {
        assert_eq!(b[i], a[i], "entry {} from the end keeps its place while searching", k - i);
    }
}

fn drawn_vista(m: &Menu) -> (Framebuffer, ()) {
    let l = seven_start::layout(m);
    let mut fb = Framebuffer::new(l.width, l.height, 0);
    seven_start::paint(&mut fb, &fonts(), m, &l);
    (fb, ())
}
