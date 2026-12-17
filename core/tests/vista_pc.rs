//! Windows Vista against the Reference PC made from the person's own disc (2026-12-09): its
//! captures (`private/reference/refs/vm/vista/vista-*.png`, 800x600, Windows Vista Basic) and
//! Windows' own pictures taken from its files (`private/probes/vista-pc/theme`). Every test here is
//! ignored: the material is private, found through BEVEL95_PRIVATE or the `private` folder above
//! this checkout.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Icon, Rect};

/// The private folder: BEVEL95_PRIVATE, or `private` in this folder or any folder above it.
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

/// A PNG as 0xAARRGGBB pixels (an RGB file opaque).
fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = match info.color_type {
        png::ColorType::Rgb => 3,
        png::ColorType::Rgba => 4,
        other => panic!("{}: {other:?}", path.display()),
    };
    let pixels = buf[..info.line_size * info.height as usize]
        .chunks(step)
        .map(|c| match step {
            4 => (u32::from(c[3]) << 24) | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]),
            _ => 0xFF00_0000 | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]),
        })
        .collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

fn capture(name: &str) -> Framebuffer {
    read_png(&private().join("reference").join("refs").join("vm").join("vista").join(format!("vista-{name}.png")))
}

fn theme_image(id: u32) -> Framebuffer {
    read_png(&private().join("probes").join("vista-pc").join("theme").join("aero").join("IMAGE").join(format!("{id}.png")))
}

fn rgb(p: u32) -> u32 {
    p & 0xFF_FFFF
}

/// Writes an opaque PNG (for looking at the differences).
fn write_png(path: &Path, fb: &Framebuffer) {
    let file = std::io::BufWriter::new(File::create(path).unwrap());
    let mut enc = png::Encoder::new(file, fb.width as u32, fb.height as u32);
    enc.set_color(png::ColorType::Rgb);
    enc.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    enc.write_header().unwrap().write_image_data(&data).unwrap();
}

fn art_dir() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("art").join("assets").join("vista")
}

fn write_rgba(name: &str, fb: &Framebuffer) {
    std::fs::create_dir_all(art_dir()).unwrap();
    let bytes: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]).collect();
    std::fs::write(art_dir().join(format!("{name}.rgba")), bytes).unwrap();
    println!("wrote {name}.rgba ({}x{})", fb.width, fb.height);
}

fn cut(img: &Framebuffer, x0: i32, y0: i32, w: i32, h: i32) -> Framebuffer {
    let pixels = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| img.get(x0 + x, y0 + y)).collect();
    Framebuffer { width: w, height: h, pixels }
}

/// Stacks pictures of one width top to bottom.
fn stack(parts: &[Framebuffer]) -> Framebuffer {
    let w = parts[0].width;
    assert!(parts.iter().all(|p| p.width == w));
    Framebuffer { width: w, height: parts.iter().map(|p| p.height).sum(), pixels: parts.iter().flat_map(|p| p.pixels.clone()).collect() }
}

/// The bar's top row on the 800x600 captures.
const TOP: i32 = 570;

/// Writes Windows Vista's pictures into art/assets/vista from the Reference PC: the theme's own
/// pictures as stored (premultiplied: `-pm`, aero.msstyles' IMAGE resources), and cuts from the
/// captures where the theme's picture is not known (opaque: the bar under them is the same in
/// every column, so the cut holds over any part of it). Run on request:
/// `cargo test -p bevel-core --test vista_pc -- --ignored cut_vista_art`.
#[test]
#[ignore = "writes art/assets/vista from the Vista Reference PC; run on request"]
fn cut_vista_art() {
    // TaskBar part 1: the bar, 1x30, repeated across.
    write_rgba("bar", &theme_image(737));
    // The orb's part inside the bar, 60x30, normal, under the pointer, pressed (= the Start menu
    // open), cut from the captures: the theme's own picture (StartBottom::Button, 872) laid over the
    // bar is exact in its opaque pixels but 75 of its 244 see-through ones differ by a step by every
    // blend tried (`probe_orb_blend`): Windows draws the orb as a window of its own over the bar.
    let orb: Vec<Framebuffer> = ["basic-desktop-empty", "basic-orb-hot", "basic-orb-menu-open"].iter().map(|n| cut(&capture(n), 0, TOP, 60, 30)).collect();
    write_rgba("orb", &stack(&orb));
    // TaskBand::Toolbar part 1: the task button, 134x174, 6 states of 29.
    write_rgba("task-button-pm", &theme_image(897));
    // TaskBand part 2 (FlashButton): 134x29.
    write_rgba("task-flash-pm", &theme_image(735));
    // TrayNotifyHoriz::Button and its open state at 96 DPI: 19x60, 3 states of 20.
    write_rgba("tray-arrow-pm", &theme_image(911));
    write_rgba("tray-arrow-open-pm", &theme_image(914));
    // TaskBar::Toolbar part 1: Quick Launch's button, 13x174, 6 states of 29.
    write_rgba("quick-button-pm", &theme_image(903));
    // TaskBandGroupMenu::Toolbar: the group's list (53x49) and its entry under the pointer (106x81,
    // 3 states of 27).
    write_rgba("group-list-pm", &theme_image(898));
    write_rgba("group-list-hot-pm", &theme_image(899));
    // Tooltip part 1: 10x22.
    write_rgba("tooltip-pm", &theme_image(771));
    // Menu: Vista's own check background (857), entry under the pointer (859, 4 states) and
    // separator (860); the rest of the popup menu equals Windows 7's pictures.
    write_rgba("menu-check-back-pm", &theme_image(857));
    write_rgba("menu-hot-pm", &theme_image(859));
    write_rgba("menu-separator-pm", &theme_image(860));
    // Cuts: the page arrows of a full bar (17x30, both pages alike) and Quick Launch's chevron:
    // normal (the glyph over the bar), under the pointer, pressed, each 17x30.
    write_rgba("page-arrows", &cut(&capture("basic-bar-full-ungrouped"), 614, TOP, 17, 30));
    // Quick Launch's Show desktop picture: its 13 opaque rows (the rows and columns round it are the
    // bar's own, checked when cut).
    write_rgba("quick-show-desktop", &cut(&capture("basic-desktop-empty"), 65, 579, 16, 13));
    // (the hot and pressed captures have the pointer's tip at 154,595: those few pixels of the
    // frame's bottom-right corner are taken from its mirror image at the left, the frame being
    // symmetric)
    let chevron: Vec<Framebuffer> = ["basic-ql-chevron", "basic-ql-chevron-hot-pointer", "basic-ql-chevron-pressed-pointer"]
        .iter()
        .enumerate()
        .map(|(k, n)| {
            let mut c = cut(&capture(n), 141, TOP, 17, 30);
            if k > 0 {
                for y in 25..30 {
                    for x in 13..17 {
                        let m = c.get(16 - x, y);
                        c.set(x, y, m);
                    }
                }
            }
            c
        })
        .collect();
    write_rgba("quick-chevron", &stack(&chevron));
}

// ---- the Start menu's pictures ----

/// A 32-bit BMP of explorer.exe's resources (bottom-up, its alpha straight) as premultiplied
/// 0xAARRGGBB pixels.
fn explorer_bitmap(id: u32) -> Framebuffer {
    let b = std::fs::read(private().join("probes").join("vista-pc").join("theme").join("explorer").join("BITMAP").join(format!("{id}.bmp"))).unwrap();
    let word = |i: usize| i32::from_le_bytes([b[i], b[i + 1], b[i + 2], b[i + 3]]);
    let (off, w, h) = (word(10) as usize, word(18), word(22));
    assert_eq!(u16::from_le_bytes([b[28], b[29]]), 32);
    let mut fb = Framebuffer::new(w, h.abs(), 0);
    for y in 0..h.abs() {
        let row = if h > 0 { h - 1 - y } else { y } as usize;
        for x in 0..w {
            let i = off + (row * w as usize + x as usize) * 4;
            let a = u32::from(b[i + 3]);
            // (rounded down: Windows' own AlphaBlend over black, as the captures show)
            let pm = |c: u8| u32::from(c) * a / 255;
            fb.set(x, y, (a << 24) | (pm(b[i + 2]) << 16) | (pm(b[i + 1]) << 8) | pm(b[i]));
        }
    }
    fb
}

/// Black ink's ClearType level (0..=6) for a channel value over white, if it is one.
fn level_over_white(v: u8) -> Option<u8> {
    (0..=6u8).find(|&k| bevel_core::cleartype::channel(0, 255, k) == v)
}

/// The ink box of a black ClearType word over white in `r` of `shot` (the pixels not white), its
/// levels (3 bytes a pixel) and how many channels matched no level.
fn word_levels(shot: &Framebuffer, r: Rect) -> (Rect, Vec<u8>, usize) {
    let ink: Vec<(i32, i32)> = (r.y..r.bottom()).flat_map(|y| (r.x..r.right()).map(move |x| (x, y))).filter(|&(x, y)| rgb(shot.get(x, y)) != 0xFF_FFFF).collect();
    let (x0, x1) = (ink.iter().map(|p| p.0).min().unwrap(), ink.iter().map(|p| p.0).max().unwrap());
    let (y0, y1) = (ink.iter().map(|p| p.1).min().unwrap(), ink.iter().map(|p| p.1).max().unwrap());
    let bbox = Rect::new(x0, y0, x1 - x0 + 1, y1 - y0 + 1);
    let (mut out, mut missed) = (Vec::new(), 0);
    for y in bbox.y..bbox.bottom() {
        for x in bbox.x..bbox.right() {
            let p = shot.get(x, y);
            for sh in [16, 8, 0] {
                match level_over_white(((p >> sh) & 0xFF) as u8) {
                    Some(k) => out.push(k),
                    None => {
                        missed += 1;
                        out.push(0);
                    }
                }
            }
        }
    }
    (bbox, out, missed)
}

fn write_bytes(name: &str, bytes: &[u8]) {
    std::fs::write(art_dir().join(format!("{name}.bin")), bytes).unwrap();
    println!("wrote {name}.bin ({} bytes)", bytes.len());
}

/// Writes the Vista Start menu's pictures into art/assets/vista from the Reference PC: the theme's
/// StartPanel parts as stored (premultiplied), explorer.exe's power and lock buttons (premultiplied
/// here from their straight alpha), and cuts from `vista-sm-open` where no picture is known (the
/// user tile over the right column, the search box's magnifier) and the bold words (All Programs,
/// Back) as ClearType levels read off white. Run on request:
/// `cargo test -p bevel-core --test vista_pc -- --ignored cut_vista_start_art --nocapture`.
#[test]
#[ignore = "writes art/assets/vista from the Vista Reference PC; run on request"]
fn cut_vista_start_art() {
    for (name, id) in [
        ("sm-left-708-pm", 708),
        ("sm-all-programs-696-pm", 696),
        ("sm-all-programs-hot-697-pm", 697),
        ("sm-right-706-pm", 706),
        ("sm-line-711-pm", 711),
        ("sm-separator-707-pm", 707),
        ("sm-hot-567-pm", 567),
        ("sm-search-box-756-pm", 756),
        ("sm-arrow-698-pm", 698),
        ("sm-arrow-hot-700-pm", 700),
        ("sm-back-702-pm", 702),
        ("sm-back-hot-704-pm", 704),
        ("sm-split-712-pm", 712),
        ("sm-split-glyph-713-pm", 713),
    ] {
        write_rgba(name, &theme_image(id));
    }
    // explorer.exe's buttons at 96 DPI: six of 53x24 side by side, three bitmaps (states).
    for (name, k) in [("sm-power-pm", 1), ("sm-lock-pm", 5)] {
        let states: Vec<Framebuffer> = [7051, 7052, 7053].iter().map(|&id| cut(&explorer_bitmap(id), 53 * k, 0, 53, 24)).collect();
        write_rgba(name, &stack(&states));
    }
    // The orb's rows above the bar (StartBottom::Button at 96 DPI, 872: 60x138, 3 states of 46,
    // laid 8 rows above the bar's top): each state's top 8 rows, stacked.
    let orb = theme_image(872);
    assert_eq!((orb.width, orb.height), (60, 138));
    write_rgba("orb-top-pm", &stack(&[cut(&orb, 0, 0, 60, 8), cut(&orb, 0, 46, 60, 8), cut(&orb, 0, 92, 60, 8)]));
    let shot = capture("sm-open");
    // The user tile: where the capture differs from the right column's own picture (706 laid over
    // black from row 1, its sizing margins 0, 7, 7, 2).
    let mut back = Framebuffer::new(800, 600, 0xFF00_0000);
    let right = Icon { width: 8, height: 427, pixels: theme_image(706).pixels };
    bevel_core::vista::paint_pm(&mut back, &right, 1, 0, (0, 7, 7, 2), Rect::new(261, 1, 145, 569));
    let differ: Vec<(i32, i32)> = (1..76).flat_map(|y| (285..385).map(move |x| (x, y))).filter(|&(x, y)| rgb(back.get(x, y)) != rgb(shot.get(x, y))).collect();
    let (x0, x1) = (differ.iter().map(|p| p.0).min().unwrap(), differ.iter().map(|p| p.0).max().unwrap());
    let (y0, y1) = (differ.iter().map(|p| p.1).min().unwrap(), differ.iter().map(|p| p.1).max().unwrap());
    println!("user tile: x {x0}..={x1}, capture rows {y0}..={y1} (menu rows {}..={})", y0 - 1, y1 - 1);
    write_rgba("sm-user-tile", &cut(&shot, x0, y0, x1 - x0 + 1, y1 - y0 + 1));
    // The magnifier, over the box's white.
    write_rgba("sm-search-glass", &cut(&shot, 240, 542, 17, 17));
    // The search hint "Start Search" (Vista's Segoe UI italic in 575757 differs from the stored
    // italic of Windows 7's): its ink box over the box's white, right of the caret.
    let ink: Vec<(i32, i32)> = (543..558).flat_map(|y| (16..120).map(move |x| (x, y))).filter(|&(x, y)| rgb(shot.get(x, y)) != 0xFF_FFFF).collect();
    let (x0, x1) = (ink.iter().map(|p| p.0).min().unwrap(), ink.iter().map(|p| p.0).max().unwrap());
    let (y0, y1) = (ink.iter().map(|p| p.1).min().unwrap(), ink.iter().map(|p| p.1).max().unwrap());
    println!("search hint: x {x0}..={x1}, capture rows {y0}..={y1} (menu rows {}..={})", y0 - 1, y1 - 1);
    write_rgba("sm-search-hint", &cut(&shot, x0, y0, x1 - x0 + 1, y1 - y0 + 1));
    // The bold words over white (All Programs in `sm-open`, Back in `sm-allprograms`).
    for (name, cap) in [("sm-word-all-programs", "sm-open"), ("sm-word-back", "sm-allprograms")] {
        let (bbox, levels, missed) = word_levels(&capture(cap), Rect::new(45, 505, 200, 21));
        println!("{name}: ink box {bbox:?} (menu row {}), {missed} channels matched no level", bbox.y - 1);
        write_bytes(name, &levels);
    }
}

/// Reads one of Windows 7's 1x pictures in art/assets/seven (RGBA bytes) as 0xAARRGGBB pixels.
fn seven_art(name: &str, width: i32) -> Framebuffer {
    let path = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("art").join("assets").join("seven").join(format!("{name}.rgba"));
    let bytes = std::fs::read(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    let pixels: Vec<u32> = bytes.chunks(4).map(|c| (u32::from(c[3]) << 24) | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2])).collect();
    Framebuffer { width, height: pixels.len() as i32 / width, pixels }
}

/// Where `pic` stands (opaque, exactly) in `shot` within `area`, if anywhere.
fn find_exactly(shot: &Framebuffer, pic: &Framebuffer, area: Rect) -> Option<(i32, i32)> {
    for y in area.y..area.bottom() - pic.height {
        for x in area.x..area.right() - pic.width {
            if (0..pic.height).all(|dy| (0..pic.width).all(|dx| rgb(shot.get(x + dx, y + dy)) == rgb(pic.get(dx, dy)))) {
                return Some((x, y));
            }
        }
    }
    None
}

/// Windows Vista's own dialog pictures at 100% for the Vista style's dress (2026-12-16): Vista's push
/// button (Button part 1, 515), its read-only drop-down (Combobox part 5, 524) and the caption's close
/// face (Window part 18, 815), as stored
/// (premultiplied; 815 is opaque); the Shut Down Windows banner cut from the capture (411 x 77 at the
/// client's top, opaque). And the checks the art request left for the builder: that Windows 7's 1x
/// pictures Bevel95 already has equal Vista's own where the themes' pictures were found equal (so the
/// Vista dress may draw them), and that the Shut Down and Run pictures on Vista's screens are the
/// ones cut from Windows 7's. Run on request:
/// `cargo test -p bevel-core --test vista_pc -- --ignored cut_vista_dialog_art --nocapture`.
#[test]
#[ignore = "writes art/assets/vista from the Vista Reference PC; run on request"]
fn cut_vista_dialog_art() {
    for (name, id, size) in [("dlg-push-515-pm", 515, (22, 138)), ("dlg-combo-524-pm", 524, (11, 84)), ("dlg-close-815", 815, (25, 120))] {
        let pic = theme_image(id);
        assert_eq!((pic.width, pic.height), size, "{id}");
        write_rgba(name, &pic);
    }
    let shot = capture("dlg-shutdown");
    // The window at (186, 112), its client from (194, 140): the banner across its top.
    write_rgba("dlg-shutdown-banner", &cut(&shot, 194, 140, 411, 77));
    // Windows 7's 1x pictures against Vista's theme (the same class, part and state).
    for (seven, width, id) in [
        ("aero-check-box", 13, 508),
        ("aero-radio-button", 13, 516),
        ("aero-group-box", 5, 514),
        ("aero-tab-item", 5, 726),
        ("basic-caption", 66, 813),
        ("basic-frame-left", 8, 820),
        ("basic-frame-right", 8, 821),
        ("basic-frame-bottom", 5, 819),
        ("basic-close-glyph", 13, 816),
        ("combo-border-526-pm", 5, 523),
    ] {
        let ours = seven_art(seven, width);
        let vista = theme_image(id);
        let same = (ours.width, ours.height) == (vista.width, vista.height) && ours.pixels == vista.pixels;
        println!("seven/{seven} against Vista's {id}: {}", if same { "the same" } else { "DIFFERENT" });
    }
    // Windows 7's list box border (Listbox part 1, 7:712: 3 x 12, 4 states, margins 1), for Quick
    // Search's list under 7 and Vista, written into art/assets/seven; Vista's own (661) checked equal.
    let seven_712 = read_png(&private().join("probes").join("win7-pc").join("theme").join("aero").join("IMAGE").join("712.png"));
    assert_eq!((seven_712.width, seven_712.height), (3, 12));
    let vista_661 = theme_image(661);
    println!("Windows 7's list box border 712 against Vista's 661: {}", if seven_712.pixels == vista_661.pixels { "the same" } else { "DIFFERENT" });
    let seven_dir = art_dir().join("..").join("seven");
    let bytes: Vec<u8> = seven_712.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]).collect();
    std::fs::write(seven_dir.join("listbox-border-712-pm.rgba"), bytes).unwrap();
    println!("wrote ../seven/listbox-border-712-pm.rgba (3x12)");
    // Windows 7's Shut Down and Run pictures (cut over F0F0F0 and white) on Vista's screens.
    let computer = seven_art("shutdown-icon", 32);
    println!("seven/shutdown-icon on Vista's Shut Down Windows at {:?}", find_exactly(&shot, &computer, Rect::new(194, 217, 60, 60)));
    let run = seven_art("run-icon", 32);
    println!("seven/run-icon on Vista's Run at {:?}", find_exactly(&capture("dlg-run"), &run, Rect::new(16, 384, 60, 60)));
}

// ---- the bar against the captures ----

use bevel_core::paint::{Bar, PointerPart, Task, TaskState};
use bevel_core::quick_launch::{Band, Control};
use bevel_core::text::{Font, Fonts};

fn fonts_and<R>(f: impl FnOnce(&Fonts) -> R) -> R {
    let regular = Font::parse(include_str!("fixtures/tahoma-11px.font")).unwrap();
    let bold = Font::parse(include_str!("fixtures/tahoma-11px-bold.font")).unwrap();
    f(&Fonts { regular: &regular, bold: &bold })
}

/// One part's counts: equal, differ, masked.
type Counts = std::collections::BTreeMap<String, (usize, usize, usize)>;

/// A scene of the bar as a capture shows it.
struct Scene {
    name: &'static str,
    bar: Bar,
    /// The tray's icons left out (live pictures), and the pointer's box when it is in the picture.
    pointer: Option<(i32, i32)>,
}

const ICON: Option<Icon> = None;

fn blank_icon() -> Option<Icon> {
    Some(Icon { width: 16, height: 16, pixels: vec![0; 256] })
}

fn task(title: &str, state: TaskState) -> Task {
    Task { title: title.into(), icon: blank_icon(), state }
}

/// The bar of the Reference PC: Quick Launch's Show desktop and Switch between windows, the
/// notification icons (`icons`), a clock.
fn vista_bar(tasks: Vec<Task>, icons: usize, arrow: Option<bool>) -> Bar {
    let mut quick = Band { icons: vec![Some(bevel_core::vista::show_desktop_picture()), blank_icon()], ..Band::default() };
    quick.width = None;
    Bar {
        tasks,
        tray: vec![blank_icon(); icons],
        clock: "10:03 AM".into(),
        clock_widest: "12:00 AM".into(),
        quick_launch: Some(quick),
        xp_arrow: arrow,
        // The network and the speaker, after the programs' icons.
        system_icons: 2,
        ..Bar::default()
    }
}

/// Paints `bar` at 800 and counts by part against the capture's bar (rows 570..599): the live
/// pictures and the pointer's box masked, the letters reported apart. The clock's minute is the one
/// between 10:00 and 10:29 that fits best.
fn compare(shot: &Framebuffer, scene: &Scene) -> Counts {
    fonts_and(|fonts| {
        let layout = bevel_core::vista::bar_layout(fonts, 800, &scene.bar);
        let paint = |bar: &Bar| {
            let mut fb = Framebuffer::new(800, 30, 0xFF00_0000);
            bevel_core::vista::paint_bar(&mut fb, fonts, bar);
            fb
        };
        let in_clock = |x: i32| x >= layout.clock.x && x < layout.well.right();
        let fb = (0..30)
            .map(|m| paint(&Bar { clock: format!("10:{m:02} AM"), ..scene.bar.clone() }))
            .max_by_key(|fb| (0..30).flat_map(|y| (0..800).map(move |x| (x, y))).filter(|&(x, y)| in_clock(x) && rgb(fb.get(x, y)) == rgb(shot.get(x, TOP + y))).count())
            .unwrap();
        if let Some(dir) = std::env::var_os("VISTA_DIFF") {
            // Mine over the capture's rows, and the differences in red, for looking at.
            let mut out = Framebuffer::new(800, 90, 0xFF00_0000);
            for y in 0..30 {
                for x in 0..800 {
                    out.set(x, y, fb.get(x, y));
                    out.set(x, 30 + y, shot.get(x, TOP + y));
                    out.set(x, 60 + y, if rgb(fb.get(x, y)) == rgb(shot.get(x, TOP + y)) { 0xFFFF_FFFF } else { 0xFFFF_0000 });
                }
            }
            write_png(&Path::new(&dir).join(format!("{}.png", scene.name)), &out);
        }
        let mut rows = Counts::new();
        let quick = layout.quick.clone().unwrap_or_else(|| bevel_core::vista::quick_layout(800, &bevel_core::quick_launch::Shape::all(0)));
        for y in 0..30 {
            for x in 0..800 {
                let task = layout.tasks.iter().position(|r| r.contains(x, y));
                let icon = task.is_some_and(|i| {
                    let r = layout.tasks[i];
                    Rect::new(r.x + bevel_core::vista::TASK_ICON_X, bevel_core::vista::TASK_ICON_Y, 17, 17).contains(x, y)
                    // (the notification icons are live pictures, and the PC's stand in its own order:
                    // their strip is left out)
                }) || (x >= layout.well.x + 2 && x < layout.clock.x && (5..26).contains(&y))
                    || quick.buttons.iter().skip(1).any(|r| Rect::new(r.x + 3, 7, 16, 16).contains(x, y));
                // (the pointer's box, and the drop shadow of the tooltip that had just appeared above
                // it: its bottom rows lie over the bar's top rows)
                let pointer = scene.pointer.is_some_and(|(px, py)| Rect::new(px, py - TOP, 13, 21).contains(x, y) || (y < 5 && (px - 10..px + 130).contains(&x)));
                let label = task.is_some_and(|i| x >= layout.tasks[i].x + bevel_core::vista::TASK_LABEL_X && x < layout.tasks[i].right() - 4 && (8..21).contains(&y));
                let part = if x < bevel_core::vista::START_W {
                    "orb".to_string()
                } else if let Some(i) = task {
                    if label { format!("task {i} (letters)") } else { format!("task {i}") }
                } else if layout.scroll.is_some_and(|s| x >= s.up.x && x < s.up.right()) {
                    "page arrows".into()
                } else if layout.tray_arrow.is_some_and(|r| r.contains(x, y)) {
                    "tray arrow".into()
                } else if in_clock(x) {
                    "clock (letters)".into()
                } else if x < bevel_core::vista::TASKS_X {
                    "quick launch".into()
                } else {
                    "bar".into()
                };
                let e = rows.entry(part).or_default();
                if icon || pointer {
                    e.2 += 1;
                } else if rgb(fb.get(x, y)) == rgb(shot.get(x, TOP + y)) {
                    e.0 += 1;
                } else {
                    e.1 += 1;
                }
            }
        }
        rows
    })
}

fn scenes() -> Vec<Scene> {
    use TaskState::{Active, Normal};
    let three = || vec![task("Untitled - Notepad", Normal), task("Calculator", Normal), task("Untitled - Paint", Active)];
    let five = |front: usize| {
        let names = ["Untitled - Notepad", "Calculator", "Untitled - Paint", "C:\\Windows\\system32\\cmd.exe", "Untitled - Notepad"];
        names.iter().enumerate().map(|(i, n)| task(n, if i == front { Active } else { Normal })).collect::<Vec<_>>()
    };
    let mut out = vec![
        Scene { name: "basic-desktop-empty", bar: vista_bar(vec![], 5, None), pointer: None },
        Scene { name: "basic-orb-hot", bar: Bar { pointer: Some(PointerPart::Start), ..vista_bar(vec![], 5, None) }, pointer: None },
        Scene { name: "basic-orb-menu-open", bar: Bar { start_pressed: true, ..vista_bar(vec![], 5, None) }, pointer: None },
        Scene { name: "basic-bar-3tasks", bar: vista_bar(three(), 5, None), pointer: None },
        Scene { name: "basic-task-hot-pointer", bar: Bar { pointer: Some(PointerPart::Task(0)), ..vista_bar(three(), 5, None) }, pointer: Some((300, 597)) },
        Scene {
            name: "basic-task-front-hot-pointer",
            bar: Bar { pointer: Some(PointerPart::Task(2)), ..vista_bar(three(), 5, None) },
            pointer: Some((600, 597)),
        },
        Scene {
            name: "basic-task-pressed-pointer",
            bar: Bar { pointer: Some(PointerPart::Task(1)), pointer_down: true, ..vista_bar(three(), 5, None) },
            pointer: Some((450, 597)),
        },
        Scene { name: "basic-bar-5tasks-ungrouped", bar: vista_bar(five(2), 4, Some(false)), pointer: None },
    ];
    // The Quick Launch chevron: 13 icons, three shown.
    let many = |hot: bool, pressed: bool| {
        let mut b = vista_bar(vec![task("10 Notepad", Normal), task("Calculator", Normal), task("Untitled - Paint", Normal), task("C:\\Windows\\system32\\cmd.exe", Active)], 4, Some(false));
        let q = b.quick_launch.as_mut().unwrap();
        q.icons = vec![blank_icon(); 13];
        q.icons[0] = Some(bevel_core::vista::show_desktop_picture());
        q.hot_control = hot.then_some(Control::Chevron);
        q.pressed_control = pressed.then_some(Control::Chevron);
        b.task_windows = vec![10, 1, 1, 1];
        b
    };
    out.push(Scene { name: "basic-ql-chevron", bar: many(false, false), pointer: None });
    out.push(Scene { name: "basic-ql-chevron-hot-pointer", bar: many(true, false), pointer: Some((154, 595)) });
    out.push(Scene { name: "basic-ql-chevron-pressed-pointer", bar: many(true, true), pointer: Some((154, 595)) });
    // A full bar without grouping: 13 buttons, 11 on the first page with the arrows (the window in
    // front is the twelfth, the first on the second page).
    let full: Vec<Task> = (0..13).map(|i| task(["Untitled - Notepad", "Calculator", "Untitled - Paint", "C:\\Windows\\system32\\cmd.exe"].get(i).copied().unwrap_or("Untitled - Notepad"), if i == 11 { Active } else { Normal })).collect();
    out.push(Scene { name: "basic-bar-full-ungrouped-page1", bar: vista_bar(full.clone(), 4, Some(false)), pointer: None });
    out.push(Scene { name: "basic-bar-full-ungrouped", bar: Bar { row: 1, ..vista_bar(full, 4, Some(false)) }, pointer: None });
    // The notification area's arrow under the pointer, held, and the area opened (its tasks as in
    // the capture: five buttons, the Notepads grouped, Taskbar Properties in front).
    let props = |front: usize| {
        let mut b = vista_bar(
            ["2 Notepad", "Calculator", "Untitled - Paint", "C:\\Windows\\system32\\cmd.exe", "Taskbar and Start Menu Properties"]
                .iter()
                .enumerate()
                .map(|(i, n)| task(n, if i == front { Active } else { Normal }))
                .collect(),
            4,
            Some(false),
        );
        b.task_windows = vec![2, 1, 1, 1, 1];
        b
    };
    out.push(Scene { name: "basic-tray-arrow-hot-pointer", bar: Bar { pointer: Some(PointerPart::TrayArrow), ..props(9) }, pointer: Some((648, 593)) });
    out.push(Scene { name: "basic-tray-arrow-pressed-pointer", bar: Bar { pointer: Some(PointerPart::TrayArrow), pointer_down: true, ..props(9) }, pointer: Some((648, 593)) });
    out.push(Scene { name: "basic-tray-open", bar: Bar { xp_arrow: Some(true), tray: vec![blank_icon(); 5], ..props(9) }, pointer: None });
    out
}

fn print_counts(name: &str, rows: &Counts, wrong: &mut Vec<String>) {
    println!("{name}: part | equal | differ | masked");
    for (part, (eq, ne, m)) in rows {
        println!("  {part:<28} {eq:>7} {ne:>7} {m:>7}");
        if *ne > 0 && !part.contains("letters") {
            wrong.push(format!("{name} {part}: {ne} differ"));
        }
    }
}

/// Vista's bar against the Reference PC's captures, by part: the bar, the orb, the task buttons
/// and Quick Launch outside the letters and the live pictures; the letters (Windows 7's stored
/// Segoe UI with ClearType standing for Vista's) reported apart.
#[test]
#[ignore = "reads the Vista Reference PC's private captures (BEVEL95_PRIVATE or private/)"]
fn vista_bar_matches_the_reference_pc() {
    let mut wrong = Vec::new();
    for s in scenes() {
        let shot = capture(s.name);
        let mut rows = compare(&shot, &s);
        // The notification area's scenes: its parts only (their task buttons are not set as the
        // capture's, which were five buttons of passing windows).
        if s.name.starts_with("basic-tray") {
            rows.retain(|part, _| !part.starts_with("task"));
        }
        print_counts(s.name, &rows, &mut wrong);
    }
    let _ = ICON;
    println!("{} parts differ:\n{}", wrong.len(), wrong.join("\n"));
    // Today's count (2026-12-16: the clock's letters, the stand-in Segoe UI): never more; lower the
    // number when a repair brings it down.
    assert!(wrong.len() <= 8, "{} parts differ, 8 known", wrong.len());
}

// ---- the bar's menus, the group's list and the tooltips ----

use bevel_core::paint::{Mark, Menu, MenuEntry, MenuGlyph};

/// Where `fb` (a menu or a tooltip as painted) stands in `shot` near `around` (searched ±`r`), and
/// how many of its pixels differ there (the masked ones left out).
fn best_place(shot: &Framebuffer, fb: &Framebuffer, mask: &dyn Fn(i32, i32) -> bool, around: (i32, i32), r: i32) -> ((i32, i32), usize, usize) {
    let mut best = ((0, 0), usize::MAX, 0);
    let save = |at: (i32, i32), name: &str| {
        if let Some(dir) = std::env::var_os("VISTA_DIFF") {
            let mut out = Framebuffer::new(fb.width * 3, fb.height, 0xFF00_0000);
            for y in 0..fb.height {
                for x in 0..fb.width {
                    let c = shot.get(at.0 + x, at.1 + y);
                    out.set(x, y, fb.get(x, y));
                    out.set(fb.width + x, y, c);
                    out.set(2 * fb.width + x, y, if rgb(c) == rgb(fb.get(x, y)) { 0xFFFF_FFFF } else { 0xFFFF_0000 });
                }
            }
            write_png(&Path::new(&dir).join(format!("{name}.png")), &out);
        }
    };
    for oy in around.1 - r..=around.1 + r {
        for ox in around.0 - r..=around.0 + r {
            let (mut n, mut all) = (0, 0);
            for y in 0..fb.height {
                for x in 0..fb.width {
                    if mask(x, y) || ox + x < 0 || oy + y < 0 || ox + x >= shot.width || oy + y >= shot.height {
                        continue;
                    }
                    all += 1;
                    if rgb(fb.get(x, y)) != rgb(shot.get(ox + x, oy + y)) {
                        n += 1;
                    }
                }
            }
            if n < best.1 {
                best = ((ox, oy), n, all);
            }
        }
    }
    save(best.0, &format!("menu-{}x{}", fb.width, fb.height));
    best
}

/// Where a picture was found, how many of its pixels differ and how many were compared.
type Found = ((i32, i32), usize, usize);

fn entry(label: &str) -> MenuEntry {
    MenuEntry::item(label, None)
}

/// Vista's popup menus (7's painter with Vista's own pictures), its group list and its tooltip
/// against the Reference PC's captures, each found where it stands; the hovered entry is the one
/// that fits best. Reported: the pixels that differ.
#[test]
#[ignore = "reads the Vista Reference PC's private captures (BEVEL95_PRIVATE or private/)"]
fn vista_menus_match_the_reference_pc() {
    let dpi = bevel_core::seven::Dpi::P100;
    let paint_menu = |m: &Menu| {
        let l = bevel_core::seven::popup::layout(m, dpi);
        let mut fb = Framebuffer::new(l.width, l.height, 0xFF00_0000);
        bevel_core::seven::popup::paint(&mut fb, m, &l, dpi);
        fb
    };
    // The task button's window menu (Restore greyed, Maximize bold, Close with Alt+F4).
    let mut window = Menu::new(vec![entry("&Restore"), entry("&Move"), entry("&Size"), entry("Mi&nimize"), entry("Ma&ximize"), MenuEntry::separator(), entry("&Close\tAlt+F4")]);
    for (i, g) in [(0, MenuGlyph::Restore), (3, MenuGlyph::Minimize), (4, MenuGlyph::Maximize), (6, MenuGlyph::Close)] {
        window.entries[i].glyph = Some(g);
    }
    window.entries[0].disabled = true;
    window.entries[4].bold = true;
    window.vista = true;
    // The bar's menu, locked.
    let mut bar = Menu::new(vec![
        MenuEntry::submenu("&Toolbars", None),
        MenuEntry::separator(),
        entry("Ca&scade Windows"),
        entry("Show Windows S&tacked"),
        entry("Show Windows Side &by Side"),
        entry("&Show the Desktop"),
        MenuEntry::separator(),
        entry("Tas&k Manager"),
        MenuEntry::separator(),
        entry("&Lock the Taskbar"),
        entry("P&roperties"),
    ]);
    for e in &mut bar.entries[2..5] {
        e.disabled = true;
    }
    bar.entries[9].mark = Some(Mark::Check);
    bar.vista = true;
    for (name, menu, around) in [("basic-task-menu", window, (235, 455)), ("basic-bar-menu-locked", bar, (400, 360))] {
        let shot = capture(name);
        let mut best: Option<(Option<usize>, Found)> = None;
        for hover in std::iter::once(None).chain((0..menu.entries.len()).map(Some)) {
            let m = Menu { hover, ..menu.clone() };
            let fb = paint_menu(&m);
            let found = best_place(&shot, &fb, &|_, _| false, around, 30);
            if best.as_ref().is_none_or(|b| found.1 < b.1 .1) {
                best = Some((hover, found));
            }
        }
        let (hover, (at, n, all)) = best.unwrap();
        println!("{name}: at {at:?}, entry under the pointer {hover:?}: {n} of {all} differ");
    }
    // The group's list: two Notepads ("Untitled"), their pictures left out.
    let mut list = Menu::new(vec![entry("Untitled"), entry("Untitled")]);
    list.vista = true;
    let l = bevel_core::seven::popup::list_layout(&list, dpi);
    let mut fb = Framebuffer::new(l.width, l.height, 0xFF00_0000);
    bevel_core::seven::popup::list_paint(&mut fb, &list, &l, dpi);
    let icons = |x: i32, y: i32| (12..28).contains(&x) && ((5..21).contains(&y) || (31..47).contains(&y));
    let (at, n, all) = best_place(&capture("basic-group-list"), &fb, &icons, (160, 518), 6);
    println!("basic-group-list: at {at:?}, {}x{}: {n} of {all} differ", l.width, l.height);
    // Quick Launch's "Show desktop" tooltip (the clock's is Vista's larger one with a calendar
    // picture: not built).
    let text = "Show desktop";
    let (w, h) = bevel_core::seven::popup::tooltip_size_vista(text);
    let shot = capture("basic-tooltip-showdesktop");
    let mut fb = Framebuffer::new(w, h, 0xFFFF_FFFF);
    bevel_core::seven::popup::tooltip_paint_vista(&mut fb, text, 0xFFFF_FFFF);
    let corners = |x: i32, y: i32| (x < 2 || x >= w - 2) && (y < 2 || y >= h - 2);
    let (at, n, all) = best_place(&shot, &fb, &corners, (75, 565), 6);
    println!("basic-tooltip-showdesktop: at {at:?}, {w}x{h}: {n} of {all} differ (the corners left out)");
}

/// A probe: which blend of the orb's premultiplied glow over the bar Windows used (the bar's
/// column under it is known: `vista/bar`, the same in every column).
#[test]
#[ignore = "a probe on the Vista Reference PC's captures"]
fn probe_orb_blend() {
    let shot = capture("basic-desktop-empty");
    let orb = theme_image(872);
    let bar = theme_image(737);
    type Blend = fn(u32, u32, u32) -> u32;
    let ways: [(&str, Blend); 6] = [
        ("dst*(255-a)/255 rounded + src", |d, s, a| (s + (d * (255 - a) + 127) / 255).min(255)),
        ("dst*(255-a)/255 floored + src", |d, s, a| (s + d * (255 - a) / 255).min(255)),
        ("dst*(256-a)>>8 + src", |d, s, a| (s + ((d * (256 - a)) >> 8)).min(255)),
        ("(src*255 + dst*(255-a)) rounded", |d, s, a| ((s * 255 + d * (255 - a) + 127) / 255).min(255)),
        ("straight, rounded", |d, s, a| ((s * a + d * (255 - a) + 127) / 255).min(255)),
        ("straight, floored", |d, s, a| ((s * a + d * (255 - a)) / 255).min(255)),
    ];
    for (name, f) in ways {
        let (mut same, mut all) = (0, 0);
        for y in 0..30 {
            for x in 0..54 {
                let p = orb.get(x, y + 8);
                let a = p >> 24;
                if a == 0 || a == 255 {
                    continue;
                }
                let d = bar.get(0, y);
                let c = |sh: u32| f((d >> sh) & 255, (p >> sh) & 255, a);
                let mine = (c(16) << 16) | (c(8) << 8) | c(0);
                all += 1;
                if mine == rgb(shot.get(x, TOP + y)) {
                    same += 1;
                }
            }
        }
        println!("{name}: {same} of {all} see-through pixels equal");
    }
}

/// A probe: the widths of the cut labels the captures show, to find the room Vista gives a label.
#[test]
#[ignore = "a probe"]
fn probe_label_widths() {
    let f = bevel_core::vista::letters();
    for t in ["Untitle...", "Untitled...", "Calcula...", "Calculat...", "C:\\Win...", "C:\\Wind...", "Untitled - P...", "Untitled - Pa...", "10 Notepad", "Untitled - Notepad"] {
        println!("{t}: {}", f.measure(t));
    }
}

// ---- the Start menu against the captures ----

use bevel_core::seven_start;

/// The often-used programs of the captures (after Vista's pinned Internet and E-mail, which
/// Bevel95 does not build), their pictures left out.
const OFTEN: [&str; 8] = [
    "Welcome Center",
    "Windows Media Center",
    "Windows Media Player",
    "Windows Photo Gallery",
    "Windows Live Messenger Download",
    "Windows DVD Maker",
    "Windows Calendar",
    "Windows Meeting Space",
];

/// The Reference PC's Start menu as Bevel95 makes it (with Games, as the PC has it), `programs`
/// of `OFTEN`, the entry `hover` under the pointer, painted on black.
fn vista_start(programs: usize, hover: Option<usize>, pressed: bool, list: Option<bevel_core::seven::menu::List>) -> (Menu, Framebuffer) {
    let rows: Vec<(String, Option<Icon>)> = OFTEN[..programs].iter().map(|n| (n.to_string(), None)).collect();
    let mut menu = seven_start::vista_menu("User", &rows, 569, true);
    if let Some(list) = list {
        seven_start::open_list(&mut menu, list);
    }
    menu.hover = hover;
    let _ = pressed;
    let layout = seven_start::layout(&menu);
    let mut fb = Framebuffer::new(layout.width, layout.height, 0xFF00_0000);
    fonts_and(|fonts| seven_start::paint(&mut fb, fonts, &menu, &layout));
    (menu, fb)
}

/// The index of the entry of `menu` that is `item`.
fn entry_of(menu: &Menu, item: seven_start::Item) -> usize {
    (0..menu.entries.len()).find(|&i| seven_start::item_at(menu, i) == Some(item)).unwrap_or_else(|| panic!("{item:?}"))
}

/// Counts `fb` (the menu, standing at the capture's (0, 1)) against `shot` by part (`part`: `None`
/// masks a pixel), with `fb`'s rows `shift` moved down in the parts `shifted` names (Vista's pinned
/// programs push the often-used ones down 84 rows); writes the differences when VISTA_DIFF is set.
fn compare_menu(name: &str, shot: &Framebuffer, fb: &Framebuffer, part: &dyn Fn(i32, i32) -> Option<String>) -> Counts {
    let mut rows = Counts::new();
    let mut out = Framebuffer::new(fb.width * 3, fb.height, 0xFF00_0000);
    for y in 0..fb.height {
        for x in 0..fb.width {
            let (mine, theirs) = (fb.get(x, y), shot.get(x, y + 1));
            out.set(x, y, mine);
            out.set(fb.width + x, y, theirs);
            let Some(p) = part(x, y) else {
                out.set(2 * fb.width + x, y, 0xFF80_8080);
                continue;
            };
            let e = rows.entry(p).or_default();
            if rgb(mine) == rgb(theirs) {
                e.0 += 1;
                out.set(2 * fb.width + x, y, 0xFFFF_FFFF);
            } else {
                e.1 += 1;
                out.set(2 * fb.width + x, y, 0xFFFF_0000);
            }
        }
    }
    if let Some(dir) = std::env::var_os("VISTA_DIFF") {
        write_png(&Path::new(&dir).join(format!("sm-{name}.png")), &out);
    }
    rows
}

/// The part of the menu a pixel belongs to, for the counts: the left pane's rows (`rows`: the
/// part where the capture's pinned programs stand, masked), the right column's letters, the user
/// tile, All Programs, the search band, the buttons, the rest (the frame and backgrounds).
fn menu_part(x: i32, y: i32, mask: &[Rect]) -> Option<String> {
    if mask.iter().any(|r| r.contains(x, y)) {
        return None;
    }
    // The search box's caret blinks (rows of the box, a column at 13..14).
    if (13..15).contains(&x) && (541..559).contains(&y) {
        return None;
    }
    // The orb's top: a window of its own over the menu's foot (Bevel95's orb stays in the bar).
    if x < 60 && y >= 558 {
        return None;
    }
    Some(
        if x >= 266 && (538..562).contains(&y) {
            "buttons".into()
        } else if x < 261 && y >= 532 {
            if (14..100).contains(&x) && (541..559).contains(&y) { "search hint (letters)".into() } else { "search band".into() }
        } else if x < 261 && y >= 502 {
            if (45..125).contains(&x) && (510..526).contains(&y) { "All Programs (word)".into() } else { "All Programs".into() }
        } else if x >= 261 && y < 70 && (300..368).contains(&x) {
            "user tile".into()
        } else if (270..400).contains(&x) && (75..534).contains(&y) {
            "right column (letters and rows)".into()
        } else {
            "frame and backgrounds".into()
        },
    )
}

/// Vista's Start menu against the Reference PC's captures, by part; the program rows' letters
/// compared apart, moved down by the 84 rows Vista's pinned programs take. Reported: the pixels
/// that differ and what they are.
#[test]
#[ignore = "reads the Vista Reference PC's private captures (BEVEL95_PRIVATE or private/)"]
fn vista_start_matches_the_reference_pc() {
    use seven_start::{Item, Right};
    // The rows of the capture's pinned and often-used programs (masked in the whole-menu counts).
    let rows = Rect::new(9, 9, 250, 392);
    let pointer = |x: i32, y: i32| Rect::new(x, y - 1, 13, 21);
    let (menu, _) = vista_start(0, None, false, None);
    let at = |item| Some(entry_of(&menu, item));
    // (name, capture, hover, pressed, masked)
    type Scene = (&'static str, &'static str, Option<usize>, bool, Vec<Rect>);
    let scenes: Vec<Scene> = vec![
        ("open", "sm-open", None, false, vec![rows]),
        ("open-2", "sm-open-2", None, false, vec![rows]),
        ("documents-hot", "sm-right-hot-documents-later", at(Item::Right(Right::Documents)), false, vec![rows, TILE_MASK, Rect::new(320, 135, 86, 30), pointer(359, 125)]),
        ("user-hot", "sm-right-hot-user", at(Item::User), false, vec![rows, TILE_MASK, Rect::new(300, 95, 106, 40)]),
        ("computer-hot", "sm-right-hot-computer", at(Item::Right(Right::Computer)), false, vec![rows, TILE_MASK, Rect::new(300, 330, 106, 50)]),
        // (the arrow button still fading from an earlier hover, the arrow's menu closing at the
        // right edge: both masked)
        ("all-programs-hot", "sm-allprograms-hot-pointer", at(Item::AllPrograms), false, vec![rows, Rect::new(60, 500, 120, 32), Rect::new(372, 538, 23, 24), Rect::new(396, 380, 10, 189)]),
        ("power-hot", "sm-power-hot-pointer", at(Item::ShutDown), false, vec![rows, Rect::new(200, 480, 206, 58), Rect::new(280, 538, 30, 24)]),
        // (the pointer rests on the lock button's foot: the button is not under it, its normal state)
        ("lock-pointer", "sm-lock-hot-pointer", None, false, vec![rows, Rect::new(330, 550, 15, 19)]),
        ("arrow-hot", "sm-arrow-hot-pointer", at(Item::PowerMenu), false, vec![rows, Rect::new(380, 550, 15, 19), Rect::new(396, 380, 10, 189)]),
    ];
    let mut wrong = Vec::new();
    for (name, cap, hover, pressed, mask) in &scenes {
        let shot = capture(cap);
        let (_, fb) = vista_start(0, *hover, *pressed, None);
        let counts = compare_menu(name, &shot, &fb, &|x, y| menu_part(x, y, mask));
        print_counts(name, &counts, &mut wrong);
    }
    // The often-used programs' names (their pictures masked), moved down 84 rows, and a row under
    // the pointer.
    for (name, cap, hover) in [("program-names", "sm-open", None), ("program-hot", "sm-left-hot-program", Some(1))] {
        let shot = capture(cap);
        let (_, fb) = vista_start(8, hover, false, None);
        let mut moved = Framebuffer::new(fb.width, fb.height, 0xFF00_0000);
        for y in 0..fb.height {
            for x in 0..fb.width {
                moved.set(x, y, fb.get(x, (y - 84).max(0)));
            }
        }
        let tip = Rect::new(120, 160, 290, 40);
        let counts = compare_menu(name, &shot, &moved, &|x, y| {
            let icon = (13..45).contains(&x) && (y - 95).rem_euclid(38) < 34;
            ((9..259).contains(&x) && (95..399).contains(&y) && !icon && !(hover.is_some() && tip.contains(x, y))).then(|| "program rows (letters and rows)".to_string())
        });
        print_counts(name, &counts, &mut wrong);
    }
    // All Programs opened in place: the capture's tree (its pictures masked), and with Accessories
    // opened and scrolled (the scroll bar).
    for (name, cap, open) in [("all-programs", "sm-allprograms", false), ("all-programs-accessories", "sm-allprograms-accessories", true)] {
        let shot = capture(cap);
        let rows = all_programs_rows(open);
        let page = 25;
        let top = if open { 7 } else { 0 };
        let list = bevel_core::seven::menu::List { rows: rows.clone(), top: bevel_core::seven::menu::clamp_top(top, rows.len(), page), open: if open { vec![vec![0]] } else { Vec::new() } };
        let (_, fb) = vista_start(0, None, false, Some(list));
        let icons = |x: i32, y: i32| (11..48).contains(&x) && (11..500).contains(&y) && (y - 11).rem_euclid(19) >= 1 && (y - 11).rem_euclid(19) < 18 && {
            let i = top + ((y - 11) / 19) as usize;
            let depth = rows.get(i).map_or(0, |r| r.depth);
            (13 + 19 * depth..13 + 19 * depth + 16).contains(&x)
        };
        let counts = compare_menu(name, &shot, &fb, &|x, y| {
            if icons(x, y) {
                return None;
            }
            menu_part(x, y, &[]).map(|p| if p == "All Programs (word)" || p == "All Programs" { "Back".into() } else if x < 259 && (9..500).contains(&y) { "tree rows".into() } else { p })
        });
        print_counts(name, &counts, &mut wrong);
    }
    // The arrow button's menu, as the PC showed it (Sleep greyed there; Bevel95's has Hibernate
    // where the PC can hibernate, as the PC did, and Sleep usable), found where it stands.
    let mut power = bevel_core::seven_start::vista_power_menu(true);
    power.entries[6].disabled = true;
    power.vista = true;
    let dpi = bevel_core::seven::Dpi::P100;
    let l = bevel_core::seven::popup::layout(&power, dpi);
    let mut fb = Framebuffer::new(l.width, l.height, 0xFF00_0000);
    bevel_core::seven::popup::paint(&mut fb, &power, &l, dpi);
    let (at, n, all) = best_place(&capture("sm-arrow-menu"), &fb, &|_, _| false, (396, 394), 8);
    println!("arrow-menu: at {at:?}, {}x{}: {n} of {all} differ", l.width, l.height);
    println!("{} parts differ:\n{}", wrong.len(), wrong.join("\n"));
    // Today's counts (2026-12-16): never more; lower them when a repair brings them down.
    assert!(wrong.len() <= 46, "{} parts differ, 46 known", wrong.len());
    assert!(n <= 26072, "the arrow button's menu: {n} pixels differ, 26072 known");
}

/// Preview pictures of the Vista style for looking at (lossless PNG, size 1), written into
/// `private/probes/vista-pc/preview`: the bar with three tasks, a hot and a pressed button, the open
/// Start menu, All Programs with Accessories open, the arrow button's menu, a tooltip, the bar's
/// right-click menu. Bevel95's own painting only (no capture is read). Run on request:
/// `cargo test -p bevel-core --test vista_pc -- --ignored write_vista_previews --nocapture`.
#[test]
#[ignore = "writes preview pictures into private/; run on request"]
fn write_vista_previews() {
    use TaskState::{Active, Normal};
    let dir = private().join("probes").join("vista-pc").join("preview");
    std::fs::create_dir_all(&dir).unwrap();
    let desktop = 0xFF1F_5C6B;
    let three = || vec![task("Untitled - Notepad", Normal), task("Calculator", Normal), task("Untitled - Paint", Active)];
    let screen = |bar: &Bar| {
        let mut fb = Framebuffer::new(800, 600, desktop);
        let mut strip = Framebuffer::new(800, 30, 0xFF00_0000);
        fonts_and(|fonts| bevel_core::vista::paint_bar(&mut strip, fonts, bar));
        fb.blit(&strip, 0, 570);
        fb
    };
    let bar_only = |bar: &Bar, name: &str| {
        let s = screen(bar);
        write_png(&dir.join(name), &cut(&s, 0, 570, 800, 30));
    };
    bar_only(&vista_bar(three(), 5, None), "bar-three-tasks.png");
    bar_only(&Bar { pointer: Some(PointerPart::Task(0)), ..vista_bar(three(), 5, None) }, "bar-task-hot.png");
    bar_only(&Bar { pointer: Some(PointerPart::Task(1)), pointer_down: true, ..vista_bar(three(), 5, None) }, "bar-task-pressed.png");
    // The Start menu over the screen (its see-through corners show the desktop), the bar's orb pressed.
    let open_bar = Bar { start_pressed: true, ..vista_bar(three(), 5, None) };
    let with_menu = |hover: Option<usize>, list: Option<bevel_core::seven::menu::List>| {
        let rows: Vec<(String, Option<Icon>)> = OFTEN.iter().map(|n| (n.to_string(), None)).collect();
        let mut menu = seven_start::vista_menu("User", &rows, 569, false);
        if let Some(list) = list {
            seven_start::open_list(&mut menu, list);
        }
        menu.hover = hover;
        let layout = seven_start::layout(&menu);
        let mut s = screen(&open_bar);
        let mut m = cut(&s, 0, 1, layout.width, layout.height);
        fonts_and(|fonts| seven_start::paint(&mut m, fonts, &menu, &layout));
        s.blit(&m, 0, 1);
        (menu, s)
    };
    let (menu, s) = with_menu(Some(1), None);
    write_png(&dir.join("start-menu-open.png"), &s);
    // All Programs in place, Accessories open, a row under the pointer.
    let rows = all_programs_rows(true);
    let list = bevel_core::seven::menu::List { rows: rows.clone(), top: 7, open: vec![vec![0]] };
    let (_, s) = with_menu(Some(17), Some(list));
    write_png(&dir.join("start-menu-all-programs.png"), &s);
    // The arrow button's menu beside it (the arrow under the pointer).
    let arrow = entry_of(&menu, seven_start::Item::PowerMenu);
    let (_, mut s) = with_menu(Some(arrow), None);
    let mut power = seven_start::vista_power_menu(true);
    power.vista = true;
    let dpi = bevel_core::seven::Dpi::P100;
    let l = bevel_core::seven::popup::layout(&power, dpi);
    let mut fb = Framebuffer::new(l.width, l.height, desktop);
    bevel_core::seven::popup::paint(&mut fb, &power, &l, dpi);
    s.blit(&fb, 396, 563 - l.height);
    write_png(&dir.join("start-menu-power-menu.png"), &s);
    // A tooltip over the bar ("Show desktop"), and the bar's right-click menu.
    let mut s = screen(&vista_bar(three(), 5, None));
    let text = "Show desktop";
    let (w, h) = bevel_core::seven::popup::tooltip_size_vista(text);
    let mut tip = Framebuffer::new(w, h, desktop);
    bevel_core::seven::popup::tooltip_paint_vista(&mut tip, text, desktop);
    s.blit(&tip, 60, 545);
    write_png(&dir.join("tooltip.png"), &cut(&s, 0, 500, 400, 100));
    let mut bar_menu = Menu::new(vec![
        MenuEntry::submenu("&Toolbars", None),
        MenuEntry::separator(),
        entry("Ca&scade Windows"),
        entry("Show Windows S&tacked"),
        entry("Show Windows Side &by Side"),
        entry("&Show the Desktop"),
        MenuEntry::separator(),
        entry("Tas&k Manager"),
        MenuEntry::separator(),
        entry("&Lock the Taskbar"),
        entry("P&roperties"),
    ]);
    bar_menu.entries[9].mark = Some(Mark::Check);
    bar_menu.vista = true;
    bar_menu.hover = Some(7);
    let l = bevel_core::seven::popup::layout(&bar_menu, dpi);
    let mut fb = Framebuffer::new(l.width, l.height, desktop);
    bevel_core::seven::popup::paint(&mut fb, &bar_menu, &l, dpi);
    let mut s = screen(&vista_bar(three(), 5, None));
    s.blit(&fb, 400, 570 - l.height);
    write_png(&dir.join("bar-menu.png"), &cut(&s, 300, 570 - l.height - 10, 500, l.height + 40));
    println!("wrote the previews into {}", dir.display());
}

/// The orb's rows above the bar (rows 562..569 of the 800x600 captures) against the captures,
/// normal, under the pointer, pressed with the Start menu open: its opaque pixels compared as they
/// are; its see-through ones laid over what is behind (the Start menu as Bevel95 paints it, or the
/// desktop's row 561 above them as a stand-in for the wallpaper behind).
#[test]
#[ignore = "reads the Vista Reference PC's private captures (BEVEL95_PRIVATE or private/)"]
fn vista_orb_top_matches_the_reference_pc() {
    use bevel_core::vista::{ORB_TOP_H, ORB_W, paint_orb_top};
    let (_, menu) = vista_start(0, None, false, None);
    for (name, state, behind_menu) in [("basic-desktop-empty", 0, false), ("basic-orb-hot", 1, false), ("basic-orb-menu-open", 2, false), ("sm-open", 2, true)] {
        let shot = capture(name);
        let (mut opaque, mut opaque_eq, mut soft, mut soft_eq) = (0, 0, 0, 0);
        let mut over = Framebuffer::new(ORB_W, ORB_TOP_H, 0);
        for y in 0..ORB_TOP_H {
            for x in 0..ORB_W {
                let behind = if behind_menu { menu.get(x, TOP - ORB_TOP_H + y - 1) } else { shot.get(x, TOP - ORB_TOP_H - 1) };
                over.set(x, y, behind);
            }
        }
        let mut clear = Framebuffer::new(ORB_W, ORB_TOP_H, 0);
        paint_orb_top(&mut clear, state);
        paint_orb_top(&mut over, state);
        for y in 0..ORB_TOP_H {
            for x in 0..ORB_W {
                let a = {
                    let mut w = Framebuffer::new(1, 1, 0xFFFF_FFFF);
                    let mut b = Framebuffer::new(1, 1, 0xFF00_0000);
                    let mut one_w = Framebuffer::new(ORB_W, ORB_TOP_H, 0xFFFF_FFFF);
                    paint_orb_top(&mut one_w, state);
                    w.set(0, 0, one_w.get(x, y));
                    b.set(0, 0, clear.get(x, y));
                    255 - ((w.get(0, 0) & 0xFF) - (b.get(0, 0) & 0xFF))
                };
                let theirs = rgb(shot.get(x, TOP - ORB_TOP_H + y));
                if a == 0 {
                    continue;
                } else if a == 255 {
                    opaque += 1;
                    opaque_eq += usize::from(rgb(clear.get(x, y)) == theirs);
                } else {
                    soft += 1;
                    soft_eq += usize::from(rgb(over.get(x, y)) == theirs);
                }
            }
        }
        println!("{name} (state {state}): opaque {} of {opaque} differ; see-through {} of {soft} differ", opaque - opaque_eq, soft - soft_eq);
    }
}

/// The Reference PC's All Programs (the capture's names, top to bottom), with Accessories open.
fn all_programs_rows(accessories: bool) -> Vec<bevel_core::seven::menu::ListRow> {
    use bevel_core::seven::menu::ListRow;
    let items = [
        "Default Programs",
        "Internet Explorer",
        "Windows Calendar",
        "Windows Contacts",
        "Windows Defender",
        "Windows DVD Maker",
        "Windows Live Messenger Download",
        "Windows Mail",
        "Windows Media Center",
        "Windows Media Player",
        "Windows Meeting Space",
        "Windows Movie Maker",
        "Windows Photo Gallery",
        "Windows Update",
    ];
    let inner = [
        "Calculator",
        "Command Prompt",
        "Connect to a Network Projector",
        "Notepad",
        "Paint",
        "Remote Desktop Connection",
        "Run",
        "Snipping Tool",
        "Sound Recorder",
        "Sync Center",
        "Welcome Center",
        "Windows Explorer",
        "Windows Sidebar",
        "WordPad",
    ];
    let row = |name: &str, depth: i32, folder: bool, path: Vec<usize>, item: Option<usize>| ListRow { name: name.into(), icon: None, depth, folder, path, item };
    let mut rows: Vec<ListRow> = items.iter().enumerate().map(|(i, n)| row(n, 0, false, Vec::new(), Some(i))).collect();
    for (j, f) in ["Accessories", "Extras and Upgrades", "Games", "Maintenance", "Startup"].iter().enumerate() {
        rows.push(row(f, 0, true, vec![j], None));
        if j == 0 && accessories {
            rows.extend(inner.iter().enumerate().map(|(i, n)| row(n, 1, false, vec![0], Some(i))));
            for (k, g) in ["Ease of Access", "System Tools", "Tablet PC"].iter().enumerate() {
                rows.push(row(g, 1, true, vec![0, k], None));
            }
        }
    }
    rows
}

/// A probe: how Windows laid explorer.exe's straight-alpha power and lock buttons over the menu
/// (each candidate blend counted against the capture, over the right column's own picture).
#[test]
#[ignore = "a probe"]
fn probe_button_blend() {
    let shot = capture("sm-open");
    let b = std::fs::read(private().join("probes").join("vista-pc").join("theme").join("explorer").join("BITMAP").join("7051.bmp")).unwrap();
    let off = u32::from_le_bytes([b[10], b[11], b[12], b[13]]) as usize;
    let (menu, _) = vista_start(0, None, false, None);
    let _ = menu;
    let mut back = Framebuffer::new(800, 600, 0xFF00_0000);
    let right = Icon { width: 8, height: 427, pixels: theme_image(706).pixels };
    bevel_core::vista::paint_pm(&mut back, &right, 1, 0, (0, 7, 7, 2), Rect::new(261, 1, 145, 569));
    type F = fn(u32, u32, u32) -> u32;
    let ways: [(&str, F); 10] = [
        ("c*a>>8 + d*(255-a)>>8", |c, a, d| ((c * a) >> 8) + ((d * (255 - a)) >> 8)),
        ("c*(a+1)>>8 + d", |c, a, d| ((c * (a + 1)) >> 8) + (d * (255 - a) + 127) / 255),
        ("(c*a + c*a>>8)>>8", |c, a, d| ((c * a + ((c * a) >> 8)) >> 8) + (d * (255 - a) + 127) / 255),
        ("floor both", |c, a, d| c * a / 255 + d * (255 - a) / 255),
        ("round premult + round over", |c, a, d| (c * a + 127) / 255 + (d * (255 - a) + 127) / 255),
        ("floor premult + round over", |c, a, d| c * a / 255 + (d * (255 - a) + 127) / 255),
        ("straight rounded", |c, a, d| (c * a + d * (255 - a) + 127) / 255),
        ("straight floored", |c, a, d| (c * a + d * (255 - a)) / 255),
        ("x257 >>16", |c, a, d| ((c * a + d * (255 - a)) * 257 + 32768) >> 16),
        ("(a+1)>>8", |c, a, d| (c * (a + 1) + d * (256 - (a + 1))) >> 8),
    ];
    for (name, f) in ways {
        let (mut same, mut all) = (0, 0);
        for (k, x0) in [(1usize, 266), (5, 319)] {
            for y in 0..24 {
                for x in 0..53 {
                    let i = off + ((23 - y) as usize * 318 + 53 * k + x as usize) * 4;
                    let a = u32::from(b[i + 3]);
                    let d = back.get(x0 + x, 539 + y);
                    let p = shot.get(x0 + x, 539 + y);
                    for (sh, c) in [(16, b[i + 2]), (8, b[i + 1]), (0, b[i])] {
                        all += 1;
                        if f(u32::from(c), a, (d >> sh) & 255).min(255) == (p >> sh) & 255 {
                            same += 1;
                        }
                    }
                }
            }
        }
        println!("{name}: {same} of {all} channels");
    }
}

/// A probe: where a line of the stored letters matches a capture's best (its pen's place).
#[test]
#[ignore = "a probe"]
fn probe_letters_place() {
    let tree = capture("sm-allprograms-accessories");
    for (s, r) in [("Windows Mail", Rect::new(38, 14, 80, 16)), ("Calculator", Rect::new(57, 166, 70, 16))] {
        let font = bevel_core::text::segoe(12, false);
        let mut best = (usize::MAX, 0, 0);
        for x in r.x - 8..r.x + 4 {
            for y in r.y - 8..r.y + 4 {
                let mut fb = Framebuffer::new(r.w + 20, r.h + 8, 0xFFFF_FFFF);
                font.draw(&mut fb, x - (r.x - 10), y - (r.y - 4), s, 0xFF00_0000);
                let n = (0..fb.height).flat_map(|yy| (0..fb.width).map(move |xx| (xx, yy))).filter(|&(xx, yy)| rgb(fb.get(xx, yy)) != rgb(tree.get(r.x - 10 + xx, r.y - 4 + yy))).count();
                if n < best.0 {
                    best = (n, x, y);
                }
            }
        }
        println!("{s}: pen at {}, cell top at {} (capture rows): {} differ", best.1, best.2, best.0);
    }
    let shot = capture("sm-open");
    let cases: [(&str, bool, u32, u32, Rect); 3] = [
        ("Start Search", true, 0xFF57_5757, 0xFFFF_FFFF, Rect::new(26, 543, 80, 15)),
        ("Welcome Center", false, 0xFF28_2828, 0xFFFF_FFFF, Rect::new(55, 106, 110, 16)),
        ("Documents", false, 0xFFFF_FFFF, 0, Rect::new(272, 118, 80, 18)),
    ];
    for (s, italic, ink, back, r) in cases {
        let font = bevel_core::text::segoe(12, italic);
        let mut best = (usize::MAX, 0, 0);
        for x in r.x - 10..r.x + 6 {
            for y in r.y - 8..r.y + 4 {
                let mut fb = cut(&shot, r.x - 10, r.y - 4, r.w + 20, r.h + 8);
                // the capture's background under the letters: the row's first pixel
                for yy in 0..fb.height {
                    let b = if back == 0 { fb.get(0, yy) } else { back };
                    for xx in 0..fb.width {
                        fb.set(xx, yy, b);
                    }
                }
                font.draw(&mut fb, x - (r.x - 10), y - (r.y - 4), s, ink);
                let n = (0..fb.height).flat_map(|yy| (0..fb.width).map(move |xx| (xx, yy))).filter(|&(xx, yy)| rgb(fb.get(xx, yy)) != rgb(shot.get(r.x - 10 + xx, r.y - 4 + yy))).count();
                if n < best.0 {
                    best = (n, x, y);
                }
            }
        }
        println!("{s}: pen at {}, cell top at {} (capture rows): {} differ", best.1, best.2, best.0);
    }
}

/// The user tile: Vista shows the hovered entry's own picture there after a moment (not built).
const TILE_MASK: Rect = Rect::new(295, 0, 80, 72);

#[allow(dead_code)]
fn unused(_: Icon, _: Rect) {}
