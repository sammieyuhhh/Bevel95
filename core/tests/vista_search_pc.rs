//! Vista's Start menu searching in itself (2026-12-16) against the Vista Reference PC's capture
//! `vista-sm-search-typed` ("note" typed: Programs, Notepad and Sticky Notes). Ignored: the capture
//! is private, found through BEVEL95_PRIVATE or the `private` folder above this checkout.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::paint::MenuStyle;
use bevel_core::seven::search::{Group, Hit, Kind, Search, Spot};
use bevel_core::text::Fonts;

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("private"))
        .find(|d| d.join("probes").join("vista-pc").exists())
        .expect("the private folder with probes/vista-pc")
}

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

/// The left pane and the box while searching for "note", as Bevel95 paints them at size 1, against
/// the capture: every part counted apart, the program pictures (Windows' own, live) left out.
#[test]
#[ignore = "reads the owner's private Vista capture"]
fn vista_search_matches_the_owners_pc() {
    let shot = read_png(&private().join("reference").join("refs").join("vm").join("vista").join("vista-sm-search-typed.png"));
    let theme = &bevel_core::theme::WINVISTA;
    let (regular, bold) = (bevel_core::text::segoe(12, false).clone(), bevel_core::text::segoe(12, true).clone());
    let fonts = Fonts { regular: &regular, bold: &bold };
    let mut menu = bevel_core::seven_start::vista_menu("User", &[], 569, true);
    let hit = |n: &str| Hit { name: n.into(), icon: None, target: n.into() };
    let search = Search { text: "note".into(), groups: vec![Group { kind: Kind::Programs, total: 2, hits: vec![hit("Notepad"), hit("Sticky Notes")] }], pointer: false };
    bevel_core::seven_start::set_search(&mut menu, Some(search));
    menu.seven_caret.shown = false;
    let layout = bevel_core::seven_start::layout(&menu);
    let mut fb = Framebuffer::new(layout.width, layout.height, 0xFF00_0000);
    bevel_core::paint::paint_menu(&mut fb, theme, &fonts, &menu, MenuStyle::SevenStart, &layout);
    let top = 1;
    let sl = bevel_core::seven_start::search_layout(&menu).unwrap();
    let rect_of = |s: Spot| sl.spots.iter().find(|(p, _)| *p == s).map(|(_, r)| *r).unwrap();
    let icons: Vec<Rect> = sl.icons.clone();
    let parts = [
        ("header", Rect::new(15, 10, 242, 20)),
        ("row 1", rect_of(Spot::Row(0, 0))),
        ("row 2", rect_of(Spot::Row(0, 1))),
        ("see all results", rect_of(Spot::More)),
        ("search the internet", rect_of(Spot::Internet)),
        ("box", Rect::new(7, 538, 254, 24)),
        ("left part", Rect::new(0, 0, 261, 569)),
    ];
    if let Some(dir) = std::env::var_os("BEVEL95_OUT") {
        let mut both = Framebuffer::new(262 * 2, 569, 0);
        for y in 0..569 {
            for x in 0..262 {
                both.set(x, y, shot.get(x, top + y));
                both.set(262 + x, y, fb.get(x, y));
            }
        }
        let file = std::io::BufWriter::new(File::create(PathBuf::from(dir).join("vista-search.png")).unwrap());
        let mut e = png::Encoder::new(file, both.width as u32, both.height as u32);
        e.set_color(png::ColorType::Rgb);
        let data: Vec<u8> = both.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
        e.write_header().unwrap().write_image_data(&data).unwrap();
    }
    for (name, r) in parts {
        let (mut same, mut differ) = (0, 0);
        for y in r.y..r.bottom() {
            for x in r.x..r.right() {
                if icons.iter().any(|i| i.contains(x, y)) {
                    continue;
                }
                if fb.get(x, y) & 0xFF_FFFF == shot.get(x, top + y) & 0xFF_FFFF {
                    same += 1;
                } else {
                    differ += 1;
                }
            }
        }
        println!("{name}: {differ} of {} pixels differ", same + differ);
    }
}
