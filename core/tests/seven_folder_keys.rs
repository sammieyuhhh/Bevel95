//! The Windows 7 folder window's typed fields, keys and sizes (made-up paths and items only).
use bevel_core::aero_controls::Glass;
use bevel_core::desktop::DesktopCommand as D;
use bevel_core::desktop_icons::{Item, Picture};
use bevel_core::fb::{Framebuffer, Icon};
use bevel_core::folder::{Command, FolderWindow, Part, Place};
use bevel_core::kit::{Effect, Form, Key, Mods};
use bevel_core::kit_letters;
use bevel_core::text::{Fonts, segoe};
use bevel_core::theme::{Era, WIN7_DIALOGS};

const DIRECTORY: &str = r"D:\Home\Projects";

fn fonts() -> Fonts<'static> {
    Fonts { regular: segoe(12, false), bold: segoe(12, true) }
}

fn folder(basic: bool) -> FolderWindow {
    let glass = Framebuffer::new(800, 320, 0xff5090bd);
    let pic = Icon { width: 16, height: 16, pixels: vec![0; 256] };
    let mut f = FolderWindow::new(Era::Win2000, "Projects", pic.clone(), true, (800, 320));
    f.set_seven(Some(Glass { glass, at: (122, 74), screen: (1024, 768), basic, vista: false, active: true }), Place::Folder(DIRECTORY.into()));
    f.show_place("Projects", pic.clone(), true, DIRECTORY, pic);
    f.apply_view_state(&f.view_state());
    f.set_history_ends(true, true);
    f.layout(&fonts());
    let items = ["Archive", "Notes.txt"]
        .into_iter()
        .map(|name| Item {
            id: format!(r"{DIRECTORY}\{name}"),
            name: name.into(),
            picture: Picture::Own(None),
            folder: !name.contains('.'),
            shortcut: false,
            type_name: "File folder".into(),
            size: 1,
            modified: 133_180_704_000_000_000,
        })
        .collect();
    f.set_items(items);
    f
}

/// Every size a person can choose on two screens, restored, narrow and maximized: painted without a
/// panic at the final size (the frame by `kit_corners::sharp`). With `SEVEN_REVIEW_OUT` set, each
/// picture is written there to be looked at.
#[test]
fn every_size_paints_restored_narrow_and_maximized() {
    use bevel_core::kit_corners;
    use bevel_core::scale::Scale;
    let out = std::env::var_os("SEVEN_REVIEW_OUT").map(std::path::PathBuf::from);
    // (every size and both screens only when the pictures are written: the whole sweep is slow)
    type Screens = &'static [((i32, i32), i32)];
    let (sizes, screens): (&[i32], Screens) =
        if out.is_some() { (&[4, 5, 6, 8, 12], &[((1366, 768), 40), ((2560, 1440), 40)]) } else { (&[5, 12], &[((1366, 768), 40)]) };
    for basic in [false, true] {
        for &q in sizes {
            let s = Scale::from_quarters(q);
            for &(screen, bar) in screens {
                let work = (s.old_fit(screen.0), s.old_fit(screen.1 - bar));
                let restored = (work.0.clamp(400, 800), work.1.clamp(220, 600));
                for (tag, size, max) in [("restored", restored, false), ("narrow", (161, 243), false), ("max", work, true)] {
                    let mut f = folder(basic);
                    f.resize(size, max);
                    f.layout(&fonts());
                    let paint = |fb: &mut Framebuffer| f.paint(fb, &WIN7_DIALOGS, &fonts());
                    let (big, _) = match f.frame_glass() {
                        Some(g) => kit_corners::sharp(f.size(), s, true, g, paint),
                        None => {
                            let pic = kit_letters::sharp(f.size(), s, true, paint);
                            (pic, Vec::new())
                        }
                    };
                    assert!(big.width >= s.len(size.0) - 1 && big.height >= s.len(size.1) - 1);
                    if let Some(dir) = &out {
                        let name = format!("{}-{}x{}-{q}-{tag}.png", if basic { "basic" } else { "aero" }, screen.0, screen.1);
                        write_png(&dir.join(name), &big);
                    }
                }
            }
        }
    }
}

fn write_png(path: &std::path::Path, fb: &Framebuffer) {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, fb.width as u32, fb.height as u32);
    encoder.set_color(png::ColorType::Rgba);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| (p | 0xff00_0000).rotate_left(8).to_be_bytes()).collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    std::fs::write(path, bytes).unwrap();
}

fn command(c: Command) -> Option<Vec<Effect<Part>>> {
    Some(vec![Effect::Activate(Part::Command(c))])
}

/// Above size 1 the typed line of each field is noted as a field's line (2026-12-19's rule:
/// `edit::paint_line_in`, `kit_letters::note_field`), never as an ordinary line of letters.
#[test]
fn typed_letters_in_the_address_and_search_are_field_lines() {
    for (x, name) in [(592, "search"), (450, "address")] {
        let mut f = folder(false);
        f.press(f.hit(x, 45), x, 45);
        if name == "address" {
            f.key(Key::Other(0x41), Mods { ctrl: true, ..Mods::default() });
        }
        for ch in "bj".chars() {
            f.typed(ch);
        }
        let mut fb = Framebuffer::new(800, 320, 0);
        let ((), ops) = kit_letters::record(true, || f.paint(&mut fb, &WIN7_DIALOGS, &fonts()));
        let line = ops.iter().find(|op| op.text == "bj").unwrap_or_else(|| panic!("{name}: no line bj"));
        assert!(line.field.is_some(), "{name}: typed letters noted as an ordinary line");
        if let Some(dir) = std::env::var_os("SEVEN_REVIEW_OUT") {
            let s = bevel_core::scale::Scale::from_quarters(8);
            let g = f.frame_glass().unwrap().clone();
            let (big, _) = bevel_core::kit_corners::sharp(f.size(), s, true, &g, |fb| f.paint(fb, &WIN7_DIALOGS, &fonts()));
            write_png(&std::path::PathBuf::from(dir).join(format!("typed-{name}-8.png")), &big);
        }
    }
}

/// 2026-12-20 (a still window's blink): between the caret shown and hidden, the window's whole
/// picture at size 2 differs only in one narrow column (what `bevel_winkit::blink` gives Windows).
#[test]
fn a_blink_changes_only_the_carets_column() {
    let s = bevel_core::scale::Scale::from_quarters(8);
    const LONG: &str = r"D:\Home\Projects\A folder with a rather long name\Another folder with a long name\Bevel95 test root";
    for (x, name, select) in
        [(592, "search", false), (450, "address", false), (450, "address selected", true), (450, "long address", true), (450, "long address typed", false)]
    {
        let mut f = folder(false);
        if name.starts_with("long") {
            let pic = Icon { width: 16, height: 16, pixels: vec![0; 256] };
            f.set_seven(f.frame_glass().cloned(), Place::Folder(LONG.into()));
            f.show_place("Bevel95 test root", pic.clone(), true, LONG, pic);
            f.layout(&fonts());
        }
        f.press(f.hit(x, 45), x, 45);
        if select {
            // (as Alt+D leaves it: the whole path selected)
            f.key(Key::Other(0x41), Mods { ctrl: true, ..Mods::default() });
        } else {
            f.typed('b');
        }
        let mut pictures = Vec::new();
        for on in [true, false] {
            f.blink(on);
            let g = f.frame_glass().unwrap().clone();
            let (big, _) = bevel_core::kit_corners::sharp(f.size(), s, true, &g, |fb| f.paint(fb, &WIN7_DIALOGS, &fonts()));
            pictures.push(big);
        }
        let (a, b) = (&pictures[0], &pictures[1]);
        let w = a.width as usize;
        let differing: Vec<(usize, usize)> =
            a.pixels.iter().zip(&b.pixels).enumerate().filter(|(_, (p, q))| p != q).map(|(i, _)| (i % w, i / w)).collect();
        assert!(!differing.is_empty(), "{name}: the blink shows");
        let (x0, x1) = (differing.iter().map(|d| d.0).min().unwrap(), differing.iter().map(|d| d.0).max().unwrap());
        let (y0, y1) = (differing.iter().map(|d| d.1).min().unwrap(), differing.iter().map(|d| d.1).max().unwrap());
        assert!(x1 - x0 < 4, "{name}: the blink changes columns {x0} to {x1}, rows {y0} to {y1}");
    }
}

#[test]
fn windows_7_keys_reach_their_commands() {
    let mut f = folder(false);
    let mut faults = Vec::new();
    let mut want = |what: &str, got: Option<Vec<Effect<Part>>>, wanted: Option<Vec<Effect<Part>>>| {
        if got != wanted {
            faults.push(format!("{what}: {got:?}, wanted {wanted:?}"));
        }
    };
    want("Alt+Left", f.alt_key_with_mods(Key::Left, Mods::default()), command(Command::Back));
    want("Alt+Right", f.alt_key_with_mods(Key::Right, Mods::default()), command(Command::Forward));
    want("Alt+Up", f.alt_key_with_mods(Key::Up, Mods::default()), command(Command::Up));
    want("Backspace (Back in 7)", f.key(Key::Other(0x08), Mods::default()), command(Command::Back));
    want("Delete", f.key(Key::Delete, Mods::default()), command(Command::Shared(D::Delete)));
    want("F2", f.key(Key::Other(0x71), Mods::default()), command(Command::Shared(D::Rename)));
    want("Ctrl+C", f.key(Key::Other(0x43), Mods { ctrl: true, ..Mods::default() }), command(Command::Shared(D::Copy)));
    want("Ctrl+Z", f.key(Key::Other(0x5A), Mods { ctrl: true, ..Mods::default() }), command(Command::Undo));
    f.key(Key::Other(0x72), Mods::default());
    if !f.has_caret() {
        faults.push("F3: the search box has no caret".into());
    }
    assert!(faults.is_empty(), "{faults:#?}");
}
