//! The 7 style's dialogs against the Windows 7 Reference PCs (2026-12-16): Shut Down Windows on the
//! QEMU PC (Windows 7 Basic, `win7-truecolor-dlg-*`) and on the VirtualBox PC with Aero
//! (`win7-aero-dlg-*`, kept beside that PC's disk: BEVEL95_AERO_CAPTURES, else skipped). Every test
//! here is ignored: the material is private, found through BEVEL95_PRIVATE or the `private` folder
//! above this checkout.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::aero_controls::Glass;
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::seven::shut_down::{self, Choice, ShutDownWindow};
use bevel_core::text::Fonts;

fn private() -> PathBuf {
    if let Ok(p) = std::env::var("BEVEL95_PRIVATE") {
        return PathBuf::from(p);
    }
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .ancestors()
        .map(|a| a.join("private"))
        .find(|d| d.join("probes").join("win7-pc").exists())
        .expect("the private folder with probes/win7-pc")
}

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

fn basic_capture(name: &str) -> Framebuffer {
    read_png(&private().join("reference").join("refs").join("vm").join(format!("win7-truecolor-{name}.png")))
}

/// The Aero PC's capture, where its folder is named (BEVEL95_AERO_CAPTURES).
fn aero_capture(name: &str) -> Option<Framebuffer> {
    let dir = PathBuf::from(std::env::var_os("BEVEL95_AERO_CAPTURES")?);
    Some(read_png(&dir.join(format!("win7-aero-{name}.png"))))
}

fn cut(img: &Framebuffer, x0: i32, y0: i32, w: i32, h: i32) -> Framebuffer {
    let pixels = (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| img.get(x0 + x, y0 + y)).collect();
    Framebuffer { width: w, height: h, pixels }
}

fn write_rgba(name: &str, fb: &Framebuffer) {
    let dir = Path::new(env!("CARGO_MANIFEST_DIR")).join("..").join("art").join("assets").join("seven");
    let bytes: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8, (p >> 24) as u8]).collect();
    std::fs::write(dir.join(format!("{name}.rgba")), bytes).unwrap();
    println!("wrote {name}.rgba ({}x{})", fb.width, fb.height);
}

fn write_png(path: &Path, fb: &Framebuffer) {
    let file = std::io::BufWriter::new(File::create(path).unwrap());
    let mut e = png::Encoder::new(file, fb.width as u32, fb.height as u32);
    e.set_color(png::ColorType::Rgb);
    e.set_depth(png::BitDepth::Eight);
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    e.write_header().unwrap().write_image_data(&data).unwrap();
}

/// Where the window stands in both captures (measured: its outer line).
const AT: (i32, i32) = (275, 169);

/// Cuts Shut Down Windows' banner and computer picture from the Basic capture, opaque over the
/// dialog's face; the Aero capture (when named) must hold the same pixels there.
#[test]
#[ignore = "reads the owner's private Windows 7 captures and writes art/assets/seven"]
fn cut_seven_shut_down_pictures() {
    let shot = basic_capture("dlg-shutdown");
    let banner = cut(&shot, AT.0 + shut_down::BANNER.x, AT.1 + shut_down::BANNER.y, shut_down::BANNER.w, shut_down::BANNER.h);
    let icon = cut(&shot, AT.0 + shut_down::ICON.0, AT.1 + shut_down::ICON.1, 32, 32);
    // Nothing of the pictures lies outside the cuts: the face round them.
    for (r, what) in [(shut_down::BANNER, "banner"), (Rect::new(shut_down::ICON.0, shut_down::ICON.1, 32, 32), "icon")] {
        for x in r.x - 1..=r.right() {
            for y in [r.y - 1, r.bottom()] {
                assert_eq!(shot.get(AT.0 + x, AT.1 + y) & 0xFF_FFFF, shut_down::FACE & 0xFF_FFFF, "{what} edge at {x},{y}");
            }
        }
    }
    if let Some(aero) = aero_capture("dlg-shutdown") {
        assert_eq!(cut(&aero, AT.0 + shut_down::BANNER.x, AT.1 + shut_down::BANNER.y, shut_down::BANNER.w, shut_down::BANNER.h).pixels, banner.pixels);
        assert_eq!(cut(&aero, AT.0 + shut_down::ICON.0, AT.1 + shut_down::ICON.1, 32, 32).pixels, icon.pixels);
        println!("the Aero capture holds the same banner and picture");
    }
    write_rgba("shutdown-banner", &banner);
    write_rgba("shutdown-icon", &icon);
}

fn painted(basic: bool) -> Framebuffer {
    let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF00_0000), at: (0, 0), screen: (1024, 768), basic, active: true, vista: false };
    // (The Reference PC could hibernate: its list held Hibernate; the closed box shows only Shut down.)
    let mut w = ShutDownWindow::new(Choice::ShutDown, glass, true);
    let fonts = Fonts { regular: bevel_core::text::tahoma_cleartype(false), bold: bevel_core::text::tahoma_cleartype(true) };
    w.layout(&fonts);
    w.show_keys();
    let mut fb = Framebuffer::new(shut_down::SIZE.0, shut_down::SIZE.1, 0);
    w.paint(&mut fb, &bevel_core::theme::WIN7_DIALOGS, &fonts);
    fb
}

/// Counts of equal and differing pixels in `r` (window pixels) of `fb` against `shot` at `AT`.
fn counts(fb: &Framebuffer, shot: &Framebuffer, r: Rect) -> (usize, usize) {
    let (mut same, mut differ) = (0, 0);
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if fb.get(x, y) & 0xFF_FFFF == shot.get(AT.0 + x, AT.1 + y) & 0xFF_FFFF {
                same += 1;
            } else {
                differ += 1;
            }
        }
    }
    (same, differ)
}

/// Bevel95's Windows 7 Run at size 1 against Windows 7's (`win7-truecolor-dlg-run-clean`, Basic; the
/// Aero PC's `win7-aero-dlg-run` where named): the box holding "desk.cpl", all of it selected, the box
/// with the keyboard; every part counted apart.
#[test]
#[ignore = "reads the owner's private Windows 7 captures"]
fn seven_run_matches_the_owners_pc() {
    use bevel_core::dialog::{Dialog, DialogWindow, Part};
    use bevel_core::seven::framed::SevenFramed;
    let at = (8, 512);
    for (look, shot) in [("basic", Some(basic_capture("dlg-run-clean"))), ("aero", aero_capture("dlg-run"))] {
        let Some(shot) = shot else { continue };
        let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF00_0000), at: (0, 0), screen: (1024, 768), basic: look == "basic", active: true, vista: false };
        let mut d = Dialog::new_seven_run();
        d.text = "desk.cpl".into();
        d.caret = 8;
        d.anchor = Some(0);
        d.focus = Part::Command;
        let mut w = SevenFramed::new(DialogWindow::new(d, Vec::new()), Some(glass));
        let fonts = Fonts { regular: bevel_core::text::tahoma_cleartype(false), bold: bevel_core::text::tahoma_cleartype(true) };
        w.layout(&fonts);
        let (width, height) = w.size();
        let mut fb = Framebuffer::new(width, height, 0);
        w.paint(&mut fb, &bevel_core::theme::WIN7_DIALOGS, &fonts);
        assert_eq!((width, height), (413, 212), "the window's size");
        if let Some(dir) = std::env::var_os("BEVEL95_OUT") {
            let mut both = Framebuffer::new(width * 2, height, 0xFF00_0000);
            for y in 0..height {
                for x in 0..width {
                    both.set(x, y, shot.get(at.0 + x, at.1 + y));
                    both.set(width + x, y, fb.get(x, y));
                }
            }
            write_png(&PathBuf::from(dir).join(format!("run-{look}.png")), &both);
        }
        let parts = [
            ("client", bevel_core::aero_controls::client(width, height)),
            ("picture", Rect::new(20, 52, 32, 32)),
            ("words", Rect::new(70, 50, 330, 34)),
            ("open", Rect::new(18, 102, 40, 18)),
            ("box", Rect::new(71, 99, 320, 23)),
            ("ok", Rect::new(118, 162, 86, 24)),
            ("cancel", Rect::new(212, 162, 86, 24)),
            ("browse", Rect::new(307, 162, 86, 24)),
        ];
        for (name, r) in parts {
            let (mut same, mut differ) = (0, 0);
            for y in r.y..r.bottom() {
                for x in r.x..r.right() {
                    if fb.get(x, y) & 0xFF_FFFF == shot.get(at.0 + x, at.1 + y) & 0xFF_FFFF {
                        same += 1;
                    } else {
                        differ += 1;
                    }
                }
            }
            println!("run {look} {name}: {differ} of {} pixels differ", same + differ);
        }
    }
}

/// Bevel95's Shut Down Windows at size 1 against Windows 7's (the keys' underlines shown, as in the
/// captures: the dialog opened by Alt+F4): every part counted apart.
#[test]
#[ignore = "reads the owner's private Windows 7 captures"]
fn seven_shut_down_matches_the_owners_pc() {
    let parts = [
        ("client", bevel_core::aero_controls::client(shut_down::SIZE.0, shut_down::SIZE.1)),
        ("banner", shut_down::BANNER),
        ("icon", Rect::new(shut_down::ICON.0, shut_down::ICON.1, 32, 32)),
        ("question", Rect::new(70, 108, 200, 18)),
        ("list", shut_down::LIST),
        ("description", shut_down::DESCRIPTION),
        ("ok", shut_down::OK),
        ("cancel", shut_down::CANCEL),
        ("help", shut_down::HELP),
        ("caption", Rect::new(8, 0, shut_down::SIZE.0 - 16, 30)),
    ];
    for (look, shot) in [("basic", Some(basic_capture("dlg-shutdown"))), ("aero", aero_capture("dlg-shutdown"))] {
        let Some(shot) = shot else {
            println!("{look}: no capture named (BEVEL95_AERO_CAPTURES)");
            continue;
        };
        let fb = painted(look == "basic");
        // For looking: Bevel95's window over the capture's, at BEVEL95_OUT (never in private/reference).
        if let Some(dir) = std::env::var_os("BEVEL95_OUT") {
            let mut both = cut(&shot, AT.0, AT.1, fb.width, fb.height * 2);
            for y in 0..fb.height {
                for x in 0..fb.width {
                    both.set(x, fb.height + y, fb.get(x, y));
                }
            }
            write_png(&PathBuf::from(dir).join(format!("shutdown-{look}.png")), &both);
        }
        for (name, r) in parts {
            let (same, differ) = counts(&fb, &shot, r);
            println!("{look} {name}: {differ} of {} pixels differ", same + differ);
        }
    }
}

/// Counts of differing pixels in `r` (window pixels) of `fb` against `shot` with the window at `at`.
fn counts_at(fb: &Framebuffer, shot: &Framebuffer, at: (i32, i32), r: Rect) -> (usize, usize) {
    let (mut same, mut differ) = (0, 0);
    for y in r.y..r.bottom() {
        for x in r.x..r.right() {
            if fb.get(x, y) & 0xFF_FFFF == shot.get(at.0 + x, at.1 + y) & 0xFF_FFFF {
                same += 1;
            } else {
                differ += 1;
            }
        }
    }
    (same, differ)
}

/// Windows 7's own Taskbar tab and Date and Time at size 1 against the Reference PCs' (Basic:
/// `win7-truecolor-dlg-taskbar-properties` (its tab row not painted when caught) and
/// `win7-truecolor-dlg-datetime-main`; Aero where named), every part counted apart; BEVEL95_KEEP writes
/// ours and theirs to the system's temporary folder.
#[test]
#[ignore = "reads the owner's private Windows 7 captures"]
fn seven_taskbar_tab_and_date_and_time_match_the_owners_pc() {
    use bevel_core::seven::date_time::{self, Rule, SevenDateTime};
    use bevel_core::seven::taskbar_props::{self, SevenTaskbarWindow};
    let fonts = Fonts { regular: bevel_core::text::tahoma_cleartype(false), bold: bevel_core::text::tahoma_cleartype(true) };
    let keep = std::env::var_os("BEVEL95_KEEP").is_some();
    for basic in [true, false] {
        let look = if basic { "basic" } else { "aero" };
        let glass = Glass { glass: Framebuffer::new(1, 1, 0xFF00_0000), at: (0, 0), screen: (1024, 768), basic, active: true, vista: false };
        let shot = if basic { Some(basic_capture("dlg-taskbar-properties")) } else { aero_capture("dlg-taskbar-properties") };
        if let Some(shot) = shot {
            let mut w = SevenTaskbarWindow::new(false, true, glass.clone());
            w.layout(&fonts);
            let mut fb = Framebuffer::new(taskbar_props::SIZE.0, taskbar_props::SIZE.1, 0);
            w.paint(&mut fb, &bevel_core::theme::WIN7_DIALOGS, &fonts);
            let at = (0, 263);
            for (name, r) in [
                ("whole client", Rect::new(8, 30, 398, 423)),
                ("tab row", Rect::new(8, 30, 398, 27)),
                ("appearance group", Rect::new(29, 70, 357, 147)),
                ("notification group", Rect::new(29, 225, 357, 54)),
                ("peek group", Rect::new(29, 287, 357, 77)),
                ("link", Rect::new(29, 384, 160, 14)),
                ("buttons", Rect::new(160, 420, 243, 29)),
            ] {
                let (same, differ) = counts_at(&fb, &shot, at, r);
                println!("{look} taskbar tab, {name}: {differ} of {} pixels differ", same + differ);
            }
            if keep {
                write_png(&std::env::temp_dir().join(format!("ours-taskbar-{look}.png")), &fb);
                write_png(&std::env::temp_dir().join(format!("theirs-taskbar-{look}.png")), &cut(&shot, at.0, at.1, fb.width, fb.height));
            }
        }
        let shot = if basic { Some(basic_capture("dlg-datetime-main")) } else { aero_capture("dlg-datetime") };
        if let Some(shot) = shot {
            let now = bevel_core::datetime::Moment { year: 2026, month: 11, day: 25, hour: 15, minute: 2, second: 41 };
            let begins = Rule { month: 3, week: 2, weekday: 0, hour: 2, minute: 0 };
            let ends = Rule { month: 11, week: 1, weekday: 0, hour: 2, minute: 0 };
            let mut w = SevenDateTime::new(now, "(UTC-08:00) Pacific Time (US & Canada)".into(), date_time::dst_note(now, begins, ends, 60), glass);
            w.layout(&fonts);
            let mut fb = Framebuffer::new(date_time::SIZE.0, date_time::SIZE.1, 0);
            w.paint(&mut fb, &bevel_core::theme::WIN7_DIALOGS, &fonts);
            // (the Aero PC's window stood at 150, 150: its clock face found there)
            let at = if basic { (100, 100) } else { (150, 150) };
            for (name, r) in [
                ("whole client", Rect::new(8, 30, 447, 444)),
                ("tab row", Rect::new(8, 30, 447, 27)),
                ("clock (hands drawn)", Rect::new(30, 78, 130, 130)),
                ("date and time words", Rect::new(175, 95, 180, 95)),
                ("change date and time", Rect::new(262, 193, 170, 25)),
                ("zone line and name", Rect::new(30, 228, 405, 45)),
                ("change time zone", Rect::new(262, 277, 170, 25)),
                ("daylight saving note", Rect::new(30, 318, 400, 35)),
                ("notify and links", Rect::new(30, 365, 330, 63)),
                ("buttons", Rect::new(209, 441, 243, 29)),
            ] {
                let (same, differ) = counts_at(&fb, &shot, at, r);
                println!("{look} date and time, {name}: {differ} of {} pixels differ", same + differ);
            }
            if keep {
                write_png(&std::env::temp_dir().join(format!("ours-datetime-{look}.png")), &fb);
                write_png(&std::env::temp_dir().join(format!("theirs-datetime-{look}.png")), &cut(&shot, at.0, at.1, fb.width, fb.height));
            }
        }
    }
}