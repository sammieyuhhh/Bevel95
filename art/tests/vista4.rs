//! The Vista style's masters (`vista4/...`, 2026-12-15): each four times its 1x picture (the orb
//! eight times the 60x46 drawing), kept in the shared art file only, all 44 there.

use bevel_art::{Art, Depth, Look, entries, get, in_file};

fn bytes(what: &str) -> &'static [u8] {
    match get(what, Look::Vista, Depth::TrueColor) {
        Some(Art::Bytes(b)) => b,
        other => panic!("{what}: {other:?}"),
    }
}

/// Masters whose 1x picture is a premultiplied (or opaque) RGBA file of the same frames: 16 times
/// its bytes.
const PAIRS: &[(&str, &str)] = &[
    ("task-button", "task-button-pm"),
    ("task-flash", "task-flash-pm"),
    ("quick-button", "quick-button-pm"),
    ("page-arrows", "page-arrows"),
    ("quick-chevron", "quick-chevron"),
    ("quick-show-desktop", "quick-show-desktop"),
    ("tray-arrow", "tray-arrow-pm"),
    ("tray-arrow-open", "tray-arrow-open-pm"),
    ("sm-left-708", "sm-left-708-pm"),
    ("sm-all-programs-696", "sm-all-programs-696-pm"),
    ("sm-right-706", "sm-right-706-pm"),
    ("sm-line-711", "sm-line-711-pm"),
    ("sm-separator-707", "sm-separator-707-pm"),
    ("sm-hot-567", "sm-hot-567-pm"),
    ("sm-all-programs-hot-697", "sm-all-programs-hot-697-pm"),
    ("sm-search-glass", "sm-search-glass"),
    ("sm-search-hint", "sm-search-hint"),
    ("sm-user-tile", "sm-user-tile"),
    ("sm-power", "sm-power-pm"),
    ("sm-lock", "sm-lock-pm"),
    ("sm-split-712", "sm-split-712-pm"),
    ("sm-split-glyph-713", "sm-split-glyph-713-pm"),
    ("menu-hot", "menu-hot-pm"),
    ("group-list", "group-list-pm"),
    ("group-list-hot", "group-list-hot-pm"),
];

#[test]
fn each_master_is_four_times_its_1x_picture() {
    for (master, one) in PAIRS {
        let (m, o) = (bytes(&format!("vista4/{master}")), bytes(&format!("vista/{one}")));
        assert_eq!(m.len(), 16 * o.len(), "{master}");
    }
    // The 1x pictures stored otherwise: the bar's column (1x30 opaque RGBA: 4x120), the bold words
    // (three levels a pixel: 71x12 and 28x9), the check's background and the tooltip (one frame of
    // three, and the picture with its margins redrawn), the separator replaced by 7's.
    assert_eq!(bytes("vista4/bar").len(), 4 * 120 * 4);
    assert_eq!(bytes("vista4/sm-word-all-programs").len(), 4 * 71 * 4 * 12 * 4);
    assert_eq!(bytes("vista4/sm-word-back").len(), 4 * 28 * 4 * 9 * 4);
    assert_eq!(bytes("vista4/menu-check-back").len(), 28 * 84 * 4);
    assert_eq!(bytes("vista4/tooltip").len(), 40 * 88 * 4);
    assert_eq!(bytes("vista4/group-arrow").len(), 28 * 16 * 4);
    assert_eq!(bytes("vista4/sm-recent-arrow").len(), 16 * 28 * 4);
}

#[test]
fn the_orb_is_three_frames_of_eight_times_its_drawing() {
    assert_eq!(bytes("vista4/orb").len(), 480 * 368 * 3 * 4);
}

#[test]
fn the_notification_pictures_are_64_square_cells() {
    for s in ["0", "1", "2", "3", "muted", "unavailable"] {
        assert_eq!(bytes(&format!("vista4/tray-speaker-{s}-16")).len(), 64 * 64 * 4, "{s}");
    }
    assert_eq!(bytes("vista4/tray-net-off").len(), 64 * 64 * 4);
    for s in ["local", "internet", "limited"] {
        assert_eq!(bytes(&format!("vista4/tray-net-{s}")).len(), 64 * 64 * 4 * 4, "{s}");
    }
    assert_eq!(bytes("vista4/tray-battery-16").len(), 43 * 64 * 64 * 4);
}

/// Premultiplied: no colour above its alpha, in any master.
#[test]
fn every_master_is_premultiplied() {
    for e in entries().filter(|e| e.what.starts_with("vista4/")) {
        let Art::Bytes(b) = e.art else { panic!("{}", e.what) };
        assert!(b.as_chunks::<4>().0.iter().all(|p| p[0] <= p[3] && p[1] <= p[3] && p[2] <= p[3]), "{}", e.what);
    }
}

#[test]
fn all_44_are_in_the_art_file_only() {
    let all: Vec<_> = entries().filter(|e| e.what.starts_with("vista4/")).collect();
    // 44 of the Vista delivery, 5 of the dialogs' (2026-12-16: the left-hand drop button, the right
    // one mirrored byte for byte, taken out; then the 15 that nothing draws yet, kept in the hand-off
    // folder: the art file's size).
    assert_eq!(all.len(), 44 + 5);
    assert_eq!(all.iter().filter(|e| e.what.starts_with("vista4/dialogs/")).count(), 5);
    assert!(all.iter().all(|e| in_file(e.what) && e.looks == [Look::Vista]));
}
