//! The bar's own notification pictures under the 7 style above size 1, from their masters (stage 6,
//! 2026-12-15; the hand-off's `tray-icons`): the speaker (no waves, one, two, three, muted), the
//! network (a cable connected and not, the wireless bars 0 to 5, not connected) and the battery (its
//! 43 cells side by side: the levels, the warnings drawn over the level at the same origin, the
//! plug's). Each chosen as `style_pictures` chooses the 1x one, then made at the final size from its
//! 64-pixel master (area on shrinking, bilinear on growing), straight alpha as the bar takes them.

use super::flyout::{master_icon, straight};
use super::menu::{Master, master};
use crate::art::Look;
use crate::fb::{Icon, Rect};
use crate::status::{Network, Power};
use crate::style_pictures::{self as sp, NetworkPicture};
use crate::window_icons::ClassicWindow;

// Windows 7 Basic, 100% All Programs and taskbar. imageres 1023, Notepad 2
// and wmplayer IDR_MAINFRAME change design between the 16 and 32 px slots.
// The small Explorer drawing is also the Libraries picture on the command bar.
const COMMANDS: Master = master!("seven4/folder-commands", 64, 64, 13);
const ITEMS: Master = master!("seven4/folder-items", 64, 64, 10);
const TREE: Master = master!("seven4/folder-tree-icons", 64, 64, 18);
const EXPLORER_SLOT: Master = master!("seven4/icon-explorer-32", 128, 128, 1);
const PAD_ROW: Master = master!("seven4/icon-notepad-16", 64, 64, 1);
const PAD_SLOT: Master = master!("seven4/icon-notepad-32", 128, 128, 1);
const PLAYER_ROW: Master = master!("seven4/icon-media-player-16", 64, 64, 1);
const PLAYER_SLOT: Master = master!("seven4/icon-media-player-32", 128, 128, 1);

/// A stack, Jump List, search result or thumbnail title. Even at 200% this
/// uses the 16 px version. The slot below shares its program, not its design.
pub fn window_row(kind: ClassicWindow, side: i32) -> Icon {
    if side == 16 {
        sp::seven_window(kind, 16)
    } else if kind == ClassicWindow::Notepad {
        master_icon(PAD_ROW, 0, side, side)
    } else {
        master_icon(COMMANDS, 3, side, side)
    }
}

/// The bar's 32 px program button, at the final display size.
pub fn window_slot(kind: ClassicWindow, side: i32) -> Icon {
    if side == 32 {
        return sp::seven_window(kind, 32);
    }
    let m = if kind == ClassicWindow::Notepad { PAD_SLOT } else { EXPLORER_SLOT };
    master_icon(m, 0, side, side)
}

pub fn player_row(side: i32) -> Icon {
    if side == 16 { sp::seven_media_player(16) } else { master_icon(PLAYER_ROW, 0, side, side) }
}

pub fn player_slot(side: i32) -> Icon {
    if side == 32 { sp::seven_media_player(32) } else { master_icon(PLAYER_SLOT, 0, side, side) }
}

/// The upright 16 px folder shown in Windows 7's All Programs list.
pub fn programs_folder(side: i32) -> Icon {
    if side == 16 {
        const SMALL: crate::art::Pic = crate::art::pic_exactly::<10240>("seven/folder-items", Look::Win7);
        return crate::luna::icon_of(&SMALL.bytes()[1024..2048], 16);
    }
    master_icon(ITEMS, 1, side, side)
}

/// Quick Search uses the same small shell pictures as the navigation pane.
pub(crate) fn place_row(kind: ClassicWindow, side: i32) -> Icon {
    let frame = match kind {
        ClassicWindow::MyComputer => 17,
        ClassicWindow::MyDocuments => 9,
        _ => return window_row(kind, side),
    };
    if side == 16 {
        const SMALL: crate::art::Pic = crate::art::pic_exactly::<18432>("seven/folder-tree-icons", Look::Win7);
        let start = frame as usize * 1024;
        return crate::aero_controls::straight(crate::luna::icon_of(&SMALL.bytes()[start..start + 1024], 16));
    }
    master_icon(TREE, frame, side, side)
}

const SPEAKER: [Master; 5] = [
    master!("seven4/tray-speaker-0-16", 64, 64, 1),
    master!("seven4/tray-speaker-1-16", 64, 64, 1),
    master!("seven4/tray-speaker-2-16", 64, 64, 1),
    master!("seven4/tray-speaker-3-16", 64, 64, 1),
    master!("seven4/tray-speaker-muted-16", 64, 64, 1),
];
const WIRED: Master = master!("seven4/tray-net-wired-16", 64, 64, 1);
const WIRED_OFF: Master = master!("seven4/tray-net-wired-off-16", 64, 64, 1);
const WIRELESS: [Master; 6] = [
    master!("seven4/tray-net-wireless-0-16", 64, 64, 1),
    master!("seven4/tray-net-wireless-1-16", 64, 64, 1),
    master!("seven4/tray-net-wireless-2-16", 64, 64, 1),
    master!("seven4/tray-net-wireless-3-16", 64, 64, 1),
    master!("seven4/tray-net-wireless-4-16", 64, 64, 1),
    master!("seven4/tray-net-wireless-16", 64, 64, 1),
];
const WIRELESS_OFF: Master = master!("seven4/tray-net-wireless-off-16", 64, 64, 1);
const BATTERY: Master = master!("seven4/tray-battery-16", 2752, 64, 1);

/// 7's speaker by the volume at `px` square (`style_pictures::seven_speaker`'s choice).
pub fn speaker(volume: f32, muted: bool, px: i32) -> Icon {
    master_icon(SPEAKER[sp::seven_speaker_index(volume, muted)], 0, px, px)
}

/// 7's network picture for `n` at `px` square (`style_pictures::seven_network`'s choice).
pub fn network(n: &Network, px: i32) -> Icon {
    let m = match sp::seven_network_picture(n) {
        NetworkPicture::Wired => WIRED,
        NetworkPicture::WiredOff => WIRED_OFF,
        NetworkPicture::Wireless(b) => WIRELESS[usize::from(b.min(5))],
        NetworkPicture::WirelessOff => WIRELESS_OFF,
    };
    master_icon(m, 0, px, px)
}

/// 7's battery for `p` at `px` square (`style_pictures::seven_power`'s cells): the cell, and the
/// warning's cell over it, each sampled from its own 64 square of the strip.
pub fn power(p: &Power, px: i32) -> Icon {
    let (cell, over) = sp::seven_power_cells(p);
    let sample = |i: usize| super::sample(BATTERY.pic.bytes(), BATTERY.w, Rect::new(64 * i as i32, 0, 64, 64), px, px);
    let mut pic = sample(cell);
    if let Some(o) = over {
        let top = sample(o);
        for (d, &s) in pic.px.iter_mut().zip(&top.px) {
            *d = super::menu::over_pm(*d, s);
        }
    }
    straight(&pic)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn physical_size_does_not_select_the_design() {
        for kind in [ClassicWindow::Folder, ClassicWindow::Notepad] {
            assert_eq!(window_row(kind, 16), sp::seven_window(kind, 16));
            assert_eq!(window_slot(kind, 32), sp::seven_window(kind, 32));
            for side in [32, 40, 48, 56, 64] {
                assert_ne!(window_row(kind, side), window_slot(kind, side));
            }
        }
        assert_ne!(player_row(32), player_slot(32));
        for q in 4..=16 {
            let n = 4 * q;
            for pic in [player_row(n), programs_folder(n), place_row(ClassicWindow::MyComputer, n), place_row(ClassicWindow::MyDocuments, n)] {
                assert_eq!((pic.width, pic.height), (n, n));
                assert!(pic.pixels.iter().any(|p| p >> 24 != 0));
            }
        }
    }

    #[test]
    fn every_master_is_whole() {
        for m in SPEAKER.into_iter().chain(WIRELESS).chain([WIRED, WIRED_OFF, WIRELESS_OFF]) {
            assert_eq!(m.pic.bytes().len(), 64 * 64 * 4, "{}", m.key);
        }
        assert_eq!(BATTERY.pic.bytes().len(), 43 * 64 * 64 * 4);
    }

    /// Each picture at the size asked, and different where the 1x ones differ.
    #[test]
    fn the_pictures_follow_the_state_at_every_size() {
        for px in [20, 24, 28, 32, 40, 48, 64, 80] {
            assert_eq!(speaker(0.5, false, px).width, px);
            assert_ne!(speaker(0.5, false, px).pixels, speaker(0.5, true, px).pixels);
            let net = |connected: bool| Network { connected, cable: true, ..Network::default() };
            assert_ne!(network(&net(true), px).pixels, network(&net(false), px).pixels);
            let battery = |percent: u8| Power { battery: true, on_ac: Some(false), percent: Some(percent), ..Power::default() };
            assert_eq!(power(&battery(50), px).width, px);
            assert_ne!(power(&battery(8), px).pixels, power(&battery(12), px).pixels, "the warning at 10%");
        }
    }
}
