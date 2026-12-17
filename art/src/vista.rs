//! Windows Vista Basic's taskbar pictures (used by `core::vista`), all from the Reference PC made
//! from the person's own disc (Windows Vista Home Premium, first release, the Windows Vista Basic
//! theme; 2026-12-09). Two kinds:
//!
//! - **Windows' own pictures**, taken as data from the PC's `aero.msstyles` (names ending `-pm`):
//!   **premultiplied**, as Windows stores them (drawn with `dst = src + dst * (255 - a) / 255`).
//! - **Cuts from the PC's captures** (opaque) where the theme's picture is not known: the page
//!   arrows of a full bar and Quick Launch's chevron, over the bar, which is the same in every
//!   column, so the cut holds anywhere on it.
//!
//! The cutting tool is `core/tests/vista_pc.rs` (`cut_vista_art`); the private list of where each
//! one came from is `private/art-inventory.md`.

use crate::{Art, Depth, Entry, Look};

const VISTA: &[Look] = &[Look::Vista];

/// One entry of Windows Vista's (True Color).
const fn vista(what: &'static str, bytes: &'static [u8]) -> Entry {
    Entry { what, looks: VISTA, depth: Depth::TrueColor, art: Art::Bytes(bytes) }
}

pub(crate) const ENTRIES: &[Entry] = &[
    // 1x30 (TaskBar part 1, picture 737): the bar, repeated across.
    vista("vista/bar", include_bytes!("../assets/vista/bar.rgba")),
    // 60x90: the orb's part inside the bar, 3 states of 30 (normal, under the pointer, pressed: also
    // while the Start menu is open), cut from the captures (the theme's picture 872 laid over the bar
    // differs in its see-through edge: Windows draws the orb as a window of its own).
    vista("vista/orb", include_bytes!("../assets/vista/orb.rgba")),
    // 60x24 premultiplied (StartBottom::Button at 96 DPI, picture 872: 3 states of 46, laid 8 rows
    // above the bar): each state's top 8 rows, the orb standing out above the bar.
    vista("vista/orb-top-pm", include_bytes!("../assets/vista/orb-top-pm.rgba")),
    // 134x174 premultiplied (TaskBand::Toolbar part 1, picture 897): the task button, 6 states of 29:
    // normal, under the pointer, pressed, -, in front, in front under the pointer; sizing margins 5,
    // 5, 15, 13; its first and last columns see-through.
    vista("vista/task-button-pm", include_bytes!("../assets/vista/task-button-pm.rgba")),
    // 134x29 premultiplied (TaskBand part 2, picture 735): the flashing button.
    vista("vista/task-flash-pm", include_bytes!("../assets/vista/task-flash-pm.rgba")),
    // 19x60 premultiplied (TrayNotifyHoriz::Button at 96 DPI, picture 911, and its open state 914):
    // the arrow that shows the hidden notification icons, 3 states of 20 (normal, under the pointer,
    // pressed).
    vista("vista/tray-arrow-pm", include_bytes!("../assets/vista/tray-arrow-pm.rgba")),
    vista("vista/tray-arrow-open-pm", include_bytes!("../assets/vista/tray-arrow-open-pm.rgba")),
    // 13x174 premultiplied (TaskBar::Toolbar part 1, picture 903): Quick Launch's button, 6 states of
    // 29 (the first see-through); sizing margins 6, 6, 15, 13.
    vista("vista/quick-button-pm", include_bytes!("../assets/vista/quick-button-pm.rgba")),
    // 17x90: Quick Launch's chevron over the bar, 3 states of 30 (normal, under the pointer,
    // pressed), cut from the captures.
    vista("vista/quick-chevron", include_bytes!("../assets/vista/quick-chevron.rgba")),
    // 16x13: Quick Launch's Show desktop picture, its opaque rows (the rows and columns round it are
    // the bar's own), cut from the capture of the empty bar.
    vista("vista/quick-show-desktop", include_bytes!("../assets/vista/quick-show-desktop.rgba")),
    // 17x30: the page arrows of a full bar, cut from the capture.
    vista("vista/page-arrows", include_bytes!("../assets/vista/page-arrows.rgba")),
    // 53x49 premultiplied (TaskBandGroupMenu::Toolbar part 0, picture 898): the group's dark list;
    // sizing margins 2, 3, 2, 3. 106x81 (part 1, picture 899): its entry under the pointer, 3 states
    // of 27, margins 1, 2, 1, 1.
    vista("vista/group-list-pm", include_bytes!("../assets/vista/group-list-pm.rgba")),
    vista("vista/group-list-hot-pm", include_bytes!("../assets/vista/group-list-hot-pm.rgba")),
    // 10x22 premultiplied (Tooltip part 1, picture 771): the tooltip, margins 4.
    vista("vista/tooltip-pm", include_bytes!("../assets/vista/tooltip-pm.rgba")),
    // Vista's own pictures of the popup menu where they differ from Windows 7's (Menu part 12, 14,
    // 15: pictures 857, 859, 860): the check's background 7x21, the entry under the pointer 13x84 (4
    // states of 21, margins 6, 6, 4, 4), the separator 144x6.
    vista("vista/menu-check-back-pm", include_bytes!("../assets/vista/menu-check-back-pm.rgba")),
    vista("vista/menu-hot-pm", include_bytes!("../assets/vista/menu-hot-pm.rgba")),
    vista("vista/menu-separator-pm", include_bytes!("../assets/vista/menu-separator-pm.rgba")),
    // The Start menu (2026-12-09; used by `core::vista_start`). The theme's StartPanel parts,
    // premultiplied as stored: the left pane 20x360 (part 4, picture 708: margins 13, 6, 13, 0), All
    // Programs' rows below it 20x23 (part 2, 696: 13, 6, 4, 18), All Programs under the pointer 5x115
    // (part 12, 697: 5 states of 23, margins 2, 2, 11, 6), the right column 8x427 (part 6, 706: 0, 7,
    // 7, 2), the left pane's line 232x2 (part 5, 711), the right column's separator 133x2 (part 7,
    // 707), All Programs' arrow and under the pointer 18x18 (part 3, 698 and 700), Back's (part 17,
    // 702 and 704), the arrow button 23x90 (part 19, 712: 3 states of 30, margins 3) and its glyph
    // 7x27 (713: 3 states of 9).
    vista("vista/sm-left-708-pm", include_bytes!("../assets/vista/sm-left-708-pm.rgba")),
    vista("vista/sm-all-programs-696-pm", include_bytes!("../assets/vista/sm-all-programs-696-pm.rgba")),
    vista("vista/sm-all-programs-hot-697-pm", include_bytes!("../assets/vista/sm-all-programs-hot-697-pm.rgba")),
    vista("vista/sm-right-706-pm", include_bytes!("../assets/vista/sm-right-706-pm.rgba")),
    vista("vista/sm-line-711-pm", include_bytes!("../assets/vista/sm-line-711-pm.rgba")),
    vista("vista/sm-separator-707-pm", include_bytes!("../assets/vista/sm-separator-707-pm.rgba")),
    vista("vista/sm-arrow-698-pm", include_bytes!("../assets/vista/sm-arrow-698-pm.rgba")),
    vista("vista/sm-arrow-hot-700-pm", include_bytes!("../assets/vista/sm-arrow-hot-700-pm.rgba")),
    vista("vista/sm-back-702-pm", include_bytes!("../assets/vista/sm-back-702-pm.rgba")),
    vista("vista/sm-back-hot-704-pm", include_bytes!("../assets/vista/sm-back-hot-704-pm.rgba")),
    vista("vista/sm-split-712-pm", include_bytes!("../assets/vista/sm-split-712-pm.rgba")),
    vista("vista/sm-split-glyph-713-pm", include_bytes!("../assets/vista/sm-split-glyph-713-pm.rgba")),
    // 7x74 premultiplied (StartMenuHover::TreeView part 1 state 2, picture 567, margins 3): a row
    // under the pointer, in both columns and in All Programs' tree.
    vista("vista/sm-hot-567-pm", include_bytes!("../assets/vista/sm-hot-567-pm.rgba")),
    // 9x92 premultiplied (SearchBox part 1, picture 756: 4 states of 23, margins 3, 5, 5, 5): the search
    // box with its ring.
    vista("vista/sm-search-box-756-pm", include_bytes!("../assets/vista/sm-search-box-756-pm.rgba")),
    // 53x72 premultiplied (explorer.exe's bitmaps 7051, 7052, 7053 at 96 DPI, their straight alpha
    // premultiplied when cut): the power button and the lock button, 3 states of 24 each.
    vista("vista/sm-power-pm", include_bytes!("../assets/vista/sm-power-pm.rgba")),
    vista("vista/sm-lock-pm", include_bytes!("../assets/vista/sm-lock-pm.rgba")),
    // Cuts from the capture of the open menu (opaque): the user tile, 62x62 (its frame and the stock
    // flower over the right column's top), and the search box's magnifier, 17x17 over its white.
    vista("vista/sm-user-tile", include_bytes!("../assets/vista/sm-user-tile.rgba")),
    vista("vista/sm-search-glass", include_bytes!("../assets/vista/sm-search-glass.rgba")),
    // 61x9 (opaque, over the box's white): the hint "Start Search", Vista's Segoe UI italic in
    // 575757, which differs from the stored italic (Windows 7's).
    vista("vista/sm-search-hint", include_bytes!("../assets/vista/sm-search-hint.rgba")),
    // The search view (2026-12-16, `core::vista_start::paint_search`): the result chosen by the keys,
    // 7x74 premultiplied (Vista's aero.msstyles picture 565, Explorer::ListView part 1 state 3 and
    // StartMenu::ListView part 1 state 5: Vista's own, not Windows 7's 601); cuts from the capture
    // `vista-sm-search-typed` (opaque, over white): the box's clear cross 15x15 where the
    // magnifier stood, and "See all results"' magnifier 16x16.
    vista("vista/sm-search-selected-565-pm", include_bytes!("../assets/vista/sm-search-selected-565-pm.rgba")),
    vista("vista/sm-search-clear", include_bytes!("../assets/vista/sm-search-clear.rgba")),
    vista("vista/sm-search-more", include_bytes!("../assets/vista/sm-search-more.rgba")),
    // The bold words Vista drew in Segoe UI bold 9 pt with ClearType, which Bevel95 does not store as
    // letters: "All Programs" (71x12) and "Back" (28x9), each pixel's red, green and blue coverage
    // level (0..=6) as read off the captures' white, drawn over any background by the stored blend.
    vista("vista/sm-word-all-programs", include_bytes!("../assets/vista/sm-word-all-programs.bin")),
    vista("vista/sm-word-back", include_bytes!("../assets/vista/sm-word-back.bin")),
    // Vista's dialogs (2026-12-16, `core::aero_controls` under the Vista dress; cut by
    // `cut_vista_dialog_art`): Vista's own theme pictures where they differ from Windows 7's, as
    // stored: the push button 22x138 (Button part 1, picture 515: 6 states of 23, margins 4) and the
    // read-only drop-down 11x84 (Combobox part 5, 524: 4 states of 21, margins 5, 5, 4, 4), both
    // premultiplied; the caption's close face 25x120 (Window part 18, 815: 8 states of 15, margins 2,
    // 2, 7, 7; opaque). Everything else of Vista's dialogs is Windows 7's picture byte for byte
    // (checked there).
    vista("vista/dlg-push-515-pm", include_bytes!("../assets/vista/dlg-push-515-pm.rgba")),
    vista("vista/dlg-combo-524-pm", include_bytes!("../assets/vista/dlg-combo-524-pm.rgba")),
    vista("vista/dlg-close-815", include_bytes!("../assets/vista/dlg-close-815.rgba")),
    // 411x77 (opaque): Shut Down Windows' banner ("Windows Vista Home Premium" on its blue band, the
    // orange line under it), cut from the capture `vista-dlg-shutdown` at the client's top.
    vista("vista/dlg-shutdown-banner", include_bytes!("../assets/vista/dlg-shutdown-banner.rgba")),
];
