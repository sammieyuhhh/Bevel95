//! A small picture's own larger size, taken only when it is provably the same picture (2026-12-15).
//!
//! Above size 2 a 16 x 16 picture another program gives (a notification icon's, a window's small
//! icon in a stack's list) looks soft however it is enlarged. Its program's file often holds the same
//! icon at larger sizes, but a program may show any picture of its own in the notification area, so a
//! larger one is taken only when the file's reading at the given picture's own size is that very
//! picture, pixel for pixel: then the file's reading at the wanted size is the same icon's other size.
//! Anything else keeps the given picture, enlarged smoothly (never in blocks). No guessing: a picture
//! that differs by a single pixel is not taken.

use crate::fb::Icon;

/// The sizes a file is asked for to find `given`'s larger size for a box `side` square: its own size
/// (for the proof) and `side`; none when it is already as large as the box.
pub fn sizes_to_ask(given: &Icon, side: i32) -> Option<(i32, i32)> {
    (given.width == given.height && given.width > 0 && given.width < side).then_some((given.width, side))
}

/// The larger picture to draw for `given` in a box `side` square: `at_side` (the file's reading at
/// `side`) when `at_given` (the file's reading at `given`'s own size) is `given` exactly and `at_side`
/// is that large; else None (the caller enlarges `given` smoothly).
pub fn proven_larger(given: &Icon, at_given: Option<&Icon>, at_side: Option<&Icon>, side: i32) -> Option<Icon> {
    sizes_to_ask(given, side)?;
    let same = at_given.is_some_and(|g| g == given);
    let large = at_side.filter(|p| p.width == side && p.height == side)?;
    same.then(|| large.clone())
}

#[cfg(test)]
mod tests {
    use super::*;

    fn pic(side: i32, seed: u32) -> Icon {
        Icon {
            width: side,
            height: side,
            pixels: (0..side * side).map(|k| 0xFF00_0000 | (k as u32).wrapping_mul(2_654_435_761) ^ seed).collect(),
        }
    }

    #[test]
    fn the_larger_is_taken_only_for_the_very_same_picture() {
        let given = pic(16, 1);
        let large = pic(64, 2);
        assert_eq!(proven_larger(&given, Some(&given.clone()), Some(&large), 64), Some(large.clone()));
        // The file's 16 differs by one pixel: not the same picture.
        let mut other = given.clone();
        other.pixels[100] ^= 1;
        assert_eq!(proven_larger(&given, Some(&other), Some(&large), 64), None);
        // Not read yet, or no picture at the wanted size, or one of another size.
        assert_eq!(proven_larger(&given, None, Some(&large), 64), None);
        assert_eq!(proven_larger(&given, Some(&given.clone()), None, 64), None);
        assert_eq!(proven_larger(&given, Some(&given.clone()), Some(&pic(48, 2)), 64), None);
    }

    #[test]
    fn a_picture_as_large_as_its_box_asks_for_nothing() {
        assert_eq!(sizes_to_ask(&pic(16, 0), 40), Some((16, 40)));
        assert_eq!(sizes_to_ask(&pic(24, 0), 40), Some((24, 40)));
        assert_eq!(sizes_to_ask(&pic(40, 0), 40), None);
        assert_eq!(sizes_to_ask(&pic(64, 0), 40), None);
        let wide = Icon { width: 16, height: 8, pixels: vec![0; 128] };
        assert_eq!(sizes_to_ask(&wide, 40), None, "not square: never");
        let given = pic(40, 1);
        assert_eq!(proven_larger(&given, Some(&given.clone()), Some(&pic(40, 2)), 40), None, "nothing larger wanted");
    }
}
