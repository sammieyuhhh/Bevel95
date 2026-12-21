//! Windows 7 Basic's Start menu in the bar (brief 114): an ordinary `Menu` of the bar's menu
//! machinery (`MenuStyle::SevenStart`), its entries in a fixed order (`menu`), laid out from
//! `seven::menu::layout` and painted by `seven::menu::paint`, so the pointer, the keys and the
//! cascades work as the classic Start menu's do. Since brief 119 it is laid out and drawn at the
//! scale in force, in the screen's own pixels (`seven::Dpi`): the platform shows its window
//! unenlarged.
//!
//! The entries, in order: the programs started most often (often.txt), a separator, All Programs
//! (the Programs cascade, 2000's look: PROVISIONAL), the search box (typing searches in the menu itself,
//! `seven::search`), the user's name (their profile folder), Documents, Pictures, Music, a separator,
//! Computer, a separator, Control Panel, Devices and Printers, Default Programs, Help and Support,
//! Shut down and its arrow (both the classic Shut Down window: PROVISIONAL). "Games" is left out:
//! today's Windows has no such place. A separator stands where it belongs also after an empty
//! list: `item_at` counts on it.
//!
//! The search box chosen by the keys: no picture exists; a one-pixel frame in `HOT_FRAME`
//! (PROVISIONAL, Bevel95's choice) marks it so the menu can be used with the keys.

use crate::fb::{Framebuffer, Icon, Rect};
use crate::language::tr;
use crate::paint::{EntryKind, Menu, MenuEntry, MenuLayout};
use crate::seven::Dpi;
use crate::programs::{Folder, Item as ProgramItem};
use crate::seven::menu::{self as sm, List, ListRow, ProgramRow, RightEntry, SevenMenu};
use crate::seven::search;
use crate::text::Fonts;

/// The right column's entries below the user's name, top to bottom (`None`: a separator).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Right {
    Documents,
    Pictures,
    Music,
    Computer,
    ControlPanel,
    Devices,
    DefaultPrograms,
    Help,
    /// Windows Vista's menu only (2026-12-09).
    Games,
    Search,
    RecentItems,
    Network,
    ConnectTo,
}

/// Windows Vista's right column below the user's name (2026-12-09), Games only when asked for.
fn vista_right(games: bool) -> Vec<Option<(Right, &'static str)>> {
    let mut list = vec![Some((Right::Documents, "Documents")), Some((Right::Pictures, "Pictures")), Some((Right::Music, "Music"))];
    if games {
        list.push(Some((Right::Games, "Games")));
    }
    list.extend([
        None,
        Some((Right::Search, "Search")),
        Some((Right::RecentItems, "Recent Items")),
        Some((Right::Computer, "Computer")),
        Some((Right::Network, "Network")),
        Some((Right::ConnectTo, "Connect To")),
        None,
        Some((Right::ControlPanel, "Control Panel")),
        Some((Right::DefaultPrograms, "Default Programs")),
        Some((Right::Help, "Help and Support")),
    ]);
    list
}

fn as_entries(list: &[Option<(Right, &'static str)>]) -> Vec<RightEntry> {
    list.iter().map(|e| e.map_or(RightEntry::Separator, |(_, l)| RightEntry::Item(tr(l).into()))).collect()
}

const RIGHT: [Option<(Right, &str)>; 10] = [
    Some((Right::Documents, "Documents")),
    Some((Right::Pictures, "Pictures")),
    Some((Right::Music, "Music")),
    None,
    Some((Right::Computer, "Computer")),
    None,
    Some((Right::ControlPanel, "Control Panel")),
    Some((Right::Devices, "Devices and Printers")),
    Some((Right::DefaultPrograms, "Default Programs")),
    Some((Right::Help, "Help and Support")),
];

/// What an entry of the 7 Start menu is.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Item {
    Program(usize),
    AllPrograms,
    /// All Programs opened in place: a row (its index in `Menu::seven_list`), and Back.
    Row(usize),
    Back,
    /// While the menu searches: a result's spot (`seven::search::Spot`), by its index.
    Result(usize),
    Search,
    User,
    Right(Right),
    /// 7's Shut down button; Vista's power button.
    ShutDown,
    /// Vista's lock button.
    Lock,
    /// The arrow beside them: 7's Shut down options, Vista's power menu (a submenu).
    PowerMenu,
}

/// The mark of the search box chosen by the keys (PROVISIONAL: no picture exists).
pub const HOT_FRAME: u32 = 0xFF7D_A2CE;

/// A 7 Start menu's shape (`Menu::seven`): its height (96 DPI), how many of the right column's
/// lines it keeps, and whether the user tile shows.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Shape {
    pub height: i32,
    pub right: usize,
    pub tile: bool,
    /// Windows Vista's menu (`vista_menu`), with or without Games.
    pub vista: bool,
    pub games: bool,
    /// Under Aero: laid over DWM's glass (`seven::menu::SevenMenu::aero`).
    pub aero: bool,
}

impl Shape {
    fn dpi(self) -> Dpi {
        Dpi::P100
    }
}

fn right_list() -> Vec<RightEntry> {
    as_entries(&RIGHT)
}

/// The menu's shape and how many programs it keeps in a room `max_h` rows high (the screen above
/// the bar, in the screen's own pixels) at `dpi`: Windows' own height (room for ten programs) while
/// it fits; shorter, the programs go first, then the user tile, then the right column's lines from
/// its bottom (`seven::menu::fit`); All Programs, the search box and Shut down always stay.
pub fn fit(dpi: Dpi, programs: usize, max_h: i32) -> (Shape, usize) {
    let (height, p, right, tile) = sm::fit(dpi, programs, &right_list(), max_h);
    (Shape { height, right, tile, vista: false, games: false, aero: false }, p)
}

/// Windows Vista's menu's shape and how many programs it keeps in a room `max_h` rows high (at
/// 100%: the Vista style enlarges it whole), with or without Games (`vista_start::fit`).
pub fn vista_fit(programs: usize, max_h: i32, games: bool) -> (Shape, usize) {
    let (height, p, right, tile) = crate::vista_start::fit(programs, &as_entries(&vista_right(games)), max_h);
    (Shape { height, right, tile, vista: true, games, aero: false }, p)
}

/// Windows Vista's Start menu (2026-12-09) for the Windows user `user` and the programs started
/// most often (names, 32x32 pictures), in a room `max_h` rows high: the 7 menu's model and
/// behaviour with Vista's entries (the right column's Search, Recent Items, Network and Connect To;
/// Games when `games`), its power and lock buttons and the arrow button with its menu
/// (`PowerMenu`, a submenu), laid out and painted by `vista_start`. Vista's pinned Internet and
/// E-mail are not built: the often-used programs stand from the top.
pub fn vista_menu(user: &str, programs: &[(String, Option<Icon>)], max_h: i32, games: bool) -> Menu {
    let (shape, p) = vista_fit(programs.len(), max_h, games);
    let mut entries: Vec<MenuEntry> = programs[..p].iter().map(|(n, i)| MenuEntry::item(n, i.clone())).collect();
    entries.push(MenuEntry::separator());
    entries.push(MenuEntry::submenu(tr("All Programs"), None));
    entries.push(MenuEntry::item(tr("Start Search"), None));
    entries.push(MenuEntry::item(user, None));
    for e in sm::trimmed(&as_entries(&vista_right(games)), shape.right) {
        entries.push(match e {
            RightEntry::Item(label) => MenuEntry::item(&label, None),
            RightEntry::Separator => MenuEntry::separator(),
        });
    }
    entries.push(MenuEntry::item(tr("Shut Down"), None));
    entries.push(MenuEntry::item(tr("Lock this computer"), None));
    entries.push(MenuEntry::submenu(tr("Shut Down options"), None));
    Menu { entries, user: user.to_string(), seven: Some(shape), ..Menu::default() }
}

/// The entries of Vista's power menu (the arrow button's) that Bevel95 carries out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum VistaPower {
    SwitchUser,
    LogOff,
    Lock,
    Restart,
    Sleep,
    /// Only where the PC can hibernate (`seven_power_menu`, `vista_power_menu`).
    Hibernate,
    ShutDown,
}

/// Vista's power menu (the capture `vista-sm-arrow-menu`: Switch User, Log Off, Lock | Restart |
/// Sleep, Hibernate, Shut Down). Hibernate only where the PC can hibernate (since 2026-12-16, as
/// under 7: Vista too left it out where the PC could not).
const VISTA_POWER: [Option<(VistaPower, &str)>; 9] = [
    Some((VistaPower::SwitchUser, "Switch &User")),
    Some((VistaPower::LogOff, "&Log Off")),
    Some((VistaPower::Lock, "L&ock")),
    None,
    Some((VistaPower::Restart, "&Restart")),
    None,
    Some((VistaPower::Sleep, "&Sleep")),
    Some((VistaPower::Hibernate, "&Hibernate")),
    Some((VistaPower::ShutDown, "Shut &Down")),
];

/// The entries of Vista's power menu on a PC that can hibernate (`hibernate`) or cannot.
fn vista_power_entries(hibernate: bool) -> Vec<Option<(VistaPower, &'static str)>> {
    VISTA_POWER.iter().copied().filter(|e| hibernate || !matches!(e, Some((VistaPower::Hibernate, _)))).collect()
}

/// The arrow button's menu (a Vista popup menu), Hibernate in it where the PC can hibernate.
pub fn vista_power_menu(hibernate: bool) -> Menu {
    Menu::new(vista_power_entries(hibernate).iter().map(|e| e.map_or_else(MenuEntry::separator, |(_, l)| MenuEntry::item(tr(l), None))).collect())
}

/// What entry `index` of `vista_power_menu(hibernate)` does.
pub fn vista_power_at(index: usize, hibernate: bool) -> Option<VistaPower> {
    vista_power_entries(hibernate).get(index).copied().flatten().map(|(p, _)| p)
}

/// Windows 7's Shut down options (the arrow beside Shut down; the capture
/// `win7-truecolor-sm-shutdown-menu`: Switch user, Log off, Lock | Restart | Sleep, Hibernate).
/// Hibernate only where the PC can hibernate, as Windows 7 showed it (`seven_power_entries`).
/// Access keys: Windows 7's own (shell32's menu: W, L, O, R, S, H).
const SEVEN_POWER: [Option<(VistaPower, &str)>; 8] = [
    Some((VistaPower::SwitchUser, "S&witch user")),
    Some((VistaPower::LogOff, "&Log off")),
    Some((VistaPower::Lock, "L&ock")),
    None,
    Some((VistaPower::Restart, "&Restart")),
    None,
    Some((VistaPower::Sleep, "&Sleep")),
    Some((VistaPower::Hibernate, "&Hibernate")),
];

/// The entries of 7's Shut down options on a PC that can hibernate (`hibernate`) or cannot.
fn seven_power_entries(hibernate: bool) -> Vec<Option<(VistaPower, &'static str)>> {
    SEVEN_POWER.iter().copied().filter(|e| hibernate || !matches!(e, Some((VistaPower::Hibernate, _)))).collect()
}

/// The 7 Start menu's Shut down options (a 7 popup menu), Hibernate in it where the PC can hibernate.
pub fn seven_power_menu(hibernate: bool) -> Menu {
    Menu::new(seven_power_entries(hibernate).iter().map(|e| e.map_or_else(MenuEntry::separator, |(_, l)| MenuEntry::item(tr(l), None))).collect())
}

/// What entry `index` of `seven_power_menu(hibernate)` does.
pub fn seven_power_at(index: usize, hibernate: bool) -> Option<VistaPower> {
    seven_power_entries(hibernate).get(index).copied().flatten().map(|(p, _)| p)
}

/// The right column of a menu made by `menu` or `vista_menu`, as made (before trimming).
fn right_of(s: Shape) -> Vec<Option<(Right, &'static str)>> {
    if s.vista { vista_right(s.games) } else { RIGHT.to_vec() }
}

/// The 7 Start menu for the Windows user `user` and the programs started most often (names,
/// pictures of the scale's size), for a room `max_h` rows high at `dpi`.
pub fn menu(user: &str, programs: &[(String, Option<Icon>)], max_h: i32, dpi: Dpi) -> Menu {
    let (shape, p) = fit(dpi, programs.len(), max_h);
    let mut entries: Vec<MenuEntry> = programs[..p].iter().map(|(n, i)| MenuEntry::item(n, i.clone())).collect();
    entries.push(MenuEntry::separator());
    entries.push(MenuEntry::submenu(tr("All Programs"), None));
    entries.push(MenuEntry::item(tr("Search programs and files"), None));
    entries.push(MenuEntry::item(user, None));
    for e in sm::trimmed(&right_list(), shape.right) {
        entries.push(match e {
            RightEntry::Item(label) => MenuEntry::item(&label, None),
            RightEntry::Separator => MenuEntry::separator(),
        });
    }
    entries.push(MenuEntry::item(tr("Shut down"), None));
    // The arrow: Windows 7's Shut down options (`seven_power_menu`), a submenu as Vista's.
    entries.push(MenuEntry::submenu(tr("Shut down options"), None));
    Menu { entries, user: user.to_string(), seven: Some(shape), ..Menu::default() }
}

fn shape(menu: &Menu) -> Shape {
    menu.seven.unwrap_or(Shape { height: sm::MEASURED_H, right: RIGHT.len(), tile: true, vista: false, games: false, aero: false })
}

fn programs_of(menu: &Menu) -> usize {
    menu.entries.iter().position(|e| e.kind == EntryKind::Separator).unwrap_or(0)
}

/// What entry `index` of a menu made by `menu` is (`None`: a separator).
pub fn item_at(menu: &Menu, index: usize) -> Option<Item> {
    let p = programs_of(menu);
    let open = menu.seven_list.is_some();
    if index < p {
        return Some(if menu.seven_search.is_some() {
            Item::Result(index)
        } else if open {
            Item::Row(index)
        } else {
            Item::Program(index)
        });
    }
    let all = if open { Item::Back } else { Item::AllPrograms };
    let mut tail: Vec<Option<Item>> = vec![None, Some(all), Some(Item::Search), Some(Item::User)];
    // The right column's entries are the list's first ones, in its order (only trailing lines left out).
    let s = shape(menu);
    let list = right_of(s);
    let shown = sm::trimmed(&as_entries(&list), s.right).len();
    tail.extend(list.iter().take(shown).map(|e| e.map(|(r, _)| Item::Right(r))));
    if s.vista {
        tail.extend([Some(Item::ShutDown), Some(Item::Lock), Some(Item::PowerMenu)]);
    } else {
        tail.extend([Some(Item::ShutDown), Some(Item::PowerMenu)]);
    }
    tail.get(index - p).copied().flatten()
}

/// The `SevenMenu` the core paints for `menu`.
pub(crate) fn seven_of(menu: &Menu) -> SevenMenu {
    let s = shape(menu);
    let p = programs_of(menu);
    let list = menu.seven_list.clone();
    let programs = match list {
        _ if menu.seven_search.is_some() => Vec::new(),
        Some(_) => Vec::new(),
        None => menu.entries[..p].iter().map(|e| ProgramRow { name: e.label.clone(), icon: e.icon.clone(), submenu: false }).collect(),
    };
    let n = menu.entries.len();
    // The entry under the pointer or chosen by keys, as Windows 7 draws it (brief 116); under the
    // Vista style the last three are the power, lock and arrow buttons.
    let vista = s.vista;
    let hot = menu.hover.and_then(|i| match i {
        i if i < p && menu.seven_search.is_some() => Some(sm::Hot::Result(i)),
        i if i < p && list.is_some() => Some(sm::Hot::ListRow(i)),
        i if i < p => Some(sm::Hot::Program(i)),
        i if i == p + 1 => Some(sm::Hot::AllPrograms),
        i if i == p + 2 => Some(sm::Hot::Search),
        i if vista && i + 3 == n => Some(sm::Hot::ShutDown),
        i if vista && i + 2 == n => Some(sm::Hot::Lock),
        i if !vista && i + 2 == n => Some(sm::Hot::ShutDown),
        i if i + 1 == n => Some(sm::Hot::ShutDownArrow),
        i if i >= p + 3 => Some(sm::Hot::Right(i - (p + 3))),
        _ => None,
    });
    let right = sm::trimmed(&as_entries(&right_of(s)), s.right);
    // Vista's Recent Items shows its fold-out arrow (the user's name is entry 0).
    let arrow_entry = right_of(s).iter().take(right.len()).position(|e| matches!(e, Some((Right::RecentItems, _)))).map(|k| k + 1).filter(|_| vista);
    SevenMenu {
        programs,
        user: menu.user.clone(),
        user_picture: menu.user_picture.clone(),
        right,
        height: s.height,
        hot,
        dpi: s.dpi(),
        tile: s.tile,
        aero: s.aero,
        list,
        vista,
        arrow_entry,
        search_hint: if vista { tr("Start Search") } else { tr("Search programs and files") }.into(),
        search: menu.seven_search.as_deref().cloned(),
        caret: menu.seven_caret,
        ..SevenMenu::default()
    }
}

/// All Programs' rows for the Programs tree `tree` (Windows 7's order: a folder's programs, then
/// its folders, each open folder's rows after it, one step further in), with the open folders
/// `open` (by their paths), each program's picture from `picture` and every folder's `folder`.
pub fn list_rows(tree: &Folder, open: &[Vec<usize>], picture: &mut impl FnMut(&ProgramItem) -> Option<Icon>, folder: &Option<Icon>) -> Vec<ListRow> {
    fn add(rows: &mut Vec<ListRow>, f: &Folder, path: &mut Vec<usize>, open: &[Vec<usize>], picture: &mut impl FnMut(&ProgramItem) -> Option<Icon>, folder: &Option<Icon>) {
        let depth = path.len() as i32;
        for (i, item) in f.items.iter().enumerate() {
            rows.push(ListRow { name: item.name.clone(), icon: picture(item), depth, folder: false, path: path.clone(), item: Some(i) });
        }
        for (j, inner) in f.folders.iter().enumerate() {
            path.push(j);
            rows.push(ListRow { name: inner.name.clone(), icon: folder.clone(), depth, folder: true, path: path.clone(), item: None });
            if open.contains(path) {
                add(rows, inner, path, open, picture, folder);
            }
            path.pop();
        }
    }
    let mut rows = Vec::new();
    add(&mut rows, tree, &mut Vec::new(), open, picture, folder);
    rows
}

/// Opens All Programs in place of the programs (brief 120): the rows of `list` stand where the
/// programs stood (kept for Back), All Programs' row becomes Back (under the pointer if All
/// Programs was).
pub fn open_list(menu: &mut Menu, list: List) {
    if menu.seven_list.is_some() {
        return set_list(menu, list);
    }
    let p = programs_of(menu);
    let was_hot = menu.hover == Some(p + 1);
    menu.seven_saved = menu.entries.drain(..p).collect();
    let rows: Vec<MenuEntry> = list.rows.iter().map(|r| MenuEntry::item(&r.name, None)).collect();
    let n = rows.len();
    menu.entries.splice(0..0, rows);
    menu.entries[n + 1] = MenuEntry::item(tr("Back"), None);
    menu.seven_list = Some(list);
    menu.hover = was_hot.then_some(n + 1);
}

/// All Programs' rows anew (a folder opened or closed, the rows scrolled): the entries follow.
pub fn set_list(menu: &mut Menu, list: List) {
    let Some(old) = &menu.seven_list else {
        return;
    };
    let p = old.rows.len();
    let hover_tail = menu.hover.filter(|&h| h >= p).map(|h| h - p);
    let rows: Vec<MenuEntry> = list.rows.iter().map(|r| MenuEntry::item(&r.name, None)).collect();
    let n = rows.len();
    menu.entries.splice(0..p, rows);
    menu.hover = match hover_tail {
        Some(t) => Some(n + t),
        None => menu.hover.map(|h| h.min(n.saturating_sub(1))).filter(|_| n > 0),
    };
    menu.seven_list = Some(list);
}

/// Back: the programs stand again where All Programs' rows stood; Back is All Programs again.
pub fn close_list(menu: &mut Menu) {
    let Some(list) = menu.seven_list.take() else {
        return;
    };
    let p = list.rows.len();
    let was_back = menu.hover == Some(p + 1);
    let saved = std::mem::take(&mut menu.seven_saved);
    let k = saved.len();
    menu.entries.splice(0..p, saved);
    menu.entries[k + 1] = MenuEntry::submenu(tr("All Programs"), None);
    menu.hover = was_back.then_some(k + 1);
}

/// All Programs' list of a menu with it open, and its layout's row page and scroll bar.
pub fn list_scroll(menu: &Menu) -> Option<(List, usize, Option<sm::ListScroll>)> {
    let list = menu.seven_list.clone()?;
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    let page = if seven.vista { (l.list_area.h / l.geo.list_pitch).max(1) as usize } else { sm::list_page(&l.geo, seven.height) };
    Some((list, page, l.scroll))
}

/// The row of All Programs (opened in place) whose picture `index` is: its box, for the caller's
/// true pictures of the scale's small size.
pub fn list_icon_boxes(menu: &Menu) -> Vec<(usize, Rect)> {
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    l.list_rows.iter().map(|(i, _)| *i).zip(l.list_icons).collect()
}

/// Use the largest quarter step that keeps the translated menu's far edge,
/// including its power arrow, on this monitor. Its height already fits above
/// the bar. Keep the original English size and the bar's settings.
pub fn fitted_scale(requested: crate::scale::Scale, menu_width: i32, monitor_width: i32) -> crate::scale::Scale {
    if crate::language::current() == crate::language::Language::En {
        requested
    } else {
        requested.fitting((menu_width, 0), (monitor_width, 0), true)
    }
}

/// Where each entry goes (one rectangle per entry, the part for pointing; a separator's empty), in
/// the screen's own pixels at the menu's scale.
pub fn layout(menu: &Menu) -> MenuLayout {
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    let p = seven.programs.len();
    let none = Rect::new(0, 0, 0, 0);
    let mut rects: Vec<Rect> = match &seven.list {
        // Searching: each result's spot; All Programs, the user and the right column are gone.
        _ if seven.search.is_some() => search_layout(menu).map(|s| s.spots.iter().map(|(_, r)| *r).collect()).unwrap_or_default(),
        // All Programs opened in place: the rows shown (cut to the rows' area), the others none.
        Some(list) => {
            let mut rects = vec![none; list.rows.len()];
            for (i, r) in &l.list_rows {
                rects[*i] = Rect::new(r.x + 2, r.y, r.w - 4, r.h);
            }
            rects
        }
        None => l.program_rows.clone(),
    };
    let searching = seven.search.is_some();
    rects.extend([none, if searching { none } else { l.all_programs }, l.search_box]);
    // (Vista keeps the user's tile and the right column while it searches, drawn and pointed at: the
    // outside review of 2026-12-16 found them drawn without places; 7's search covers the menu whole)
    let mut rows = l.entry_rows.iter().filter(|_| !searching || seven.vista);
    rects.push(rows.next().copied().unwrap_or(none));
    for e in &seven.right {
        rects.push(match e {
            RightEntry::Item(_) => rows.next().copied().unwrap_or(none),
            RightEntry::Separator => none,
        });
    }
    if seven.vista {
        // Vista's three buttons, whole.
        rects.extend([l.shut_down, l.lock, l.shut_down_arrow]);
    } else {
        // For pointing: the button's and the arrow's faces inside their light rings.
        rects.extend([l.shut_down.inset(1, 1, 0, 1), l.shut_down_arrow.inset(0, 1, 1, 1)]);
    }
    debug_assert_eq!(rects.len(), menu.entries.len(), "{p} programs");
    let w = l.geo.width;
    MenuLayout { width: w, height: seven.height + l.geo.top, rects, shortcut_x: 0, frame: 0, columns: vec![(0, w)], lines: Vec::new(), scroll: None }
}

/// The boxes of the program rows' pictures (the scale's icon size), by entry index: the caller
/// draws a true picture of that size there (the owner, 2026-11-25).
pub fn live_icon_boxes(menu: &Menu) -> Vec<(usize, Rect)> {
    if menu.seven_search.is_some() {
        return Vec::new();
    }
    let seven = seven_of(menu);
    sm::layout(&seven, seven.height).program_icons.into_iter().enumerate().collect()
}

/// The results' layout of a menu searching (`seven::search::layout`), in its window's pixels.
pub fn search_layout(menu: &Menu) -> Option<search::Layout> {
    let search = menu.seven_search.as_ref()?;
    let seven = seven_of(menu);
    if seven.vista {
        return Some(crate::vista_start::search_layout(seven.height, search));
    }
    let g = sm::layout(&seven, seven.height).geo;
    Some(search::layout(&g, seven.height + g.top, search))
}

/// The menu searches for `search` (`None`: it stops, the programs back): the result entries stand
/// where the programs stood (All Programs, if open, goes first), the first result chosen by the
/// keys (Windows 7 chooses it as the results come).
pub fn set_search(menu: &mut Menu, search: Option<search::Search>) {
    close_list(menu);
    let p = programs_of(menu);
    match (menu.seven_search.is_some(), search) {
        (_, Some(mut s)) => {
            if menu.seven_search.is_none() {
                menu.seven_saved = menu.entries.drain(..p).collect();
            } else {
                menu.entries.drain(..p);
            }
            s.pointer = false;
            // A new text: the caret at its end and showing (an edit shows the caret afresh; the
            // caller places it where an edit left it: `set_caret`); the same text dealt again (its
            // files came) leaves the caret as it is.
            if menu.seven_search.as_deref().is_none_or(|old| old.text != s.text) {
                menu.seven_caret = search::Caret { at: s.text.chars().count(), shown: true };
            }
            // The same text dealt again (its files came): the spot chosen stays chosen, by what it
            // stands for, not by its row.
            let kept = menu.seven_search.as_deref().filter(|old| old.text == s.text).and_then(|old| {
                let l = search_layout(menu)?;
                search::chosen(old, &l, menu.hover?)
            });
            menu.seven_search = Some(Box::new(s));
            let l = search_layout(menu).unwrap_or_default();
            let rows: Vec<MenuEntry> = l.spots.iter().map(|_| MenuEntry::item("", None)).collect();
            menu.entries.splice(0..0, rows);
            let new = menu.seven_search.as_deref();
            menu.hover = kept.and_then(|c| search::spot_of(new?, &l, &c)).or_else(|| search::first(&l));
        }
        (true, None) => {
            menu.seven_search = None;
            let saved = std::mem::take(&mut menu.seven_saved);
            menu.entries.splice(0..p, saved);
            menu.hover = None;
            menu.seven_caret = search::Caret { at: 0, shown: true };
        }
        (false, None) => {}
    }
}

/// The text the 7 Start menu's box holds (empty at rest).
pub fn box_text(menu: &Menu) -> &str {
    menu.seven_search.as_deref().map_or("", |s| s.text.as_str())
}

/// Whether the menu's search box keeps a blinking caret: Windows 7's Start menu and, since
/// 2026-12-16, Vista's (its box searches in the menu as 7's). Its blink runs only while such a menu is
/// open (the platform's timer is its window's and goes with it).
pub fn caret_blinks(menu: &Menu) -> bool {
    menu.seven.is_some()
}

/// The caret goes to character `at` of the box's text (at most its end) and shows afresh, as an
/// edit box's does after a click or a key. Nothing for a menu whose caret does not blink.
pub fn set_caret(menu: &mut Menu, at: usize) {
    if caret_blinks(menu) {
        menu.seven_caret = search::Caret { at: at.min(box_text(menu).chars().count()), shown: true };
    }
}

/// One blink: the caret shows or hides.
pub fn blink(menu: &mut Menu) {
    if caret_blinks(menu) {
        menu.seven_caret.shown = !menu.seven_caret.shown;
    }
}

/// Whether (x, y), the menu window's 1x pixels, is where a click places the search box's caret: inside
/// the box (its 1-pixel border included), not on the clear button while the menu searches. Never in
/// Vista's menu.
pub fn on_search_box(menu: &Menu, x: i32, y: i32) -> bool {
    if !caret_blinks(menu) {
        return false;
    }
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    l.search_box.contains(x, y) && !search_layout(menu).is_some_and(|s| s.clear.contains(x, y))
}

/// Where a click at column `x` of the menu's window puts the caret (a character's place in the box's
/// text): the place nearest it among those of the text as it is DRAWN in the window: the 1x line
/// enlarged by `scale`, or, drawn sharp from the masters (`sharp`: the letters chosen), the final
/// line's own places (the caret's place from the final text run, the review of 2026-12-16). An empty
/// box: its start.
pub fn caret_at(menu: &Menu, x: i32, scale: crate::scale::Scale, sharp: Option<crate::seven4::bar::Letters>) -> usize {
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    let (first, places) = match sharp {
        Some(how) if scale.quarters() > 4 => crate::seven4::menu::box_places(&seven, &l, scale, how),
        _ => {
            let (first, places) = box_places_1x(&seven, &l);
            (first, places.into_iter().map(|p| scale.at(p)).collect())
        }
    };
    first + search::nearest(&places, x)
}

/// The box's caret places at 1x: the first character shown, and the 1x column of every place.
pub(crate) fn box_places_1x(seven: &SevenMenu, l: &sm::MenuLayout) -> (usize, Vec<i32>) {
    let b = if seven.vista { crate::vista_start::text_box(l.search_box) } else { l.search_box };
    match &seven.search {
        Some(s) => {
            let g = &l.geo;
            let results = if seven.vista { crate::vista_start::search_layout(seven.height, s) } else { search::layout(g, seven.height + g.top, s) };
            let (first, shown, x) = search::box_line(g, b, &s.text, seven.caret.at, &results);
            (first, search::stops(g.dpi.letters(false), x, shown))
        }
        None => (0, vec![b.x + search::TEXT_IN]),
    }
}

/// The pointer resting on All Programs this long opens it (Windows 7 on the VM, 2026-12-09: 1.40 to
/// 1.45 s, twice; its cascades' 400). Back opens nothing by resting on it, only by a click.
pub const ALL_PROGRAMS_HOVER_MS: u32 = 1400;

/// The switch between the programs and All Programs (both ways) is a cross-fade of the whole menu
/// this long (Windows 7 on the VM: 0.47, 0.73, 0.91, 0.99 at 50, 105, 160, 220 ms).
pub const SWITCH_FADE_MS: u32 = 270;

/// How far the cross-fade is `ms` into it, 0 to 255: a quadratic ease-out (Windows 7's fit).
pub fn switch_fade(ms: u32) -> u8 {
    let u = ms.min(SWITCH_FADE_MS) as f32 / SWITCH_FADE_MS as f32;
    (255.0 * (1.0 - (1.0 - u) * (1.0 - u))).round() as u8
}

/// The menu's picture (premultiplied: painted over black) and its coverage `t`/255 of the way from
/// `old` to `new`, into `new`. A picture of another size is left as it is.
pub fn cross_fade(old: &Framebuffer, old_cov: &[u8], new: &mut Framebuffer, new_cov: &mut [u8], t: u8) {
    if (old.width, old.height) != (new.width, new.height) {
        return;
    }
    let (t, s) = (t as u32, 255 - t as u32);
    let mix = |a: u32, b: u32| (a * s + b * t + 127) / 255;
    for (n, &o) in new.pixels.iter_mut().zip(&old.pixels) {
        *n = [24, 16, 8, 0].iter().fold(0, |acc, &k| acc | mix((o >> k) & 255, (*n >> k) & 255) << k);
    }
    if old_cov.len() == new_cov.len() {
        for (n, &o) in new_cov.iter_mut().zip(old_cov) {
            *n = mix(o as u32, *n as u32) as u8;
        }
    }
}

/// Whether a point of the menu (its window's pixels at 1x) is on the user tile, whose click opens
/// User Accounts on Windows 7. Never where the tile does not show.
pub fn on_picture(menu: &Menu, x: i32, y: i32) -> bool {
    let seven = seven_of(menu);
    seven.search.is_none() && sm::layout(&seven, seven.height).tile.contains(x, y)
}

/// Under Aero: the rows of the menu's window laid on DWM's glass (the menu below the tile's), in
/// the window's pixels.
pub fn glass_rect(menu: &Menu) -> Option<Rect> {
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    seven.aero.then(|| Rect::new(0, l.geo.top, l.geo.width, seven.height))
}

/// The menu painted over black (`over_black`, with its `coverage`) laid on `glass`, its
/// `glass_rect`'s glass: `sm::on_glass`.
pub fn on_glass(menu: &Menu, over_black: &Framebuffer, coverage: &[u8], glass: &Framebuffer, at: (i32, i32), screen: (i32, i32)) -> (Framebuffer, Vec<u8>) {
    let seven = seven_of(menu);
    sm::on_glass(&sm::layout(&seven, seven.height), over_black, coverage, glass, at, screen)
}

/// Paints the 7 Start menu (`fb` as `layout` makes it).
pub fn paint(fb: &mut Framebuffer, fonts: &Fonts, menu: &Menu, layout: &MenuLayout) {
    let seven = seven_of(menu);
    let l = sm::layout(&seven, seven.height);
    let _ = fonts;
    sm::paint(fb, &seven, &l);
    // The search box chosen by keys has no picture of its own in the captures: the old frame.
    if seven.hot == Some(sm::Hot::Search)
        && let Some(r) = menu.hover.and_then(|i| layout.rects.get(i)).copied().filter(|r| r.w > 0)
    {
        fb.frame(r, HOT_FRAME, HOT_FRAME);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn names(n: usize) -> Vec<(String, Option<Icon>)> {
        (0..n).map(|i| (format!("Program {i}"), None)).collect()
    }

    #[test]
    fn translated_power_arrow_stays_clickable_on_narrow_screens() {
        use crate::language::Language;
        use crate::paint::MenuStyle;
        use crate::scale::Scale;
        let requested = Scale::whole(2);
        assert_eq!(fitted_scale(requested, sm::W, 768), requested);
        for lang in Language::TRANSLATED {
            crate::text::extra::with_metrics(lang, || {
                for (w, h) in [(800, 600), (768, 1366), (1366, 768), (1920, 1080)] {
                    let screen = Rect::new(-w, 0, w, h);
                    let button = Rect::new(-w, h - 80, 108, 80);
                    let room = requested.old_fit(button.y);
                    for m in [menu("User", &[], room, Dpi::P100), vista_menu("User", &[], room, false)] {
                        let l = layout(&m);
                        let s = fitted_scale(requested, l.width, w);
                        if w == 1366 {
                            assert_eq!(s, requested, "{lang:?}");
                        }
                        let (width, height) = (s.len(l.width), s.len(l.height));
                        let (x, y) = crate::layout::place_start_menu(button, width, height, screen);
                        assert_eq!((x, y + height), (button.x, button.y));
                        assert!(width <= w && y >= screen.y);
                        assert!(s == requested || Scale::from_quarters(s.quarters() + 1).len(l.width) > w);
                        let i = m.entries.len() - 1;
                        let arrow = s.rect(l.rects[i]);
                        let (cx, cy) = (arrow.x + arrow.w / 2, arrow.y + arrow.h / 2);
                        assert!(screen.contains(x + cx, y + cy));
                        assert_eq!(l.hit(&m, MenuStyle::SevenStart, s.old(cx), s.old(cy)), Some(i));
                        assert_eq!(item_at(&m, i), Some(Item::PowerMenu));
                    }
                }
            });
        }
    }

    /// 7's Shut down options: Hibernate last, after Sleep, only where the PC can hibernate (the
    /// capture `win7-truecolor-sm-shutdown-menu`); every entry's index tells what it does.
    #[test]
    fn hibernate_follows_sleep_only_where_the_pc_can_hibernate() {
        let labels = |m: &Menu| m.entries.iter().map(|e| e.label.clone()).collect::<Vec<_>>();
        let without = seven_power_menu(false);
        let with = seven_power_menu(true);
        assert_eq!(without.entries.len(), 7);
        assert_eq!(with.entries.len(), 8);
        assert!(!labels(&without).iter().any(|l| l.contains("Hibernate")));
        assert_eq!(labels(&with)[7], "&Hibernate");
        assert_eq!(labels(&with)[6], "&Sleep");
        assert_eq!(seven_power_at(7, true), Some(VistaPower::Hibernate));
        assert_eq!(seven_power_at(7, false), None);
        assert_eq!(seven_power_at(6, false), Some(VistaPower::Sleep));
        assert_eq!(seven_power_at(3, true), None, "a separator");
        // Vista's: Hibernate between Sleep and Shut Down (the capture), only where the PC can.
        assert!((0..8).all(|i| vista_power_at(i, false) != Some(VistaPower::Hibernate)));
        assert_eq!(vista_power_at(7, false), Some(VistaPower::ShutDown));
        assert_eq!(vista_power_at(7, true), Some(VistaPower::Hibernate));
        assert_eq!(vista_power_at(8, true), Some(VistaPower::ShutDown));
        let vista = labels(&vista_power_menu(true));
        assert_eq!(vista[6..], ["&Sleep", "&Hibernate", "Shut &Down"]);
    }

    /// Windows 7's switch: the measured cross-fade (within 0.03 of the film's frames), whole at its
    /// end and after; a pixel and its coverage mixed alike.
    #[test]
    fn the_switch_fades_as_windows_7s() {
        assert_eq!((switch_fade(0), switch_fade(SWITCH_FADE_MS), switch_fade(5000)), (0, 255, 255));
        for (ms, seen) in [(73, 0.47), (128, 0.73), (183, 0.91), (245, 0.99)] {
            assert!((switch_fade(ms) as f32 / 255.0 - seen).abs() < 0.03, "{ms}");
        }
        let old = Framebuffer::new(2, 1, 0xFF00_0000);
        let mut new = Framebuffer::new(2, 1, 0xFFFF_FFFF);
        let mut cov = [255, 0];
        cross_fade(&old, &[0, 255], &mut new, &mut cov, 128);
        assert_eq!((new.pixels[0], cov), (0xFF80_8080, [128, 127]));
    }

    /// The user tile is clicked inside its frame, on Basic and on Aero (above the menu), and nowhere
    /// else: not on the user's name below it, not on a program, not once the tile is left out.
    #[test]
    fn the_user_tile_is_found_by_the_pointer() {
        for aero in [false, true] {
            let mut m = menu("User", &names(3), 2000, Dpi::P100);
            if let Some(s) = m.seven.as_mut() {
                s.aero = aero;
            }
            let seven = seven_of(&m);
            let t = sm::layout(&seven, seven.height).tile;
            assert!(t.w > 0, "{aero}");
            assert!(on_picture(&m, t.x + t.w / 2, t.y + t.h / 2) && on_picture(&m, t.x, t.y) && on_picture(&m, t.right() - 1, t.bottom() - 1), "{aero}");
            assert!(!on_picture(&m, t.x - 1, t.y + 1) && !on_picture(&m, t.x + 1, t.bottom()), "{aero}");
            let l = layout(&m);
            let user = (0..m.entries.len()).find(|&i| item_at(&m, i) == Some(Item::User)).unwrap();
            let (u, p) = (l.rects[user], l.rects[0]);
            assert!(!on_picture(&m, u.x + 3, u.y + 3) && !on_picture(&m, p.x + 3, p.y + 3), "{aero}");
            if let Some(s) = m.seven.as_mut() {
                s.tile = false;
            }
            assert!(!on_picture(&m, t.x + t.w / 2, t.y + t.h / 2), "{aero}: no tile");
        }
    }

    /// Every entry by its place, with and without programs; the layout gives each a place inside the
    /// menu, found again by the pointer; separators are none.
    #[test]
    fn every_entry_is_known_and_found() {
        use crate::paint::MenuStyle;
        {
            let (q, dpi) = (4, Dpi::P100);
            for n in [0, 3, 9] {
                let m = menu("User", &names(n), 2000, dpi);
                let l = layout(&m);
                assert_eq!(l.rects.len(), m.entries.len());
                let kinds: Vec<Option<Item>> = (0..m.entries.len()).map(|i| item_at(&m, i)).collect();
                assert!(kinds.contains(&Some(Item::AllPrograms)) && kinds.contains(&Some(Item::Search)) && kinds.contains(&Some(Item::User)));
                assert!(kinds.contains(&Some(Item::Right(Right::Help))) && kinds.contains(&Some(Item::ShutDown)));
                for (i, e) in m.entries.iter().enumerate() {
                    if m.selectable(i, MenuStyle::SevenStart) {
                        let r = l.rects[i];
                        assert!(r.w > 0 && r.bottom() <= l.height && r.right() <= l.width, "{q} {n} {i} {:?}", e.label);
                        assert_eq!(l.hit(&m, MenuStyle::SevenStart, r.x + 3, r.y + 3), Some(i), "{q} {n} {i}");
                    }
                }
            }
        }
        let m = menu("User", &names(2), 485, Dpi::P100);
        assert_eq!(item_at(&m, 0), Some(Item::Program(0)));
        assert_eq!(item_at(&m, 2), None);
        assert_eq!(item_at(&m, 6), Some(Item::Right(Right::Documents)));
        assert_eq!(item_at(&m, 9), None, "the separator after Music");
        assert_eq!(item_at(&m, 10), Some(Item::Right(Right::Computer)));
    }

    /// All Programs opened in place (brief 120): its rows stand where the programs stood, a folder's
    /// rows follow it when open, Back stands in All Programs' row; Back puts the programs back. Every
    /// row shown is found by the pointer; rows scrolled away are not.
    #[test]
    fn all_programs_opens_in_place_and_back_returns() {
        use crate::paint::MenuStyle;
        use crate::programs::{Folder, Item as P};
        let item = |n: &str| P { name: n.into(), target: format!("{n}.lnk") };
        let inner = Folder { name: "Accessories".into(), folders: Vec::new(), items: (0..30).map(|i| item(&format!("Tool {i}"))).collect() };
        let tree = Folder { name: String::new(), folders: vec![inner], items: vec![item("Alpha"), item("Beta")] };
        let mut m = menu("User", &names(3), 2000, Dpi::P100);
        let n = m.entries.len();
        m.hover = Some(4);
        let rows = list_rows(&tree, &[], &mut |_| None, &None);
        assert_eq!(rows.iter().map(|r| (r.name.as_str(), r.folder)).collect::<Vec<_>>(), [("Alpha", false), ("Beta", false), ("Accessories", true)]);
        open_list(&mut m, sm::List { rows, ..Default::default() });
        assert_eq!(item_at(&m, 0), Some(Item::Row(0)));
        assert_eq!(item_at(&m, 4), Some(Item::Back));
        assert_eq!(m.hover, Some(4), "Back under the pointer where All Programs was");
        assert_eq!(m.entries.len(), n);
        // Accessories opened: its 30 rows follow it; the list scrolls.
        let open = vec![vec![0]];
        let rows = list_rows(&tree, &open, &mut |_| None, &None);
        assert_eq!(rows.len(), 33);
        assert_eq!((rows[3].depth, rows[3].path.clone(), rows[3].item), (1, vec![0], Some(0)));
        let list = sm::List { rows, top: 0, open };
        let page = list_scroll(&m).unwrap().1;
        let top = sm::top_after_opening(&list, 2, page);
        assert_eq!(top, 2, "the folder at the top, as many of its rows as fit below it");
        set_list(&mut m, sm::List { top, ..list });
        assert_eq!(m.entries.len(), n + 30);
        assert_eq!(item_at(&m, 34), Some(Item::Back));
        let l = layout(&m);
        assert!(l.rects[0].w == 0 && l.rects[2].w > 0, "row 0 scrolled away, the folder at the top");
        assert!(list_scroll(&m).unwrap().2.is_some(), "a scroll bar");
        let r = l.rects[5];
        assert_eq!(l.hit(&m, MenuStyle::SevenStart, r.x + 3, r.y + 3), Some(5));
        close_list(&mut m);
        assert_eq!(m.entries.len(), n);
        assert_eq!(item_at(&m, 0), Some(Item::Program(0)));
        assert_eq!(item_at(&m, 4), Some(Item::AllPrograms));
        assert_eq!(m.entries[4].kind, EntryKind::Submenu);
    }

    /// The search (2026-12-10): its spots stand where the programs stood (All Programs closed
    /// first), the first result chosen; each spot is found by the pointer, the clear button is in
    /// the box, the tile is not; All Programs and the right column cannot be pointed at; the empty
    /// text puts the programs back.
    #[test]
    fn the_search_keeps_its_choice_when_the_files_come() {
        use crate::seven::search::{Group, Hit, Kind, Search};
        let hit = |n: &str| Hit { name: n.into(), icon: None, target: n.into() };
        let programs = Group { kind: Kind::Programs, total: 2, hits: vec![hit("Paint"), hit("Pinball")] };
        let mut m = menu("User", &names(3), 2000, Dpi::P100);
        set_search(&mut m, Some(Search { text: "p".into(), groups: vec![programs.clone()], pointer: false }));
        // The keys chose Pinball (header 0, Paint 1, Pinball 2).
        m.hover = Some(2);
        // Dealt again with a program more above it: Pinball moves down a row and stays chosen.
        let programs = Group { kind: Kind::Programs, total: 3, hits: vec![hit("Paint"), hit("Paint 3D"), hit("Pinball")] };
        let panel = Group { kind: Kind::ControlPanel, total: 1, hits: vec![hit("Power")] };
        let files = Group { kind: Kind::Files, total: 1, hits: vec![hit("p.txt")] };
        let mut s = Search { text: "p".into(), groups: Vec::new(), pointer: false };
        s.put(&[Kind::Programs, Kind::ControlPanel, Kind::Files], vec![programs, panel, files]);
        set_search(&mut m, Some(s.clone()));
        let l = search_layout(&m).unwrap();
        let chosen = crate::seven::search::chosen(m.seven_search.as_ref().unwrap(), &l, m.hover.unwrap());
        assert_eq!(chosen, Some(crate::seven::search::Chosen::Row(Kind::Programs, "Pinball".into())));
        assert_eq!(m.hover, Some(3));
        // Other text: the first result again.
        s.text = "pa".into();
        set_search(&mut m, Some(s));
        assert_eq!(m.hover, crate::seven::search::first(&search_layout(&m).unwrap()));
    }

    /// text puts the programs back.
    #[test]
    fn the_search_stands_in_the_programs_place() {
        use crate::paint::MenuStyle;
        use crate::seven::search::{Group, Hit, Kind, Search, Spot};
        let hit = |n: &str| Hit { name: n.into(), icon: None, target: String::new() };
        let mut m = menu("User", &names(3), 2000, Dpi::P100);
        let n = m.entries.len();
        open_list(&mut m, sm::List { rows: Vec::new(), ..Default::default() });
        let groups = vec![Group { kind: Kind::Programs, total: 2, hits: vec![hit("Paint"), hit("Pinball")] }, Group { kind: Kind::Files, total: 1, hits: vec![hit("p.txt")] }];
        set_search(&mut m, Some(Search { text: "p".into(), groups, pointer: true }));
        assert!(m.seven_list.is_none() && !m.seven_search.as_ref().unwrap().pointer);
        let spots = search_layout(&m).unwrap().spots;
        assert_eq!(spots.len(), 6, "two headers, three rows, See more results");
        assert_eq!(m.entries.len(), n - 3 + 6);
        assert_eq!(m.hover, Some(1), "the first result");
        assert_eq!(item_at(&m, 0), Some(Item::Result(0)));
        assert_eq!(item_at(&m, 7), Some(Item::AllPrograms));
        let l = layout(&m);
        for (i, (_, r)) in spots.iter().enumerate() {
            assert_eq!(l.hit(&m, MenuStyle::SevenStart, r.x + 3, r.y + 3), Some(i), "{:?}", spots[i].0);
        }
        assert_eq!(spots[5].0, Spot::More);
        assert_eq!(l.rects[7].w, 0, "All Programs is gone");
        let user = (0..m.entries.len()).find(|&i| item_at(&m, i) == Some(Item::User)).unwrap();
        assert_eq!(l.rects[user].w, 0, "so is the right column");
        let c = search_layout(&m).unwrap().clear;
        let b = l.rects[8];
        assert!(b.contains(c.x, c.y) && b.contains(c.right() - 1, c.bottom() - 1), "the X is in the box");
        let seven = seven_of(&m);
        let t = sm::layout(&seven, seven.height).tile;
        assert!(!on_picture(&m, t.x + t.w / 2, t.y + t.h / 2));
        set_search(&mut m, None);
        assert_eq!((m.entries.len(), m.seven_search.is_none(), m.hover), (n, true, None));
        assert_eq!(item_at(&m, 0), Some(Item::Program(0)));
    }

    /// A short screen: the menu shortens to its room, programs first, then the tile, then the right
    /// column's lines from its bottom; All Programs, the search box and Shut down stay.
    #[test]
    fn the_menu_shortens_to_a_short_screen() {
        // The owner's PC: 476 rows at 100% (room for Windows' ten programs; brief 116).
        let (s, p) = fit(Dpi::P100, 10, 900);
        assert_eq!((s.height, p, s.right, s.tile), (476, 10, 10, true));
        {
            let dpi = Dpi::P100;
            let mut last = (usize::MAX, usize::MAX);
            for room in [1400, 900, 700, 476, 420, 354, 300, 250] {
                let (s, p) = fit(dpi, 9, room);
                assert!(p <= last.0 && s.right <= last.1, "{dpi:?} {room}");
                last = (p, s.right);
                let m = menu("User", &names(9), room, dpi);
                let l = layout(&m);
                assert!(l.height <= room.max(l.height.min(room + 400)), "{dpi:?} {room}");
                let kinds: Vec<Option<Item>> = (0..m.entries.len()).map(|i| item_at(&m, i)).collect();
                assert!(kinds.contains(&Some(Item::AllPrograms)) && kinds.contains(&Some(Item::ShutDown)), "{room}");
            }
        }
    }
}
