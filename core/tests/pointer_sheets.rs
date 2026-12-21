//! Golden pictures of each look's mouse pointers (decisions.md, "The look's mouse pointers"):
//! `tests/golden/pointers-<windows>.png`, every role side by side at size 1 and at size 2, each
//! on white and on the classic desktop's teal (an inverted pixel shows as the background turned
//! over); Windows 7's two animations frame by frame under them. Written only by the ignored
//! `write_pointer_sheets` (on request; it also puts copies in `private/probes/pointers-20261208`
//! for looking), checked on every run.

use std::fs::File;
use std::io::BufReader;
use std::path::{Path, PathBuf};

use bevel_core::fb::Framebuffer;
use bevel_core::system_pointers::{Picture, Px, Role, Set, picture};

const BACKS: [u32; 2] = [0xFFFF_FFFF, 0xFF00_8080];

fn name(set: Set) -> &'static str {
    match set {
        Set::Win95 => "win95",
        Set::Win98 => "win98",
        Set::Win2000 => "win2000",
        Set::WinXp => "winxp",
        Set::Win7 => "win7",
        Set::Win31 => "win31",
    }
}

/// `p`'s frame `frame` drawn with its top left at (x, y) over what is there.
fn draw(fb: &mut Framebuffer, p: &Picture, frame: usize, x: i32, y: i32) {
    for py in 0..p.h {
        for px in 0..p.w {
            let (sx, sy) = (x + px, y + py);
            let i = (sy * fb.width + sx) as usize;
            let under = fb.pixels[i];
            fb.pixels[i] = match p.px(frame, px, py) {
                Px::Clear => under,
                Px::Invert => 0xFF00_0000 | (!under & 0xFF_FFFF),
                Px::Argb(c) => {
                    let a = c >> 24;
                    let mix = |shift: u32| {
                        ((((c >> shift) & 0xFF) * a + ((under >> shift) & 0xFF) * (255 - a) + 127) / 255) << shift
                    };
                    0xFF00_0000 | mix(16) | mix(8) | mix(0)
                }
            };
        }
    }
}

/// The sheet of `set`: a band per size (1, 2), in each a row on white and a row on teal; then,
/// for an animated set, every frame of each animation at size 1.
fn sheet(set: Set) -> Framebuffer {
    let cell = |k: i32| 34 * k;
    let width = cell(2) * Role::ALL.len() as i32;
    let animations: Vec<Picture> = Role::ALL.iter().map(|&r| picture(set, r, 1)).filter(|p| p.is_animated()).collect();
    let frames_h = animations.len() as i32 * 2 * cell(1);
    let height = 2 * cell(1) + 2 * cell(2) + frames_h;
    let mut fb = Framebuffer::new(width, height, 0xFFC0_C0C0);
    let mut y = 0;
    for k in [1, 2] {
        for back in BACKS {
            fb.fill(bevel_core::fb::Rect::new(0, y, width, cell(k)), back);
            for (i, &role) in Role::ALL.iter().enumerate() {
                // (since 2026-12-17 Windows 7's at size 2 drawn sharp from its masters, as the bar
                // makes them by default: `grade`)
                let p = picture(set, role, bevel_core::system_pointers::grade(set, 4 * k, true));
                draw(&mut fb, &p, 0, i as i32 * cell(2) + k, y + k);
            }
            y += cell(k);
        }
    }
    for p in &animations {
        for back in BACKS {
            fb.fill(bevel_core::fb::Rect::new(0, y, width, cell(1)), back);
            for f in 0..p.frames.len() {
                draw(&mut fb, p, f, f as i32 * cell(1) + 1, y + 1);
            }
            y += cell(1);
        }
    }
    fb
}

fn golden_dir() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("tests").join("golden")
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

fn write_png(path: &Path, fb: &Framebuffer) {
    let mut bytes = Vec::new();
    let mut encoder = png::Encoder::new(&mut bytes, fb.width as u32, fb.height as u32);
    encoder.set_color(png::ColorType::Rgb);
    encoder.set_depth(png::BitDepth::Eight);
    let mut writer = encoder.write_header().unwrap();
    let data: Vec<u8> = fb.pixels.iter().flat_map(|&p| [(p >> 16) as u8, (p >> 8) as u8, p as u8]).collect();
    writer.write_image_data(&data).unwrap();
    writer.finish().unwrap();
    std::fs::write(path, bytes).unwrap_or_else(|e| panic!("{}: {e}", path.display()));
}

#[test]
fn pointer_sheets_match_their_golden_pictures() {
    for set in Set::ALL {
        let path = golden_dir().join(format!("pointers-{}.png", name(set)));
        let want = read_png(&path);
        let got = sheet(set);
        assert_eq!((got.width, got.height), (want.width, want.height), "{}", path.display());
        let differ = got.pixels.iter().zip(&want.pixels).filter(|(a, b)| a != b).count();
        assert_eq!(differ, 0, "{}: {differ} pixels differ", path.display());
    }
}

#[test]
#[ignore]
fn write_pointer_sheets() {
    let private = std::env::var_os("BEVEL95_PRIVATE")
        .map(PathBuf::from)
        .unwrap_or_else(|| PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("..").join("private"))
        .join("probes")
        .join("pointers-20261208");
    std::fs::create_dir_all(&private).unwrap();
    for set in Set::ALL {
        let fb = sheet(set);
        let file = format!("pointers-{}.png", name(set));
        write_png(&golden_dir().join(&file), &fb);
        write_png(&private.join(&file), &fb);
    }
}
