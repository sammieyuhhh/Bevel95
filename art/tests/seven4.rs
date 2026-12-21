//! The 7 style's masters (`seven4/...`, 2026-12-15): each four times its 1x picture, kept in the
//! shared art file only.

use bevel_art::{Art, Depth, Look, entries, get, in_file};

fn bytes(what: &str) -> &'static [u8] {
    match get(what, Look::Win7, Depth::TrueColor) {
        Some(Art::Bytes(b)) => b,
        other => panic!("{what}: {other:?}"),
    }
}

/// Masters whose 1x picture is the same kind of file (four bytes a pixel, or one): 16 times its
/// bytes, so four times as wide and four times as high (the widths are checked below).
const PAIRS: &[(&str, &str)] = &[
    ("icon-explorer-32", "icon-explorer-32"),
    ("icon-notepad-16", "icon-notepad-16"),
    ("icon-notepad-32", "icon-notepad-32"),
    ("icon-media-player-16", "icon-media-player-16"),
    ("icon-media-player-32", "icon-media-player-32"),
    ("aero-show-desktop", "aero-show-desktop-pm"),
    ("clock-box-1060", "clock-box-1060-pm"),
    ("lang-button-1046", "lang-button-1046-pm"),
    ("page-arrows", "page-arrows"),
    ("tray-arrow-96", "tray-arrow-96-pm"),
    ("tray-arrow-open-96", "tray-arrow-open-96-pm"),
    ("tray-box-1061", "tray-box-1061-pm"),
    ("stack-edge", "stack-edge-pm"),
    ("stack-edge-front", "stack-edge-front-pm"),
    ("task-progress-green", "task-progress-green-pm"),
    ("task-progress-marquee", "task-progress-marquee-pm"),
    ("task-progress-red", "task-progress-red-pm"),
    ("task-progress-yellow", "task-progress-yellow-pm"),
    ("task-button", "task-button-pm"),
    ("folder-basic-face", "folder-basic-face"),
    ("folder-basic-marks", "folder-basic-marks"),
    ("folder-aero-face", "folder-aero-face"),
    ("folder-aero-end", "folder-aero-end"),
    ("folder-aero-end-inactive", "folder-aero-end-inactive"),
    ("folder-minimize", "folder-minimize"),
    ("folder-maximize", "folder-maximize"),
    ("folder-restore", "folder-restore"),
    ("folder-items", "folder-items"),
    ("folder-aero-glow", "folder-aero-glow"),
    ("folder-back", "folder-back"),
    ("folder-forward", "folder-forward"),
    ("folder-well", "folder-well"),
    ("folder-search", "folder-search"),
    ("folder-field", "folder-field"),
    ("folder-refresh", "folder-refresh"),
    ("folder-arrows", "folder-arrows"),
    ("folder-band", "folder-band"),
    ("folder-menubar", "folder-menubar"),
    ("folder-command", "folder-command"),
    ("folder-commands", "folder-commands"),
    ("folder-command-arrow", "folder-command-arrow"),
    ("folder-organize", "folder-organize"),
    ("folder-slider", "folder-slider"),
    ("folder-tree-icons", "folder-tree-icons"),
    ("folder-tree-arrows", "folder-tree-arrows"),
    ("folder-tree-row", "folder-tree-row"),
    ("dwm-close", "dwm-close"),
    ("dwm-close-glow", "dwm-close-glow"),
    ("dwm-close-glyph", "dwm-close-glyph"),
    ("dwm-close-inactive", "dwm-close-inactive"),
    ("aero-check-box", "aero-check-box"),
    ("aero-radio-button", "aero-radio-button"),
    ("aero-combo-readonly", "aero-combo-readonly"),
    ("aero-group-box", "aero-group-box"),
    ("aero-push-button", "aero-push-button"),
    ("aero-tab-item", "aero-tab-item"),
    ("net-refresh-16", "net-refresh-16"),
    ("net-refresh-box-96", "net-refresh-box-96"),
    ("vol-device-box-96", "vol-device-box-96"),
    ("vol-mute-box-96", "vol-mute-box-96"),
    ("vol-thumb-96", "vol-thumb-96-pm"),
    ("vol-wedge-96", "vol-wedge-96"),
    ("wifi-button-2-96", "wifi-button-2-96"),
    ("wifi-button-3-96", "wifi-button-3-96"),
    ("wifi-button-5-96", "wifi-button-5-96"),
    ("wifi-check-1-13", "wifi-check-1-13"),
    ("wifi-check-2-13", "wifi-check-2-13"),
    ("wifi-check-3-13", "wifi-check-3-13"),
    ("wifi-check-5-13", "wifi-check-5-13"),
    ("wifi-check-6-13", "wifi-check-6-13"),
    ("wifi-check-7-13", "wifi-check-7-13"),
    ("wifi-expando-15", "wifi-expando-15"),
    ("wifi-expando-8-1-15", "wifi-expando-8-1-15"),
    ("wifi-expando-8-2-15", "wifi-expando-8-2-15"),
    ("wifi-expando-8-3-15", "wifi-expando-8-3-15"),
    ("wifi-expando-9-2-15", "wifi-expando-9-2-15"),
    ("wifi-expando-9-3-15", "wifi-expando-9-3-15"),
    ("wifi-item-2", "wifi-item-2"),
    ("wifi-item-3", "wifi-item-3"),
    ("wifi-item-6", "wifi-item-6"),
    ("dwm-glow-34", "dwm-glow-34"),
    ("menu-all-programs-806", "menu-all-programs-806-pm"),
    ("menu-band-813", "menu-band-813-pm"),
    ("menu-band-right-804", "menu-band-right-804-pm"),
    ("menu-left-811", "menu-left-811-pm"),
    ("menu-line-816", "menu-line-816-pm"),
    ("menu-right-808", "menu-right-808-pm"),
    ("menu-search-band-814", "menu-search-band-814-pm"),
    ("menu-search-pane-812", "menu-search-pane-812-pm"),
    ("menu-separator-810", "menu-separator-810-pm"),
    ("menu-all-programs-hot-756", "menu-all-programs-hot-756-pm"),
    ("menu-list-hot-603", "menu-list-hot-603-pm"),
    ("menu-right-hot", "menu-right-hot-pm"),
    ("menu-row-hot-795", "menu-row-hot-795-pm"),
    ("menu-search-box-864", "menu-search-box-864-pm"),
    ("menu-search-more", "menu-search-more-pm"),
    ("menu-search-selected-601", "menu-search-selected-601-pm"),
    ("menu-shutdown-787", "menu-shutdown-787-pm"),
    ("menu-shutdown-arrow-767", "menu-shutdown-arrow-767-pm"),
    ("jump-close-16", "jump-close-16"),
    ("jump-pin-16", "jump-pin-16"),
    ("jump-unpin-16", "jump-unpin-16"),
    ("menu-all-programs-arrow-96", "menu-all-programs-arrow-96-pm"),
    ("menu-back-arrow-96", "menu-back-arrow-96-pm"),
    ("menu-search-clear-4", "menu-search-clear-4"),
    ("menu-search-glass-4", "menu-search-glass-4"),
    ("menu-shutdown-glyph-96", "menu-shutdown-glyph-96-pm"),
    ("menu-submenu-arrow-96", "menu-submenu-arrow-96-pm"),
    ("jump-face-779", "jump-face-779-pm"),
    ("popup-arrow-982", "popup-arrow-982-pm"),
    ("popup-background-974", "popup-background-974-pm"),
    ("popup-border-975", "popup-border-975-pm"),
    ("popup-check-96", "popup-check-96-pm"),
    ("popup-check-back-978", "popup-check-back-978-pm"),
    ("popup-close-983", "popup-close-983-pm"),
    ("popup-gutter-979", "popup-gutter-979-pm"),
    ("popup-item-980", "popup-item-980-pm"),
    ("popup-maximize-984", "popup-maximize-984-pm"),
    ("popup-minimize-985", "popup-minimize-985-pm"),
    ("popup-restore-986", "popup-restore-986-pm"),
    ("popup-separator-981", "popup-separator-981-pm"),
    ("tooltip-881", "tooltip-881-pm"),
    ("wifi-signal-0-24", "wifi-signal-0-24"),
    ("wifi-signal-1-24", "wifi-signal-1-24"),
    ("wifi-signal-2-24", "wifi-signal-2-24"),
    ("wifi-signal-3-24", "wifi-signal-3-24"),
    ("wifi-signal-4-24", "wifi-signal-4-24"),
    ("wifi-signal-5-24", "wifi-signal-5-24"),
    ("wifi-signal-open-0-24", "wifi-signal-open-0-24"),
    ("wifi-signal-open-1-24", "wifi-signal-open-1-24"),
    ("wifi-signal-open-2-24", "wifi-signal-open-2-24"),
    ("wifi-signal-open-3-24", "wifi-signal-open-3-24"),
    ("wifi-signal-open-4-24", "wifi-signal-open-4-24"),
    ("wifi-signal-open-5-24", "wifi-signal-open-5-24"),
    ("preview-border-1035", "preview-border-1035-pm"),
    ("preview-close-966", "preview-close-966-pm"),
    ("preview-close-glyph-96", "preview-close-glyph-96-pm"),
    ("preview-frame-1032", "preview-frame-1032-pm"),
    ("preview-shadow-1033", "preview-shadow-1033-pm"),
    ("stack-list-1045", "stack-list-1045-pm"),
    ("stack-list-hot-1034", "stack-list-hot-1034-pm"),
    ("scroll-button-717", "scroll-button-717-pm"),
    ("scroll-glyph-13", "scroll-glyph-13-pm"),
    ("scroll-gripper-96", "scroll-gripper-96-pm"),
    ("scroll-thumb-733", "scroll-thumb-733-pm"),
    ("scroll-track-728", "scroll-track-728-pm"),
    ("menu-tile-64", "menu-tile-64-pm"),
    ("tray-battery-16", "tray-battery-16"),
    ("tray-net-wired-16", "tray-net-wired-16"),
    ("tray-net-wired-off-16", "tray-net-wired-off-16"),
    ("tray-net-wireless-0-16", "tray-net-wireless-0-16"),
    ("tray-net-wireless-1-16", "tray-net-wireless-1-16"),
    ("tray-net-wireless-16", "tray-net-wireless-16"),
    ("tray-net-wireless-2-16", "tray-net-wireless-2-16"),
    ("tray-net-wireless-3-16", "tray-net-wireless-3-16"),
    ("tray-net-wireless-4-16", "tray-net-wireless-4-16"),
    ("tray-net-wireless-off-16", "tray-net-wireless-off-16"),
    ("tray-speaker-0-16", "tray-speaker-0-16"),
    ("tray-speaker-1-16", "tray-speaker-1-16"),
    ("tray-speaker-2-16", "tray-speaker-2-16"),
    ("tray-speaker-3-16", "tray-speaker-3-16"),
    ("tray-speaker-muted-16", "tray-speaker-muted-16"),
    ("vol-muted-16", "vol-muted-16"),
    ("vol-speaker-16", "vol-speaker-16"),
    // Windows 7 Basic's (its own delivery) and the Aero sheet's icon delivered with it.
    ("basic/menu-all-programs-771", "menu-all-programs-771-pm"),
    ("basic/menu-band-783", "menu-band-783-pm"),
    ("basic/menu-band-right-769", "menu-band-right-769-pm"),
    ("basic/menu-left", "menu-left-pm"),
    ("basic/menu-right", "menu-right-pm"),
    ("basic/menu-search-band-784", "menu-search-band-784-pm"),
    ("basic/menu-search-pane-782", "menu-search-pane-782-pm"),
    ("basic/basic-caption", "basic-caption"),
    ("basic/basic-close", "basic-close"),
    ("basic/basic-close-glyph", "basic-close-glyph"),
    ("basic/basic-frame-bottom", "basic-frame-bottom"),
    ("basic/basic-frame-left", "basic-frame-left"),
    ("basic/basic-frame-right", "basic-frame-right"),
    ("basic/sheet-icon-basic", "sheet-icon-basic"),
    ("sheet-icon", "sheet-icon"),
];

/// Widths of some masters, from the delivery's list, four times the 1x width the core lays them at.
const WIDTHS: &[(&str, usize, usize)] = &[
    ("aero-show-desktop", 60, 15),
    ("clock-box-1060", 220, 55),
    ("lang-button-1046", 52, 13),
    ("page-arrows", 68, 17),
    ("tray-arrow-96", 84, 21),
    ("tray-box-1061", 124, 31),
    ("stack-edge", 32, 8),
    ("task-progress-green", 168, 42),
    ("task-button", 240, 60),
];

#[test]
fn each_master_is_four_times_its_1x_picture() {
    for &(master, onex) in PAIRS {
        let (big, small) = (bytes(&format!("seven4/{master}")), bytes(&format!("seven/{onex}")));
        assert_eq!(big.len(), 16 * small.len(), "{master} against seven/{onex}");
    }
    for &(master, w4, w1) in WIDTHS {
        assert_eq!(w4, 4 * w1, "{master}");
        let rows = bytes(&format!("seven4/{master}")).len() / (4 * w4);
        assert_eq!(rows % 4, 0, "{master}: {rows} rows, four times a whole number");
        assert_eq!(rows * w4 * 4, bytes(&format!("seven4/{master}")).len(), "{master}");
    }
    // The coverage masks: the size of the material they go with.
    for (mask, material) in [("menu-left-811-mask", "menu-left-811"), ("menu-right-808-mask", "menu-right-808"), ("menu-search-pane-812-mask", "menu-search-pane-812"), ("preview-frame-mask", "preview-frame-1032")] {
        assert_eq!(bytes(&format!("seven4/{mask}")).len(), bytes(&format!("seven4/{material}")).len(), "{mask}");
    }
    // The new layouts: the DWM frame 79x80 at 1x, eight bytes a pixel at 4x (four at 1x); Peek's
    // 79x160, four bytes a pixel at 4x (three at 1x); the band 118 rows, one byte.
    assert_eq!(bytes("seven4/dwm-frame-96").len(), 316 * 320 * 8);
    assert_eq!(bytes("seven/dwm-frame-96").len(), 79 * 80 * 4);
    assert_eq!(bytes("seven4/peek-sheet").len(), 316 * 640 * 4);
    assert_eq!(bytes("seven/peek-sheet").len(), 79 * 160 * 3);
    assert_eq!(bytes("seven4/dwm-band-43").len(), 472);
    // The bar's own: 160 rows (the 40-row bar), the zone and the middle one column wide, the fade
    // 39 columns of 1x and a guard column; the search band's right end 21x54 at 1x.
    assert_eq!(bytes("seven4/bar-zone").len(), 160 * 4);
    assert_eq!(bytes("seven4/bar-center").len(), 160 * 4);
    assert_eq!(bytes("seven4/bar-fade").len(), (4 * 39 + 1) * 160 * 4);
    assert_eq!(bytes("seven4/menu-search-band-right").len(), 84 * 216 * 4);
    // The orb: eight times the 100% orb's 60x45, three frames.
    assert_eq!(bytes("seven4/orb").len(), 3 * (8 * 60) * (8 * 45) * 4);
    // Basic's three with no 1x picture yet: the search band's right end 21x54, its continuation
    // 27x31, the dark Shut down glyph 6x9.
    assert_eq!(bytes("seven4/basic/menu-search-band-right-basic").len(), 84 * 216 * 4);
    assert_eq!(bytes("seven4/basic/menu-search-continuation").len(), 108 * 124 * 4);
    assert_eq!(bytes("seven4/basic/menu-search-shutdown-glyph").len(), 24 * 36 * 4);
}

#[test]
fn explorer_pickers_have_detail_inside_the_old_pixels() {
    for (name, frames) in [("folder-commands", 4..13), ("folder-organize", 3..4), ("folder-items", 7..8)] {
        let strip = bytes(&format!("seven4/{name}"));
        for frame in frames {
            let pixels = &strip[frame * 64 * 64 * 4..][..64 * 64 * 4];
            let rgba = pixels.as_chunks::<4>().0;
            let repeated = rgba.iter().enumerate().all(|(i, pixel)| {
                let (x, y) = (i % 64, i / 64);
                let top_left = (y / 4 * 4) * 64 + x / 4 * 4;
                *pixel == rgba[top_left]
            });
            assert!(!repeated, "{name} frame {frame} repeats every pixel in a 4 by 4 block");
        }
    }
}

#[test]
fn the_masters_live_in_the_art_file_only() {
    let all: Vec<_> = entries().filter(|e| e.what.starts_with("seven4/")).collect();
    // 144 of the Aero delivery, 18 of the Basic one, 7 of the dialogs' 28 (2026-12-16: the 21 that
    // nothing draws yet stay in the hand-off folder).
    // Explorer's caption, navigation row and file icons, then its command bar and navigation pane.
    // Five separate 16/32 px program designs. Small Explorer shares Libraries.
    assert_eq!(all.len(), 169 + 17 + 7 + 3 + 5);
    assert_eq!(all.iter().filter(|e| e.what.starts_with("seven4/basic/")).count(), 17);
    let dialogs: Vec<_> = all.iter().filter(|e| e.what.starts_with("seven4/dialogs/")).collect();
    assert_eq!(dialogs.len(), 7);
    let dialog_bytes: usize = dialogs.iter().map(|e| if let Art::Bytes(b) = e.art { b.len() } else { 0 }).sum();
    for e in &all {
        assert!(in_file(e.what), "{}", e.what);
        assert_eq!(e.looks, &[Look::Win7], "{}", e.what);
    }
    let total: usize = all.iter().map(|e| if let Art::Bytes(b) = e.art { b.len() } else { 0 }).sum();
    let program_art = (2 * 64 * 64 + 3 * 128 * 128) * 4;
    assert_eq!(total, 16_469_912 + 2_516_736 + dialog_bytes + 3_023_552 + 347_520 + 605_440 + program_art);
}
