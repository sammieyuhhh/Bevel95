//! The two rows below Explorer's navigation row. Both painting and hit testing use
//! this layout. In particular the overflow menu lists the commands that did not fit.
use super::{Hit, Seven, art7, font};
use crate::desktop::DesktopCommand as D;
use crate::fb::{Framebuffer, Rect};
use crate::folder::Place;
use crate::folder::{Command, FolderWindow, Part, meet};
use crate::kit::{Effect, Key};

pub mod menus;
pub mod picker;

const BAND: i32 = 31;
const MENU: i32 = 21;
pub const TITLES: [&str; 5] = ["&File", "&Edit", "&View", "&Tools", "&Help"];
const TITLE_EDGES: [i32; 6] = [2, 36, 72, 113, 158, 199];

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Button {
    Organize,
    Open,
    Include,
    Share,
    NewFolder,
    System,
    Uninstall,
    Map,
    Empty,
    Restore,
    More,
    View,
    Arrow,
    Preview,
    Help,
    Title(usize),
}

impl Button {
    pub fn part(self) -> Part {
        Part::Seven(Hit::Button(self))
    }
    pub fn title(self) -> Option<usize> {
        if let Self::Title(i) = self { Some(i) } else { None }
    }
    pub fn action(self) -> Option<Command> {
        match self {
            Self::Open => Some(Command::Shared(D::Open)),
            Self::NewFolder => Some(Command::Shared(D::NewFolder)),
            Self::Empty => Some(Command::Shared(D::EmptyRecycleBin)),
            Self::Restore => Some(Command::Restore),
            Self::Help => Some(Command::HelpAndSupport),
            _ => None,
        }
    }
    fn enabled(self) -> bool {
        matches!(self, Self::Organize | Self::More | Self::View | Self::Arrow | Self::Title(_))
            || self.action().is_some()
    }
    fn label(self) -> &'static str {
        match self {
            Self::Organize => "Organize",
            Self::Open => "Open",
            Self::Include => "Include in library",
            Self::Share => "Share with",
            Self::NewFolder => "New folder",
            Self::System => "System properties",
            Self::Uninstall => "Uninstall or change a program",
            Self::Map => "Map network drive",
            Self::Empty => "Empty the Recycle Bin",
            Self::Restore => "Restore the selected items",
            Self::Preview => "Preview pane",
            Self::Help => "View help",
            _ => "",
        }
    }
    fn arrow(self) -> bool {
        matches!(self, Self::Organize | Self::Include | Self::Share)
    }
    fn width(self) -> i32 {
        match self {
            Self::Organize => 91,
            Self::Open => 79,
            Self::Include => 132,
            Self::Share => 99,
            Self::NewFolder => 88,
            Self::System => 124,
            Self::Uninstall => 190,
            Self::Map => 131,
            _ => font().measure(self.label()) + 30,
        }
    }
}

#[derive(Default, Clone, Debug)]
pub(super) struct Bar {
    pub(super) pinned: bool,
    pub(super) focus: Option<usize>,
    pub(super) open: Option<Button>,
    pub(super) held: Option<(Button, Vec<String>)>,
}
impl Bar {
    pub(super) fn showing(&self) -> bool {
        self.pinned || self.focus.is_some()
    }
    pub(super) fn height(&self) -> i32 {
        BAND + if self.showing() { MENU } else { 0 }
    }
}

struct Layout {
    band: Rect,
    menu: Option<Rect>,
    buttons: Vec<(Button, Rect)>,
    hidden: &'static [Button],
    open_icon: i32,
}

impl FolderWindow {
    fn band_layout(&self, s: &Seven) -> Layout {
        use Button::*;
        let r = self.layout7().area;
        let menu = s.bar.showing().then(|| Rect::new(r.x, r.y, r.w, MENU));
        let band = Rect::new(r.x, r.y + s.bar.height() - BAND, r.w, BAND);
        let mut buttons = Vec::with_capacity(16);
        if let Some(m) = menu {
            for (i, edge) in TITLE_EDGES.windows(2).enumerate() {
                let title = meet(m, Rect::new(m.x + edge[0], m.y, edge[1] - edge[0], MENU));
                if title.w > 0 {
                    buttons.push((Title(i), title));
                }
            }
        }
        // The right group stays fixed. At minimum width even the split
        // button falls off, leaving Preview and Help.
        let y = band.y + 3;
        let mut stop = band.right() - 9;
        for button in [Help, Preview] {
            if stop - 28 >= r.x + 24 {
                stop -= 28;
                buttons.push((button, Rect::new(stop, y, 28, 24)));
                stop -= 8;
            }
        }
        if stop - 47 >= r.x + 24 {
            stop -= 47;
            buttons.push((View, Rect::new(stop, y, 26, 24)));
            buttons.push((Arrow, Rect::new(stop + 26, y, 19, 24)));
            stop -= 8;
        }
        // Only distinguish zero, one and several. No list of paths is
        // allocated on a repaint or on a move across the band.
        let mut selected = self.view.selected_items();
        let first = selected.next();
        let several = selected.next().is_some();
        let folder = first.is_some_and(|item| item.folder);
        let open_icon = if folder { 3 } else { 4 };
        let group: &'static [Button] = match &s.place {
            Place::MyComputer => &[Organize, System, Uninstall, Map],
            Place::RecycleBin if self.view.items.is_empty() => &[Organize],
            Place::RecycleBin if first.is_some() => &[Organize, Empty, Restore],
            Place::RecycleBin => &[Organize, Empty],
            _ if several => &[Organize, Open, NewFolder],
            _ if folder => &[Organize, Open, Include, Share, NewFolder],
            _ if first.is_some() => &[Organize, Open, Share, NewFolder],
            _ => &[Organize, Include, Share, NewFolder],
        };
        let mut x = band.x + 3;
        let mut hidden: &[Button] = &[];
        for (i, &button) in group.iter().enumerate() {
            let w = button.width();
            if x + w + if i + 1 < group.len() { 23 } else { 0 } > stop {
                hidden = &group[i..];
                if x + 23 <= band.right() {
                    buttons.push((More, Rect::new(x, y, 23, 24)));
                }
                break;
            }
            buttons.push((button, Rect::new(x, y, w, 24)));
            x += w;
        }
        Layout { band, menu, buttons, hidden, open_icon }
    }
    pub(super) fn command_hit(&self, x: i32, y: i32) -> Option<Part> {
        let s = self.seven.as_ref()?;
        let r = self.layout7().area;
        if !r.contains(x, y) || y >= r.y + s.bar.height() {
            return None;
        }
        self.band_layout(s).buttons.into_iter().find(|(b, r)| r.contains(x, y) && b.enabled()).map(|(b, _)| b.part())
    }
    pub fn command_rect(&self, button: Button) -> Option<Rect> {
        self.band_layout(self.seven.as_ref()?).buttons.into_iter().find(|(b, _)| *b == button).map(|(_, r)| r)
    }
    pub(in crate::folder) fn seven_menu_has_focus(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.bar.focus.is_some())
    }
    pub fn seven_bar_visible(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.bar.showing())
    }
    pub fn seven_menu_pinned(&self) -> bool {
        self.seven.as_ref().is_some_and(|s| s.bar.pinned)
    }
    pub fn seven_pin_menu(&mut self) {
        if let Some(s) = self.seven.as_mut() {
            s.bar.pinned = !s.bar.pinned;
            self.seven_menu_focus(None);
            self.fit();
        }
    }
    pub fn seven_menu_focus(&mut self, title: Option<usize>) {
        if let Some(s) = self.seven.as_mut() {
            let was = s.bar.showing();
            s.bar.focus = title.filter(|i| *i < TITLES.len());
            s.bar.open = None;
            s.hot = None;
            s.menu = None;
            if was != s.bar.showing() {
                self.fit();
            }
        }
    }
    pub fn seven_open_button(&mut self, button: Button) {
        if let Some(i) = button.title() {
            self.seven_menu_focus(Some(i));
        }
        if let Some(s) = self.seven.as_mut() {
            s.bar.open = Some(button);
        }
    }
    pub(in crate::folder) fn seven_alt(&mut self) -> Vec<Effect<Part>> {
        if self.view.renaming().is_none() {
            let at = self.seven.as_ref().is_some_and(|s| s.bar.focus.is_none()).then_some(0);
            self.seven_menu_focus(at);
        }
        Vec::new()
    }
    pub(in crate::folder) fn seven_letter(&mut self, c: char) -> Vec<Effect<Part>> {
        if self.view.renaming().is_some() {
            return Vec::new();
        }
        let Some(i) = TITLES.iter().position(|label| crate::text::matches_access_key(label, c)) else {
            return Vec::new();
        };
        self.seven_menu_focus(Some(i));
        vec![Effect::Activate(Button::Title(i).part())]
    }
    pub(super) fn bar_key(&mut self, key: Key) -> Option<Vec<Effect<Part>>> {
        let i = self.seven.as_ref()?.bar.focus?;
        let n = TITLES.len();
        match key {
            Key::Right => self.seven_menu_focus(Some((i + 1) % n)),
            Key::Left => self.seven_menu_focus(Some((i + n - 1) % n)),
            Key::Escape => self.seven_menu_focus(None),
            Key::Down | Key::Up | Key::Enter | Key::Space => {
                return Some(vec![Effect::Activate(Button::Title(i).part())]);
            }
            // Only a letter's or a digit's key is an access key: F5 (0x74, "t") or the number pad's
            // 6 (0x66, "f") never open a menu (the review of 5d7b955).
            Key::Other(k) if matches!(k, 0x30..=0x39 | 0x41..=0x5a) => return Some(self.seven_letter(k as u8 as char)),
            _ => {}
        }
        Some(Vec::new())
    }

    pub(super) fn paint_commands(&self, fb: &mut Framebuffer, s: &Seven) {
        use Button::*;
        use art7::{BAND as BAND_IMAGE, COMMAND, COMMAND_ARROW, COMMANDS, MENUBAR, draw};
        let layout = self.band_layout(s);
        if let Some(m) = layout.menu {
            draw(fb, &MENUBAR, 0, m);
        }
        draw(fb, &BAND_IMAGE, 0, layout.band);
        for (button, r) in layout.buttons {
            let hot = s.hot == Some(button.part());
            let chosen = s.bar.open == Some(button) || self.pressed == Some(button.part());
            if let Title(i) = button {
                let active = s.bar.focus == Some(i);
                if active || hot {
                    fb.fill(r, if active { 0xff3399ff } else { 0xffd9e8fb });
                }
                if r.w > 16 {
                    font().draw_label(fb, (r.x + 8, r.y + 2), TITLES[i], r.w - 12, 0xff000000, s.bar.focus.is_some());
                }
                continue;
            }
            if button == View {
                let drop = Arrow.part();
                let open = chosen || s.bar.open == Some(Arrow);
                if hot || s.hot == Some(drop) || open {
                    draw(fb, &COMMAND, i32::from(open), Rect::new(r.x, r.y, 45, r.h));
                    fb.vline(r.right(), r.y + 1, r.h - 2, 0xff96aac1);
                }
            } else if button != Arrow && (hot || chosen) {
                draw(fb, &COMMAND, i32::from(chosen), r);
            }
            let ink = if button.enabled() { 0xff1e395b } else { 0xff738297 };
            match button {
                View | Preview | Help => {
                    let n = match button {
                        View => 0,
                        Preview => 1,
                        _ => 2,
                    };
                    let dx = if button == View { 5 } else { 6 };
                    draw(fb, &COMMANDS, n, Rect::new(r.x + dx, r.y + 4, 16, 16));
                }
                More | Arrow => draw(
                    fb,
                    &COMMAND_ARROW,
                    i32::from(button == More),
                    Rect::new(r.x + if button == More { 7 } else { 5 }, r.y + 10, 9, 5),
                ),
                _ => {
                    let mut x = r.x + 15;
                    if button == Open {
                        draw(fb, &COMMANDS, layout.open_icon, Rect::new(x, r.y + 4, 16, 16));
                        x += 20;
                    }
                    if button.arrow() {
                        draw(fb, &COMMAND_ARROW, 0, Rect::new(r.right() - 24, r.y + 10, 9, 5));
                    }
                    let end = r.right() - if button.arrow() { 26 } else { 10 };
                    crate::kit_letters::cell(fb, font(), Rect::new(x, r.y + 4, end - x, 16), button.label(), ink);
                }
            }
        }
    }
}
