//! The Windows 7 Aero masters (2026-12-15): Bevel95's own large pictures for the 7 style above size
//! 1, drawn new for Bevel95 from Windows 7's 100% (96 DPI) pictures, each four times its 1x picture
//! (the orb eight times), not cut from Windows. Brought in by `tools/dev/seven-kit.ps1`, which checks
//! every file's byte count and SHA-256 against the delivery's list before writing anything; the
//! private list of each one is `private/art-inventory.md`. Kept in the shared art file only
//! (`IN_FILE`'s `seven4/`), never inside a program.
//!
//! Layouts (top-down rows, no header, no row padding):
//! - `-pm` pictures: RGBA8 with the colour already multiplied by alpha (premultiplied); the states
//!   of a picture stacked vertically in its 1x picture's order (the battery: 43 cells side by side).
//! - `seven4/orb`: 480x1080, three 480x360 frames (resting, under the pointer, pressed), 8x the
//!   100% orb's 60x45, the disc's centre at (240, 180) in each frame.
//! - `-mask`: coverage in alpha, the same size and place as the material it goes with.
//! - `seven4/dwm-band-43`, `seven4/dwm-glow-34`: one byte a pixel (a field of shares).
//! - `seven4/dwm-frame-96`: eight bytes a pixel (the DWM frame's coefficients); `seven4/peek-sheet`:
//!   four bytes a pixel (Peek's coefficients). Both new layouts that need their own readers.
//!
//! Left out on purpose: the delivery's four `-layout` sheets (an exact 400% layout Bevel95 no longer
//! has), the two `-transparent` glyphs, the network shield and the three standalone `.a` fields
//! that the DWM material already holds.

use crate::{Art, Depth, Entry, Look};

const SEVEN: &[Look] = &[Look::Win7];

/// One master of the 7 style (True Color).
const fn s(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: SEVEN, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    // The suffix is the size of the Windows 7 design, before display scaling.
    s("seven4/icon-explorer-32", include_bytes!("../assets/seven4/icon-explorer-32.rgba")),
    s("seven4/icon-notepad-16", include_bytes!("../assets/seven4/icon-notepad-16.rgba")),
    s("seven4/icon-notepad-32", include_bytes!("../assets/seven4/icon-notepad-32.rgba")),
    s("seven4/icon-media-player-16", include_bytes!("../assets/seven4/icon-media-player-16.rgba")),
    s("seven4/icon-media-player-32", include_bytes!("../assets/seven4/icon-media-player-32.rgba")),
    // bar-details
    s("seven4/aero-show-desktop", include_bytes!("../assets/seven4/aero-show-desktop-400-pm.rgba")),
    s("seven4/clock-box-1060", include_bytes!("../assets/seven4/clock-box-1060-400-pm.rgba")),
    s("seven4/lang-button-1046", include_bytes!("../assets/seven4/lang-button-1046-400-pm.rgba")),
    s("seven4/page-arrows", include_bytes!("../assets/seven4/page-arrows-400-pm.rgba")),
    s("seven4/tray-arrow-96", include_bytes!("../assets/seven4/tray-arrow-96-400-pm.rgba")),
    s("seven4/tray-arrow-open-96", include_bytes!("../assets/seven4/tray-arrow-open-96-400-pm.rgba")),
    s("seven4/tray-box-1061", include_bytes!("../assets/seven4/tray-box-1061-400-pm.rgba")),
    // bar-stacks
    s("seven4/stack-edge", include_bytes!("../assets/seven4/stack-edge-400-pm.rgba")),
    s("seven4/stack-edge-front", include_bytes!("../assets/seven4/stack-edge-front-400-pm.rgba")),
    s("seven4/task-progress-green", include_bytes!("../assets/seven4/task-progress-green-400-pm.rgba")),
    s("seven4/task-progress-marquee", include_bytes!("../assets/seven4/task-progress-marquee-400-pm.rgba")),
    s("seven4/task-progress-red", include_bytes!("../assets/seven4/task-progress-red-400-pm.rgba")),
    s("seven4/task-progress-yellow", include_bytes!("../assets/seven4/task-progress-yellow-400-pm.rgba")),
    // caption
    s("seven4/folder-basic-face", include_bytes!("../assets/seven4/folder-basic-face.rgba")),
    s("seven4/folder-basic-marks", include_bytes!("../assets/seven4/folder-basic-marks.rgba")),
    s("seven4/folder-aero-face", include_bytes!("../assets/seven4/folder-aero-face.rgba")),
    s("seven4/folder-aero-end", include_bytes!("../assets/seven4/folder-aero-end.rgba")),
    s("seven4/folder-aero-end-inactive", include_bytes!("../assets/seven4/folder-aero-end-inactive.rgba")),
    s("seven4/folder-minimize", include_bytes!("../assets/seven4/folder-minimize.rgba")),
    s("seven4/folder-maximize", include_bytes!("../assets/seven4/folder-maximize.rgba")),
    s("seven4/folder-restore", include_bytes!("../assets/seven4/folder-restore.rgba")),
    s("seven4/folder-items", include_bytes!("../assets/seven4/folder-items.rgba")),
    s("seven4/folder-aero-glow", include_bytes!("../assets/seven4/folder-aero-glow.rgba")),
    s("seven4/folder-back", include_bytes!("../assets/seven4/folder-back.rgba")),
    s("seven4/folder-forward", include_bytes!("../assets/seven4/folder-forward.rgba")),
    s("seven4/folder-well", include_bytes!("../assets/seven4/folder-well.rgba")),
    s("seven4/folder-search", include_bytes!("../assets/seven4/folder-search.rgba")),
    s("seven4/folder-field", include_bytes!("../assets/seven4/folder-field.rgba")),
    s("seven4/folder-refresh", include_bytes!("../assets/seven4/folder-refresh.rgba")),
    s("seven4/folder-arrows", include_bytes!("../assets/seven4/folder-arrows.rgba")),
    s("seven4/folder-band", include_bytes!("../assets/seven4/folder-band.rgba")),
    s("seven4/folder-menubar", include_bytes!("../assets/seven4/folder-menubar.rgba")),
    s("seven4/folder-command", include_bytes!("../assets/seven4/folder-command.rgba")),
    s("seven4/folder-commands", include_bytes!("../assets/seven4/folder-commands.rgba")),
    s("seven4/folder-command-arrow", include_bytes!("../assets/seven4/folder-command-arrow.rgba")),
    s("seven4/folder-organize", include_bytes!("../assets/seven4/folder-organize.rgba")),
    s("seven4/folder-slider", include_bytes!("../assets/seven4/folder-slider.rgba")),
    s("seven4/folder-tree-icons", include_bytes!("../assets/seven4/folder-tree-icons.rgba")),
    s("seven4/folder-tree-arrows", include_bytes!("../assets/seven4/folder-tree-arrows.rgba")),
    s("seven4/folder-tree-row", include_bytes!("../assets/seven4/folder-tree-row.rgba")),
    s("seven4/dwm-close", include_bytes!("../assets/seven4/dwm-close-400-pm.rgba")),
    s("seven4/dwm-close-glow", include_bytes!("../assets/seven4/dwm-close-glow-400-pm.rgba")),
    s("seven4/dwm-close-glyph", include_bytes!("../assets/seven4/dwm-close-glyph-400-pm.rgba")),
    s("seven4/dwm-close-inactive", include_bytes!("../assets/seven4/dwm-close-inactive-400-pm.rgba")),
    // checks
    s("seven4/aero-check-box", include_bytes!("../assets/seven4/aero-check-box-400-pm.rgba")),
    s("seven4/aero-radio-button", include_bytes!("../assets/seven4/aero-radio-button-400-pm.rgba")),
    // dialog
    s("seven4/aero-combo-readonly", include_bytes!("../assets/seven4/aero-combo-readonly-400-pm.rgba")),
    s("seven4/aero-group-box", include_bytes!("../assets/seven4/aero-group-box-400-pm.rgba")),
    s("seven4/aero-push-button", include_bytes!("../assets/seven4/aero-push-button-400-pm.rgba")),
    s("seven4/aero-tab-item", include_bytes!("../assets/seven4/aero-tab-item-400-pm.rgba")),
    // flyouts
    s("seven4/net-refresh-16", include_bytes!("../assets/seven4/net-refresh-16-400-pm.rgba")),
    s("seven4/net-refresh-box-96", include_bytes!("../assets/seven4/net-refresh-box-96-400-pm.rgba")),
    s("seven4/vol-device-box-96", include_bytes!("../assets/seven4/vol-device-box-96-400-pm.rgba")),
    s("seven4/vol-mute-box-96", include_bytes!("../assets/seven4/vol-mute-box-96-400-pm.rgba")),
    s("seven4/vol-thumb-96", include_bytes!("../assets/seven4/vol-thumb-96-400-pm.rgba")),
    s("seven4/vol-wedge-96", include_bytes!("../assets/seven4/vol-wedge-96-400-pm.rgba")),
    s("seven4/wifi-button-2-96", include_bytes!("../assets/seven4/wifi-button-2-96-400-pm.rgba")),
    s("seven4/wifi-button-3-96", include_bytes!("../assets/seven4/wifi-button-3-96-400-pm.rgba")),
    s("seven4/wifi-button-5-96", include_bytes!("../assets/seven4/wifi-button-5-96-400-pm.rgba")),
    s("seven4/wifi-check-1-13", include_bytes!("../assets/seven4/wifi-check-1-13-400-pm.rgba")),
    s("seven4/wifi-check-2-13", include_bytes!("../assets/seven4/wifi-check-2-13-400-pm.rgba")),
    s("seven4/wifi-check-3-13", include_bytes!("../assets/seven4/wifi-check-3-13-400-pm.rgba")),
    s("seven4/wifi-check-5-13", include_bytes!("../assets/seven4/wifi-check-5-13-400-pm.rgba")),
    s("seven4/wifi-check-6-13", include_bytes!("../assets/seven4/wifi-check-6-13-400-pm.rgba")),
    s("seven4/wifi-check-7-13", include_bytes!("../assets/seven4/wifi-check-7-13-400-pm.rgba")),
    s("seven4/wifi-expando-15", include_bytes!("../assets/seven4/wifi-expando-15-400-pm.rgba")),
    s("seven4/wifi-expando-8-1-15", include_bytes!("../assets/seven4/wifi-expando-8-1-15-400-pm.rgba")),
    s("seven4/wifi-expando-8-2-15", include_bytes!("../assets/seven4/wifi-expando-8-2-15-400-pm.rgba")),
    s("seven4/wifi-expando-8-3-15", include_bytes!("../assets/seven4/wifi-expando-8-3-15-400-pm.rgba")),
    s("seven4/wifi-expando-9-2-15", include_bytes!("../assets/seven4/wifi-expando-9-2-15-400-pm.rgba")),
    s("seven4/wifi-expando-9-3-15", include_bytes!("../assets/seven4/wifi-expando-9-3-15-400-pm.rgba")),
    s("seven4/wifi-item-2", include_bytes!("../assets/seven4/wifi-item-2-400-pm.rgba")),
    s("seven4/wifi-item-3", include_bytes!("../assets/seven4/wifi-item-3-400-pm.rgba")),
    s("seven4/wifi-item-6", include_bytes!("../assets/seven4/wifi-item-6-400-pm.rgba")),
    // glass-frames
    s("seven4/dwm-band-43", include_bytes!("../assets/seven4/dwm-band-43-400.a")),
    s("seven4/dwm-frame-96", include_bytes!("../assets/seven4/dwm-frame-96-400.bin")),
    s("seven4/dwm-glow-34", include_bytes!("../assets/seven4/dwm-glow-34-400.a")),
    s("seven4/peek-sheet", include_bytes!("../assets/seven4/peek-sheet-400.gaf")),
    // menu
    s("seven4/menu-all-programs-806", include_bytes!("../assets/seven4/menu-all-programs-806-400-pm.rgba")),
    s("seven4/menu-band-813", include_bytes!("../assets/seven4/menu-band-813-400-pm.rgba")),
    s("seven4/menu-band-right-804", include_bytes!("../assets/seven4/menu-band-right-804-400-pm.rgba")),
    s("seven4/menu-left-811", include_bytes!("../assets/seven4/menu-left-811-400-pm.rgba")),
    s("seven4/menu-left-811-mask", include_bytes!("../assets/seven4/menu-left-811-mask-400-pm.rgba")),
    s("seven4/menu-line-816", include_bytes!("../assets/seven4/menu-line-816-400-pm.rgba")),
    s("seven4/menu-right-808", include_bytes!("../assets/seven4/menu-right-808-400-pm.rgba")),
    s("seven4/menu-right-808-mask", include_bytes!("../assets/seven4/menu-right-808-mask-400-pm.rgba")),
    s("seven4/menu-search-band-814", include_bytes!("../assets/seven4/menu-search-band-814-400-pm.rgba")),
    s("seven4/menu-search-band-right", include_bytes!("../assets/seven4/menu-search-band-right-400-pm.rgba")),
    s("seven4/menu-search-pane-812", include_bytes!("../assets/seven4/menu-search-pane-812-400-pm.rgba")),
    s("seven4/menu-search-pane-812-mask", include_bytes!("../assets/seven4/menu-search-pane-812-mask-400-pm.rgba")),
    s("seven4/menu-separator-810", include_bytes!("../assets/seven4/menu-separator-810-400-pm.rgba")),
    // menu-controls
    s("seven4/menu-all-programs-hot-756", include_bytes!("../assets/seven4/menu-all-programs-hot-756-400-pm.rgba")),
    s("seven4/menu-list-hot-603", include_bytes!("../assets/seven4/menu-list-hot-603-400-pm.rgba")),
    s("seven4/menu-right-hot", include_bytes!("../assets/seven4/menu-right-hot-400-pm.rgba")),
    s("seven4/menu-row-hot-795", include_bytes!("../assets/seven4/menu-row-hot-795-400-pm.rgba")),
    s("seven4/menu-search-box-864", include_bytes!("../assets/seven4/menu-search-box-864-400-pm.rgba")),
    s("seven4/menu-search-more", include_bytes!("../assets/seven4/menu-search-more-400-pm.rgba")),
    s("seven4/menu-search-selected-601", include_bytes!("../assets/seven4/menu-search-selected-601-400-pm.rgba")),
    s("seven4/menu-shutdown-787", include_bytes!("../assets/seven4/menu-shutdown-787-400-pm.rgba")),
    s("seven4/menu-shutdown-arrow-767", include_bytes!("../assets/seven4/menu-shutdown-arrow-767-400-pm.rgba")),
    // menu-glyphs
    s("seven4/jump-close-16", include_bytes!("../assets/seven4/jump-close-16-400-pm.rgba")),
    s("seven4/jump-pin-16", include_bytes!("../assets/seven4/jump-pin-16-400-pm.rgba")),
    s("seven4/jump-unpin-16", include_bytes!("../assets/seven4/jump-unpin-16-400-pm.rgba")),
    s("seven4/menu-all-programs-arrow-96", include_bytes!("../assets/seven4/menu-all-programs-arrow-96-400-pm.rgba")),
    s("seven4/menu-back-arrow-96", include_bytes!("../assets/seven4/menu-back-arrow-96-400-pm.rgba")),
    s("seven4/menu-search-clear-4", include_bytes!("../assets/seven4/menu-search-clear-4-400-pm.rgba")),
    s("seven4/menu-search-glass-4", include_bytes!("../assets/seven4/menu-search-glass-4-400-pm.rgba")),
    s("seven4/menu-shutdown-glyph-96", include_bytes!("../assets/seven4/menu-shutdown-glyph-96-400-pm.rgba")),
    s("seven4/menu-submenu-arrow-96", include_bytes!("../assets/seven4/menu-submenu-arrow-96-400-pm.rgba")),
    // menus-popup
    s("seven4/jump-face-779", include_bytes!("../assets/seven4/jump-face-779-400-pm.rgba")),
    s("seven4/popup-arrow-982", include_bytes!("../assets/seven4/popup-arrow-982-400-pm.rgba")),
    s("seven4/popup-background-974", include_bytes!("../assets/seven4/popup-background-974-400-pm.rgba")),
    s("seven4/popup-border-975", include_bytes!("../assets/seven4/popup-border-975-400-pm.rgba")),
    s("seven4/popup-check-96", include_bytes!("../assets/seven4/popup-check-96-400-pm.rgba")),
    s("seven4/popup-check-back-978", include_bytes!("../assets/seven4/popup-check-back-978-400-pm.rgba")),
    s("seven4/popup-close-983", include_bytes!("../assets/seven4/popup-close-983-400-pm.rgba")),
    s("seven4/popup-gutter-979", include_bytes!("../assets/seven4/popup-gutter-979-400-pm.rgba")),
    s("seven4/popup-item-980", include_bytes!("../assets/seven4/popup-item-980-400-pm.rgba")),
    s("seven4/popup-maximize-984", include_bytes!("../assets/seven4/popup-maximize-984-400-pm.rgba")),
    s("seven4/popup-minimize-985", include_bytes!("../assets/seven4/popup-minimize-985-400-pm.rgba")),
    s("seven4/popup-restore-986", include_bytes!("../assets/seven4/popup-restore-986-400-pm.rgba")),
    s("seven4/popup-separator-981", include_bytes!("../assets/seven4/popup-separator-981-400-pm.rgba")),
    s("seven4/tooltip-881", include_bytes!("../assets/seven4/tooltip-881-400-pm.rgba")),
    // network-symbols
    s("seven4/wifi-signal-0-24", include_bytes!("../assets/seven4/wifi-signal-0-24-400-pm.rgba")),
    s("seven4/wifi-signal-1-24", include_bytes!("../assets/seven4/wifi-signal-1-24-400-pm.rgba")),
    s("seven4/wifi-signal-2-24", include_bytes!("../assets/seven4/wifi-signal-2-24-400-pm.rgba")),
    s("seven4/wifi-signal-3-24", include_bytes!("../assets/seven4/wifi-signal-3-24-400-pm.rgba")),
    s("seven4/wifi-signal-4-24", include_bytes!("../assets/seven4/wifi-signal-4-24-400-pm.rgba")),
    s("seven4/wifi-signal-5-24", include_bytes!("../assets/seven4/wifi-signal-5-24-400-pm.rgba")),
    s("seven4/wifi-signal-open-0-24", include_bytes!("../assets/seven4/wifi-signal-open-0-24-400-pm.rgba")),
    s("seven4/wifi-signal-open-1-24", include_bytes!("../assets/seven4/wifi-signal-open-1-24-400-pm.rgba")),
    s("seven4/wifi-signal-open-2-24", include_bytes!("../assets/seven4/wifi-signal-open-2-24-400-pm.rgba")),
    s("seven4/wifi-signal-open-3-24", include_bytes!("../assets/seven4/wifi-signal-open-3-24-400-pm.rgba")),
    s("seven4/wifi-signal-open-4-24", include_bytes!("../assets/seven4/wifi-signal-open-4-24-400-pm.rgba")),
    s("seven4/wifi-signal-open-5-24", include_bytes!("../assets/seven4/wifi-signal-open-5-24-400-pm.rgba")),
    // orb
    s("seven4/orb", include_bytes!("../assets/seven4/orb-800-pm.rgba")),
    // preview
    s("seven4/preview-border-1035", include_bytes!("../assets/seven4/preview-border-1035-400-pm.rgba")),
    s("seven4/preview-close-966", include_bytes!("../assets/seven4/preview-close-966-400-pm.rgba")),
    s("seven4/preview-close-glyph-96", include_bytes!("../assets/seven4/preview-close-glyph-96-400-pm.rgba")),
    s("seven4/preview-frame-1032", include_bytes!("../assets/seven4/preview-frame-1032-400-pm.rgba")),
    s("seven4/preview-frame-mask", include_bytes!("../assets/seven4/preview-frame-mask-400-pm.rgba")),
    s("seven4/preview-shadow-1033", include_bytes!("../assets/seven4/preview-shadow-1033-400-pm.rgba")),
    s("seven4/stack-list-1045", include_bytes!("../assets/seven4/stack-list-1045-400-pm.rgba")),
    s("seven4/stack-list-hot-1034", include_bytes!("../assets/seven4/stack-list-hot-1034-400-pm.rgba")),
    // scroll
    s("seven4/scroll-button-717", include_bytes!("../assets/seven4/scroll-button-717-400-pm.rgba")),
    s("seven4/scroll-glyph-13", include_bytes!("../assets/seven4/scroll-glyph-13-400-pm.rgba")),
    s("seven4/scroll-gripper-96", include_bytes!("../assets/seven4/scroll-gripper-96-400-pm.rgba")),
    s("seven4/scroll-thumb-733", include_bytes!("../assets/seven4/scroll-thumb-733-400-pm.rgba")),
    s("seven4/scroll-track-728", include_bytes!("../assets/seven4/scroll-track-728-400-pm.rgba")),
    // taskbar
    s("seven4/bar-center", include_bytes!("../assets/seven4/bar-center-400-pm.rgba")),
    s("seven4/bar-fade", include_bytes!("../assets/seven4/bar-fade-400-pm.rgba")),
    s("seven4/bar-zone", include_bytes!("../assets/seven4/bar-zone-400-pm.rgba")),
    s("seven4/task-button", include_bytes!("../assets/seven4/task-button-400-pm.rgba")),
    // tile
    s("seven4/menu-tile-64", include_bytes!("../assets/seven4/menu-tile-64-400-pm.rgba")),
    // tray-icons
    s("seven4/tray-battery-16", include_bytes!("../assets/seven4/tray-battery-16-400-pm.rgba")),
    s("seven4/tray-net-wired-16", include_bytes!("../assets/seven4/tray-net-wired-16-400-pm.rgba")),
    s("seven4/tray-net-wired-off-16", include_bytes!("../assets/seven4/tray-net-wired-off-16-400-pm.rgba")),
    s("seven4/tray-net-wireless-0-16", include_bytes!("../assets/seven4/tray-net-wireless-0-16-400-pm.rgba")),
    s("seven4/tray-net-wireless-1-16", include_bytes!("../assets/seven4/tray-net-wireless-1-16-400-pm.rgba")),
    s("seven4/tray-net-wireless-16", include_bytes!("../assets/seven4/tray-net-wireless-16-400-pm.rgba")),
    s("seven4/tray-net-wireless-2-16", include_bytes!("../assets/seven4/tray-net-wireless-2-16-400-pm.rgba")),
    s("seven4/tray-net-wireless-3-16", include_bytes!("../assets/seven4/tray-net-wireless-3-16-400-pm.rgba")),
    s("seven4/tray-net-wireless-4-16", include_bytes!("../assets/seven4/tray-net-wireless-4-16-400-pm.rgba")),
    s("seven4/tray-net-wireless-off-16", include_bytes!("../assets/seven4/tray-net-wireless-off-16-400-pm.rgba")),
    s("seven4/tray-speaker-0-16", include_bytes!("../assets/seven4/tray-speaker-0-16-400-pm.rgba")),
    s("seven4/tray-speaker-1-16", include_bytes!("../assets/seven4/tray-speaker-1-16-400-pm.rgba")),
    s("seven4/tray-speaker-2-16", include_bytes!("../assets/seven4/tray-speaker-2-16-400-pm.rgba")),
    s("seven4/tray-speaker-3-16", include_bytes!("../assets/seven4/tray-speaker-3-16-400-pm.rgba")),
    s("seven4/tray-speaker-muted-16", include_bytes!("../assets/seven4/tray-speaker-muted-16-400-pm.rgba")),
    // volume-symbols
    s("seven4/vol-muted-16", include_bytes!("../assets/seven4/vol-muted-16-400-pm.rgba")),
    s("seven4/vol-speaker-16", include_bytes!("../assets/seven4/vol-speaker-16-400-pm.rgba")),
    // Windows 7 Basic's own (its delivery's smaller import, 2026-12-15), apart from Aero's in
    // `seven4/basic/` (both deliveries have a bar-zone and a bar-fade, different pictures; the Basic
    // bar's zones, fades, Show desktop, arrow and orb are Aero's masters over Basic's opaque body, so
    // its own of those are not taken). The Start menu (10) and the window kit (7) for later stages.
    s("seven4/basic/menu-all-programs-771", include_bytes!("../assets/seven4/basic/menu-all-programs-771-400-pm.rgba")),
    s("seven4/basic/menu-band-783", include_bytes!("../assets/seven4/basic/menu-band-783-400-pm.rgba")),
    s("seven4/basic/menu-band-right-769", include_bytes!("../assets/seven4/basic/menu-band-right-769-400-pm.rgba")),
    s("seven4/basic/menu-left", include_bytes!("../assets/seven4/basic/menu-left-400-pm.rgba")),
    s("seven4/basic/menu-right", include_bytes!("../assets/seven4/basic/menu-right-400-pm.rgba")),
    s("seven4/basic/menu-search-band-784", include_bytes!("../assets/seven4/basic/menu-search-band-784-400-pm.rgba")),
    s("seven4/basic/menu-search-band-right-basic", include_bytes!("../assets/seven4/basic/menu-search-band-right-basic-400-pm.rgba")),
    s("seven4/basic/menu-search-continuation", include_bytes!("../assets/seven4/basic/menu-search-continuation-400-pm.rgba")),
    s("seven4/basic/menu-search-pane-782", include_bytes!("../assets/seven4/basic/menu-search-pane-782-400-pm.rgba")),
    s("seven4/basic/menu-search-shutdown-glyph", include_bytes!("../assets/seven4/basic/menu-search-shutdown-glyph-400-pm.rgba")),
    s("seven4/basic/basic-caption", include_bytes!("../assets/seven4/basic/basic-caption-400-pm.rgba")),
    s("seven4/basic/basic-close", include_bytes!("../assets/seven4/basic/basic-close-400-pm.rgba")),
    s("seven4/basic/basic-close-glyph", include_bytes!("../assets/seven4/basic/basic-close-glyph-400-pm.rgba")),
    s("seven4/basic/basic-frame-bottom", include_bytes!("../assets/seven4/basic/basic-frame-bottom-400-pm.rgba")),
    s("seven4/basic/basic-frame-left", include_bytes!("../assets/seven4/basic/basic-frame-left-400-pm.rgba")),
    s("seven4/basic/basic-frame-right", include_bytes!("../assets/seven4/basic/basic-frame-right-400-pm.rgba")),
    s("seven4/basic/sheet-icon-basic", include_bytes!("../assets/seven4/basic/sheet-icon-basic-400-pm.rgba")),
    // The Aero property sheet's icon (delivered with Basic's, the one Aero master missing).
    s("seven4/sheet-icon", include_bytes!("../assets/seven4/basic/sheet-icon-400-pm.rgba")),
    // The dialog masters of 2026-12-16 (`tools/dev/dialogs-kit.ps1`): Run's and Shut Down's pictures, the clock,
    // the edit and list borders. Only the masters something draws (2026-12-16: the 21 others, the
    // calendar, the small dials, the hands, the spin and combo parts, the caption glyphs, the tree glyphs,
    // the list selection and Run's caption icons, stay in the hand-off folder until their windows use them).
    s("seven4/dialogs/7-banner", include_bytes!("../assets/seven4/dialogs/7-banner-400-pm.rgba")),
    s("seven4/dialogs/7-clock-face", include_bytes!("../assets/seven4/dialogs/7-clock-face-400-pm.rgba")),
    s("seven4/dialogs/7-clock-glass", include_bytes!("../assets/seven4/dialogs/7-clock-glass-400-pm.rgba")),
    s("seven4/dialogs/7-edit-border", include_bytes!("../assets/seven4/dialogs/7-edit-border-400-pm.rgba")),
    s("seven4/dialogs/7-listbox-border", include_bytes!("../assets/seven4/dialogs/7-listbox-border-400-pm.rgba")),
    s("seven4/dialogs/7-run-icon", include_bytes!("../assets/seven4/dialogs/7-run-icon-400-pm.rgba")),
    s("seven4/dialogs/7-shutdown-icon", include_bytes!("../assets/seven4/dialogs/7-shutdown-icon-400-pm.rgba")),
];
