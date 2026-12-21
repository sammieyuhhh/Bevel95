//! Windows 7's folder window. The view, selection, file operations and history
//! belong to FolderWindow and its host just as they do under the older looks.

use super::seven_art as art7;
use super::*;
use crate::aero_controls::{self as aero, Glass};

pub mod commands;
pub mod context;
pub mod navigation;

pub const TOP: i32 = 65;
const VK_F3: u16 = 0x72;
// Restored frame after dragging the bottom right as far as it goes at 96 dpi.
pub const MIN: (i32, i32) = (161, 243);

/// The Details list's Date modified column (1x), measured at the final sizes (2026-12-20: the
/// person's dates crisp in some rows and soft in others, each made smaller or not to fit the 1x
/// column; now no line is made smaller, so the column is as wide as the widest date needs at any size
/// from 1 to 4, Windows 7's own sheets being a few per cent wider than the 1x letters times the size):
/// the widest date line (every digit as wide: Segoe UI's figures are tabular) at each quarter's sheet,
/// back in 1x pixels, rounded up, with the cell's margins (8 before, 4 after); never narrower than
/// the 120 the builder measured.
pub fn date_column() -> i32 {
    let widest = (4..=16)
        .map(|q| {
            let sheet = crate::text::segoe(3 * q, false);
            let w = ["12/31/2025 12:59 AM", "12/31/2025 12:59 PM"].iter().map(|t| sheet.measure(t)).max().unwrap_or(0);
            (4 * w + q - 1) / q
        })
        .max()
        .unwrap_or(0);
    (widest + 12).max(120)
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Hit {
    Pane(navigation::Zone),
    Button(commands::Button),
    History,
    Crumb(usize),
    Children(usize),
    Typed,
    Search,
    Clear,
    Refresh,
    Row(usize),
}

#[derive(Clone, Debug)]
pub enum Destination {
    Place(Place),
    Back(usize),
    Forward(usize),
}

#[derive(Clone, Debug)]
struct Drop {
    at: Rect,
    rows: Vec<(String, Destination)>,
    selected: Option<usize>,
    first: usize,
    waiting: Option<String>,
}

impl Drop {
    fn page(&self) -> usize {
        ((self.at.h - 6) / 22).max(1) as usize
    }
    fn reveal(&mut self, i: usize) {
        self.selected = Some(i);
        self.first = self.first.min(i).max((i + 1).saturating_sub(self.page()));
    }
}

#[derive(Clone, Debug)]
pub(super) struct Seven {
    pub(super) glass: Glass,
    place: Place,
    hot: Option<Part>,
    pub(super) search: address::Field,
    pub(super) unfiltered: Option<Vec<Item>>,
    typed: Vec<Place>,
    menu: Option<Drop>,
    bar: commands::Bar,
    nav: navigation::Navigation,
    pub(super) context: Option<context::Request>,
}

#[derive(Clone, Copy)]
struct Layout {
    area: Rect,
    back: Rect,
    next: Rect,
    history: Rect,
    address: Rect,
    typed: Rect,
    refresh: Rect,
    search: Rect,
    erase: Rect,
}

impl Layout {
    fn new((w, h): (i32, i32), max: bool) -> Self {
        let e = if max { 0 } else { 8 };
        let end = w - e - 1;
        // The search box keeps its 242 pixels until the address runs short.
        // At the narrow end Explorer clips the whole strip on the right rather
        // than squeezing the address or shifting the search icon left over it.
        let y = e + 26;
        let split = (end - 242).max((end - 152).clamp(e + 305, e + 309));
        let search = (end - split).max(114);
        let stop = split - 6;
        Self {
            area: Rect::new(e, e + TOP - 8, (w - e * 2).max(0), (h - e * 2 - TOP + 8).max(0)),
            back: Rect::new(e + 2, y - 2, 27, 27),
            next: Rect::new(e + 30, y - 2, 27, 27),
            history: Rect::new(e + TOP - 8, y, 13, 23),
            address: Rect::new(e + 70, y, (stop - e - 70).max(1), 24),
            typed: Rect::new(stop - 45, y + 2, 19, 20),
            refresh: Rect::new(stop - 26, y + 1, 25, 22),
            search: Rect::new(split, y, search, 24),
            erase: Rect::new(split + search - 22, y + 2, 20, 20),
        }
    }
    fn visible(self, r: Rect) -> Option<Rect> {
        let w = r.w.min(self.area.right() - r.x);
        (w > 0).then_some(Rect::new(r.x, r.y, w, r.h))
    }
    fn field(self) -> Rect {
        Rect::new(self.address.x + 24, self.address.y + 4, (self.typed.x - self.address.x - 25).max(0), 16)
    }
    fn input(self) -> Rect {
        self.search.inset(8, 4, 23, 4)
    }
}

fn label(place: &Place) -> String {
    match place {
        Place::Folder(p) if place.is_drive() => format!("Local Disk ({})", p.trim_end_matches('\\')),
        Place::Folder(p) => p.trim_end_matches('\\').rsplit('\\').next().unwrap_or(p).into(),
        Place::Desktop => "Desktop".into(),
        Place::MyComputer => "Computer".into(),
        Place::RecycleBin => "Recycle Bin".into(),
    }
}

fn font() -> &'static Font {
    crate::text::segoe(12, false)
}

impl FolderWindow {
    pub fn is_seven(&self) -> bool {
        self.seven.is_some()
    }

    pub fn set_seven(&mut self, glass: Option<Glass>, place: Place) {
        if let Some(mut glass) = glass {
            art7::register();
            glass.active = self.active;
            if let Some(s) = self.seven.as_mut() {
                s.glass = glass;
                if s.place != place {
                    s.context = None;
                    s.nav.follow(&place);
                }
                s.place = place;
                return;
            }
            self.seven = Some(Box::new(Seven {
                nav: navigation::Navigation::new(&place),
                context: None,
                glass,
                place,
                hot: None,
                search: empty_search(),
                unfiltered: None,
                typed: Vec::new(),
                menu: None,
                bar: commands::Bar::default(),
            }));
            self.tree_shown = false;
            self.tree_focus = false;
            self.status_bar = false;
            self.list = None;
            self.set_web(false);
            self.set_view_mode(ViewMode::Details);
            self.set_font(font());
        } else if let Some(mut s) = self.seven.take() {
            if let Some(items) = s.unfiltered.take() {
                self.set_items(items);
            }
            self.replace_font(None);
        } else {
            return;
        }
        self.fit();
    }

    pub fn seven_place(&mut self, p: Place) {
        if let Some(s) = &mut self.seven {
            s.context = None;
            s.bar.held = None;
            s.nav.follow(&p);
            s.place = p;
            s.search = empty_search();
            self.field.blur();
            s.menu = None;
            s.unfiltered = None;
        }
    }
    pub fn seven_typed(&mut self, p: Place) {
        if let Some(s) = &mut self.seven {
            s.typed.retain(|a| *a != p);
            s.typed.insert(0, p);
            s.typed.truncate(20);
        }
    }
    pub fn seven_glass(&mut self, g: Glass) {
        if let Some(s) = &mut self.seven {
            s.glass = Glass { active: self.active, ..g };
        }
    }
    fn layout7(&self) -> Layout {
        Layout::new(self.size, self.maximized)
    }
    pub(super) fn seven_inside(&self) -> Rect {
        self.seven_body().inset(self.nav_width(), 0, 0, 0)
    }
    fn seven_body(&self) -> Rect {
        let area = self.layout7().area;
        let top = self.seven.as_ref().map_or(0, |s| s.bar.height()).min(area.h);
        area.inset(0, top, 0, 0)
    }
    fn caption7(&self, basic: bool) -> [(Part, Rect); 3] {
        let w = self.size.0;
        let delta = if self.maximized { 8 } else { 0 };
        let right = w + delta;
        let (a, b, c) = if basic {
            (
                Rect::new(right - 107, 10 - delta, 31, 17),
                Rect::new(right - 74, 10 - delta, 31, 17),
                Rect::new(right - 41, 10 - delta, 31, 17),
            )
        } else {
            let right = if self.maximized { w + 6 } else { w };
            (Rect::new(right - 111, 0, 29, 21), Rect::new(right - 82, 0, 27, 21), aero::close_button(right, false))
        };
        [(Part::Minimize, a), (Part::Maximize, b), (Part::Close, c)]
    }

    fn crumbs(&self, s: &Seven) -> Vec<(usize, Rect, Rect, String)> {
        let l = self.layout7();
        let chain = s.place.chain();
        let mut room = (l.typed.x - l.address.x - 35).max(0);
        let mut buttons = Vec::new();
        for (i, p) in chain.iter().enumerate().rev() {
            let text = label(p);
            let space = font().measure(&text) + 10;
            if !buttons.is_empty() && space + 13 > room {
                break;
            }
            let w = space.min((room - 13).max(0));
            if w < 8 {
                break;
            }
            buttons.push((i, w, font().elide(&text, w - 7)));
            room -= w + 13;
        }
        let mut x = l.address.x + 35;
        buttons
            .into_iter()
            .rev()
            .map(|(index, w, text)| {
                let title = Rect::new(x, l.address.y + 2, w, 20);
                let arrow = Rect::new(x + w, l.address.y + 2, 13, 20);
                x += w + 13;
                (index, title, arrow, text)
            })
            .collect()
    }

    pub(super) fn seven_hit(&self, x: i32, y: i32) -> Option<Part> {
        let s = self.seven.as_ref()?;
        let l = self.layout7();
        if let Some(m) = &s.menu
            && m.at.contains(x, y)
        {
            let n = (y - m.at.y - 3).max(0) as usize / 22 + m.first;
            return (n < m.rows.len()).then_some(Part::Seven(Hit::Row(n)));
        }
        for (p, r) in self.caption7(s.glass.basic) {
            if r.contains(x, y) {
                return Some(p);
            }
        }
        if x >= l.area.right() {
            return None;
        }
        for (p, r) in [
            (Part::Tool(Tool::Back), l.back),
            (Part::Tool(Tool::Forward), l.next),
            (Part::Seven(Hit::History), l.history),
            (Part::Seven(Hit::Typed), l.typed),
            (if self.field.focused { Part::Go } else { Part::Seven(Hit::Refresh) }, l.refresh),
        ] {
            if r.contains(x, y) {
                return Some(p);
            }
        }
        if l.search.contains(x, y) {
            return Some(Part::Seven(if !s.search.text.is_empty() && l.erase.contains(x, y) {
                Hit::Clear
            } else {
                Hit::Search
            }));
        }
        if l.address.contains(x, y) {
            if !self.field.focused {
                for (i, t, a, _) in self.crumbs(s) {
                    if t.contains(x, y) {
                        return Some(Part::Seven(Hit::Crumb(i)));
                    }
                    if a.contains(x, y) {
                        return Some(Part::Seven(Hit::Children(i)));
                    }
                }
            }
            return Some(Part::Address);
        }
        if y < l.area.y + s.bar.height() {
            return self.command_hit(x, y);
        }
        if let Some(p) = self.nav_hit(x, y) { return Some(p); }
        if let Some(p) = self.scroll_hit(x, y) {
            return Some(p);
        }
        self.shown().contains(x, y).then_some(Part::List)
    }

    pub(super) fn seven_rect(&self, p: Part) -> Option<Rect> {
        let s = self.seven.as_ref()?;
        let l = self.layout7();
        match p {
            Part::Tool(Tool::Back) => Some(l.back),
            Part::Tool(Tool::Forward) => Some(l.next),
            Part::Address => l.visible(l.field()),
            Part::Go | Part::Seven(Hit::Refresh) => l.visible(l.refresh),
            Part::Seven(Hit::Button(b)) => self.command_rect(b),
            Part::Seven(Hit::Pane(z)) => self.nav_rect(z),
            Part::Seven(Hit::Search) => l.visible(l.input()),
            Part::Seven(Hit::Clear) => l.visible(l.erase),
            Part::Seven(Hit::History) => Some(l.history),
            Part::Seven(Hit::Typed) => l.visible(l.typed),
            Part::Seven(Hit::Crumb(i) | Hit::Children(i)) => self
                .crumbs(s)
                .into_iter()
                .find(|(n, ..)| *n == i)
                .map(|(_, t, a, _)| if p == Part::Seven(Hit::Crumb(i)) { t } else { a }),
            _ => self.caption7(s.glass.basic).into_iter().find(|(part, _)| *part == p).map(|(_, r)| r),
        }
    }

    pub fn seven_destination(&mut self, hit: Hit, history: &History) -> Option<Destination> {
        if let Hit::Pane(z) = hit { return self.nav_destination(z).map(Destination::Place); }
        let anchor = self.seven_rect(Part::Seven(hit));
        let size = self.size;
        let s = self.seven.as_mut()?;
        if let Hit::Row(n) = hit {
            return s.menu.take()?.rows.into_iter().nth(n).map(|(_, d)| d);
        }
        s.menu = None;
        if let Hit::Crumb(i) = hit {
            return s.place.chain().get(i).cloned().map(Destination::Place);
        }
        let a = anchor?;
        let mut rows = Vec::new();
        let mut waiting = None;
        match hit {
            Hit::History => {
                let forward = history.forward_list();
                for (i, p) in forward.iter().enumerate().rev() {
                    rows.push((label(p), Destination::Forward(i + 1)));
                }
                rows.push((label(history.now()), Destination::Place(history.now().clone())));
                for (i, p) in history.back_list().iter().enumerate() {
                    rows.push((label(p), Destination::Back(i + 1)));
                }
            }
            Hit::Typed => {
                for p in &s.typed {
                    rows.push((
                        match p {
                            Place::Folder(path) => path.clone(),
                            _ => label(p),
                        },
                        Destination::Place(p.clone()),
                    ));
                }
            }
            Hit::Children(i) => {
                let parent = s.place.chain().get(i)?.clone();
                waiting = match parent {
                    Place::Folder(p) => Some(p),
                    Place::MyComputer => Some("::my-computer".to_string()),
                    Place::Desktop => Some("::desktop".to_string()),
                    Place::RecycleBin => None,
                };
            }
            _ => return None,
        }
        let width = if hit == Hit::Typed { Layout::new(size, self.maximized).address.w } else { 234 };
        let mut menu = Drop {
            at: Rect::new(
                if hit == Hit::Typed { Layout::new(size, self.maximized).address.x } else { a.x },
                a.bottom(),
                width,
                0,
            ),
            waiting,
            rows,
            selected: None,
            first: 0,
        };
        menu.fit(size);
        s.menu = Some(menu);
        None
    }
    pub fn seven_waiting(&self) -> Option<&str> {
        self.seven.as_ref()?.menu.as_ref()?.waiting.as_deref()
    }
    pub fn seven_children(&mut self, parent: &str, children: Vec<(String, Place)>) {
        if self.seven_waiting() == Some(parent)
            && let Some(m) = self.seven.as_mut().and_then(|s| s.menu.as_mut())
        {
            m.waiting = None;
            m.rows = children.into_iter().map(|(text, p)| (text, Destination::Place(p))).collect();
            m.fit(self.size);
        }
    }
    pub(super) fn seven_filter(&mut self, items: Vec<Item>) -> Vec<Item> {
        let Some(s) = self.seven.as_mut() else { return items };
        let query = s.search.text.trim().to_lowercase();
        if query.is_empty() {
            s.unfiltered = None;
            return items;
        }
        let found = items.iter().filter(|i| i.name.to_lowercase().contains(&query)).cloned().collect();
        s.unfiltered = Some(items);
        found
    }
    fn refilter(&mut self) {
        let items = self.seven.as_mut().and_then(|s| s.unfiltered.take()).unwrap_or_else(|| self.view.items.clone());
        self.scroll = (0, 0);
        self.set_items(items);
    }
    pub(super) fn seven_double(&mut self, hit: Option<Part>, x: i32) -> bool {
        let layout = self.layout7();
        let Some(s) = &mut self.seven else {
            return false;
        };
        let (field, r) = match hit {
            Some(Part::Address) if self.field.focused => (&mut self.field, layout.field()),
            Some(Part::Seven(Hit::Search)) if s.search.focused => (&mut s.search, layout.input()),
            _ => return false,
        };
        field.double_click_at(font(), x - r.x);
        true
    }

    pub(super) fn seven_drag(&mut self, part: Part, x: i32) -> Option<bool> {
        let l = self.layout7();
        let s = self.seven.as_mut()?;
        match part {
            Part::Address => Some(self.field.drag_at(font(), x - l.field().x)),
            Part::Seven(Hit::Search) => Some(s.search.drag_at(font(), x - l.input().x)),
            _ => None,
        }
    }

    pub(super) fn seven_press(&mut self, p: Option<Part>, x: i32, y: i32) -> Option<Press<Part>> {
        self.seven.as_mut()?.context = None;
        if self.seven.as_ref()?.bar.focus.is_some()
            && !matches!(p, Some(Part::Seven(Hit::Button(commands::Button::Title(_)))))
        {
            // Closing a transient menu bar moves the list up by a row. Never
            // let its dismissing press act on the item that moved underneath.
            self.seven_menu_focus(None);
            return Some(Press::Done);
        }
        let l = self.layout7();
        let s = self.seven.as_mut()?;
        s.bar.held = None;
        if let Some(p @ Part::Seven(Hit::Row(_))) = p {
            return Some(Press::Act(p));
        }
        // A press on the command bar while a list of the navigation row is open only closes the
        // list (the 2026-12-16 rule: no button acts while a list is open; the review of 5d7b955).
        if s.menu.take().is_some() && matches!(p, Some(Part::Seven(Hit::Button(_) | Hit::Pane(_)))) {
            return Some(Press::Done);
        }
        if p != Some(Part::Address) && p != Some(Part::Go) && self.field.focused {
            self.field.show(&self.field.place_text.clone());
            self.field.blur();
        }
        if p != Some(Part::Seven(Hit::Search)) {
            s.search.blur();
        }
        if let Some(pressed) = self.nav_press(p, x, y) { return Some(pressed); }
        let s = self.seven.as_mut()?;
        match p {
            Some(Part::Seven(Hit::Search)) => {
                if s.search.press_at(font(), x - l.input().x, false) {
                    Some(Press::Grab(Part::Seven(Hit::Search), 0))
                } else {
                    Some(Press::Done)
                }
            }
            Some(Part::Seven(Hit::Clear)) => {
                s.search.show("");
                s.search.focus();
                self.refilter();
                Some(Press::Done)
            }
            Some(Part::Address) => {
                if self.field.press_at(font(), x - l.field().x, false) {
                    Some(Press::Grab(Part::Address, 0))
                } else {
                    Some(Press::Done)
                }
            }
            Some(p @ Part::Seven(Hit::Button(b))) if let Some(cmd) = b.action() => {
                let ids = if cmd.acts_on_selection() {
                    self.view.selected_items().map(|item| item.id.clone()).collect()
                } else {
                    Vec::new()
                };
                s.bar.held = Some((b, ids));
                Some(Press::Hold(p))
            }
            Some(p @ Part::Seven(Hit::Button(commands::Button::View | commands::Button::Arrow))) => Some(Press::Hold(p)),
            Some(p @ Part::Seven(_)) => Some(Press::Act(p)),
            _ => None,
        }
    }
    // A folder change clears the press in seven_place. A refresh can keep
    // the same button under the pointer but replace its selected items.
    pub(super) fn seven_released(&mut self, b: commands::Button) -> bool {
        let Some(cmd) = b.action() else { return true };
        let Some((button, ids)) = self.seven.as_mut().and_then(|s| s.bar.held.take()) else { return false };
        button == b && (!cmd.acts_on_selection() || ids == self.selected_ids())
    }

    pub(super) fn seven_key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        if let Some(e) = self.bar_key(key) {
            return Some(e);
        }
        if let Some(s) = &self.seven
            && (key == Key::Other(VK_APPS) || key == Key::Other(VK_F10) && mods.shift)
            && s.menu.is_none() && !self.field.focused && !s.search.focused
        {
            return Some(self.seven_keyboard_context());
        }
        if let Some(e) = self.nav_key(key, mods) { return Some(e); }
        let s = self.seven.as_mut()?;
        if let Some(m) = s.menu.as_mut() {
            let count = m.rows.len();
            match key {
                Key::Up | Key::Down if count > 0 => {
                    let i = match (m.selected, key) {
                        (Some(i), Key::Up) => (i + count - 1) % count,
                        (Some(i), _) => (i + 1) % count,
                        (None, Key::Up) => count - 1,
                        _ => 0,
                    };
                    m.reveal(i);
                }
                Key::Enter if m.selected.is_some() => {
                    return Some(vec![Effect::Activate(Part::Seven(Hit::Row(m.selected?)))]);
                }
                _ => s.menu = None,
            }
            return Some(Vec::new());
        }
        if mods.ctrl && mods.shift && key == Key::Other(0x4e) && !s.search.focused && !self.field.focused
            && self.files && !self.bin
        {
            return Some(vec![Effect::Activate(Part::Command(Command::Shared(crate::desktop::DesktopCommand::NewFolder)))]);
        }
        // Ctrl+E, Ctrl+F and F3 put the keyboard in the search box (Windows 7's Explorer).
        if (mods.ctrl && matches!(key, Key::Other(0x46 | 0x45)))
            || (key == Key::Other(VK_F3) && !mods.ctrl && !mods.shift)
            || (key == Key::Tab && self.field.focused)
        {
            self.field.blur();
            s.search.focus();
            return Some(Vec::new());
        }
        if (mods.ctrl && key == Key::Other(VK_L)) || key == Key::F4 {
            s.search.blur();
            self.field.focus();
            if key == Key::F4 {
                return Some(vec![Effect::Activate(Part::Seven(Hit::Typed))]);
            }
            return Some(Vec::new());
        }
        if s.search.focused {
            let before = s.search.text.clone();
            let actions = match key {
                Key::Escape => {
                    s.search.show("");
                    s.search.blur();
                    Vec::new()
                }
                Key::Tab | Key::Enter => {
                    s.search.blur();
                    Vec::new()
                }
                _ => s.search.edit_key(key, mods).unwrap_or_default(),
            };
            if s.search.text != before {
                self.refilter();
            }
            return Some(actions);
        }
        if self.field.focused {
            match key {
                Key::Escape => {
                    self.field.show(&self.field.place_text.clone());
                    self.field.blur();
                    return Some(Vec::new());
                }
                Key::Up | Key::Down => return Some(vec![Effect::Activate(Part::Seven(Hit::Typed))]),
                _ => {}
            }
        } else if key == Key::Other(VK_BACK) && !mods.ctrl {
            // Windows 7's Backspace goes Back (XP's and the classic looks' went up a level).
            return Some(vec![Effect::Activate(Part::Command(Command::Back))]);
        }
        None
    }

    /// Alt+Up: up one level, as Windows 7's Explorer (Alt+Down still opens the typed places
    /// while the address has the keyboard).
    pub(super) fn seven_alt_key(&self, key: Key) -> Option<Vec<Effect<Part>>> {
        (self.is_seven() && key == Key::Up && !self.field.focused).then(|| vec![Effect::Activate(Part::Command(Command::Up))])
    }
    pub(super) fn seven_input(&mut self, text: &str, paste: bool) -> bool {
        let Some(s) = self.seven.as_mut().filter(|s| s.search.focused) else { return false };
        if paste {
            s.search.paste(text);
        } else if let Some(c) = text.chars().next().filter(|c| !c.is_control()) {
            s.search.key(address::EditKey::Char(c), false);
        } else {
            return true;
        }
        self.refilter();
        true
    }
    pub(super) fn seven_hover(&mut self, part: Option<Part>) -> bool {
        let Some(s) = &mut self.seven else { return false };
        if let Some(m) = &mut s.menu {
            m.selected = if let Some(Part::Seven(Hit::Row(i))) = part { Some(i) } else { None };
        }
        std::mem::replace(&mut s.hot, part) != part
    }
    pub(super) fn seven_wheel(&mut self, n: i32) -> bool {
        if self.nav_wheel(n) { return true; }
        let Some(m) = self.seven.as_mut().and_then(|s| s.menu.as_mut()) else { return false };
        m.first = (m.first as i32 - n * 3).clamp(0, m.rows.len().saturating_sub(m.page()) as i32) as usize;
        m.selected = None;
        true
    }
    pub(super) fn search7(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.search.focused)
    }
    pub(super) fn seven_caret(&self) -> Option<Rect> {
        if self.search7() {
            self.seven_rect(Part::Seven(Hit::Search))
        } else if self.field.focused {
            self.seven_rect(Part::Address)
        } else {
            None
        }
    }
}

impl Drop {
    fn fit(&mut self, size: (i32, i32)) {
        self.at.w = self.at.w.min((size.0 - 18).max(1));
        self.at.x = self.at.x.min(size.0 - 9 - self.at.w).max(0);
        let count = self.rows.len().clamp(1, 16).min(((size.1 - self.at.y - 14) / 22).max(1) as usize);
        self.at.h = 6 + 22 * count as i32;
    }
}

fn empty_search() -> address::Field {
    let mut f = address::Field::default();
    f.show("");
    f
}

/// A field's typed line in `r`, its letters free to reach into `room` (the field's inside). Above
/// size 1 under the 7 dress the whole line is noted as a field's line (`kit_letters::note_field`, the
/// rule of 2026-12-19: Segoe UI at the final size, never made smaller, never cut at the pen, the
/// selection and the caret where those letters put them) and nothing of it is drawn at 1x.
fn paint_edit(fb: &mut Framebuffer, r: Rect, room: Rect, f: &address::Field, active: bool) {
    let font = font();
    let offset = f.fit(font, r.w.max(1));
    if crate::kit_letters::notes(font) {
        fb.fill(r, 0xffffffff);
        let on = active && f.focused;
        let (a, b) = f.selection();
        let before: String = f.text.chars().take(f.caret).collect();
        let line = crate::kit_letters::FieldLine {
            width: r.w.max(1),
            height: 16,
            scroll: offset,
            caret: (on && f.caret_on).then_some(f.caret),
            caret_x: font.measure(&before),
            caret_at: f.caret,
            selection: (on && b > a).then_some((a, b)),
            selection_colors: (0xff3399ff, 0xffffffff),
        };
        crate::kit_letters::note_field(fb, font, r.x, r.y, &f.text, 0xff000000, room, line);
        return;
    }
    let mut tmp = Framebuffer::new(r.w.max(1), 16, 0xffffffff);
    let at = |n: usize| font.measure(&f.text.chars().take(n).collect::<String>()) - offset;
    font.draw(&mut tmp, -offset, 0, &f.text, 0xff000000);
    if active && f.focused {
        let (a, b) = f.selection();
        let (left, right) = (at(a), at(b));
        if right > left {
            let mut piece = Framebuffer::new((right - left).min(tmp.width).max(1), 16, 0xff3399ff);
            font.draw(&mut piece, -offset - left.max(0), 0, &f.text, 0xffffffff);
            let start = left.max(0);
            for x in start..right.min(tmp.width) {
                for y in 0..16 {
                    tmp.set(x, y, piece.get(x - start, y));
                }
            }
        }
        if f.caret_on {
            tmp.fill(Rect::new(at(f.caret), 0, 1, 16), 0xff000000);
        }
    }
    fb.blit(&tmp, r.x, r.y);
}

fn field_border(fb: &mut Framebuffer, r: Rect, writing: bool) {
    art7::draw(fb, &art7::FIELD, 0, r);
    if writing {
        fb.fill(r.inset(2, 2, 2, 2), 0xffffffff);
    }
}

// The small masks keep their 1x positions. Each sloping edge has a separate
// high resolution drawing for the smooth setting.
fn triangle(fb: &mut Framebuffer, x: i32, y: i32, state: i32) {
    let top = if state == 1 { y - 1 } else { y - 3 };
    art7::draw(fb, &art7::ARROWS, state, Rect::new(x - 3, top, 7, 7));
}

fn selected(fb: &mut Framebuffer, r: Rect, active: bool) {
    let (a, b) = if active { (0xffeaf6fd, 0xffc4e5fc) } else { (0xfffafafa, 0xffeaeaea) };
    let edge = if active { 0xff7da2ce } else { 0xffd9d9d9 };
    fb.frame(r, edge, edge);
    for y in 1..r.h - 1 {
        fb.fill(Rect::new(r.x + 1, r.y + y, r.w - 2, 1), crate::aero_motion::mix(a, b, (y * 256 / r.h) as u32));
    }
}

fn icon(fb: &mut Framebuffer, state: i32, x: i32, y: i32) {
    art7::draw(fb, &art7::ITEMS, state, Rect::new(x, y, 16, 16));
}
fn kind(place: &Place) -> i32 {
    match place {
        Place::MyComputer => 2,
        Place::Desktop => 3,
        p if p.is_drive() => 4,
        _ => 1,
    }
}

fn caption_button(fb: &mut Framebuffer, s: &Seven, r: Rect, part: Part, down: bool, maximized: bool) {
    use art7::*;
    let behind = i32::from(!s.glass.active);
    let button = if part == Part::Minimize {
        0
    } else if maximized {
        2
    } else {
        1
    };
    let hot = s.hot == Some(part);
    let state = if down && hot { 2 } else { i32::from(hot) };
    if s.glass.basic {
        let face = if button == 0 { 8 } else { 0 };
        draw(fb, &BASIC_FACE, face + 4 * behind + state, r);
        draw(fb, &BASIC_MARKS, 8 * button + 4 * behind + state, Rect::new(r.x + 9, r.y + 2, 13, 13));
    } else {
        let base = if button == 0 { 0 } else { 4 };
        let state = state + 8 * behind + base;
        let b = Rect::new(r.x - 1, r.y, 31, 22);
        let row = &AERO_FACE;
        let pic = row.picture();
        let clip = r.inset(0, 1, 0, 0);
        crate::luna_masters::note_seven(fb, row.hd, &pic, row.states, state, row.margins, b, Some(clip));
        let mut tmp = crate::luna_masters::snapshot(fb, b);
        crate::xp::paint_part(&mut tmp, &pic, row.states, state, row.margins, Rect::new(0, 0, b.w, b.h), false);
        for y in clip.y..clip.bottom() {
            for x in clip.x..clip.right() {
                fb.set(x, y, tmp.get(x - b.x, y - b.y));
            }
        }
        // The glyphs sit a little to the right of the centre of their hit
        // boxes. DWM omits the atlas padding around the visible marks.
        let (mark, x, y) = match button {
            0 => (&MINIMIZE, 10, 4),
            1 => (&MAXIMIZE, 8, 3),
            _ => (&RESTORE, 7, 3),
        };
        let h = mark.picture().height / mark.states;
        draw(fb, mark, state % 4, Rect::new(r.x + x, r.y + y, mark.width, h));
    }
}

impl FolderWindow {
    pub(super) fn seven_dismiss(&mut self) {
        if let Some(s) = &mut self.seven {
            s.context = None;
            s.nav.focus = false;
            s.menu = None;
            s.hot = None;
            if s.bar.focus.is_some() || s.bar.open.is_some() {
                self.seven_menu_focus(None);
            }
        }
    }
    pub(super) fn paint_seven(&self, fb: &mut Framebuffer, theme: &Theme, s: &Seven) {
        use art7::*;
        let l = self.layout7();
        let buttons = self.caption7(s.glass.basic);
        let close = buttons[2].1;
        let close_hot = self.pressed == Some(Part::Close);
        let shade = if self.active { 0xffb9d1ea } else { 0xffd7e4f2 };
        fb.fill(Rect::new(0, 0, fb.width, fb.height), shade);
        if self.maximized {
            if s.glass.basic {
                for y in 1..21 {
                    fb.hline(0, y, fb.width, crate::aero_motion::mix(0xff98b4d0, shade, ((y - 1) * 256 / 20) as u32));
                }
            } else {
                fb.blit(&s.glass.glass, 0, 0);
            }
        } else {
            aero::folder_frame(fb, &s.glass, l.area);
        }
        // The glow extends past its own button and belongs behind all three.
        if !s.glass.basic {
            for (p, r) in buttons.into_iter().take(2) {
                if s.hot == Some(p) {
                    draw(fb, &AERO_GLOW, 0, Rect::new(r.x - 10, r.y - 9, 49, 39));
                }
            }
        }
        let end = if s.glass.active { &END } else { &END_INACTIVE };
        aero::folder_close(fb, &s.glass, close, close_hot, end);
        for (p, r) in buttons.into_iter().take(2) {
            caption_button(fb, s, r, p, self.pressed == Some(p), self.maximized);
        }
        let b = l.back;
        let state =
            if s.hot == Some(Part::Seven(Hit::History)) { 2 } else { i32::from(self.nav.back || self.nav.forward) };
        draw(fb, &WELL, state, Rect::new(b.x - 1, b.y, 70, 29));
        for (p, box_, art) in [(Tool::Back, b, &BACK), (Tool::Forward, l.next, &FORWARD)] {
            let part = Part::Tool(p);
            let state = if !self.enabled(part) {
                3
            } else if self.pressed == Some(part) {
                2
            } else {
                i32::from(s.hot == Some(part))
            };
            draw(fb, art, state, box_);
        }
        // The search highlight extends one pixel past its hit target.
        if l.search.right() >= l.area.right() {
            // Clip the master pictures and the deferred lettering too. Protect
            // just the eight pixels of frame at the end of each 1x scan line.
            let right = l.area.right();
            let clip = Rect::new(0, l.address.y, right, l.address.h);
            let edge = Rect::new(right, clip.y, fb.width - right, clip.h);
            let mut saved = Framebuffer::new(edge.w, edge.h, 0);
            saved.blit_part(fb, edge, 0, 0);
            crate::luna_masters::within((0, 0), Some(clip), || self.seven_fields(fb, l, s));
            fb.blit(&saved, right, clip.y);
        } else {
            self.seven_fields(fb, l, s);
        }
        let ft = font();
        self.paint_commands(fb, s);
        self.paint_navigation(fb, s);
        self.seven_files(fb, theme, s);
        if let Some(m) = &s.menu {
            let r = m.at;
            crate::kit_letters::cover(fb, r, false);
            fb.fill(r, 0xfff6f6f6);
            fb.frame(r, 0xff979797, 0xff979797);
            if m.rows.is_empty() {
                ft.draw(fb, r.x + 7, r.y + 6, if m.waiting.is_some() { "Loading..." } else { "(Empty)" }, 0xff666666);
            }
            for (i, (text, dest)) in m.rows.iter().enumerate().skip(m.first).take(m.page()) {
                let y = r.y + 3 + 22 * (i - m.first) as i32;
                if m.selected == Some(i) {
                    selected(fb, Rect::new(r.x + 3, y, r.w - 6, 22), true);
                }
                let index = match dest {
                    Destination::Place(p) => kind(p),
                    _ => 1,
                };
                icon(fb, index, r.x + 7, y + 3);
                ft.draw(fb, r.x + 30, y + 3, &ft.elide(text, (r.w - 39).max(1)), 0xff000000);
            }
        }
    }

    fn seven_fields(&self, fb: &mut Framebuffer, l: Layout, s: &Seven) {
        use art7::*;
        let writing = self.field.focused;
        // The title glass is laid again at the final size. Keep both fields above
        // it, in one pass, so their glyphs see the field and not the bare glass.
        // Each field casts a one-pixel highlight into the six-pixel gap.
        // Keep the four clear columns and leave the hit targets unchanged.
        let address = l.address.inset(0, 0, -1, 0);
        let search = l.search.inset(-1, 0, -1, 0);
        crate::kit_letters::cover(fb, address, false);
        if search.x < l.area.right() {
            crate::kit_letters::cover(fb, search, false);
        }
        field_border(fb, address, writing);
        if search.x < l.area.right() {
            field_border(fb, search, s.search.focused);
        }
        let ft = font();
        let y = l.field().y;
        icon(fb, kind(&s.place), l.address.x + 5, y);
        if writing {
            let r = l.field();
            let room = Rect::new(r.x - 3, l.address.y + 2, r.w + 3, l.address.h - 4);
            paint_edit(fb, r, room, &self.field, self.active);
        } else {
            triangle(fb, l.address.x + 29, y + 8, 0);
            for (i, t, a, text) in self.crumbs(s) {
                if matches!(s.hot, Some(Part::Seven(Hit::Crumb(j) | Hit::Children(j))) if j == i) {
                    selected(fb, Rect::new(t.x, t.y, t.w + a.w, t.h), true);
                    fb.vline(a.x, a.y, a.h, 0xff95b3c9);
                }
                crate::kit_letters::cell(fb, ft, Rect::new(t.x + 5, y, t.w - 7, 16), &text, 0xff000000);
                triangle(fb, a.x + 6, y + 8, 0);
            }
        }
        for (hit, r) in [(Hit::Typed, l.typed), (Hit::Refresh, l.refresh)] {
            if s.hot == Some(Part::Seven(hit)) {
                selected(fb, r, true);
            }
        }
        triangle(fb, l.typed.x + 9, y + 8, 1);
        fb.vline(l.refresh.x, l.refresh.y, l.refresh.h, 0xff646669);
        let (x, y0) = (l.refresh.x + 12, y + 8);
        if writing {
            fb.hline(x - 6, y0, 10, 0xff218249);
            triangle(fb, x + 4, y0, 2);
        } else {
            draw(fb, &REFRESH, 0, Rect::new(x - 8, y, 16, 16));
        }
        if l.search.x >= l.area.right() {
            return;
        }
        if s.search.text.is_empty() && !s.search.focused {
            let prompt = format!("Search {}", label(&s.place));
            let italic = crate::seven::Dpi::P100.letters(true);
            crate::kit_letters::cell(fb, italic, Rect::new(l.input().x, y, l.input().w, 16), &prompt, 0xff737373);
        } else {
            let r = l.input();
            let room = Rect::new(r.x - 6, l.search.y + 2, r.w + 6, l.search.h - 4);
            paint_edit(fb, r, room, &s.search, self.active);
        }
        if s.search.text.is_empty() {
            draw(fb, &SEARCH, 0, Rect::new(l.erase.x + 1, y + 1, 16, 16));
        } else {
            draw(fb, &SEARCH, 1, Rect::new(l.erase.x + 2, y, 16, 16));
        }
    }

    fn seven_files(&self, fb: &mut Framebuffer, theme: &Theme, s: &Seven) {
        let list = self.shown();
        let font = font();
        fb.fill(self.seven_inside(), 0xfffbfbfb);
        let mut x = list.x - self.scroll.0;
        let columns = if self.files {
            ["Name", "Date modified", "Type", "Size"]
        } else {
            ["Name", "Type", "Total Size", "Free Space"]
        };
        for (k, width) in self.view.columns.iter().copied().enumerate().take(4) {
            if x >= list.x && x < list.right() - 16 {
                let width = width.min(list.right() - x);
                let room = Rect::new(x + 8, list.y + 5, (width - 14).max(0), 16);
                crate::kit_letters::cell(fb, font, room, columns[k], 0xff4c607a);
                if x + width < list.right() {
                    fb.vline(x + width, list.y + 1, 20, 0xffe5eaf5);
                }
            }
            x += width;
        }
        let region = self.rows_area();
        if self.view.items.is_empty() {
            let text = if s.unfiltered.is_some() { "No items match your search." } else { "This folder is empty." };
            let text = font.elide(text, (list.w - 12).max(1));
            font.draw(fb, region.x + (region.w - font.measure(&text)) / 2, region.y + 14, &text, 0xff666666);
        }
        for i in self.view.visible_items(region) {
            let cell = self.view.cell(i);
            let item = &self.view.items[i];
            let y = cell.y + 1;
            if y < region.y || y + 16 > region.bottom() {
                continue;
            }
            if self.view.is_selected(i) {
                selected(fb, Rect::new(list.x + 1, y - 1, list.w - 2, ROW_H), self.active);
            }
            let x = cell.x + 3;
            if x >= list.x && x + 16 <= list.right() {
                if let Picture::Shell(ref pic) = item.picture
                    && let Some(shell) = &pic.small
                {
                    fb.draw_icon(shell, x, y);
                } else if let Picture::Own(Some(ref pic)) = item.picture {
                    fb.draw_icon(&pic.square(16), x, y);
                } else {
                    let k = if history::is_root(&item.id) {
                        4
                    } else if item.folder {
                        1
                    } else {
                        match item.name.rsplit('.').next().unwrap_or("").to_ascii_lowercase().as_str() {
                            "txt" | "log" => 5,
                            "mp3" | "wav" => 6,
                            "mp4" | "avi" => 7,
                            "jpg" | "png" | "bmp" => 8,
                            _ => 0,
                        }
                    };
                    icon(fb, k, x, y);
                }
            }
            let mut x = cell.x;
            for (k, w) in self.view.columns.iter().copied().take(4).enumerate() {
                let col = if self.files { [0, 3, 2, 1][k] } else { k };
                let start = x + if k == 0 { 22 } else { 8 };
                let available = (x + w).min(list.right()) - start - 4;
                if start >= list.x && available > 0 {
                    let color = if k == 0 { 0xff000000 } else { 0xff666666 };
                    let room = Rect::new(start, y, available, 16);
                    crate::kit_letters::cell(fb, font, room, &self.view.cell_text(i, col), color);
                }
                x += w;
            }
        }
        if self.view.renaming().is_some() {
            self.view.paint_rename(fb, theme, font, region);
        }
        let (v, h) = self.bar_rects();
        if let (Some(r), Some(t)) = (v, self.v_thumb()) {
            aero::scroll_bar(
                fb,
                r,
                t,
                self.pressed == Some(Part::Scroll(Scroll::Up)),
                self.pressed == Some(Part::Scroll(Scroll::Down)),
            );
        }
        if let (Some(r), Some(t)) = (h, self.h_thumb()) {
            fb.fill(r, 0xfff0f0f0);
            selected(fb, t, false);
            triangle(fb, r.right() - 8, r.y + 8, 3);
            for i in 0..4 {
                fb.vline(r.x + 10 - i, r.y + 5 + i, 7 - i * 2, 0xff505050);
            }
        }
    }
}
