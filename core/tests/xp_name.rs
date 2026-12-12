//! Windows XP's Start menu name (Luna's user band: Franklin Gothic Medium 19 px, smoothed, white,
//! over a soft shadow) against the XP Reference PC's own drawing of the same names (ignored: the
//! captures are private, `private/probes/xp-letters/caps`):
//!
//!     cargo test -p bevel-core --test xp_name -- --ignored --nocapture

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::Framebuffer;
use bevel_core::text::Fonts;

fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = if info.color_type == png::ColorType::Rgba { 4 } else { 3 };
    let pixels = buf[..info.line_size * info.height as usize]
        .chunks(step)
        .map(|c| 0xFF00_0000 | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]))
        .collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

fn caps() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private").join("probes").join("xp-letters").join("caps")).find(|d| d.exists())
}

/// Bevel95's XP Start menu with `user` (at 1x, as the bar paints it).
fn menu(user: &str) -> Framebuffer {
    let (regular, bold) = (bevel_core::text::stored("Tahoma", 11, false).unwrap(), bevel_core::text::stored("Tahoma", 11, true).unwrap());
    let fonts = Fonts { regular: &regular, bold: &bold };
    let m = bevel_core::xp_start::menu(user, &[], &[]);
    let layout = bevel_core::xp_start::layout(&m);
    let mut fb = Framebuffer::new(layout.width, layout.height, 0xFF00_0000);
    bevel_core::xp_start::paint(&mut fb, &fonts, &m, &layout);
    fb
}

/// The letters as the XP Reference PC drew them: the probe `xpl.exe grid a|p` draws every
/// character of the stored set (`chars.txt`, in the stored order), Franklin Gothic Medium 19 px
/// smoothed or plain, white on black, one per cell 30 x 31 (26 a row; the pen at the cell's (3, 0)),
/// a bar under each as long as its advance (the cell's row 27), and bars as long as the cell's
/// height (y 575) and its baseline (y 585). A red pixel at the cell's (0, 29): XP's file lacks it.
fn font_from_grid(png: &Path, chars: &[char], name: &str, near: &bevel_core::text::Font) -> bevel_core::text::Font {
    let pc = read_png(png);
    let bar = |y: i32| (0..pc.width).take_while(|&x| pc.get(x, y) & 0xFF_FFFF == 0xFF_FFFF).count() as i32;
    let (height, ascent) = (bar(575), bar(585));
    assert!(height > 0 && ascent > 0 && ascent <= height && height <= 27, "{}: the cell's bars", png.display());
    let mut glyphs = Vec::new();
    for (i, &ch) in chars.iter().enumerate() {
        let (cx, cy) = ((i as i32 % 26) * 30, (i as i32 / 26) * 31);
        assert_ne!(pc.get(cx, cy + 29) & 0xFF_FFFF, 0xFF_0000, "{ch:?}: XP's file lacks it");
        let advance = (cx + 3..cx + 30).take_while(|&x| pc.get(x, cy + 27) & 0xFF_FFFF == 0xFF_FFFF).count() as i32;
        let ink = |x: i32, y: i32| pc.get(x, y) & 255;
        // A few letters (Greek capitals with tonos) reach a pixel or two into the cell before: each
        // letter's columns are looked for around where `near` (the same letter as GDI on this PC
        // draws it from XP's file) has its ink, a pixel to either side, never into a neighbour's.
        let pen = cx + 3;
        let g = near.glyphs().iter().find(|g| g.ch == ch).expect("the same set");
        let next = chars.get(i + 1).and_then(|c| near.glyphs().iter().find(|g| g.ch == *c)).map_or(i32::MAX, |n| pen + 30 + n.ink_x);
        let prev = if i % 26 == 0 { i32::MIN } else { chars.get(i.wrapping_sub(1)).and_then(|c| near.glyphs().iter().find(|g| g.ch == *c)).map_or(i32::MIN, |p| pen - 30 + p.ink_x + p.ink_w - 1) };
        let lo = (pen + g.ink_x - 1).max(prev + 1).max(cx - 3);
        let hi = (pen + g.ink_x + g.ink_w).min(next - 1).min(cx + 32);
        let cols: Vec<i32> = (lo..=hi).filter(|&x| (cy..cy + height).any(|y| ink(x, y) > 0)).collect();
        let (ink_x, ink_w) = match (cols.first(), cols.last()) {
            (Some(&a), Some(&b)) => (a - pen, b - a + 1),
            _ => (0, 0),
        };
        let share: Vec<u8> = (0..height).flat_map(|y| (0..ink_w).map(move |x| (x, y))).map(|(x, y)| ink(cx + 3 + ink_x + x, cy + y) as u8).collect();
        glyphs.push((bevel_core::text::Glyph { ch, advance, ink_x, ink_w, ink: Vec::new() }, share));
    }
    bevel_core::text::Font::new_gray(name.to_string(), false, height, ascent, glyphs).unwrap()
}

/// The stored set's characters, in order (as the probe's `chars.txt`).
fn stored_chars() -> Vec<char> {
    bevel_core::text::xp_user_name().glyphs().iter().map(|g| g.ch).collect()
}

/// The stored name letters are the XP Reference PC's own, letter for letter.
#[test]
#[ignore = "needs the XP Reference PC's captures"]
fn the_name_letters_are_the_pcs_own() {
    let Some(dir) = caps() else { return };
    let stored = bevel_core::text::xp_user_name();
    let pc = font_from_grid(&dir.join("grid-smooth-2.png"), &stored_chars(), "Franklin Gothic Medium", stored);
    let differ: Vec<char> = pc.glyphs().iter().zip(stored.glyphs()).filter(|(a, b)| a != b).map(|(a, _)| a.ch).collect();
    println!("height {} / {}, ascent {} / {}; {} of {} letters differ: {:?}", pc.height, stored.height, pc.ascent, stored.ascent, differ.len(), pc.glyphs().len(), differ.iter().collect::<String>());
    assert_eq!(*stored, pc);
}

/// Writes the name letters from the XP Reference PC's own drawing (art/assets/fonts). Run:
/// `cargo test -p bevel-core --test xp_name -- --ignored --exact regenerate_xp_name_letters_from_the_pc`
#[test]
#[ignore = "writes art/assets/fonts/franklin-gothic-medium-19px-*.gray; needs the XP Reference PC's captures"]
fn regenerate_xp_name_letters_from_the_pc() {
    let Some(dir) = caps() else { return };
    let chars = stored_chars();
    let font = font_from_grid(&dir.join("grid-smooth-2.png"), &chars, "Franklin Gothic Medium", bevel_core::text::xp_user_name());
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("../art/assets/fonts/franklin-gothic-medium-19px-smooth.gray");
    std::fs::write(&path, font.to_stored_gray().unwrap()).unwrap();
    println!("wrote {} ({} letters)", path.display(), font.glyphs().len());
}

/// The menu's top on the PC's 800x600 screen (478 high over the 30-row bar).
const TOP: i32 = 92;

/// The XP Reference PC's Start menu opened by the mouse in a fresh session (XP drew the name
/// once), and the account's name.
const NAMES: [(&str, &str); 6] = [
    ("b2-start-open-1-mouse", "User"),
    ("name-jim-1-mouse", "Jim Midnite"),
    ("name-nathan-1-mouse", "Nathan"),
    ("name-amanda-1-mouse", "Amanda"),
    ("name-long-1-mouse", "Christopher Montgomery-Wellington III"),
    ("name-longer-1-mouse", "Christopher Montgomery-Wellington of Somerset"),
];

/// Bevel95's user band against the PC's, for each name: the letters' own pixels (where the
/// smoothed letters have ink), the shadow's (around them), and the rest of the band.
#[test]
#[ignore = "needs the XP Reference PC's captures"]
fn the_name_matches_the_pc() {
    let Some(dir) = caps() else { return };
    let font = bevel_core::text::xp_user_name();
    for (scene, name) in NAMES {
        let pc = read_png(&dir.join(format!("{scene}.png")));
        let ours = menu(name);
        let mut ink = Framebuffer::new(400, 64, 0xFF00_0000);
        font.draw(&mut ink, 67, 20, &font.elide(name, bevel_core::xp_start::NAME_ROOM), 0xFFFF_FFFF);
        let mut c = [(0u32, 0u32, 0u32); 3];
        for y in 0..64 {
            // From x 64: the user picture is another (the PC's account has XP's flower).
            for x in 64..380 {
                let (o, p) = (ours.get(x, y) & 0xFF_FFFF, pc.get(x, TOP + y) & 0xFF_FFFF);
                let near = (60..375).contains(&x) && (16..46).contains(&y);
                let k = if ink.get(x, y) & 255 > 0 { 0 } else if near { 1 } else { 2 };
                c[k].0 += 1;
                if o != p {
                    c[k].1 += 1;
                    c[k].2 = c[k].2.max([16, 8, 0].iter().map(|&s| (((o >> s) & 255) as i32 - ((p >> s) & 255) as i32).unsigned_abs()).max().unwrap());
                }
            }
        }
        println!(
            "{scene} \"{name}\": letters {}/{} differ (max {}), shadow area {}/{} (max {}), rest of the band {}/{} (max {})",
            c[0].1, c[0].0, c[0].2, c[1].1, c[1].0, c[1].2, c[2].1, c[2].0, c[2].2
        );
    }
    // The cut: XP kept "Christopher Montgomery-Wellington III" whole and showed "...Wellington ..."
    // for the longer name.
    let shown = |n: &str| font.elide(n, bevel_core::xp_start::NAME_ROOM);
    println!(
        "room {}: widths {} (kept whole), {} (shown), {} (one letter more)",
        bevel_core::xp_start::NAME_ROOM,
        font.measure("Christopher Montgomery-Wellington III"),
        font.measure("Christopher Montgomery-Wellington ..."),
        font.measure("Christopher Montgomery-Wellington o...")
    );
    assert_eq!(shown("Christopher Montgomery-Wellington III"), "Christopher Montgomery-Wellington III");
    assert_eq!(shown("Christopher Montgomery-Wellington of Somerset"), "Christopher Montgomery-Wellington ...");
}

