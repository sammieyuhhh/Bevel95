//! Program Manager's window as the control kit drives it (`kit::Form`): what the mouse and the keys
//! do, as 3.1's Program Manager did it (the brief's list; INDEX.md): a click chooses a group and an
//! item, a double-click starts the item, restores an icon or maximizes a group by its caption;
//! dragging a caption moves the group and a border sizes it, directly (3.1 drew an outline while
//! dragging; the captures do not show one, so the group follows the pointer: Bevel95's choice);
//! the arrows move the choice, a letter jumps to the next item starting with it, Enter starts;
//! Ctrl+Tab and Ctrl+F6 go to the next group, Ctrl+F4 makes the group an icon, Shift+F5 cascades,
//! Shift+F4 tiles; Alt and F10 choose the menu bar, Alt+letter opens a menu, Alt+Space the system
//! menu, Alt+- the group's. What reaches outside (starting a program, the menus, Run, Exit
//! Windows) is the platform's: it gets the part through `Effect::Activate`.

use crate::fb::{Framebuffer, Rect};
use crate::kit::{Effect, Form, Key, Mods, Press};
use crate::text::Fonts;
use crate::theme::Theme;
use crate::win31::{DEFAULT, frame};

use super::menus::{self, Command, SysCommand};
use super::{CELL, Chrome, ClientHit, Desk, Item, client_hit, main_layout};

/// The parts the mouse and the keys act on.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Part {
    SystemBox,
    Minimize,
    Maximize,
    /// A menu title.
    Menu(usize),
    /// With a group maximized: its system box and restore button in the menu bar.
    ChildSystemBox,
    ChildRestore,
    /// A group window's system box and buttons.
    GroupSystemBox(usize),
    GroupMinimize(usize),
    GroupMaximize(usize),
    /// The MDI client (groups, items, icons, scroll bars).
    Client,
    /// Start the chosen item (Enter, a double-click, File > Open on an item).
    Start,
    /// Alt+Space: the main window's system menu from the keyboard; Alt+-: the group's.
    KeyMenu,
    ChildKeyMenu,
    /// A menu command to carry out (from a key: none yet but these).
    Do(Command),
    /// A right click on an item of the Notification Area group (`notify::GROUP`): the icon's right
    /// click (2026-12-10; 3.1's items had none: the one liberty, in that group only).
    ItemMenu,
}

/// What a held mouse button is doing in the client.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Drag {
    /// Moving group `g` from `rect`, grabbed at `at`.
    Move { g: usize, rect: Rect, at: (i32, i32) },
    /// Sizing group `g` by the edges `edges` (left, top, right, bottom).
    Size { g: usize, rect: Rect, at: (i32, i32), edges: [bool; 4] },
    /// A scroll thumb of group `g` (vertical or not), grabbed at `at` with the scroll at `from`.
    Thumb { g: usize, vertical: bool, at: (i32, i32), from: i32 },
}

/// The smallest group window (3.1 kept a group as big as its caption's parts).
const MIN_GROUP: (i32, i32) = (100, 60);

/// Program Manager's window.
#[derive(Clone, Debug)]
pub struct ProgmanWindow {
    pub desk: Desk,
    size: (i32, i32),
    /// Maximized on the screen.
    pub zoomed: bool,
    active: bool,
    /// The menu title chosen by the keyboard (Alt, F10), its menu not open.
    chosen: Option<usize>,
    menu_open: bool,
    pressed: Option<Part>,
    drag: Option<Drag>,
    /// The groups have been read (until then the client is empty).
    pub loaded: bool,
    /// Shift held at the last press (not used by 3.1's Program Manager; kept for the kit).
    shift: bool,
    /// The last `Part::Start` came from a double-click (not Enter): the Notification Area group passes
    /// a double-click on to its icon as a double-click (`notify::Act`).
    pub started_by_double: bool,
}

impl ProgmanWindow {
    pub fn new(desk: Desk, size: (i32, i32)) -> ProgmanWindow {
        ProgmanWindow { desk, size, zoomed: false, active: true, chosen: None, menu_open: false, pressed: None, drag: None, loaded: false, shift: false, started_by_double: false }
    }

    /// The window got a new size (the platform's sizing border, maximize and restore).
    pub fn set_size(&mut self, size: (i32, i32), zoomed: bool) {
        self.size = (size.0.max(120), size.1.max(80));
        self.zoomed = zoomed;
        for g in 0..self.desk.all.len() {
            self.desk.clamp_scroll(g);
        }
    }

    /// The MDI client in the window.
    pub fn client(&self) -> Rect {
        main_layout(self.size, &self.desk).client
    }

    fn client_size(&self) -> (i32, i32) {
        let c = self.client();
        (c.w, c.h)
    }

    /// The groups were read: shown as `desk` arranges them.
    pub fn set_desk(&mut self, desk: Desk) {
        self.desk = desk;
        self.loaded = true;
        self.drag = None;
    }

    // The menu bar, for the platform's tracking (`winkit::menu::MenuBar`).
    pub fn title_rect(&self, title: usize) -> Option<Rect> {
        main_layout(self.size, &self.desk).titles.get(title).copied()
    }
    pub fn show_menu(&mut self, title: Option<usize>) {
        self.chosen = title;
        self.menu_open = title.is_some();
    }
    pub fn back_to_bar(&mut self, title: usize) {
        self.chosen = Some(title);
        self.menu_open = false;
    }
    pub fn reached_by_keyboard(&mut self, _keyboard: bool) {}

    /// Menu `title` as it is now.
    pub fn menu(&self, title: usize) -> crate::paint::Menu {
        menus::menu(&self.desk, title)
    }

    /// The command of menu `title`'s entry `row`.
    pub fn command_at(&self, title: usize, row: usize) -> Option<Command> {
        menus::command_at(&self.desk, title, row)
    }

    /// The group whose system menu a part opens (the active one for the keyboard).
    pub fn group_of(&self, part: Part) -> Option<usize> {
        match part {
            Part::GroupSystemBox(g) => Some(g),
            Part::ChildSystemBox | Part::ChildKeyMenu => self.desk.maximized_group().or_else(|| self.desk.active()),
            _ => None,
        }
    }

    /// Where a group's system menu opens: under its box (window coordinates); an icon's above it.
    pub fn group_menu_at(&self, g: usize) -> (i32, i32) {
        let l = main_layout(self.size, &self.desk);
        if let (Some(b), Some(_)) = (l.child_box, self.desk.maximized_group()) {
            return (b.x, b.bottom() + 1);
        }
        let c = l.client;
        if let Some(k) = self.desk.icons.iter().position(|&i| i == g) {
            let (x, y) = self.desk.icon_positions()(k, c.w, c.h);
            return (c.x + x, c.y + y);
        }
        let r = super::group_frame(self.desk.all[g].rect, false, false).system_box;
        (c.x + r.x, c.y + r.bottom() + 1)
    }

    /// Carries out a menu command that stays inside Program Manager; false: the platform's to do
    /// (Open, Run, Exit Windows, About, Help).
    pub fn command(&mut self, c: Command) -> bool {
        let client = self.client_size();
        match c {
            Command::AutoArrange => {
                self.desk.options.auto_arrange = !self.desk.options.auto_arrange;
                if self.desk.options.auto_arrange {
                    for g in self.desk.open() {
                        self.desk.all[g].arrange();
                    }
                }
            }
            Command::MinimizeOnUse => self.desk.options.minimize_on_use = !self.desk.options.minimize_on_use,
            Command::SaveOnExit => self.desk.options.save_on_exit = !self.desk.options.save_on_exit,
            Command::Cascade => self.desk.cascade(client),
            Command::Tile => self.desk.tile(client),
            Command::ArrangeIcons => self.desk.arrange_icons(),
            Command::Window(g) => {
                if self.desk.all.get(g).is_some_and(|x| x.minimized) && !self.desk.maximized {
                    // 3.1's Window menu restored a group that was an icon.
                    self.desk.restore(g);
                } else {
                    self.desk.activate(g);
                    if self.desk.maximized {
                        self.desk.restore(g);
                    }
                }
            }
            Command::New | Command::Move | Command::Copy | Command::Delete | Command::Properties => {}
            _ => return false,
        }
        true
    }

    /// A group's system-menu command.
    pub fn group_command(&mut self, g: usize, c: SysCommand) {
        match c {
            SysCommand::Restore => {
                if self.desk.all[g].minimized {
                    self.desk.restore(g);
                } else {
                    self.desk.maximized = false;
                }
            }
            SysCommand::Maximize => self.desk.maximize(g),
            // Closing a group window made it an icon in 3.1's Program Manager.
            SysCommand::Minimize | SysCommand::Close => self.desk.minimize(g),
            SysCommand::Next => self.desk.next(false),
            // Moving and sizing from the keyboard: not built (the mouse does both).
            SysCommand::Move | SysCommand::Size | SysCommand::SwitchTo => {}
        }
    }

    /// The item Enter or a double-click starts: the active group's chosen one.
    pub fn chosen_item(&self) -> Option<&Item> {
        let g = self.desk.active()?;
        let group = &self.desk.all[g];
        if group.minimized {
            return None;
        }
        group.items.get(group.selected)
    }

    fn leave_bar(&mut self) {
        self.chosen = None;
        self.menu_open = false;
    }

    /// The title whose access key is `ch`.
    fn title_for(&self, ch: char) -> Option<usize> {
        menus::titles().iter().position(|title| crate::text::matches_access_key(title, ch))
    }

    /// Moves the active group's choice by `dx` columns and `dy` rows, scrolling it into view.
    fn move_choice(&mut self, dx: i32, dy: i32) {
        let Some(g) = self.desk.active() else { return };
        let group = &mut self.desk.all[g];
        if group.minimized || group.items.is_empty() {
            return;
        }
        let cols = group.cols.max(1) as i32;
        let n = group.items.len() as i32;
        let at = (group.selected as i32 + dx + dy * cols).clamp(0, n - 1);
        group.selected = at as usize;
        self.show_chosen(g);
    }

    /// Scrolls group `g` so that its chosen item shows.
    fn show_chosen(&mut self, g: usize) {
        let client = self.client_size();
        let view = self.desk.inside_of(g, Some(client)).view;
        let group = &mut self.desk.all[g];
        let cell = group.cell(group.selected);
        if cell.y < group.scroll.1 {
            group.scroll.1 = cell.y;
        } else if cell.bottom() > group.scroll.1 + view.h {
            group.scroll.1 = cell.bottom() - view.h;
        }
        if cell.x < group.scroll.0 {
            group.scroll.0 = cell.x;
        } else if cell.right() > group.scroll.0 + view.w {
            group.scroll.0 = cell.right() - view.w;
        }
        self.desk.clamp_scroll(g);
    }

    /// A letter: the next item of the active group whose name starts with it.
    fn jump(&mut self, ch: char) {
        let Some(g) = self.desk.active() else { return };
        let group = &self.desk.all[g];
        if group.minimized || group.items.is_empty() {
            return;
        }
        let n = group.items.len();
        let lower: String = ch.to_lowercase().collect();
        let hit = (1..=n).map(|k| (group.selected + k) % n).find(|&i| group.items[i].name.to_lowercase().starts_with(&lower));
        if let Some(i) = hit {
            self.desk.all[g].selected = i;
            self.show_chosen(g);
        }
    }

    /// Scrolls group `g` by `delta` pixels (vertical or not).
    fn scroll_by(&mut self, g: usize, vertical: bool, delta: i32) {
        let group = &mut self.desk.all[g];
        if vertical {
            group.scroll.1 += delta;
        } else {
            group.scroll.0 += delta;
        }
        self.desk.clamp_scroll(g);
    }

    fn client_point(&self, x: i32, y: i32) -> (i32, i32) {
        let c = self.client();
        (x - c.x, y - c.y)
    }

    fn client_hit_at(&self, x: i32, y: i32) -> Option<ClientHit> {
        let c = self.client();
        if !c.contains(x, y) {
            return None;
        }
        client_hit(&self.desk, (c.w, c.h), x - c.x, y - c.y)
    }
}

impl Form for ProgmanWindow {
    type Part = Part;

    fn title(&self) -> &str {
        super::TITLE
    }
    fn size(&self) -> (i32, i32) {
        self.size
    }
    fn layout(&mut self, _fonts: &Fonts) {}

    fn paint(&self, fb: &mut Framebuffer, _theme: &Theme, _fonts: &Fonts) {
        let pressed = match self.pressed {
            Some(Part::Minimize) => Some(frame::Button::Minimize),
            Some(Part::Maximize) => Some(frame::Button::Maximize),
            _ => None,
        };
        let menu = if self.menu_open || self.chosen.is_some() { self.chosen } else { None };
        let chrome = Chrome { active: self.active, menu, pressed, zoomed: self.zoomed };
        let mut own = Framebuffer::new(self.size.0, self.size.1, DEFAULT.app_workspace);
        super::paint(&mut own, &self.desk, &chrome, &DEFAULT);
        fb.blit(&own, 0, 0);
    }

    fn hit(&self, x: i32, y: i32) -> Option<Part> {
        let l = main_layout(self.size, &self.desk);
        let f = l.frame;
        if f.system_box.contains(x, y) {
            return Some(Part::SystemBox);
        }
        if f.minimize.is_some_and(|r| r.contains(x, y)) {
            return Some(Part::Minimize);
        }
        if f.maximize.is_some_and(|r| r.contains(x, y)) {
            return Some(Part::Maximize);
        }
        if l.child_box.is_some_and(|r| r.contains(x, y)) {
            return Some(Part::ChildSystemBox);
        }
        if l.child_restore.is_some_and(|r| r.contains(x, y)) {
            return Some(Part::ChildRestore);
        }
        if let Some(i) = l.titles.iter().position(|r| r.contains(x, y)) {
            return Some(Part::Menu(i));
        }
        if l.client.contains(x, y) {
            return Some(match self.client_hit_at(x, y) {
                Some(ClientHit::SystemBox(g)) => Part::GroupSystemBox(g),
                Some(ClientHit::Minimize(g)) => Part::GroupMinimize(g),
                Some(ClientHit::Maximize(g)) => Part::GroupMaximize(g),
                _ => Part::Client,
            });
        }
        None
    }

    fn rect(&self, part: Part) -> Option<Rect> {
        let l = main_layout(self.size, &self.desk);
        let c = l.client;
        let group = |g: usize, f: fn(&frame::Layout) -> Option<Rect>| {
            let r = self.desk.all.get(g)?.rect;
            f(&super::group_frame(r, false, false)).map(|b| Rect::new(b.x + c.x, b.y + c.y, b.w, b.h))
        };
        match part {
            Part::SystemBox => Some(l.frame.system_box),
            Part::Minimize => l.frame.minimize,
            Part::Maximize => l.frame.maximize,
            Part::ChildSystemBox => l.child_box,
            Part::ChildRestore => l.child_restore,
            Part::Menu(i) => l.titles.get(i).copied(),
            Part::GroupSystemBox(g) => group(g, |f| Some(f.system_box)),
            Part::GroupMinimize(g) => group(g, |f| f.minimize),
            Part::GroupMaximize(g) => group(g, |f| f.maximize),
            Part::Client => Some(c),
            Part::Start | Part::KeyMenu | Part::ChildKeyMenu | Part::Do(_) | Part::ItemMenu => None,
        }
    }

    fn enabled(&self, part: Part) -> bool {
        part != Part::Start || self.chosen_item().is_some()
    }
    fn focus(&self) -> Part {
        Part::Client
    }
    fn set_focus(&mut self, _part: Part) {}
    fn tab_stops(&self) -> Vec<Part> {
        Vec::new()
    }
    fn set_pressed(&mut self, part: Option<Part>) {
        self.pressed = part;
    }
    fn show_keys(&mut self) {}
    fn enter(&self) -> Part {
        Part::Start
    }
    fn escape(&self) -> Part {
        Part::Client
    }

    fn key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        // The menu bar chosen from the keyboard: the arrows go along it, Enter or Down opens.
        if let Some(t) = self.chosen.filter(|_| !self.menu_open) {
            let n = menus::TITLES.len();
            match key {
                Key::Left => self.chosen = Some((t + n - 1) % n),
                Key::Right => self.chosen = Some((t + 1) % n),
                Key::Enter | Key::Down | Key::Up => return Some(vec![Effect::Activate(Part::Menu(t))]),
                Key::Escape => self.leave_bar(),
                // Keep the bar selected for the following typed character. Its virtual
                // key alone does not tell us which letter the keyboard layout produced.
                Key::Modifier | Key::Other(0x30..=0x5A | 0xBA..=0xE2) => {}
                _ => self.leave_bar(),
            }
            return Some(Vec::new());
        }
        let vk = key.vk();
        match key {
            Key::Tab if mods.ctrl => self.desk.next(mods.shift),
            Key::Other(0x75) if mods.ctrl => self.desk.next(mods.shift),
            Key::F4 if mods.ctrl => {
                if let Some(g) = self.desk.active() {
                    self.desk.minimize(g);
                }
            }
            Key::F4 if mods.shift => return Some(vec![Effect::Activate(Part::Do(Command::Tile))]),
            Key::Other(0x74) if mods.shift => return Some(vec![Effect::Activate(Part::Do(Command::Cascade))]),
            Key::Enter => {
                if let Some(g) = self.desk.active().filter(|&g| self.desk.all[g].minimized) {
                    self.desk.restore(g);
                } else if self.chosen_item().is_some() {
                    self.started_by_double = false;
                    return Some(vec![Effect::Activate(Part::Start)]);
                }
            }
            Key::Left => self.move_choice(-1, 0),
            Key::Right => self.move_choice(1, 0),
            Key::Up => self.move_choice(0, -1),
            Key::Down => self.move_choice(0, 1),
            Key::Home => self.move_choice(-10_000, 0),
            Key::End => self.move_choice(10_000, 10_000),
            Key::PageUp | Key::PageDown => {
                if let Some(g) = self.desk.active() {
                    let page = (self.desk.inside_of(g, Some(self.client_size())).view.h / CELL.1).max(1);
                    self.move_choice(0, if key == Key::PageUp { -page } else { page });
                }
            }
            // F7 (Move), F8 (Copy), Del (Delete): grayed in version 1.
            Key::Delete | Key::Other(0x76) | Key::Other(0x77) => {}
            _ => {
                let _ = vk;
                return None;
            }
        }
        Some(Vec::new())
    }

    fn alt_key_with_mods(&mut self, key: Key, _mods: Mods) -> Option<Vec<Effect<Part>>> {
        match key {
            // Alt+Enter: Properties, grayed in version 1.
            Key::Enter => Some(Vec::new()),
            Key::Modifier => Some(Vec::new()),
            _ => None,
        }
    }

    fn typed(&mut self, ch: char) -> Vec<Effect<Part>> {
        if self.chosen.is_some() && !self.menu_open {
            return match self.title_for(ch) {
                Some(t) => vec![Effect::Activate(Part::Menu(t))],
                None => Vec::new(),
            };
        }
        if ch.is_alphanumeric() {
            self.jump(ch);
        }
        Vec::new()
    }

    fn access(&mut self, ch: char) -> Vec<Effect<Part>> {
        match ch {
            ' ' => vec![Effect::Activate(Part::KeyMenu)],
            '-' => {
                if self.desk.active().is_some() {
                    vec![Effect::Activate(Part::ChildKeyMenu)]
                } else {
                    Vec::new()
                }
            }
            _ => match self.title_for(ch) {
                Some(t) => {
                    self.chosen = Some(t);
                    vec![Effect::Activate(Part::Menu(t))]
                }
                None => Vec::new(),
            },
        }
    }

    fn space(&mut self) -> Vec<Effect<Part>> {
        Vec::new()
    }

    fn menu_key(&mut self) -> Vec<Effect<Part>> {
        if self.chosen.is_some() {
            self.leave_bar();
        } else {
            self.chosen = Some(0);
        }
        Vec::new()
    }

    fn press(&mut self, part: Option<Part>, x: i32, y: i32) -> Press<Part> {
        self.leave_bar();
        match part {
            Some(p @ (Part::SystemBox | Part::Menu(_) | Part::ChildSystemBox)) => Press::Act(p),
            Some(p @ Part::GroupSystemBox(g)) => {
                self.desk.activate(g);
                Press::Act(p)
            }
            Some(p @ (Part::GroupMinimize(g) | Part::GroupMaximize(g))) => {
                self.desk.activate(g);
                Press::Hold(p)
            }
            Some(p @ (Part::Minimize | Part::Maximize | Part::ChildRestore)) => Press::Hold(p),
            Some(Part::Client) => {
                let at = self.client_point(x, y);
                match self.client_hit_at(x, y) {
                    Some(ClientHit::Icon(g)) => {
                        self.desk.activate(g);
                        Press::Done
                    }
                    Some(ClientHit::Caption(g)) => {
                        self.desk.activate(g);
                        self.drag = Some(Drag::Move { g, rect: self.desk.all[g].rect, at });
                        Press::Grab(Part::Client, 0)
                    }
                    Some(ClientHit::Border(g, edges)) => {
                        self.desk.activate(g);
                        self.drag = Some(Drag::Size { g, rect: self.desk.all[g].rect, at, edges });
                        Press::Grab(Part::Client, 0)
                    }
                    Some(ClientHit::Item(g, i)) => {
                        self.desk.activate(g);
                        self.desk.all[g].selected = i;
                        Press::Done
                    }
                    Some(ClientHit::Scroll(g, vertical, part)) => {
                        self.desk.activate(g);
                        let step = if vertical { CELL.1 } else { CELL.0 };
                        let page = {
                            let v = self.desk.inside_of(g, Some(self.client_size())).view;
                            if vertical { v.h } else { v.w }
                        };
                        match part {
                            0 => self.scroll_by(g, vertical, -step),
                            1 => self.scroll_by(g, vertical, step),
                            2 => self.scroll_by(g, vertical, -page),
                            3 => self.scroll_by(g, vertical, page),
                            _ => {
                                let from = if vertical { self.desk.all[g].scroll.1 } else { self.desk.all[g].scroll.0 };
                                self.drag = Some(Drag::Thumb { g, vertical, at, from });
                                return Press::Grab(Part::Client, 0);
                            }
                        }
                        Press::Done
                    }
                    Some(ClientHit::Inside(g)) => {
                        self.desk.activate(g);
                        Press::Done
                    }
                    Some(ClientHit::SystemBox(_) | ClientHit::Minimize(_) | ClientHit::Maximize(_)) | None => Press::Done,
                }
            }
            Some(_) => Press::Done,
            None => Press::Nothing,
        }
    }

    fn release(&mut self, part: Part) -> Vec<Effect<Part>> {
        match part {
            Part::GroupMinimize(g) => self.desk.minimize(g),
            Part::GroupMaximize(g) => self.desk.maximize(g),
            Part::ChildRestore => self.desk.maximized = false,
            other => return vec![Effect::Activate(other)],
        }
        Vec::new()
    }

    fn drag(&mut self, _part: Part, _grab_y: i32, _value: i32, x: i32, y: i32) -> bool {
        let (cx, cy) = self.client_point(x, y);
        match self.drag {
            Some(Drag::Move { g, rect, at }) => {
                let r = Rect::new(rect.x + cx - at.0, rect.y + cy - at.1, rect.w, rect.h);
                let changed = self.desk.all[g].rect != r;
                self.desk.all[g].rect = r;
                changed
            }
            Some(Drag::Size { g, rect, at, edges }) => {
                let (dx, dy) = (cx - at.0, cy - at.1);
                let (mut l, mut t, mut r, mut b) = (rect.x, rect.y, rect.right(), rect.bottom());
                if edges[0] {
                    l = (l + dx).min(r - MIN_GROUP.0);
                }
                if edges[1] {
                    t = (t + dy).min(b - MIN_GROUP.1);
                }
                if edges[2] {
                    r = (r + dx).max(l + MIN_GROUP.0);
                }
                if edges[3] {
                    b = (b + dy).max(t + MIN_GROUP.1);
                }
                let new = Rect::new(l, t, r - l, b - t);
                let changed = self.desk.all[g].rect != new;
                self.desk.all[g].rect = new;
                self.desk.clamp_scroll(g);
                changed
            }
            Some(Drag::Thumb { g, vertical, at, from }) => {
                let inside = self.desk.inside_of(g, Some(self.client_size()));
                let (ew, eh) = self.desk.all[g].extent();
                let (range, bar, moved) = if vertical {
                    (eh - inside.view.h, inside.vbar.map_or(0, |b| b.h), cy - at.1)
                } else {
                    (ew - inside.view.w, inside.hbar.map_or(0, |b| b.w), cx - at.0)
                };
                let travel = crate::win31::controls::thumb_travel(bar).max(1);
                let before = self.desk.all[g].scroll;
                let to = from + moved * range.max(0) / travel;
                if vertical {
                    self.desk.all[g].scroll.1 = to;
                } else {
                    self.desk.all[g].scroll.0 = to;
                }
                self.desk.clamp_scroll(g);
                self.desk.all[g].scroll != before
            }
            None => false,
        }
    }

    fn dropped(&mut self, _part: Part, _x: i32, _y: i32) -> Vec<Effect<Part>> {
        if let Some(Drag::Size { g, .. } | Drag::Move { g, .. }) = self.drag.take() {
            self.desk.after_resize(g);
        }
        Vec::new()
    }

    fn double_click(&mut self, x: i32, y: i32) -> Option<Vec<Effect<Part>>> {
        let l = main_layout(self.size, &self.desk);
        match self.hit(x, y) {
            // The main window's system box: Close, which asks the Exit Windows question.
            Some(Part::SystemBox) => return Some(vec![Effect::Close]),
            Some(Part::ChildSystemBox) => {
                if let Some(g) = self.desk.maximized_group() {
                    self.desk.minimize(g);
                }
                return Some(Vec::new());
            }
            Some(Part::GroupSystemBox(g)) => {
                self.desk.minimize(g);
                return Some(Vec::new());
            }
            None if l.frame.caption.contains(x, y) => return Some(vec![Effect::Activate(Part::Maximize)]),
            Some(Part::Client) => {}
            _ => return None,
        }
        match self.client_hit_at(x, y) {
            Some(ClientHit::Icon(g)) => self.desk.restore(g),
            Some(ClientHit::Caption(g)) => self.desk.maximize(g),
            Some(ClientHit::Item(g, i)) => {
                self.desk.activate(g);
                self.desk.all[g].selected = i;
                self.started_by_double = true;
                return Some(vec![Effect::Activate(Part::Start)]);
            }
            _ => return None,
        }
        Some(Vec::new())
    }

    /// The right button let go over an item of the Notification Area group: the item is chosen and its
    /// icon gets the right click (`Part::ItemMenu`). Anywhere else the right button does nothing, as in
    /// 3.1.
    fn button(&mut self, button: crate::kit::Button, down: bool, x: i32, y: i32) -> Vec<Effect<Part>> {
        if button != crate::kit::Button::Right || down || self.hit(x, y) != Some(Part::Client) {
            return Vec::new();
        }
        match self.client_hit_at(x, y) {
            Some(ClientHit::Item(g, i)) if self.desk.all[g].name == super::notify::GROUP => {
                self.desk.activate(g);
                self.desk.all[g].selected = i;
                vec![Effect::Activate(Part::ItemMenu)]
            }
            _ => Vec::new(),
        }
    }

    fn set_active(&mut self, active: bool) {
        self.active = active;
        if !active {
            self.leave_bar();
        }
    }

    fn wheel(&mut self, notches: i32) {
        if let Some(g) = self.desk.active().filter(|&g| !self.desk.all[g].minimized) {
            self.scroll_by(g, true, -notches * CELL.1 / 3);
        }
    }

    fn mouse_mods(&mut self, mods: Mods) {
        self.shift = mods.shift;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::progman::{FIRST_PLACE, first_desk};

    fn window() -> ProgmanWindow {
        let items: Vec<Item> = ["File Manager", "Control Panel", "MS-DOS Prompt", "Bevel95 Settings", "Clock", "Calendar", "Cardfile"]
            .iter()
            .map(|n| Item::new(n, n, None))
            .collect();
        let d = first_desk(vec![("Main".into(), items), ("Games".into(), vec![Item::new("Solitaire", "s", None)])]);
        let mut w = ProgmanWindow::new(d, (FIRST_PLACE.w, FIRST_PLACE.h));
        w.loaded = true;
        w
    }

    #[test]
    fn arrows_letters_and_enter() {
        let mut w = window();
        w.key(Key::Right, Mods::default());
        assert_eq!(w.chosen_item().unwrap().name, "Control Panel");
        w.key(Key::Down, Mods::default());
        assert_eq!(w.chosen_item().unwrap().name, "Cardfile", "a row down: five columns on");
        w.typed('c');
        assert_eq!(w.chosen_item().unwrap().name, "Control Panel", "round again");
        w.typed('c');
        assert_eq!(w.chosen_item().unwrap().name, "Clock");
        assert_eq!(w.key(Key::Enter, Mods::default()), Some(vec![Effect::Activate(Part::Start)]));
    }

    #[test]
    fn the_menu_bar_from_the_keyboard() {
        let mut w = window();
        w.menu_key();
        w.key(Key::Right, Mods::default());
        assert_eq!(w.key(Key::Down, Mods::default()), Some(vec![Effect::Activate(Part::Menu(1))]));
        let mut w = window();
        assert_eq!(w.access('w'), vec![Effect::Activate(Part::Menu(2))]);
        assert_eq!(w.access(' '), vec![Effect::Activate(Part::KeyMenu)]);
    }

    #[test]
    fn a_double_click_starts_and_restores() {
        let mut w = window();
        let c = w.client();
        // File Manager's picture: Main's inside at 4,23 in the client, the picture 23,2 in.
        let (x, y) = (c.x + 4 + 23 + 10, c.y + 23 + 2 + 10);
        assert_eq!(w.double_click(x, y), Some(vec![Effect::Activate(Part::Start)]));
        let games = w.desk.by_name("Games").unwrap();
        let (ix, iy) = crate::win31::desktop::picture_at(0, c.w, c.h);
        w.double_click(c.x + ix + 5, c.y + iy + 5);
        assert!(!w.desk.all[games].minimized);
        assert_eq!(w.desk.active(), Some(games));
    }

    #[test]
    fn a_group_moves_with_its_caption() {
        let mut w = window();
        let c = w.client();
        let main = w.desk.by_name("Main").unwrap();
        let (x, y) = (c.x + 200, c.y + 10);
        assert_eq!(w.press(w.hit(x, y), x, y), Press::Grab(Part::Client, 0));
        assert!(w.drag(Part::Client, 0, 0, x + 30, y + 20));
        w.dropped(Part::Client, x + 30, y + 20);
        assert_eq!(w.desk.all[main].rect, Rect::new(30, 20, 416, 202));
    }

    #[test]
    fn ctrl_f4_makes_the_group_an_icon_and_shift_f5_cascades() {
        let mut w = window();
        let main = w.desk.by_name("Main").unwrap();
        w.key(Key::F4, Mods { ctrl: true, shift: false });
        assert!(w.desk.all[main].minimized);
        assert_eq!(w.key(Key::Other(0x74), Mods { shift: true, ctrl: false }), Some(vec![Effect::Activate(Part::Do(Command::Cascade))]));
        assert!(w.command(Command::Window(main)));
        assert!(!w.desk.all[main].minimized, "the Window menu brings an icon back");
    }
}
