//! A Windows 7 popup belongs to the row pressed, even if a reader returns
//! while the mouse is down. No list index is kept across the menu loop.
use super::navigation::{PaneTarget, Zone};
use super::{Effect, FolderWindow, Hit, IconButton, IconMods, Part, ROW_H, font};
use crate::desktop_icons::ViewMode;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Target {
    Items(Vec<String>),
    Background,
    Pane(PaneTarget),
}

#[derive(Clone, Debug)]
pub struct Request {
    pub target: Target,
    pub keyboard: bool,
}

impl Request {
    pub fn pane(&self) -> Option<&PaneTarget> {
        if let Target::Pane(p) = &self.target { Some(p) } else { None }
    }
    fn effect(&self) -> Effect<Part> {
        Effect::Activate(match self.target {
            Target::Items(_) => Part::ItemMenu,
            Target::Background => Part::BackgroundMenu,
            Target::Pane(_) => Part::TreeMenu,
        })
    }
}

impl FolderWindow {
    pub fn seven_sort(&mut self, by: crate::desktop_icons::Arrange, descending: bool) {
        if self.is_seven() && self.files && !self.bin {
            self.view.sort(by, descending);
            self.sorted_by_header = true;
            self.fit();
        }
    }

    pub fn seven_context(&self) -> Option<&Request> {
        self.seven.as_ref()?.context.as_ref()
    }

    pub fn seven_end_context(&mut self) {
        if let Some(s) = self.seven.as_mut() {
            s.context = None;
        }
    }

    fn context_selection(&self) -> Target {
        let ids = self.view.ids_of(&self.view.selection());
        if ids.is_empty() { Target::Background } else { Target::Items(ids) }
    }

    pub(super) fn seven_keyboard_context(&mut self) -> Vec<Effect<Part>> {
        let Some(s) = &self.seven else { return vec![] };
        let area = self.rows_area();
        let target = if s.nav.focus {
            let Some((t, row)) = self.context_focus() else { return vec![] };
            self.menu_at = (row.x + 28, row.y + row.h / 2);
            Target::Pane(t)
        } else {
            let selected = self.view.selection();
            let focus = self.view.focus.filter(|&i| self.view.is_selected(i)).or_else(|| selected.first().copied());
            self.menu_at = match focus {
                Some(i) => {
                    let r = self.view.icon_rect(i);
                    (
                        (r.x + r.w / 2).clamp(area.x, area.right().max(area.x)),
                        (r.y + r.h / 2).clamp(area.y, area.bottom().max(area.y)),
                    )
                }
                None => (area.x, area.y),
            };
            self.context_selection()
        };
        let request = Request { target, keyboard: true };
        let effect = request.effect();
        self.seven.as_mut().unwrap().context = Some(request);
        vec![effect]
    }

    fn context_hit(&self, x: i32, y: i32) -> Option<usize> {
        if self.view.mode() != ViewMode::Details {
            return self.view.hit(font(), x, y);
        }
        // The Date, Type and Size columns belong to the same item. Use
        // the scrolled origin and the row height of the actual list.
        let first = self.view.cell(0);
        let dy = y - first.y;
        if dy < 0 || x < first.x || x >= first.x + self.view.columns.iter().take(4).sum::<i32>() {
            return None;
        }
        let row = (dy / ROW_H) as usize;
        (row < self.view.items.len()).then_some(row)
    }

    pub(in crate::folder) fn seven_context_button(
        &mut self,
        part: Option<Part>,
        down: bool,
        x: i32,
        y: i32,
    ) -> Vec<Effect<Part>> {
        let Some(s) = self.seven.as_mut() else { return vec![] };
        let held = s.context.take();
        if down && (s.menu.is_some() || s.bar.focus.is_some()) {
            self.seven_menu_focus(None);
            return vec![];
        }
        if !down {
            self.view.cancel();
            if held.is_none() {
                return vec![];
            }
        }
        let pane = match part {
            Some(Part::Seven(Hit::Pane(Zone::Row(i) | Zone::Arrow(i)))) => Some(i),
            Some(Part::List) => None,
            _ => return vec![],
        };
        if down {
            if self.field.focused {
                self.field.show(&self.field.place_text.clone());
                self.field.blur();
            }
            s.search.blur();
            s.nav.focus = pane.is_some();
        }
        let target = if let Some(i) = pane {
            let Some(t) = s.nav.context(i) else { return vec![] };
            Target::Pane(t)
        } else {
            if !self.rows_area().contains(x, y) {
                return vec![];
            }
            let hit = self.context_hit(x, y);
            if down {
                self.view.press_hit(font(), (x, y), IconButton::Right, IconMods::default(), hit);
            } else if hit != self.view.focus.filter(|&i| self.view.is_selected(i)) {
                return vec![];
            }
            self.context_selection()
        };
        if !down && !held.is_some_and(|p| !p.keyboard && p.target == target) {
            return vec![];
        }
        let request = Request { target, keyboard: false };
        let effect = request.effect();
        self.seven.as_mut().unwrap().context = Some(request);
        self.menu_at = (x, y);
        if down { vec![] } else { vec![effect] }
    }
}
