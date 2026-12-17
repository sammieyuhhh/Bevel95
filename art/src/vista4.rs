//! The Windows Vista Basic masters (2026-12-15): Bevel95's own large pictures for the Vista style
//! above size 1, drawn new for Bevel95 from Windows Vista's 100% (96 DPI) pictures, each four times
//! its 1x picture (the orb eight times), not cut from Windows. Brought in by
//! `tools/dev/vista-kit.ps1`, which checks every file's byte count and SHA-256 against the
//! delivery's list before writing anything; the private list of each one is
//! `private/art-inventory.md`. Kept in the shared art file only (`IN_FILE`'s `vista4/`), never
//! inside a program.
//!
//! Every picture is RGBA8 with the colour already multiplied by alpha (premultiplied), top-down rows,
//! no header; the states of a picture stacked vertically in its 1x picture's order (the battery: 43
//! cells side by side). `vista4/orb`: 480x1104, three 480x368 frames (resting, under the pointer,
//! pressed or open), 8x the 60x46 drawing of the orb whose top 8 rows stand above the bar.
//!
//! Where Vista's 100% picture is byte for byte Windows 7's (the popup's border, face, gutter, check,
//! arrow and window commands; the scroll bar; the search box and All Programs' and Back's arrows),
//! the 7 style's masters (`seven4/`) are drawn from, as the delivery suggests: they are the same
//! pictures.

use crate::{Art, Depth, Entry, Look};

const VISTA: &[Look] = &[Look::Vista];

/// One master of the Vista style (True Color).
const fn v(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: VISTA, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

#[rustfmt::skip]
pub(crate) const ENTRIES: &[Entry] = &[
    // taskbar
    v("vista4/bar", include_bytes!("../assets/vista4/bar-400-pm.rgba")),
    v("vista4/task-button", include_bytes!("../assets/vista4/task-button-400-pm.rgba")),
    v("vista4/task-flash", include_bytes!("../assets/vista4/task-flash-400-pm.rgba")),
    v("vista4/quick-button", include_bytes!("../assets/vista4/quick-button-400-pm.rgba")),
    // bar-details
    v("vista4/page-arrows", include_bytes!("../assets/vista4/page-arrows-400-pm.rgba")),
    v("vista4/quick-chevron", include_bytes!("../assets/vista4/quick-chevron-400-pm.rgba")),
    v("vista4/quick-show-desktop", include_bytes!("../assets/vista4/quick-show-desktop-400-pm.rgba")),
    v("vista4/tray-arrow", include_bytes!("../assets/vista4/tray-arrow-400-pm.rgba")),
    v("vista4/tray-arrow-open", include_bytes!("../assets/vista4/tray-arrow-open-400-pm.rgba")),
    v("vista4/group-arrow", include_bytes!("../assets/vista4/group-arrow-400-pm.rgba")),
    // orb
    v("vista4/orb", include_bytes!("../assets/vista4/orb-full-800-pm.rgba")),
    // menu
    v("vista4/sm-left-708", include_bytes!("../assets/vista4/sm-left-708-400-pm.rgba")),
    v("vista4/sm-all-programs-696", include_bytes!("../assets/vista4/sm-all-programs-696-400-pm.rgba")),
    v("vista4/sm-right-706", include_bytes!("../assets/vista4/sm-right-706-400-pm.rgba")),
    v("vista4/sm-line-711", include_bytes!("../assets/vista4/sm-line-711-400-pm.rgba")),
    v("vista4/sm-separator-707", include_bytes!("../assets/vista4/sm-separator-707-400-pm.rgba")),
    // controls
    v("vista4/sm-hot-567", include_bytes!("../assets/vista4/sm-hot-567-400-pm.rgba")),
    v("vista4/sm-all-programs-hot-697", include_bytes!("../assets/vista4/sm-all-programs-hot-697-400-pm.rgba")),
    v("vista4/sm-search-glass", include_bytes!("../assets/vista4/sm-search-glass-400-pm.rgba")),
    // labels
    v("vista4/sm-search-hint", include_bytes!("../assets/vista4/sm-search-hint-400-pm.rgba")),
    v("vista4/sm-word-all-programs", include_bytes!("../assets/vista4/sm-word-all-programs-400-pm.rgba")),
    v("vista4/sm-word-back", include_bytes!("../assets/vista4/sm-word-back-400-pm.rgba")),
    v("vista4/sm-recent-arrow", include_bytes!("../assets/vista4/sm-recent-arrow-400-pm.rgba")),
    // tile
    v("vista4/sm-user-tile", include_bytes!("../assets/vista4/sm-user-tile-400-pm.rgba")),
    // power
    v("vista4/sm-power", include_bytes!("../assets/vista4/sm-power-400-pm.rgba")),
    v("vista4/sm-lock", include_bytes!("../assets/vista4/sm-lock-400-pm.rgba")),
    v("vista4/sm-split-712", include_bytes!("../assets/vista4/sm-split-712-400-pm.rgba")),
    v("vista4/sm-split-glyph-713", include_bytes!("../assets/vista4/sm-split-glyph-713-400-pm.rgba")),
    // popup
    v("vista4/menu-hot", include_bytes!("../assets/vista4/menu-hot-400-pm.rgba")),
    v("vista4/menu-check-back", include_bytes!("../assets/vista4/menu-check-back-400-pm.rgba")),
    v("vista4/group-list", include_bytes!("../assets/vista4/group-list-400-pm.rgba")),
    v("vista4/group-list-hot", include_bytes!("../assets/vista4/group-list-hot-400-pm.rgba")),
    v("vista4/tooltip", include_bytes!("../assets/vista4/tooltip-400-pm.rgba")),
    // the notification area's own pictures (Vista's, where the 100% style borrows Windows 7's)
    v("vista4/tray-speaker-0-16", include_bytes!("../assets/vista4/tray-speaker-0-16-400-pm.rgba")),
    v("vista4/tray-speaker-1-16", include_bytes!("../assets/vista4/tray-speaker-1-16-400-pm.rgba")),
    v("vista4/tray-speaker-2-16", include_bytes!("../assets/vista4/tray-speaker-2-16-400-pm.rgba")),
    v("vista4/tray-speaker-3-16", include_bytes!("../assets/vista4/tray-speaker-3-16-400-pm.rgba")),
    v("vista4/tray-speaker-muted-16", include_bytes!("../assets/vista4/tray-speaker-muted-16-400-pm.rgba")),
    v("vista4/tray-speaker-unavailable-16", include_bytes!("../assets/vista4/tray-speaker-unavailable-16-400-pm.rgba")),
    v("vista4/tray-net-off", include_bytes!("../assets/vista4/tray-net-off-400-pm.rgba")),
    v("vista4/tray-net-local", include_bytes!("../assets/vista4/tray-net-local-400-pm.rgba")),
    v("vista4/tray-net-internet", include_bytes!("../assets/vista4/tray-net-internet-400-pm.rgba")),
    v("vista4/tray-net-limited", include_bytes!("../assets/vista4/tray-net-limited-400-pm.rgba")),
    v("vista4/tray-battery-16", include_bytes!("../assets/vista4/tray-battery-vista-16-400-pm.rgba")),
    // The dialog masters of 2026-12-16 (`tools/dev/dialogs-kit.ps1`), imported for Vista's windows to come.
    v("vista4/dialogs/V-banner", include_bytes!("../assets/vista4/dialogs/V-banner-400-pm.rgba")),
    v("vista4/dialogs/V-clock-face", include_bytes!("../assets/vista4/dialogs/V-clock-face-400-pm.rgba")),
    v("vista4/dialogs/V-clock-face-small", include_bytes!("../assets/vista4/dialogs/V-clock-face-small-400-pm.rgba")),
    v("vista4/dialogs/V-clock-glass", include_bytes!("../assets/vista4/dialogs/V-clock-glass-400-pm.rgba")),
    v("vista4/dialogs/V-clock-glass-small", include_bytes!("../assets/vista4/dialogs/V-clock-glass-small-400-pm.rgba")),
    v("vista4/dialogs/V-clock-hands", include_bytes!("../assets/vista4/dialogs/V-clock-hands-400-pm.rgba")),
    v("vista4/dialogs/V-close", include_bytes!("../assets/vista4/dialogs/V-close-400-pm.rgba")),
    v("vista4/dialogs/V-combo", include_bytes!("../assets/vista4/dialogs/V-combo-400-pm.rgba")),
    v("vista4/dialogs/V-combo-button", include_bytes!("../assets/vista4/dialogs/V-combo-button-400-pm.rgba")),
    v("vista4/dialogs/V-combo-dropbutton", include_bytes!("../assets/vista4/dialogs/V-combo-dropbutton-400-pm.rgba")),
    v("vista4/dialogs/V-explorer-tree-glyphs", include_bytes!("../assets/vista4/dialogs/V-explorer-tree-glyphs-400-pm.rgba")),
    v("vista4/dialogs/V-list-selected", include_bytes!("../assets/vista4/dialogs/V-list-selected-400-pm.rgba")),
    v("vista4/dialogs/V-max", include_bytes!("../assets/vista4/dialogs/V-max-400-pm.rgba")),
    v("vista4/dialogs/V-notification-preview-bg", include_bytes!("../assets/vista4/dialogs/V-notification-preview-bg-400-pm.rgba")),
    v("vista4/dialogs/V-notification-preview-icons", include_bytes!("../assets/vista4/dialogs/V-notification-preview-icons-400-pm.rgba")),
    v("vista4/dialogs/V-push", include_bytes!("../assets/vista4/dialogs/V-push-400-pm.rgba")),
    v("vista4/dialogs/V-search-clear", include_bytes!("../assets/vista4/dialogs/V-search-clear-400-pm.rgba")),
    v("vista4/dialogs/V-search-more-glass", include_bytes!("../assets/vista4/dialogs/V-search-more-glass-400-pm.rgba")),
    v("vista4/dialogs/V-taskbar-preview", include_bytes!("../assets/vista4/dialogs/V-taskbar-preview-400-pm.rgba")),
    v("vista4/dialogs/V-tree-glyphs", include_bytes!("../assets/vista4/dialogs/V-tree-glyphs-400-pm.rgba")),
];
