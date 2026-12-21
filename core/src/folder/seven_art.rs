//! Windows 7 ExplorerFrame, the DWM atlas, Basic's Window class and imageres.
//! Only the folder painter registers these masters. Other programs never refer to them.

use crate::{
    aero_controls::{Hd, Row},
    art::{Look, pic_exactly},
    fb::{Framebuffer, Rect},
};

const BASE: u8 = crate::aero_controls::HD.len() as u8;
const MASTERS: [Hd; 27] = [
    Hd {
        key: "seven4/folder-basic-face",
        pic: pic_exactly::<87040>("seven4/folder-basic-face", Look::Win7),
        w: 20,
        h: 68,
        states: 16,
        margins: (2, 2, 7, 7),
    },
    Hd {
        key: "seven4/folder-basic-marks",
        pic: pic_exactly::<259584>("seven4/folder-basic-marks", Look::Win7),
        w: 52,
        h: 52,
        states: 24,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-aero-face",
        pic: pic_exactly::<698368>("seven4/folder-aero-face", Look::Win7),
        w: 124,
        h: 88,
        states: 16,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-minimize",
        pic: pic_exactly::<46080>("seven4/folder-minimize", Look::Win7),
        w: 48,
        h: 60,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-maximize",
        pic: pic_exactly::<43008>("seven4/folder-maximize", Look::Win7),
        w: 48,
        h: 56,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-restore",
        pic: pic_exactly::<57344>("seven4/folder-restore", Look::Win7),
        w: 56,
        h: 64,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-items",
        pic: pic_exactly::<163840>("seven4/folder-items", Look::Win7),
        w: 64,
        h: 64,
        states: 10,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-aero-glow",
        pic: pic_exactly::<122304>("seven4/folder-aero-glow", Look::Win7),
        w: 196,
        h: 156,
        states: 1,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-back",
        pic: pic_exactly::<186624>("seven4/folder-back", Look::Win7),
        w: 108,
        h: 108,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-forward",
        pic: pic_exactly::<186624>("seven4/folder-forward", Look::Win7),
        w: 108,
        h: 108,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-well",
        pic: pic_exactly::<519680>("seven4/folder-well", Look::Win7),
        w: 280,
        h: 116,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-search",
        pic: pic_exactly::<32768>("seven4/folder-search", Look::Win7),
        w: 64,
        h: 64,
        states: 2,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-field",
        pic: pic_exactly::<16896>("seven4/folder-field", Look::Win7),
        w: 44,
        h: 96,
        states: 1,
        margins: (5, 5, 3, 3),
    },
    Hd {
        key: "seven4/folder-refresh",
        pic: pic_exactly::<16384>("seven4/folder-refresh", Look::Win7),
        w: 64,
        h: 64,
        states: 1,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-arrows",
        pic: pic_exactly::<12544>("seven4/folder-arrows", Look::Win7),
        w: 28,
        h: 28,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-aero-end",
        pic: pic_exactly::<287232>("seven4/folder-aero-end", Look::Win7),
        w: 204,
        h: 88,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-aero-end-inactive",
        pic: pic_exactly::<287232>("seven4/folder-aero-end-inactive", Look::Win7),
        w: 204,
        h: 88,
        states: 4,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-band",
        pic: pic_exactly::<5952>("seven4/folder-band", Look::Win7),
        w: 12,
        h: 124,
        states: 1,
        margins: (1, 1, 0, 0),
    },
    Hd {
        key: "seven4/folder-menubar",
        pic: pic_exactly::<4032>("seven4/folder-menubar", Look::Win7),
        w: 12,
        h: 84,
        states: 1,
        margins: (1, 1, 0, 0),
    },
    Hd {
        key: "seven4/folder-command",
        pic: pic_exactly::<21504>("seven4/folder-command", Look::Win7),
        w: 28,
        h: 96,
        states: 2,
        margins: (3, 3, 3, 3),
    },
    Hd {
        key: "seven4/folder-commands",
        pic: pic_exactly::<212992>("seven4/folder-commands", Look::Win7),
        w: 64,
        h: 64,
        states: 13,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-command-arrow",
        pic: pic_exactly::<5760>("seven4/folder-command-arrow", Look::Win7),
        w: 36,
        h: 20,
        states: 2,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-organize",
        pic: pic_exactly::<81920>("seven4/folder-organize", Look::Win7),
        w: 64,
        h: 64,
        states: 5,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-slider",
        pic: pic_exactly::<15360>("seven4/folder-slider", Look::Win7),
        w: 80,
        h: 48,
        states: 1,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-tree-icons",
        pic: pic_exactly::<294912>("seven4/folder-tree-icons", Look::Win7),
        w: 64,
        h: 64,
        states: 18,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-tree-arrows",
        pic: pic_exactly::<262144>("seven4/folder-tree-arrows", Look::Win7),
        w: 64,
        h: 64,
        states: 16,
        margins: (0, 0, 0, 0),
    },
    Hd {
        key: "seven4/folder-tree-row",
        pic: pic_exactly::<48384>("seven4/folder-tree-row", Look::Win7),
        w: 36,
        h: 84,
        states: 4,
        margins: (4, 4, 0, 0),
    },
];
pub(super) fn register() {
    let _ = crate::aero_controls::FOLDER_MASTERS.set(&MASTERS);
}

pub(super) const TREE_ICONS: Row = Row {
    name: "folder tree icons",
    bytes: pic_exactly::<18432>("seven/folder-tree-icons", Look::Win7),
    width: 16,
    states: 18,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 24,
};
pub(super) const TREE_ARROWS: Row = Row {
    name: "folder tree arrows",
    bytes: pic_exactly::<16384>("seven/folder-tree-arrows", Look::Win7),
    width: 16,
    states: 16,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 25,
};
pub(super) const TREE_ROW: Row = Row {
    name: "folder tree row",
    bytes: pic_exactly::<3024>("seven/folder-tree-row", Look::Win7),
    width: 9,
    states: 4,
    margins: (4, 4, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 26,
};
pub(super) const BAND: Row = Row {
    name: "folder band",
    bytes: pic_exactly::<372>("seven/folder-band", Look::Win7),
    width: 3,
    states: 1,
    margins: (1, 1, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 17,
};
pub(super) const MENUBAR: Row = Row {
    name: "folder menubar",
    bytes: pic_exactly::<252>("seven/folder-menubar", Look::Win7),
    width: 3,
    states: 1,
    margins: (1, 1, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 18,
};
pub(super) const COMMAND: Row = Row {
    name: "folder command",
    bytes: pic_exactly::<1344>("seven/folder-command", Look::Win7),
    width: 7,
    states: 2,
    margins: (3, 3, 3, 3),
    tile: false,
    premultiplied: true,
    hd: BASE + 19,
};
pub(super) const COMMANDS: Row = Row {
    name: "folder commands",
    bytes: pic_exactly::<13312>("seven/folder-commands", Look::Win7),
    width: 16,
    states: 13,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 20,
};
pub(super) const COMMAND_ARROW: Row = Row {
    name: "folder command-arrow",
    bytes: pic_exactly::<360>("seven/folder-command-arrow", Look::Win7),
    width: 9,
    states: 2,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 21,
};
pub(super) const ORGANIZE: Row = Row {
    name: "folder organize",
    bytes: pic_exactly::<5120>("seven/folder-organize", Look::Win7),
    width: 16,
    states: 5,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 22,
};
pub(super) const SLIDER: Row = Row {
    name: "folder slider",
    bytes: pic_exactly::<960>("seven/folder-slider", Look::Win7),
    width: 20,
    states: 1,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 23,
};

pub(super) const BASIC_FACE: Row = Row {
    name: "folder basic-face",
    bytes: pic_exactly::<5440>("seven/folder-basic-face", Look::Win7),
    width: 5,
    states: 16,
    margins: (2, 2, 7, 7),
    tile: false,
    premultiplied: true,
    hd: BASE,
};
pub(super) const BASIC_MARKS: Row = Row {
    name: "folder basic-marks",
    bytes: pic_exactly::<16224>("seven/folder-basic-marks", Look::Win7),
    width: 13,
    states: 24,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 1,
};
pub(super) const AERO_FACE: Row = Row {
    name: "folder aero-face",
    bytes: pic_exactly::<43648>("seven/folder-aero-face", Look::Win7),
    width: 31,
    states: 16,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 2,
};
pub(super) const MINIMIZE: Row = Row {
    name: "folder minimize",
    bytes: pic_exactly::<2880>("seven/folder-minimize", Look::Win7),
    width: 12,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 3,
};
pub(super) const MAXIMIZE: Row = Row {
    name: "folder maximize",
    bytes: pic_exactly::<2688>("seven/folder-maximize", Look::Win7),
    width: 12,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 4,
};
pub(super) const RESTORE: Row = Row {
    name: "folder restore",
    bytes: pic_exactly::<3584>("seven/folder-restore", Look::Win7),
    width: 14,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 5,
};
pub(super) const END: Row = Row {
    name: "folder aero-end",
    bytes: pic_exactly::<17952>("seven/folder-aero-end", Look::Win7),
    width: 51,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 15,
};
pub(super) const END_INACTIVE: Row = Row {
    name: "folder aero-end-inactive",
    bytes: pic_exactly::<17952>("seven/folder-aero-end-inactive", Look::Win7),
    width: 51,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 16,
};
pub(super) const ITEMS: Row = Row {
    name: "folder items",
    bytes: pic_exactly::<10240>("seven/folder-items", Look::Win7),
    width: 16,
    states: 10,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 6,
};
pub(super) const AERO_GLOW: Row = Row {
    name: "folder aero-glow",
    bytes: pic_exactly::<7644>("seven/folder-aero-glow", Look::Win7),
    width: 49,
    states: 1,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 7,
};
pub(super) const BACK: Row = Row {
    name: "folder back",
    bytes: pic_exactly::<11664>("seven/folder-back", Look::Win7),
    width: 27,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 8,
};
pub(super) const FORWARD: Row = Row {
    name: "folder forward",
    bytes: pic_exactly::<11664>("seven/folder-forward", Look::Win7),
    width: 27,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 9,
};
pub(super) const WELL: Row = Row {
    name: "folder well",
    bytes: pic_exactly::<32480>("seven/folder-well", Look::Win7),
    width: 70,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 10,
};
pub(super) const SEARCH: Row = Row {
    name: "folder search",
    bytes: pic_exactly::<2048>("seven/folder-search", Look::Win7),
    width: 16,
    states: 2,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: false,
    hd: BASE + 11,
};
pub(super) const FIELD: Row = Row {
    name: "folder field",
    bytes: pic_exactly::<1056>("seven/folder-field", Look::Win7),
    width: 11,
    states: 1,
    margins: (5, 5, 3, 3),
    tile: false,
    premultiplied: true,
    hd: BASE + 12,
};
pub(super) const REFRESH: Row = Row {
    name: "folder refresh",
    bytes: pic_exactly::<1024>("seven/folder-refresh", Look::Win7),
    width: 16,
    states: 1,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 13,
};

pub(super) const ARROWS: Row = Row {
    name: "folder arrows",
    bytes: pic_exactly::<784>("seven/folder-arrows", Look::Win7),
    width: 7,
    states: 4,
    margins: (0, 0, 0, 0),
    tile: false,
    premultiplied: true,
    hd: BASE + 14,
};

/// Pass just the requested state to the shared popup painter. Its gutter
/// stays 16 logical pixels wide even when the source is the 64-pixel master.
pub(super) fn organize_icon(n: usize, large: bool) -> crate::fb::Icon {
    let (pic, side) = if large {
        (MASTERS[(ORGANIZE.hd - BASE) as usize].pic, 64)
    } else {
        (ORGANIZE.bytes, 16)
    };
    let len = side * side * 4;
    let p = &pic.bytes()[n * len..(n + 1) * len];
    let pixels = p.as_chunks::<4>().0.iter().map(|&[r, g, b, a]| u32::from_be_bytes([a, r, g, b])).collect();
    crate::aero_controls::straight(crate::fb::Icon { width: side as i32, height: side as i32, pixels })
}

/// New > Folder and Text Document use the same 16 px designs as the file list.
pub(super) fn new_icon(n: usize, large: bool) -> crate::fb::Icon {
    let (pic, side) = if large {
        (MASTERS[(ITEMS.hd - BASE) as usize].pic, 64)
    } else {
        (ITEMS.bytes, 16)
    };
    let len = side * side * 4;
    let icon = crate::luna::icon_of(&pic.bytes()[n * len..(n + 1) * len], side as i32);
    if large { crate::aero_controls::straight(icon) } else { icon }
}

pub(super) fn draw(fb: &mut Framebuffer, row: &Row, state: i32, r: Rect) {
    crate::aero_controls::lay(fb, row, state, r);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::{aero_controls, luna_masters, scale::Scale, seven4};

    #[test]
    fn navigation_filters_one_state_at_a_time_at_the_snapped_size() {
        register();
        for row in [BACK, FORWARD] {
            let hd = aero_controls::master(row.hd).unwrap();
            let len = (hd.w * hd.h * 4) as usize;
            for state in 0..row.states {
                let offset = state as usize * len;
                let src = &hd.pic.bytes()[offset..offset + len];
                for q in [8, 11, 16] {
                    let scale = Scale::from_quarters(q);
                    let xs = seven4::snapped_edges(scale, 10, 27, 0, 0);
                    let ys = seven4::snapped_edges(scale, 32, 27, 0, 0);
                    let (w, h) = (xs[3] - xs[0], ys[3] - ys[0]);
                    let expected = if q == 11 {
                        assert_ne!(w, h);
                        seven4::orb::fitted(src, (hd.w, hd.h), (w, h))
                    } else {
                        seven4::sample(src, hd.w, Rect::new(0, 0, hd.w, hd.h), w, h)
                    };
                    let got = luna_masters::seven_master(row.hd, state, xs, ys);
                    assert!(*got == expected, "{} at {q}/4 in state {state}", row.name);
                }
            }
        }
    }
}
