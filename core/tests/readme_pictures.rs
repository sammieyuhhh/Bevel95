//! Pictures for the README and the project's page, painted by Bevel95's own code from made-up
//! data (never from anyone's screen, never from the golden scenes that copy an old Windows
//! screen). Not golden pictures: no test compares them, and nothing here runs by default.
//!
//! Every picture comes as a pair with the same layout: `<name>.png` and `<name>-2x.png`, twice as
//! wide and tall, for screens at 200%. For the 95, 98 and 2000 looks the twin is the program's own
//! painting at twice the size (a whole size: every pixel repeated, as the bar enlarges its 1x
//! picture); for the XP and 7 styles it is a real painting at that size through the program's own
//! path (XP: the upscaled way from Bevel95's 4x masters, `xp4`; 7: drawn in the screen's own
//! pixels at its scale, `seven::Dpi`), never a doubled picture. Windows 7's own rule makes its twin
//! twice as wide but not always twice as tall (its 200% bar is 72 rows, not 80).
//!
//! What is written (into the folder named by `BEVEL95_README_PICTURES`, else this build's
//! temporary folder):
//! - `bar-<look>-left`, `bar-<look>-right`: the bar laid out for a wide screen (1920 pixels at
//!   size 1), its left and its right 600 pixels at size 1, the twins at size 2.
//! - `bar-<look>-size<N>-left`: the bar at size N (each look's sizes), its left 600 pixels; the
//!   twin at size 2N, its left 1200.
//! - `explorer-<look>-small` (a window 300 wide at size 1, painted at size 2; the twin at 4) and
//!   `explorer-<look>-wide` (600 wide at size 1; the twin at 2), each cut at the window's edge.
//! - `ie-98`, `ie-2000`: Internet Explorer's frame 600 wide at size 1, the twin at 2; the page
//!   inside is the web engine's and stays white here.
//! - `sheet-bars.png`, `sheet-explorers.png`: for checking only, every picture of the group
//!   stacked at its real pixels with its file name under it.
//!
//! Run: `cargo test -p bevel-core --test readme_pictures -- --ignored --exact write_readme_pictures --nocapture`

use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Icon, Rect};
use bevel_core::kit::Form;
use bevel_core::paint::{self, Bar, LiveIcon, Task, TaskState};
use bevel_core::scale::Scale;
use bevel_core::seven::Dpi;
use bevel_core::text::{Font, Fonts, fixture_name};
use bevel_core::theme::{BarStyle, Era, Theme, WIN7, WIN95, WIN98, WIN2000, WINXP, rgb};

/// The bar's width at size 1 (a wide screen): at size N the screen is N times as wide, so the
/// bar's layout is the same at every size.
const SCREEN_1X: i32 = 1920;
const CROP: i32 = 600;
const CLOCK: &str = "9:41 AM";
const WIDEST: &str = "12:00 AM";
/// The 7 style's second line (made up).
const DATE: &str = "11/28/2026";

fn load_font(theme: &Theme, bold: bool) -> Font {
    let path = PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("fixtures").join(fixture_name(
        theme.font_face,
        theme.font_px,
        bold,
    ));
    let src = std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
    Font::parse(&src).unwrap().with_period_glyphs()
}

fn png_bytes(fb: &Framebuffer) -> Vec<u8> {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, fb.width as u32, fb.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    bytes
}

/// The part `r` of `fb` as a picture of its own.
fn part_of(fb: &Framebuffer, r: Rect) -> Framebuffer {
    let mut out = Framebuffer::new(r.w, r.h, 0);
    out.blit_part(fb, r, 0, 0);
    out
}

/// A look as a person chooses it: the three classic looks and the two bar styles.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Look {
    W95,
    W98,
    W2000,
    Xp,
    Seven,
}

const LOOKS: [Look; 5] = [Look::W95, Look::W98, Look::W2000, Look::Xp, Look::Seven];

impl Look {
    fn name(self) -> &'static str {
        match self {
            Look::W95 => "95",
            Look::W98 => "98",
            Look::W2000 => "2000",
            Look::Xp => "xp",
            Look::Seven => "7",
        }
    }

    /// The look Bevel95's own windows are drawn in (2000's under XP and 7).
    fn era(self) -> Era {
        match self {
            Look::W95 => Era::Win95,
            Look::W98 => Era::Win98,
            _ => Era::Win2000,
        }
    }

    fn theme(self) -> &'static Theme {
        match self {
            Look::W95 => &WIN95,
            Look::W98 => &WIN98,
            Look::W2000 => &WIN2000,
            Look::Xp => &WINXP,
            Look::Seven => &WIN7,
        }
    }

    /// The sizes shown in the "sizes" set, in quarters (XP and 7 also 4; 7 also 1.25 and 1.5).
    fn sizes(self) -> &'static [i32] {
        match self {
            Look::W95 | Look::W98 | Look::W2000 => &[4, 8, 12],
            Look::Xp => &[4, 8, 12, 16],
            Look::Seven => &[4, 5, 6, 8, 12, 16],
        }
    }
}

/// One of the sample windows: its title, its 16x16 picture and, where its program gives Windows
/// one, its 32x32 (what the program sets as its window's large icon: `kit::set_program_icons`).
struct Sample {
    title: &'static str,
    small: Icon,
    big: Option<Icon>,
}

/// The same five windows in every look, each with the pictures its program shows in that look
/// (under XP and 7 Bevel95's own windows are drawn in the 2000 look): a folder window, Internet
/// Explorer on its start page, Solitaire, Minesweeper, the Calculator.
fn samples(era: Era) -> Vec<Sample> {
    use bevel_core::window_icons::{self, ClassicWindow};
    vec![
        Sample { title: "My Computer", small: window_icons::icon(era, ClassicWindow::MyComputer), big: None },
        Sample {
            title: "Bevel95 Start Page - Microsoft Internet Explorer",
            small: bevel_core::web::art::title_picture(era),
            big: None,
        },
        Sample {
            title: "Solitaire",
            small: bevel_core::solitaire::art::icon(era, 16),
            big: Some(bevel_core::solitaire::art::icon(era, 32)),
        },
        Sample {
            title: bevel_core::minefield::form::TITLE,
            small: bevel_core::minefield::art::icon(era, 16),
            big: Some(bevel_core::minefield::art::icon(era, 32)),
        },
        Sample {
            title: bevel_core::calculator::form::TITLE,
            small: bevel_core::calculator::art::icon(era, 16),
            big: Some(bevel_core::calculator::art::icon(era, 32)),
        },
    ]
}

/// What the bar shows: the five windows, the first in front; Quick Launch where the look has it
/// by default; Bevel95's own network, battery and speaker pictures (in the bar's order: its own
/// two, then Windows' icons); the clock.
fn bar_state(look: Look) -> Bar {
    use bevel_core::status::{self, Network, Power};
    let era = look.era();
    let tasks = samples(era)
        .into_iter()
        .enumerate()
        .map(|(i, s)| Task {
            title: s.title.to_string(),
            icon: Some(s.small),
            state: if i == 0 { TaskState::Active } else { TaskState::Normal },
        })
        .collect();
    let quick_launch = (look.theme().bar_style == BarStyle::Classic && bevel_core::quick_launch::on_by_default(era))
        .then(|| {
            let icons = bevel_core::quick_launch::builtins(era)
                .iter()
                .map(|&b| bevel_core::quick_launch::picture(era, b))
                .collect();
            bevel_core::quick_launch::Band { icons, ..Default::default() }
        });
    let net = Network { connected: true, ..Network::default() };
    let power = Power { battery: true, on_ac: Some(false), charging: false, percent: Some(87), seconds_left: None };
    let mut bar = Bar {
        tasks,
        tray: vec![
            Some(status::network_icon(era, &net)),
            Some(status::power_icon(era, &power)),
            Some(bevel_core::icons::speaker(false)),
        ],
        clock: CLOCK.to_string(),
        clock_widest: WIDEST.to_string(),
        quick_launch,
        ..Bar::default()
    };
    if look == Look::Seven {
        // The slots' 32x32 pictures: the program's own large one, else (None) its 16 doubled.
        bar.big_icons = samples(era).into_iter().map(|s| s.big).collect();
        bar.date = DATE.to_string();
        bar.task_windows = vec![1; 5];
        bar.tray_all_shown = true;
    }
    bar
}

/// The whole bar at `quarters`, as the bar paints it (`bar.rs`'s paint): the classic looks at 1x,
/// enlarged; XP at 1x, then (above size 1) the parts with masters laid again from Bevel95's 4x
/// masters, and the programs' pictures at their final size over it; 7 in the screen's own pixels at
/// its scale.
fn bar_at(look: Look, quarters: i32) -> Framebuffer {
    let theme = look.theme();
    let (regular, bold) = (load_font(theme, false), load_font(theme, true));
    let fonts = Fonts { regular: &regular, bold: &bold };
    let mut bar = bar_state(look);
    let scale = Scale::from_quarters(quarters);
    match look {
        Look::Seven => {
            // (since 2026-12-15 every size is the 100% bar times the size: here enlarged exactly)
            let dpi = Dpi::P100;
            bar.seven_dpi = dpi;
            let mut fb = Framebuffer::new(SCREEN_1X, dpi.height(), 0);
            paint::paint_bar(&mut fb, theme, &fonts, &bar);
            scale.enlarge(&fb)
        }
        Look::Xp => {
            // The live pictures at their final size (also at size 1), where the program gives one
            // as large: the window's large icon shrunk to the box (`final_pictures`'s `window`).
            let era = look.era();
            let bigs: Vec<Option<Icon>> = samples(era).into_iter().map(|s| s.big).collect();
            let mut finals = Vec::new();
            for (which, r) in paint::live_icon_boxes(theme, &fonts, SCREEN_1X, &bar) {
                let LiveIcon::Task(t) = which else { continue };
                let side = scale.rect(r).w;
                if let Some(big) = bigs.get(t).cloned().flatten().filter(|b| b.width >= side) {
                    bar.drawn_later.push(which);
                    finals.push((r, big.downscaled(side)));
                }
            }
            let mut fb = Framebuffer::new(SCREEN_1X, theme.bar.height, 0);
            let (_, ops) = bevel_core::xp4::record(|| paint::paint_bar(&mut fb, theme, &fonts, &bar));
            let mut screen = if quarters > 4 { bevel_core::xp4::upscale(&fb, &ops, scale) } else { fb };
            for (r, icon) in &finals {
                assert!(paint::draw_final_icon(&mut screen, scale, *r, icon));
            }
            screen
        }
        _ => {
            let mut fb = Framebuffer::new(SCREEN_1X, theme.bar.height, 0);
            paint::paint_bar(&mut fb, theme, &fonts, &bar);
            scale.enlarge(&fb)
        }
    }
}

fn left(fb: &Framebuffer, w: i32) -> Framebuffer {
    part_of(fb, Rect::new(0, 0, w.min(fb.width), fb.height))
}

fn right(fb: &Framebuffer, w: i32) -> Framebuffer {
    let w = w.min(fb.width);
    part_of(fb, Rect::new(fb.width - w, 0, w, fb.height))
}

/// The size's name in a file name: "1", "1.25", "2".
fn size_name(quarters: i32) -> String {
    Scale::from_quarters(quarters).label()
}

/// A small Explorer window at 1x in `era`, `size` (1x) outside: the tree Desktop > My Computer >
/// (C:) read and (C:) selected in it, a handful of made-up folders on the right in large icons, no
/// web view, the window in front.
fn explorer(era: Era, size: (i32, i32), tree_pane: Option<i32>) -> Framebuffer {
    use bevel_core::desktop_icons::{Item, Picture};
    use bevel_core::folder::art::{self, DriveKind, Small};
    use bevel_core::folder::menus::Nav;
    use bevel_core::folder::pane::{NodeKind as K, NodeSpec, Tree};
    use bevel_core::folder::{FolderWindow, Space, tree_art};
    let theme = match era {
        Era::Win95 => &WIN95,
        Era::Win98 => &WIN98,
        Era::Win2000 => &WIN2000,
    };
    let (regular, bold) = (load_font(theme, false), load_font(theme, true));
    let fonts = Fonts { regular: &regular, bold: &bold };
    let spec = |id: &str, name: &str, kind: K, has_rows: bool| NodeSpec {
        id: id.into(),
        name: name.into(),
        kind,
        has_rows,
        hidden: false,
    };
    let drive = if era == Era::Win2000 { "Local Disk (C:)" } else { "(C:)" };
    let mut tree = Tree::new();
    let _ = tree.wanted();
    let mut on_desktop = vec![
        spec("::my-computer", "My Computer", K::MyComputer, true),
        spec("::recycle-bin", "Recycle Bin", K::RecycleBin, false),
    ];
    if era != Era::Win95 {
        on_desktop.insert(
            if era == Era::Win98 { 1 } else { 0 },
            spec("::my-documents", "My Documents", K::MyDocuments, true),
        );
    }
    tree.set_rows("::desktop", on_desktop);
    tree.set_rows(
        "::my-computer",
        vec![
            spec("A:\\", "3\u{bd} Floppy (A:)", K::Drive(DriveKind::Floppy), true),
            spec("C:\\", drive, K::Drive(DriveKind::Fixed), true),
            spec("D:\\", "(D:)", K::Drive(DriveKind::CdRom), true),
            spec("::control-panel", "Control Panel", K::ControlPanel, false),
        ],
    );
    let names = ["Documents", "Games", "Music", "Pictures"];
    tree.set_rows("C:\\", names.iter().map(|n| spec(&format!("C:\\{n}"), n, K::Folder, false)).collect());
    tree.follow(vec!["::my-computer".into(), "C:\\".into()], 20);
    let title = if era == Era::Win2000 { drive.to_string() } else { format!("Exploring - {drive}") };
    let icon = tree_art::explorer(era);
    let mut w = FolderWindow::new(era, &title, icon.clone(), true, size);
    w.layout(&fonts);
    if era != Era::Win95 {
        let address = if era == Era::Win98 { "C:\\" } else { drive };
        w.show_place(drive, icon.clone(), true, address, art::listed(era, Small::Drive(DriveKind::Fixed)));
        w.set_nav(Nav { up: true, ..Nav::default() });
    }
    w.title = title;
    w.icon = icon;
    w.place_name = drive.into();
    w.exploring = true;
    w.tree = tree;
    w.show_tree(true);
    // A narrow window's tree pane dragged narrower, so the icons keep room (a person can).
    if let Some(pane) = tree_pane {
        w.tree_width = pane;
    }
    let item = |name: &str| Item {
        id: format!("C:\\{name}"),
        name: name.to_string(),
        picture: Picture::Folder,
        shortcut: false,
        folder: true,
        type_name: "File Folder".into(),
        size: 0,
        modified: 0,
    };
    w.set_items(names.iter().map(|n| item(n)).collect());
    w.spaces.insert("C:\\".into(), Space { free: 312 << 30, capacity: 476 << 30 });
    w.disk_free = Some(312 << 30);
    w.tree_focus = true;
    w.layout(&fonts);
    w.tree_selection_shown();
    if tree_pane.is_some() {
        // (the narrow pane scrolled back to its left edge, as a person would see it after a look
        // at the top of the tree)
        w.tree.scroll_x = 0;
    }
    let (ww, wh) = w.size_now();
    let mut fb = Framebuffer::new(ww, wh, 0);
    w.paint(&mut fb, theme, &fonts);
    fb
}

/// Internet Explorer's frame in `era` (98: IE 4.01, 2000: IE 5.01), 600 x 411 at 1x, on Bevel95's
/// start page as it opens. The page itself is drawn by Windows' web engine, which a test does not
/// start: its pane stays white.
fn browser(era: Era) -> Framebuffer {
    use bevel_core::web::BrowserWindow;
    let theme = if era == Era::Win2000 { &WIN2000 } else { &WIN98 };
    let (regular, bold) = (load_font(theme, false), load_font(theme, true));
    let fonts = Fonts { regular: &regular, bold: &bold };
    let mut w = BrowserWindow::new(era, (600, 411));
    w.layout(&fonts);
    w.with_nav(|n| {
        n.going_home();
        n.starting("about:blank");
        n.source_changed("about:blank");
        n.title_changed("Bevel95 Start Page");
        n.completed();
        n.history_changed(false, false);
    });
    w.layout(&fonts);
    let (width, height) = w.size();
    let mut fb = Framebuffer::new(width, height, 0);
    w.paint(&mut fb, theme, &fonts);
    fb
}

/// The pictures stacked at their real pixels on white, each with its file name under it.
fn sheet(pictures: &[(String, Framebuffer)]) -> Framebuffer {
    const CAPTION: i32 = 18;
    const GAP: i32 = 10;
    let font = load_font(&WIN2000, false);
    let width = pictures.iter().map(|(_, p)| p.width).max().unwrap_or(1) + 2 * GAP;
    let height = pictures.iter().map(|(_, p)| p.height + CAPTION + GAP).sum::<i32>() + GAP;
    let mut out = Framebuffer::new(width, height, rgb(0xFFFFFF));
    let mut y = GAP;
    for (name, p) in pictures {
        out.blit(p, GAP, y);
        y += p.height + 3;
        font.draw(&mut out, GAP, y, name, rgb(0x000000));
        y += CAPTION - 3 + GAP;
    }
    out
}

fn out_dir() -> PathBuf {
    match std::env::var_os("BEVEL95_README_PICTURES") {
        Some(dir) => PathBuf::from(dir),
        None => PathBuf::from(env!("CARGO_TARGET_TMPDIR")).join("readme-pictures"),
    }
}

fn write(dir: &Path, name: &str, fb: &Framebuffer, list: &mut Vec<(String, Framebuffer)>) {
    let file = format!("{name}.png");
    std::fs::write(dir.join(&file), png_bytes(fb)).unwrap_or_else(|e| panic!("{file}: {e}"));
    println!("{file}: {} x {}", fb.width, fb.height);
    list.push((file, fb.clone()));
}

/// Writes every pair (see the module's notes) and the two sheets.
#[test]
#[ignore = "writes the README's pictures into BEVEL95_README_PICTURES (else the build's temporary folder); run it on request"]
fn write_readme_pictures() {
    let dir = out_dir();
    std::fs::create_dir_all(&dir).unwrap();
    let mut bars = Vec::new();
    for look in LOOKS {
        let n = look.name();
        let (one, two) = (bar_at(look, 4), bar_at(look, 8));
        assert_eq!(two.width, 2 * one.width, "the twin twice as wide");
        // (Windows 7 drew its 200% bar 72 rows high, not 80: its own rule, kept.)
        assert!(look == Look::Seven || two.height == 2 * one.height, "the twin twice as tall");
        write(&dir, &format!("bar-{n}-left"), &left(&one, CROP), &mut bars);
        write(&dir, &format!("bar-{n}-left-2x"), &left(&two, 2 * CROP), &mut bars);
        write(&dir, &format!("bar-{n}-right"), &right(&one, CROP), &mut bars);
        write(&dir, &format!("bar-{n}-right-2x"), &right(&two, 2 * CROP), &mut bars);
    }
    for look in LOOKS {
        let n = look.name();
        for &q in look.sizes() {
            let s = size_name(q);
            let (one, two) = (bar_at(look, q), bar_at(look, 2 * q));
            assert!(look == Look::Seven || two.height == 2 * one.height, "size {s}: the twin twice as tall");
            write(&dir, &format!("bar-{n}-size{s}-left"), &left(&one, CROP), &mut bars);
            write(&dir, &format!("bar-{n}-size{s}-left-2x"), &left(&two, 2 * CROP), &mut bars);
        }
    }
    let mut windows = Vec::new();
    for (look, era) in [(Look::W95, Era::Win95), (Look::W98, Era::Win98), (Look::W2000, Era::Win2000)] {
        let n = look.name();
        // (98's toolbar is the tallest: its window 40 taller, so its four folders show whole)
        let small = explorer(era, (300, if era == Era::Win98 { 300 } else { 260 }), Some(112));
        write(&dir, &format!("explorer-{n}-small"), &Scale::whole(2).enlarge(&small), &mut windows);
        write(&dir, &format!("explorer-{n}-small-2x"), &Scale::whole(4).enlarge(&small), &mut windows);
        let wide = explorer(era, (600, 330), None);
        write(&dir, &format!("explorer-{n}-wide"), &wide, &mut windows);
        write(&dir, &format!("explorer-{n}-wide-2x"), &Scale::whole(2).enlarge(&wide), &mut windows);
    }
    for (name, era) in [("98", Era::Win98), ("2000", Era::Win2000)] {
        let frame = browser(era);
        write(&dir, &format!("ie-{name}"), &frame, &mut windows);
        write(&dir, &format!("ie-{name}-2x"), &Scale::whole(2).enlarge(&frame), &mut windows);
    }
    let mut none = Vec::new();
    write(&dir, "sheet-bars", &sheet(&bars), &mut none);
    write(&dir, "sheet-explorers", &sheet(&windows), &mut none);
    println!("wrote {} pictures into {}", bars.len() + windows.len(), dir.display());
}
