//! Explorer's view menu has a track instead of the normal popup gutter.
//! The large icons take more of the track than the fixed-size views.
use super::{art7, font};
use crate::desktop_icons::ViewMode;
use crate::fb::{Framebuffer, Rect};
use crate::paint::{Menu, MenuEntry, MenuLayout};
use crate::scale::Scale;
use crate::{aero_controls, kit_letters, luna_masters};

pub const VIEWS: [&str; 8] =
    ["E&xtra large icons", "La&rge icons", "&Medium icons", "Small ico&ns", "&List", "&Details", "Tile&s", "Con&tent"];
const LABELS: [&str; 8] =
    ["Extra Large Icons", "Large Icons", "Medium Icons", "Small Icons", "List", "Details", "Tiles", "Content"];
const Y: [i32; 8] = [18, 58, 85, 129, 158, 188, 218, 247];
const EDGES: [i32; 9] = [3, 38, 72, 107, 144, 174, 204, 233, 262];
pub const DETAILS: usize = 5;

pub fn mode(index: usize) -> Option<ViewMode> {
    // Only the real layouts are enabled. Keep this table common to the
    // slider and View so neither menu can select a classic renderer.
    (index == DETAILS).then_some(ViewMode::Details)
}

pub fn menu() -> Menu {
    Menu::new(
        LABELS
            .iter()
            .enumerate()
            .map(|(i, name)| {
                let mut row = MenuEntry::item(name, None);
                row.disabled = mode(i).is_none();
                row
            })
            .collect(),
    )
}
pub fn layout() -> MenuLayout {
    let rects = EDGES.windows(2).map(|e| Rect::new(3, e[0], 166, e[1] - e[0])).collect();
    MenuLayout {
        width: 172,
        height: 265,
        rects,
        shortcut_x: 0,
        frame: 1,
        columns: vec![(0, 172)],
        lines: vec![],
        scroll: None,
    }
}
pub fn thumb_y() -> i32 {
    Y[DETAILS] + 2
}

fn draw(menu: &Menu, l: &MenuLayout, fb: &mut Framebuffer) {
    use art7::{COMMANDS, SLIDER, draw};
    fb.frame(Rect::new(0, 0, l.width, l.height), 0xff646464, 0xff646464);
    fb.vline(33, 3, 259, 0xffe0e0e0);
    fb.vline(34, 3, 259, 0xffffffff);
    fb.frame(Rect::new(16, 14, 4, 238), 0xffababab, 0xffffffff);
    fb.vline(17, 15, 236, 0xffd8d8d8);
    for y in [144, 174, 203, 232] {
        fb.hline(36, y, 133, 0xffe0e0e0);
        fb.hline(36, y + 1, 133, 0xffffffff);
    }
    for (i, (e, y)) in menu.entries.iter().zip(Y).enumerate() {
        if menu.hover == Some(i) {
            super::super::selected(fb, Rect::new(36, y - 11, 133, 22), !e.disabled);
        }
        draw(fb, &COMMANDS, 5 + i as i32, Rect::new(46, y - 8, 16, 16));
        let color = if e.disabled { crate::seven::popup::DISABLED } else { crate::seven::popup::TEXT };
        kit_letters::cell(fb, font(), Rect::new(66, y - 8, 103, 16), &e.label, color);
    }
    draw(fb, &SLIDER, 0, Rect::new(9, thumb_y() - 6, 20, 12));
}

pub fn picture(menu: &Menu, layout: &MenuLayout, scale: Scale) -> Framebuffer {
    art7::register();
    let mut one = Framebuffer::new(layout.width, layout.height, 0xfff0f0f0);
    let hd = scale.quarters() > 4 && aero_controls::upscaled();
    let (((), parts), text) = kit_letters::record(hd && aero_controls::smooth_letters(false), || {
        luna_masters::parts(hd, || draw(menu, layout, &mut one))
    });
    let mut enlarged = scale.enlarge(&one);
    if hd {
        luna_masters::lay_masters(&mut enlarged, &one, &parts, scale);
        kit_letters::lay(&mut enlarged, &text, scale);
    }
    enlarged
}
