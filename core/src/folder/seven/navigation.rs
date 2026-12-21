//! Windows 7 navigation pane. A pane::Tree owns the hierarchy and its read
//! state. The virtual Desktop root is hidden, with one empty line between
//! the four sections. Slots are rebuilt on a tree change, never per frame.
use super::{Hit, Seven, art7, font, icon};
use crate::{
    aero_controls,
    fb::{Framebuffer, Rect},
    folder::{
        FolderWindow, Part, Place,
        art::DriveKind,
        pane::{NodeKind, NodeSpec, Tree, TreeKey},
    },
    kit::{Effect, Key, Mods, Press},
};
use std::sync::atomic::{AtomicU64, Ordering};

const FAV: &str = "::7-favorites";
const LIB: &str = "::7-libraries";
pub const PC: &str = "::my-computer";
pub const NET: &str = "::7-network";
pub const LINKS: &str = "::7-links";
const DESK: &str = "::7-desktop";
const DOWNLOADS: &str = "::7-downloads";
const RECENT: &str = "::7-recent";
const LIBRARIES: [(&str, &str); 4] =
    [("::7-documents", "Documents"), ("::7-music", "Music"), ("::7-pictures", "Pictures"), ("::7-videos", "Videos")];
pub const TARGETS: [&str; 10] = [
    FAV,
    DOWNLOADS,
    "::7-documents",
    "::7-music",
    "::7-pictures",
    "::7-videos",
    "::7-public-documents",
    "::7-public-music",
    "::7-public-pictures",
    "::7-public-videos",
];
const ROW: i32 = 21;
const TOP: i32 = 9;
const SCROLL: i32 = 17;
const FADE: u8 = 7;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Zone {
    Row(usize),
    Arrow(usize),
    Space,
    Divider,
    Up,
    Down,
    Above,
    Below,
    Thumb,
}

/// The pane can show a link to a folder, a group, or the folder itself.
/// In particular, Remove on a favorite must never delete its destination.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Role {
    Favorites, Favorite, Recent, Libraries, Library, Computer, Network, Drive, Folder, Member,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct PaneTarget {
    pub id: String,
    pub role: Role,
    pub place: Option<Place>,
    pub open: bool,
    pub expandable: bool,
    instance: u64,
}
impl Zone {
    fn part(self) -> Part {
        Part::Seven(Hit::Pane(self))
    }
    fn index(self) -> Option<usize> {
        match self {
            Self::Row(i) | Self::Arrow(i) => Some(i),
            _ => None,
        }
    }
}

#[derive(Clone, Debug)]
pub(super) struct Navigation {
    tree: Tree,
    slots: Vec<Option<usize>>,
    // Paths come from the existing background tree reader, including
    // redirected known folders. Never ask the shell from a paint or a key.
    targets: Vec<NodeSpec>,
    instance: u64,
    links_requested: bool,
    pending: bool,
    pub(super) shown: bool,
    pub(super) focus: bool,
    width: i32,
    top: usize,
    fade: u8,
    held: Option<String>,
}

fn node(id: &str, name: &str, kind: NodeKind, has_rows: bool) -> NodeSpec {
    NodeSpec { id: id.into(), name: name.into(), kind, has_rows, hidden: false }
}

impl Navigation {
    pub(super) fn context(&self, i: usize) -> Option<PaneTarget> {
        if !self.shown || !self.slots.contains(&Some(i)) { return None; }
        let node = self.tree.nodes.get(i)?;
        let (role, place) = match node.id.as_str() {
            PC => (Role::Computer, Some(Place::MyComputer)),
            DESK => (Role::Favorite, Some(Place::Desktop)),
            LIB => (Role::Libraries, None),
            NET => (Role::Network, None),
            RECENT => (Role::Recent, None),
            id => {
                let role = match id {
                    FAV => Role::Favorites,
                    DOWNLOADS => Role::Favorite,
                    // A second listing of a mapped drive is a link. Its
                    // synthetic id must never be used as a file system path.
                    _ if id.starts_with("::7-share:") => Role::Member,
                    _ if LIBRARIES.iter().any(|&(k, _)| k == id) => Role::Library,
                    _ if matches!(node.kind, NodeKind::Drive(_)) => Role::Drive,
                    _ if node.kind == NodeKind::Folder => Role::Folder,
                    _ => Role::Member,
                };
                (role, self.target(id).map(|t| Place::Folder(t.to_owned())))
            }
        };
        Some(PaneTarget {
            id: node.id.clone(), role, place, open: node.open, expandable: node.has_rows, instance: self.instance,
        })
    }

    pub(super) fn new(place: &Place) -> Self {
        static NEXT: AtomicU64 = AtomicU64::new(1);
        use NodeKind::*;
        let mut tree = Tree::new();
        tree.set_rows(
            "::desktop",
            vec![
                node(FAV, "Favorites", PlaceFolder, true),
                node(LIB, "Libraries", PlaceFolder, true),
                node(PC, "Computer", MyComputer, true),
                node(NET, "Network", NetworkPlaces, true),
            ],
        );
        tree.set_rows(
            FAV,
            vec![
                node(DESK, "Desktop", Desktop, false),
                node(DOWNLOADS, "Downloads", PlaceFolder, false),
                node(RECENT, "Recent Places", PlaceFolder, false),
            ],
        );
        tree.set_rows(LIB, LIBRARIES.iter().map(|&(id, name)| node(id, name, PlaceFolder, true)).collect());
        for id in [FAV, LIB] {
            let at = tree.find(id).unwrap();
            tree.open(at, 20);
        }
        let mut nav = Self {
            tree,
            slots: Vec::new(),
            targets: Vec::new(),
            instance: NEXT.fetch_add(1, Ordering::Relaxed),
            links_requested: false,
            pending: true,
            shown: true,
            focus: false,
            width: 158,
            top: 0,
            fade: 0,
            held: None,
        };
        nav.rebuild();
        nav.follow(place);
        nav
    }

    fn rebuild(&mut self) {
        self.slots.clear();
        for i in self.tree.visible().into_iter().skip(1) {
            if self.tree.nodes[i].depth == 1 && !self.slots.is_empty() {
                self.slots.push(None);
            }
            self.slots.push(Some(i));
        }
    }
    fn target<'a>(&'a self, id: &'a str) -> Option<&'a str> {
        if let Some(path) = id.strip_prefix("::7-share:") {
            return Some(path);
        }
        if !id.starts_with("::") {
            return Some(id);
        }
        let key = id.strip_prefix("::7-personal").unwrap_or(id);
        self.targets.iter().find(|n| n.name == key).map(|n| n.id.as_str())
    }
    pub(super) fn follow(&mut self, place: &Place) {
        self.held = None;
        let mut best = 0;
        let mut chosen = self.tree.find(PC).unwrap();
        match place {
            Place::Desktop => chosen = self.tree.find(DESK).unwrap(),
            Place::Folder(path) => {
                let path = path.to_lowercase();
                for &i in self.slots.iter().flatten() {
                    let n = &self.tree.nodes[i];
                    let Some(t) = self.target(&n.id) else { continue };
                    let t = t.trim_end_matches('\\').to_lowercase();
                    if (t.len() > best || (t.len() == best && self.tree.sel == i))
                        && path.strip_prefix(&t).is_some_and(|tail| tail.is_empty() || tail.starts_with('\\'))
                    {
                        best = t.len();
                        chosen = i;
                    }
                }
            }
            _ => {}
        }
        if self.tree.nodes.get(chosen).is_some_and(|n| n.id == DESK) && !self.slots.contains(&Some(chosen)) {
            chosen = self.tree.find(FAV).unwrap();
        }
        self.tree.sel = chosen;
    }
    fn set_rows(&mut self, id: &str, rows: Option<Vec<NodeSpec>>) {
        if id == LINKS {
            self.targets = rows.unwrap_or_default();
            for (i, (root, label)) in LIBRARIES.iter().enumerate() {
                let mut children = Vec::new();
                if self.target(root).is_some() {
                    children.push(node(
                        &format!("::7-personal{root}"),
                        &format!("My {label}"),
                        NodeKind::PlaceFolder,
                        false,
                    ));
                }
                let public = TARGETS[6 + i];
                if self.target(public).is_some() {
                    children.push(node(public, &format!("Public {label}"), NodeKind::PlaceFolder, false));
                }
                self.tree.set_rows(root, children);
            }
        } else if let Some(rows) = rows {
            self.tree.set_rows(id, rows);
        } else {
            self.tree.unreadable(id);
        }
        self.rebuild();
    }
    fn toggle(&mut self, i: usize, page: usize) {
        if !self.tree.nodes.get(i).is_some_and(|n| n.has_rows) {
            return;
        }
        self.tree.toggle(i, page);
        self.pending = true;
        self.rebuild();
        self.reveal(i, page);
    }
    fn reveal(&mut self, i: usize, page: usize) {
        if let Some(slot) = self.slots.iter().position(|s| *s == Some(i)) {
            self.top = self.top.min(slot).max((slot + 1).saturating_sub(page));
        }
        self.top = self.top.min(self.slots.len().saturating_sub(page));
    }
    fn select(&mut self, i: usize, page: usize) -> Option<Place> {
        let n = self.tree.nodes.get(i)?;
        let dest = match n.id.as_str() {
            PC => Place::MyComputer,
            DESK => Place::Desktop,
            LIB | NET => {
                self.toggle(i, page);
                return None;
            }
            _ => Place::Folder(self.target(&n.id)?.to_owned()),
        };
        self.tree.select(i, page);
        self.reveal(i, page);
        Some(dest)
    }
    fn key(&mut self, key: Key, page: usize) -> Vec<Effect<Part>> {
        let i = self.tree.sel;
        let k = match key {
            Key::Tab | Key::Escape => {
                self.focus = false;
                return vec![];
            }
            Key::Enter | Key::Space => {
                self.held = Some(self.tree.nodes[i].id.clone());
                return vec![Effect::Activate(Zone::Row(i).part())];
            }
            Key::Up => TreeKey::Up,
            Key::Down => TreeKey::Down,
            Key::Home => TreeKey::Home,
            Key::End => TreeKey::End,
            Key::PageUp => TreeKey::PageUp,
            Key::PageDown => TreeKey::PageDown,
            Key::Left if self.tree.nodes[i].depth == 1 && !self.tree.nodes[i].open => return vec![],
            Key::Left => TreeKey::Left,
            Key::Right => TreeKey::Right,
            Key::Other(0x6b) => TreeKey::Plus,
            Key::Other(0x6d) => TreeKey::Minus,
            _ => return vec![],
        };
        self.tree.key(k, page);
        if self.tree.sel == 0 {
            self.tree.sel = 1;
        }
        self.pending = true;
        self.rebuild();
        self.reveal(self.tree.sel, page);
        vec![]
    }
}

#[derive(Clone, Copy)]
struct Layout {
    pane: Rect,
    body: Rect,
    top: usize,
    page: usize,
    max: usize,
    thumb: Option<Rect>,
}
impl Layout {
    fn new(r: Rect, n: &Navigation) -> Self {
        let w = if n.shown { n.width.min((r.w - 134).max(66)).min((r.w - 32).max(0)) } else { 0 };
        let pane = Rect::new(r.x, r.y, w, r.h);
        let page = ((r.h - TOP) / ROW).max(1) as usize;
        let max = n.slots.len().saturating_sub(page);
        let top = n.top.min(max);
        let mut body = pane;
        let thumb = if max > 0 && pane.w >= SCROLL && pane.h > SCROLL * 2 + 8 {
            body.w -= SCROLL;
            let track = pane.h - 2 * SCROLL;
            let len = ((track as usize * page / n.slots.len()) as i32).clamp(8, track);
            let y = r.y + SCROLL + ((track - len) as usize * top / max) as i32;
            Some(Rect::new(body.right(), y, SCROLL, len))
        } else {
            None
        };
        Self { pane, body, page, top, max, thumb }
    }
    fn row(self, slot: usize) -> Rect {
        Rect::new(
            self.body.x + 1,
            self.body.y + TOP + (slot as i32 - self.top as i32) * ROW,
            (self.body.w - 2).max(0),
            ROW,
        )
    }
    fn bar(self) -> Rect {
        Rect::new(self.body.right(), self.body.y, SCROLL, self.body.h)
    }
    fn divider(self) -> Rect {
        Rect::new(self.pane.right() - 2, self.pane.y, 5, self.pane.h)
    }
    fn hit(self, n: &Navigation, x: i32, y: i32) -> Option<Zone> {
        if self.pane.w == 0 {
            return None;
        }
        if self.divider().contains(x, y) {
            return Some(Zone::Divider);
        }
        if !self.pane.contains(x, y) {
            return None;
        }
        if let Some(t) = self.thumb
            && x >= self.body.right()
        {
            return Some(if y < t.y {
                if y < self.pane.y + SCROLL { Zone::Up } else { Zone::Above }
            } else if y >= t.bottom() {
                if y >= self.pane.bottom() - SCROLL { Zone::Down } else { Zone::Below }
            } else {
                Zone::Thumb
            });
        }
        let dy = y - self.body.y - TOP;
        if dy >= 0
            && (dy / ROW) < self.page as i32
            && let Some(&Some(i)) = n.slots.get(self.top + (dy / ROW) as usize)
        {
            let node = &n.tree.nodes[i];
            let left = indent(node.depth);
            return Some(if node.has_rows && x < self.body.x + left && x >= self.body.x + left - 16 {
                Zone::Arrow(i)
            } else {
                Zone::Row(i)
            });
        }
        Some(Zone::Space)
    }
}
fn indent(depth: usize) -> i32 {
    20 + 10 * (depth as i32 - 1)
}
fn zone(part: Option<Part>) -> Option<Zone> {
    if let Some(Part::Seven(Hit::Pane(z))) = part { Some(z) } else { None }
}

impl FolderWindow {
    fn nav_layout(&self) -> Option<Layout> {
        Some(Layout::new(self.seven_body(), &self.seven.as_ref()?.nav))
    }
    pub(super) fn nav_width(&self) -> i32 {
        self.nav_layout().map_or(0, |l| if l.pane.w > 0 { l.pane.w + 1 } else { 0 })
    }
    pub(super) fn nav_hit(&self, x: i32, y: i32) -> Option<Part> {
        self.nav_layout()?.hit(&self.seven.as_ref()?.nav, x, y).map(Zone::part)
    }
    pub(super) fn nav_rect(&self, z: Zone) -> Option<Rect> {
        let l = self.nav_layout()?;
        if l.pane.w == 0 {
            return None;
        }
        let n = &self.seven.as_ref()?.nav;
        match z {
            Zone::Row(i) | Zone::Arrow(i) => {
                let slot = n.slots.iter().position(|s| *s == Some(i))?;
                (slot >= l.top && slot < l.top + l.page).then(|| l.row(slot))
            }
            Zone::Divider => Some(l.divider()),
            Zone::Thumb => l.thumb,
            _ => Some(l.pane),
        }
    }
    pub fn seven_pane_visible(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.nav.shown)
    }

    pub(super) fn context_focus(&mut self) -> Option<(PaneTarget, Rect)> {
        let l = self.nav_layout()?;
        let n = &mut self.seven.as_mut()?.nav;
        let i = n.tree.sel;
        n.reveal(i, l.page);
        Some((n.context(i)?, self.nav_rect(Zone::Row(i))?))
    }

    /// Repeat the lookup after the modal loop. Resolving a link or rereading
    /// a branch can have changed the destination while its menu was open.
    pub fn seven_context_node(&self, target: &PaneTarget) -> Option<crate::folder::pane::Node> {
        let nav = &self.seven.as_ref()?.nav;
        let i = nav.tree.find(&target.id)?;
        (nav.context(i)? == *target).then(|| nav.tree.nodes[i].clone())
    }

    pub fn seven_toggle_branch(&mut self, target: &PaneTarget) {
        let Some(l) = self.nav_layout() else { return };
        let Some(s) = self.seven.as_mut() else { return };
        if let Some(i) = s.nav.tree.find(&target.id)
            && s.nav.context(i).as_ref() == Some(target)
        {
            s.nav.toggle(i, l.page);
        }
    }
    pub fn seven_toggle_pane(&mut self) {
        if let Some(s) = self.seven.as_mut() {
            s.nav.shown = !s.nav.shown;
            s.nav.focus = false;
            s.nav.held = None;
            s.nav.fade = 0;
            s.hot = None;
            self.fit();
        }
    }
    pub fn seven_tree_pending(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.nav.shown && s.nav.pending)
    }
    pub fn seven_tree_reads(&mut self) -> Option<(u64, Vec<String>)> {
        self.seven_tree_reads_due(Vec::new())
    }
    /// The shared tree timer also requests a reread after file commands.
    /// Only reread actual folders still represented by this pane.
    pub fn seven_tree_reads_due(&mut self, due: Vec<String>) -> Option<(u64, Vec<String>)> {
        let n = &mut self.seven.as_mut()?.nav;
        if !n.shown || !std::mem::take(&mut n.pending) && due.is_empty() {
            return None;
        }
        let mut ids = n.tree.wanted();
        // The initial lookup supplies the targets of all four libraries.
        ids.retain(|id| !LIBRARIES.iter().any(|(root, _)| root == id));
        if !n.links_requested {
            n.links_requested = true;
            ids.insert(0, LINKS.into());
        }
        for id in due {
            if !id.starts_with("::") && !ids.contains(&id)
                && let Some(i) = n.tree.find(&id)
                && matches!(n.tree.nodes[i].kind, NodeKind::Folder | NodeKind::Drive(_))
            {
                ids.push(id);
            }
        }
        Some((n.instance, ids))
    }
    pub fn seven_tree_rows(&mut self, instance: u64, id: &str, rows: Option<Vec<NodeSpec>>) {
        let Some(l) = self.nav_layout() else { return };
        let Some(s) = self.seven.as_mut().filter(|s| s.nav.instance == instance) else { return };
        let n = &mut s.nav;
        n.set_rows(id, rows);
        if !n.focus {
            n.follow(&s.place);
        }
        // An answer in the background must not scroll the pane away
        // from the row under the pointer, even in a short window.
        n.top = n.top.min(n.slots.len().saturating_sub(l.page));
        // A late answer must not leave hover or a held click on a different row.
        if zone(s.hot).is_some() {
            s.hot = Some(Zone::Space.part());
        }
    }
    pub(super) fn nav_press(&mut self, p: Option<Part>, x: i32, y: i32) -> Option<Press<Part>> {
        let l = self.nav_layout()?;
        let n = &mut self.seven.as_mut()?.nav;
        n.held = None;
        let Some(z) = zone(p) else {
            n.focus = false;
            return None;
        };
        n.focus = true;
        match z {
            Zone::Row(i) => {
                n.held = Some(n.tree.nodes.get(i)?.id.clone());
                return Some(Press::Hold(z.part()));
            }
            Zone::Arrow(i) => n.toggle(i, l.page),
            Zone::Space => {}
            Zone::Divider => return Some(Press::Grab(z.part(), x - l.pane.right())),
            Zone::Thumb => return Some(Press::Grab(z.part(), y - l.thumb?.y)),
            Zone::Up => n.top = l.top.saturating_sub(1),
            Zone::Down => n.top = (l.top + 1).min(l.max),
            Zone::Above => n.top = l.top.saturating_sub(l.page),
            Zone::Below => n.top = (l.top + l.page).min(l.max),
        }
        Some(Press::Done)
    }
    pub(in crate::folder) fn nav_drag(&mut self, p: Part, value: i32, x: i32, y: i32) -> Option<bool> {
        let z = zone(Some(p))?;
        let l = self.nav_layout()?;
        let n = &mut self.seven.as_mut()?.nav;
        match z {
            Zone::Divider => {
                let w = (x - value - l.pane.x).clamp(66, (self.size.0 - 134).max(66));
                if n.width == w {
                    return Some(false);
                }
                n.width = w;
                self.fit();
                Some(true)
            }
            Zone::Thumb => {
                let track = (l.pane.h - 2 * SCROLL - l.thumb?.h).max(1);
                let top = (y - value - l.pane.y - SCROLL).clamp(0, track) as usize;
                n.top = (top * l.max + track as usize / 2) / track as usize;
                Some(n.top != l.top)
            }
            _ => None,
        }
    }
    pub(super) fn nav_destination(&mut self, z: Zone) -> Option<Place> {
        let Zone::Row(i) = z else { return None };
        let l = self.nav_layout()?;
        let n = &mut self.seven.as_mut()?.nav;
        if n.held.take()? != n.tree.nodes.get(i)?.id || !n.shown || !n.slots.contains(&Some(i)) {
            return None;
        }
        n.select(i, l.page)
    }
    pub(super) fn nav_wheel(&mut self, steps: i32) -> bool {
        let Some(l) = self.nav_layout() else { return false };
        let Some(s) = self.seven.as_mut() else { return false };
        if !s.nav.shown || s.menu.is_some() || !(zone(s.hot).is_some() || s.nav.focus && s.hot.is_none()) {
            return false;
        }
        s.nav.top = (l.top as i32 - steps * 3).clamp(0, l.max as i32) as usize;
        s.hot = Some(Zone::Space.part());
        true
    }
    pub(super) fn nav_key(&mut self, key: Key, mods: Mods) -> Option<Vec<Effect<Part>>> {
        let l = self.nav_layout()?;
        let s = self.seven.as_mut()?;
        if !s.nav.shown || s.menu.is_some() {
            return None;
        }
        if !mods.ctrl
            && key == Key::Tab
            && (s.search.focused && !mods.shift
                || !s.search.focused && !self.field.focused && mods.shift && !s.nav.focus)
        {
            s.search.blur();
            s.nav.focus = true;
            s.nav.reveal(s.nav.tree.sel, l.page);
            return Some(vec![]);
        }
        if !s.nav.focus {
            return None;
        }
        // Keep search, address and history shortcuts. File shortcuts must
        // never target an unrelated selection in the right hand list.
        if matches!(key, Key::F4 | Key::Other(0x72 | 8)) || mods.ctrl && matches!(key, Key::Other(0x45 | 0x46 | 0x4c)) {
            s.nav.focus = false;
            return None;
        }
        if mods.ctrl {
            return Some(vec![]);
        }
        Some(s.nav.key(key, l.page))
    }
    pub(in crate::folder) fn nav_focused(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.nav.focus)
    }
    pub(in crate::folder) fn leave_seven_pane(&mut self) {
        if let Some(s) = self.seven.as_mut() {
            s.nav.focus = false;
        }
    }
    pub fn seven_arrows_moving(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.nav.fade != fade_target(s))
    }
    pub fn seven_fade_arrows(&mut self) -> bool {
        let Some(s) = self.seven.as_mut() else { return false };
        let target = fade_target(s);
        if s.nav.fade == target {
            return false;
        }
        if s.nav.fade < target {
            s.nav.fade += 1;
        } else {
            s.nav.fade -= 1;
        }
        true
    }
    pub(super) fn paint_navigation(&self, fb: &mut Framebuffer, s: &Seven) {
        let l = Layout::new(self.seven_body(), &s.nav);
        if l.pane.w == 0 {
            return;
        }
        let n = &s.nav;
        fb.fill(l.pane, 0xfffcfcfc);
        fb.vline(l.pane.right(), l.pane.y, l.pane.h, 0xffd6e5f5);
        let over = zone(s.hot);
        for (slot, &i) in n.slots.iter().enumerate().skip(l.top).take(l.page) {
            let Some(i) = i else { continue };
            let row = l.row(slot);
            if row.bottom() > l.pane.bottom() {
                break;
            }
            let node = &n.tree.nodes[i];
            let hot = over.and_then(Zone::index) == Some(i);
            let selected = match s.context.as_ref().and_then(|request| request.pane()) {
                Some(target) => node.id == target.id,
                None => i == n.tree.sel,
            };
            let focus = n.focus && self.active;
            if selected || hot {
                let state = if selected { if hot { 3 } else { i32::from(focus) } } else { 2 };
                art7::draw(fb, &art7::TREE_ROW, state, row);
            }
            let x = l.pane.x + indent(node.depth);
            let y = row.y + 2;
            if n.fade > 0 && node.has_rows && x <= l.body.right() {
                let hot = over == Some(Zone::Arrow(i));
                let k = if hot { 14 } else { 2 * i32::from(n.fade - 1) } + i32::from(node.open);
                art7::draw(fb, &art7::TREE_ARROWS, k, Rect::new(x - 16, y, 16, 16));
            }
            if x + 16 > l.body.right() {
                continue;
            }
            if let Some(k) = picture(&node.id, node.kind) {
                art7::draw(fb, &art7::TREE_ICONS, k, Rect::new(x, y, 16, 16));
            } else {
                let state = if matches!(node.kind, NodeKind::Drive(_)) { 4 } else { 1 };
                icon(fb, state, x, y);
            }
            let room = l.body.right() - x - 22;
            if room > 0 {
                let grey = node.id == RECENT || node.hidden;
                crate::kit_letters::cell(
                    fb,
                    font(),
                    Rect::new(x + 21, y + 1, room, 16),
                    &node.name,
                    if grey { 0xff7a7a7a } else { 0xff000000 },
                );
            }
        }
        if let Some(t) = l.thumb {
            aero_controls::scroll_bar(
                fb,
                l.bar(),
                t,
                self.pressed == Some(Zone::Up.part()),
                self.pressed == Some(Zone::Down.part()),
            );
        }
    }
}
fn fade_target(s: &Seven) -> u8 {
    if s.nav.shown && (s.nav.focus || zone(s.hot).is_some()) { FADE } else { 0 }
}
fn picture(id: &str, kind: NodeKind) -> Option<i32> {
    Some(match id {
        FAV => 0,
        RECENT => 1,
        LIB => 2,
        NET => 7,
        // The shell's small image list rounds colours differently from
        // the address bar, including on fully opaque pixels.
        DESK => 15,
        DOWNLOADS => 16,
        PC => 17,
        "::7-documents" => 3,
        "::7-music" => 4,
        "::7-pictures" => 5,
        "::7-videos" => 6,
        "::7-personal::7-documents" => 9,
        "::7-personal::7-pictures" => 10,
        "::7-personal::7-music" => 11,
        "::7-personal::7-videos" => 12,
        _ => match kind {
            NodeKind::Drive(DriveKind::Fixed) if id.eq_ignore_ascii_case("C:\\") => 8,
            NodeKind::Drive(DriveKind::CdRom) => 13,
            NodeKind::Drive(DriveKind::Network) => 14,
            _ => return None,
        },
    })
}
