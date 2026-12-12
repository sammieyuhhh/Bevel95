//! Windows XP's smoothed letters against published screenshots of stock XP (ignored: the
//! screenshots are kept in the private folder, `private/probes/xp-letters/shots`, with the
//! addresses they came from). Every XP window caption found in a screenshot (Luna's caption
//! picture matched by its corners) is drawn by Bevel95 with the same title at the same width, and
//! the title's pixels are counted:
//!
//!     cargo test -p bevel-core --test xp_letters -- --ignored --nocapture
//!
//! Each title is also drawn as if XP had painted its letters twice over themselves ("twice"), a
//! state the XP Reference PC shows after some repaints (decisions.md, the XP look's letters).

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::{Framebuffer, Icon, Rect};
use bevel_core::luna::{self, Kind, TALLER};
use bevel_core::text::Fonts;
use bevel_core::theme::WINXP;
use bevel_core::window::{self, ButtonLook, Frame, TitleButton};

fn read_png(path: &Path) -> Framebuffer {
    let file = BufReader::new(File::open(path).unwrap_or_else(|e| panic!("{}: {e}", path.display())));
    let mut decoder = png::Decoder::new(file);
    decoder.set_transformations(png::Transformations::EXPAND | png::Transformations::STRIP_16);
    let mut reader = decoder.read_info().unwrap();
    let mut buf = vec![0; reader.output_buffer_size().unwrap()];
    let info = reader.next_frame(&mut buf).unwrap();
    let step = match info.color_type {
        png::ColorType::Rgba => 4,
        png::ColorType::Rgb => 3,
        png::ColorType::GrayscaleAlpha => 2,
        _ => 1,
    };
    let pixels = buf[..info.line_size * info.height as usize]
        .chunks(step)
        .map(|c| if step >= 3 { 0xFF00_0000 | (u32::from(c[0]) << 16) | (u32::from(c[1]) << 8) | u32::from(c[2]) } else { 0xFF00_0000 | (u32::from(c[0]) * 0x01_0101) })
        .collect();
    Framebuffer { width: info.width as i32, height: info.height as i32, pixels }
}

fn shots() -> Option<PathBuf> {
    Path::new(env!("CARGO_MANIFEST_DIR")).ancestors().map(|a| a.join("private").join("probes").join("xp-letters").join("shots")).find(|d| d.exists())
}

fn fonts() -> (bevel_core::text::Font, bevel_core::text::Font) {
    (bevel_core::text::stored("Tahoma", 11, false).unwrap(), bevel_core::text::stored("Tahoma", 11, true).unwrap())
}

/// How a title is drawn: as Bevel95 draws it, or its letters (and the shadow under them, in front)
/// laid twice.
#[derive(Clone, Copy, PartialEq, Debug)]
enum Way {
    Once,
    Twice,
}

/// XP's window `w` wide of `kind` with `title` (an icon, or none), in front or not, drawn `way`.
fn caption(kind: Kind, icon: bool, w: i32, title: &str, active: bool, way: Way) -> Framebuffer {
    let (regular, bold) = fonts();
    let f = Fonts { regular: &regular, bold: &bold };
    let h = 60;
    let pic: Icon = bevel_core::xp4::menu_icon(4, 16);
    let mut classic = Framebuffer::new(w, h - TALLER, 0xFFEC_E9D8);
    let ((), recs) = match (kind, icon) {
        (Kind::Fixed, false) => {
            let buttons = [TitleButton::Close].map(|button| ButtonLook { button, rect: window::title_button_rect(w, button), pressed: false, enabled: true });
            let frame = Frame { era: WINXP.era, title, icon: None, active, buttons: &buttons };
            luna::record(|| window::paint_frame(&mut classic, &WINXP, &f, &frame))
        }
        (Kind::Fixed, true) => {
            let buttons = [TitleButton::Minimize, TitleButton::Maximize, TitleButton::Close]
                .map(|button| ButtonLook { button, rect: window::title_button_rect(w, button), pressed: false, enabled: button != TitleButton::Maximize });
            let frame = Frame { era: WINXP.era, title, icon: Some(&pic), active, buttons: &buttons };
            luna::record(|| window::paint_frame(&mut classic, &WINXP, &f, &frame))
        }
        (kind, _) => luna::record(|| window::paint_sizable_frame(&mut classic, &WINXP, &f, WINXP.era, title, &pic, active, None, kind == Kind::Maximized)),
    };
    let rec = luna::window_frame(recs, (classic.width, classic.height)).expect("the frame was recorded");
    let mut out = Framebuffer::new(classic.width, classic.height + rec.taller(), 0);
    out.blit(&classic, 0, rec.taller());
    luna::paint(&mut out, &rec, None, &regular);
    if way == Way::Twice && !title.is_empty() {
        let font = bevel_core::text::xp_caption();
        let (x, y) = text_at(kind, icon);
        if active {
            font.draw(&mut out, x + 1, y + 1, title, luna::SHADOW);
            font.draw(&mut out, x, y, title, luna::TEXT);
        } else {
            font.draw(&mut out, x, y, title, luna::TEXT_BEHIND);
        }
    }
    out
}

/// Where the title's pen starts (luna's TEXT_X_ICON 22 / TEXT_X 4, TEXT_Y 4 from the frame).
fn text_at(kind: Kind, icon: bool) -> (i32, i32) {
    let f = kind.frame();
    (f + if icon { 22 } else { 4 }, f + 4)
}

/// The kinds of caption looked for.
const KINDS: [(Kind, bool); 4] = [(Kind::Sizable, true), (Kind::Fixed, false), (Kind::Fixed, true), (Kind::Maximized, true)];

/// A caption found: the screenshot's window at (x, y), `w` wide.
#[derive(Clone, Copy, Debug)]
struct Found {
    x: i32,
    y: i32,
    w: i32,
    kind: Kind,
    icon: bool,
    active: bool,
}

fn close(a: u32, b: u32, tol: i32) -> bool {
    [16, 8, 0].iter().all(|&s| (((a >> s) & 255) as i32 - ((b >> s) & 255) as i32).abs() <= tol)
}

/// Every XP caption in `shot`: its left corner's rows 0..5 (columns 5..20) matched, then its right
/// corner's on the same rows.
fn find(shot: &Framebuffer) -> Vec<Found> {
    let mut out: Vec<Found> = Vec::new();
    for &(kind, icon) in &KINDS {
        for active in [true, false] {
            let probe = caption(kind, icon, 200, "", active, Way::Once);
            let left: Vec<(i32, i32, u32)> = (0..5).flat_map(|y| (5..20).map(move |x| (x, y))).map(|(x, y)| (x, y, probe.get(x, y))).collect();
            let right: Vec<(i32, i32, u32)> = (0..5).flat_map(|y| (180..195).map(move |x| (x, y))).map(|(x, y)| (x - 200, y, probe.get(x, y))).collect();
            let fits = |pat: &[(i32, i32, u32)], x0: i32, y0: i32| {
                pat.iter().filter(|&&(x, y, c)| {
                    let (px, py) = (x0 + x, y0 + y);
                    px < 0 || py < 0 || px >= shot.width || py >= shot.height || !close(shot.get(px, py), c, 2)
                }).count() <= 3
            };
            for y0 in 0..shot.height - 30 {
                for x0 in -4..shot.width - 60 {
                    if !fits(&left, x0, y0) {
                        continue;
                    }
                    if out.iter().any(|f| (f.x - x0).abs() < 3 && (f.y - y0).abs() < 3) {
                        continue;
                    }
                    if let Some(x1) = (x0 + 80..=shot.width + 4).find(|&x1| fits(&right, x1, y0)) {
                        out.push(Found { x: x0, y: y0, w: x1 - x0, kind, icon, active });
                    }
                }
            }
        }
    }
    out
}

/// (title pixels compared, differing, largest step, lighter in the screenshot, darker), counted
/// where either drawing differs from the blank caption, inside the title's box.
fn count(ours: &Framebuffer, blank: &Framebuffer, shot: &Framebuffer, at: (i32, i32), b: Rect) -> (u32, u32, u32, u32, u32) {
    let mut c = (0, 0, 0, 0, 0);
    for y in b.y..b.bottom() {
        for x in b.x..b.right() {
            let (sx, sy) = (at.0 + x, at.1 + y);
            if sx < 0 || sy < 0 || sx >= shot.width || sy >= shot.height || x >= ours.width {
                continue;
            }
            let (o, k, s) = (ours.get(x, y) & 0xFF_FFFF, blank.get(x, y) & 0xFF_FFFF, shot.get(sx, sy) & 0xFF_FFFF);
            if o == k && s == k {
                continue;
            }
            c.0 += 1;
            if o != s {
                c.1 += 1;
                let step = [16, 8, 0].iter().map(|&q| (((o >> q) & 255) as i32 - ((s >> q) & 255) as i32).unsigned_abs()).max().unwrap();
                c.2 = c.2.max(step);
                let sum = |p: u32| ((p >> 16) & 255) + ((p >> 8) & 255) + (p & 255);
                if sum(s) > sum(o) {
                    c.3 += 1;
                } else {
                    c.4 += 1;
                }
            }
        }
    }
    c
}

/// `text::DARKER` as stored (the darker side's share per share, fitted on the XP Reference PC).
const DARKER: [(u32, u32); 15] = [
    (104, 14), (124, 20), (140, 30), (154, 37), (167, 45), (178, 56), (189, 65), (199, 76),
    (208, 87), (217, 99), (225, 113), (233, 131), (240, 150), (248, 177), (255, 255),
];

fn darker(share: u32) -> u32 {
    DARKER.iter().find(|&&(s, _)| s >= share).map_or(255, |&(s, d)| if s == share { d } else { d * share / s })
}

/// The ways of laying a share `a` (0..=255) of `f` over `b` tried against the screenshots.
fn mix(way: u32, b: u32, f: u32, a: u32) -> u32 {
    match way {
        0 => (b * (256 - (a + 1)) + f * (a + 1)) >> 8,
        1 => (b * (255 - a) + f * a + 127) / 255,
        2 => (b * (255 - a) + f * a) / 255,
        3 => (b * (256 - a) + f * a) >> 8,
        _ => (b * (255 - a) + f * a).div_ceil(255),
    }
}

/// The title laid by hand from GDI's shares (the stored letters drawn white on black): the
/// shadow (in front), then the letters, each channel by `mix(way)`, the darker side by `DARKER`.
fn laid(kind: Kind, icon: bool, w: i32, title: &str, active: bool, way: u32) -> Framebuffer {
    let font = bevel_core::text::xp_caption();
    let mut out = caption(kind, icon, w, "", active, Way::Once);
    let (x, y) = text_at(kind, icon);
    let mut share = Framebuffer::new(out.width, out.height, 0xFF00_0000);
    font.draw(&mut share, x, y, title, 0xFFFF_FFFF);
    let lay = |out: &mut Framebuffer, dx: i32, color: u32| {
        for py in 0..out.height {
            for px in 0..out.width {
                let (sx, sy) = (px - dx, py - dx);
                if sx < 0 || sy < 0 {
                    continue;
                }
                let a = share.get(sx, sy) & 255;
                if a == 0 {
                    continue;
                }
                let back = out.get(px, py);
                let ch = |s: u32| {
                    let (b, f) = ((back >> s) & 255, (color >> s) & 255);
                    if way >= 10 {
                        // The share raised to the power way / 10 (both sides), laid as mix 0.
                        let g = |v: u32| (255.0 * (f64::from(v) / 255.0).powf(f64::from(way) / 10.0)).round() as u32;
                        return mix(0, b, f, g(if f >= b { a } else { darker(a) })) << s;
                    }
                    mix(way, b, f, if f >= b { a } else { darker(a) }) << s
                };
                out.set(px, py, 0xFF00_0000 | ch(16) | ch(8) | ch(0));
            }
        }
    };
    if active {
        lay(&mut out, 1, luna::SHADOW);
        lay(&mut out, 0, luna::TEXT);
    } else {
        lay(&mut out, 0, luna::TEXT_BEHIND);
    }
    out
}

/// The screenshots and the titles that may stand in each (the best fitting one is taken).
const CASES: &[(&str, &[&str])] = &[
    ("toastytech/wxpmycomputer.png", &["My Computer"]),
    ("toastytech/wxpcontrolpanel.png", &["Control Panel"]),
    ("toastytech/wxpsearch.png", &["Search Results"]),
    ("toastytech/wxpfolders2.png", &["New Folder", "New Folder Properties", "Change Icon for New Folder Folder", "Change Icon"]),
    ("toastytech/wxpdisplayprop.png", &["Display Properties", "Remote Desktop Connection"]),
    ("toastytech/wxpinconsistant.png", &["Sound - Sound Recorder", "Properties for Sound", "Date and Time Properties"]),
    ("toastytech/wxpmediaplayer.png", &["Windows Media Player"]),
    ("toastytech/wxpshutdown.png", &["Turn off computer"]),
    ("guidebook/applications_office_notepad_winxppro.png", &["Untitled - Notepad"]),
    ("guidebook/applications_office_texteditor_winxppro.png", &["Document - WordPad"]),
    ("guidebook/applications_office_calculator_winxppro.png", &["Calculator"]),
    ("guidebook/applications_office_addressbook_winxppro.png", &["Address Book - Main Identity", "Address Book"]),
    ("guidebook/applications_multimedia_sound_winxppro.png", &["Sound - Sound Recorder"]),
    ("guidebook/applications_networking_terminal_winxppro.png", &["New Connection - HyperTerminal", "Connection Description"]),
    ("guidebook/applications_internet_browser_winxppro.png", &["about:blank - Microsoft Internet Explorer"]),
    ("guidebook/applications_internet_mail_winxppro.png", &["Outlook Express"]),
    ("guidebook/applications_accessibility_keyboardmap_winxppro.png", &["Character Map"]),
    ("guidebook/settings_display_winxppro.png", &["Display Properties"]),
    ("guidebook/settings_desktopthemes_winxppro.png", &["Display Properties", "Active Window"]),
    ("guidebook/system_managers_filemanager_winxppro.png", &["My Computer"]),
    ("guidebook/system_managers_tasks_winxppro-1-1.png", &["Windows Task Manager"]),
    ("guidebook/system_features_help_winxppro.png", &["Help and Support Center"]),
    ("guidebook/system_features_search_winxppro.png", &["Search Results"]),
    ("guidebook/system_features_trashcan_winxppro.png", &["Recycle Bin"]),
    ("guidebook/system_features_run_winxppro.png", &["Run"]),
    ("guidebook/system_utilities_commandprompt_winxppro.png", &["Command Prompt"]),
    ("guidebook/interface_dialogs_aboutgui_winxppro.png", &["About Windows"]),
    ("guidebook/desktop_full_winxppro.png", &["My Computer", "Help and Support Center", "Remote Desktop Connection", "Calculator"]),
    ("betawiki/WindowsXP-5.1.2600.1106sp1-About.PNG", &["About Windows"]),
    ("betawiki/WindowsXP-SP2-About.png", &["About Windows"]),
    ("betawiki/WindowsXP-ServicePack3-About.png", &["About Windows"]),
    ("betawiki/WindowsXP-5.1.2600.2163sp2rc-SecurityCenter.png", &["Windows Security Center"]),
];

#[test]
#[ignore = "needs the published screenshots in the private folder"]
fn xp_titles_against_published_screenshots() {
    let Some(dir) = shots() else {
        println!("no screenshots");
        return;
    };
    let font = bevel_core::text::xp_caption();
    for &(file, titles) in CASES {
        let path = dir.join(file);
        if !path.exists() {
            println!("{file}: missing");
            continue;
        }
        let shot = read_png(&path);
        let found = find(&shot);
        if found.is_empty() {
            println!("{file}: no XP caption found");
        }
        for found in found {
            type Best<'a> = (u32, &'a str, Found, [(u32, u32, u32, u32, u32); 2]);
            let mut best: Option<Best> = None;
            for &(kind, icon) in &KINDS {
                let f = Found { kind, icon, ..found };
                if (kind == Kind::Maximized) != (found.kind == Kind::Maximized) {
                    continue;
                }
                let (tx, ty) = text_at(f.kind, f.icon);
                let blank = caption(f.kind, f.icon, f.w, "", f.active, Way::Once);
                for &t in titles {
                    let wide = font.measure(t);
                    let b = Rect::new(tx - 2, ty - 2, wide + 6, 22);
                    let once = count(&caption(f.kind, f.icon, f.w, t, f.active, Way::Once), &blank, &shot, (f.x, f.y), b);
                    let twice = count(&caption(f.kind, f.icon, f.w, t, f.active, Way::Twice), &blank, &shot, (f.x, f.y), b);
                    let score = once.1.min(twice.1) * 1000 / once.0.max(1);
                    if best.as_ref().is_none_or(|b| score < b.0) {
                        best = Some((score, t, f, [once, twice]));
                    }
                }
            }
            let (_, t, f, [once, twice]) = best.unwrap();
            println!(
                "{file} @({},{}) w {} {:?}{} {}: \"{t}\" once {}/{} differ (max {}, shot lighter {} darker {}); twice {}/{} (max {}, lighter {} darker {})",
                f.x, f.y, f.w, f.kind, if f.icon { "+icon" } else { "" }, if f.active { "active" } else { "inactive" },
                once.1, once.0, once.2, once.3, once.4, twice.1, twice.0, twice.2, twice.3, twice.4
            );
            if file.starts_with("toastytech") && once.2 < 100 {
                let (tx, ty) = text_at(f.kind, f.icon);
                let b = Rect::new(tx - 2, ty - 2, font.measure(t) + 6, 22);
                let blank = caption(f.kind, f.icon, f.w, "", f.active, Way::Once);
                let fits: Vec<String> = (10..=30)
                    .step_by(2)
                    .map(|g| {
                        let c = count(&laid(f.kind, f.icon, f.w, t, f.active, g), &blank, &shot, (f.x, f.y), b);
                        format!("^{:.1} {}/{} (max {})", f64::from(g) / 10.0, c.1, c.0, c.2)
                    })
                    .collect();
                println!("    shares raised: {}", fits.join(", "));
            }
            if once.2 <= 1 {
                let (tx, ty) = text_at(f.kind, f.icon);
                let b = Rect::new(tx - 2, ty - 2, font.measure(t) + 6, 22);
                let blank = caption(f.kind, f.icon, f.w, "", f.active, Way::Once);
                let ways: Vec<String> = (0..5)
                    .map(|way| {
                        let c = count(&laid(f.kind, f.icon, f.w, t, f.active, way), &blank, &shot, (f.x, f.y), b);
                        format!("mix{way} {}/{} (max {})", c.1, c.0, c.2)
                    })
                    .collect();
                println!("    laid by hand: {}", ways.join(", "));
            }
            if std::env::var("BEVEL95_SHOW").is_ok_and(|s| file.contains(&s)) {
                // The title's rows: '.' equal, '+' the screenshot lighter, '-' darker, lowercase within 8.
                let ours = caption(f.kind, f.icon, f.w, t, f.active, Way::Once);
                let (tx, ty) = text_at(f.kind, f.icon);
                for y in ty - 2..ty + 20 {
                    let row: String = (tx - 2..tx + font.measure(t) + 4)
                        .map(|x| {
                            let (o, s) = (ours.get(x, y) & 0xFF_FFFF, shot.get(f.x + x, f.y + y) & 0xFF_FFFF);
                            let sum = |p: u32| ((p >> 16) & 255) + ((p >> 8) & 255) + (p & 255);
                            let step = [16, 8, 0].iter().map(|&q| (((o >> q) & 255) as i32 - ((s >> q) & 255) as i32).unsigned_abs()).max().unwrap();
                            match (o == s, sum(s) > sum(o), step <= 8) {
                                (true, ..) => '.',
                                (_, true, false) => '+',
                                (_, true, true) => 'p',
                                (_, false, false) => '-',
                                (_, false, true) => 'm',
                            }
                        })
                        .collect();
                    println!("  {y:3} {row}");
                }
            }
        }
    }
}
