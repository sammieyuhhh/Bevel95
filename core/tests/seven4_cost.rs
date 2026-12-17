//! What the 7 bar's glass costs on a 2560-pixel-wide screen, before 2026-12-15 and now (ignored:
//! timings, run by hand with `cargo test --release -p bevel-core --test seven4_cost -- --ignored
//! --nocapture`). Before: at size 2 Windows 7's own 200% bar (72 rows) blurred at the screen's own
//! pixels; at size 4 the 200% bar's glass, the screen reduced to its pixels (1280 x 72), blurred
//! there and the whole bar enlarged 2x. Now: the 100% bar's glass (640 x 40), the screen reduced to
//! the 100% bar's pixels by the size, blurred there; then the bar drawn from the masters at the size
//! (`seven4::bar::upscale`: the glass enlarged smoothly, the parts laid over it), and for comparison
//! the 1x picture enlarged exactly.

use bevel_core::fb::Framebuffer;
use bevel_core::paint::{self, Bar};
use bevel_core::scale::Scale;
use bevel_core::seven::glass;
use bevel_core::text::Fonts;
use std::time::Instant;

fn backdrop(w: i32, h: i32) -> Framebuffer {
    let mut f = Framebuffer::new(w, h, 0);
    for (i, p) in f.pixels.iter_mut().enumerate() {
        *p = 0xFF00_0000 | ((i as u32).wrapping_mul(2_654_435_761) & 0x00FF_FFFF);
    }
    f
}

/// The median of `n` runs of `f`, in microseconds.
fn median(n: usize, mut f: impl FnMut()) -> u128 {
    let mut t: Vec<u128> = (0..n)
        .map(|_| {
            let s = Instant::now();
            f();
            s.elapsed().as_micros()
        })
        .collect();
    t.sort();
    t[n / 2]
}

/// Where one new glass frame's time goes on the bar's two threads, at 100%, 2 and 4 (2560 wide):
/// the glass's thread reduces the screen read to the bar's 1x pixels, blurs and tints them and lays
/// the reflection; the bar's thread paints the 1x bar (recorded) and, above size 1, draws it anew
/// from the masters (or enlarges it).
#[test]
#[ignore = "timings, by hand"]
fn where_a_glass_frame_goes() {
    let sky = glass::Colorization::default();
    let screen_w = 2560;
    let theme = &bevel_core::theme::WIN7;
    let font = bevel_core::text::stored("Tahoma", 11, false).unwrap();
    let fonts = Fonts { regular: &font, bold: &font };
    for q in [4, 8, 16] {
        let s = Scale::from_quarters(q);
        let (rx, ry) = glass::reach_on_screen(s);
        let h = s.len(40);
        let around = backdrop(screen_w + 2 * rx, h + ry);
        let w1 = s.old_cover(screen_w);
        let origin = (4 * rx - glass::REACH_X * q, 4 * ry - glass::REACH_Y * q);
        let reduce_us = if q == 4 {
            0
        } else {
            median(21, || {
                std::hint::black_box(glass::reduce(&around, s, origin, w1 + 2 * glass::REACH_X, 40 + 2 * glass::REACH_Y));
            })
        };
        let small = if q == 4 { around.clone() } else { glass::reduce(&around, s, origin, w1 + 2 * glass::REACH_X, 40 + 2 * glass::REACH_Y) };
        let (gx, gy) = if q == 4 { (rx, ry) } else { (glass::REACH_X, glass::REACH_Y) };
        let blur_us = median(21, || {
            std::hint::black_box(glass::glass(&small, gx, gy, w1, 40, &sky));
        });
        let mut g = glass::glass(&small, gx, gy, w1, 40, &sky);
        let reflect_us = median(21, || {
            glass::reflect(&mut g, 0, 1400 / q * 4, w1, 1440 * 4 / q);
        });
        // A day's bar: five pinned programs, three of them running, two more running, five
        // notification icons at their final size (16 x the size).
        let icon = |side: i32, seed: u32| {
            let pixels = (0..side * side).map(|k| 0xFF00_0000 | ((k as u32 ^ seed).wrapping_mul(2_654_435_761) & 0x00FF_FFFF)).collect();
            bevel_core::fb::Icon { width: side, height: side, pixels }
        };
        let tasks: Vec<paint::Task> = (0..5).map(|k| paint::Task { title: format!("Task {k}"), icon: Some(icon(16, k)), state: bevel_core::paint::TaskState::Normal }).collect();
        let pinned = (0..5).map(|k| paint::Pinned { icon: Some(icon(32, 10 + k)), task: (k < 3).then_some(k as usize) }).collect();
        let tray_side = s.len(16);
        let bar = Bar {
            clock: "3:45 PM".into(),
            date: "12/15/2026".into(),
            tray: (0..5).map(|k| Some(icon(tray_side, 20 + k))).collect(),
            tasks,
            pinned,
            big_icons: (0..5).map(|k| Some(icon(32, 30 + k))).collect(),
            task_windows: vec![1, 2, 1, 1, 3],
            seven_glass: Some(g),
            ..Bar::default()
        };
        let mut fb = Framebuffer::new(w1, 40, 0);
        let paint_us = median(21, || {
            let (_, rec) = bevel_core::seven4::bar::record(|| paint::paint_bar(&mut fb, theme, &fonts, &bar));
            std::hint::black_box(rec);
        });
        let (_, rec) = bevel_core::seven4::bar::record(|| paint::paint_bar(&mut fb, theme, &fonts, &bar));
        let rec = rec.unwrap();
        let _ = bevel_core::seven4::bar::upscale(&rec, s, bevel_core::seven4::bar::Letters::Smooth);
        let draw_us = if q == 4 {
            0
        } else {
            median(21, || {
                std::hint::black_box(bevel_core::seven4::bar::upscale(&rec, s, bevel_core::seven4::bar::Letters::Smooth));
            })
        };
        // The same bar without its pictures: what drawing the pictures costs.
        let bare = Bar { tray: vec![None; 5], pinned: (0..5).map(|k| paint::Pinned { icon: None, task: (k < 3).then_some(k as usize) }).collect(), big_icons: vec![None; 5], tasks: (0..5).map(|k| paint::Task { title: format!("Task {k}"), icon: None, state: bevel_core::paint::TaskState::Normal }).collect(), ..bar.clone() };
        let (_, rec_bare) = bevel_core::seven4::bar::record(|| paint::paint_bar(&mut fb, theme, &fonts, &bare));
        let rec_bare = rec_bare.unwrap();
        let bare_us = if q == 4 {
            0
        } else {
            median(21, || {
                std::hint::black_box(bevel_core::seven4::bar::upscale(&rec_bare, s, bevel_core::seven4::bar::Letters::Smooth));
            })
        };
        println!("size {s}: drawn from the masters without the pictures {bare_us} us");
        println!(
            "size {s}: screen read {}x{} ({} px); reduce {reduce_us} us; blur and tint {w1}x40 {blur_us} us; reflection {reflect_us} us; the 1x bar painted {paint_us} us; drawn from the masters {draw_us} us",
            around.width,
            around.height,
            around.width * around.height
        );
    }
}

/// A paint while a window moves behind the glass (the review of 2026-12-16): the bar drawn again
/// from the masters where only its glass changed (a window's width of it), at 2 and 4 on screens
/// 2560 and 3840 wide; and a paint with nothing new at all. Each paint as the bar makes it: the
/// picture handed to the window (one read of it stands for the copy to the screen).
#[test]
#[ignore = "timings, by hand"]
fn a_paint_with_only_the_glass_changed() {
    let theme = &bevel_core::theme::WIN7;
    let font = bevel_core::text::stored("Tahoma", 11, false).unwrap();
    let fonts = Fonts { regular: &font, bold: &font };
    for screen_w in [2560, 3840] {
        for q in [8, 16] {
            let s = Scale::from_quarters(q);
            let w1 = s.old_cover(screen_w);
            let glass_a = backdrop(w1, 40);
            let mut glass_b = glass_a.clone();
            for y in 0..40 {
                for x in 300..360 {
                    glass_b.set(x, y, glass_b.get(x, y) ^ 0x0033_CC77);
                }
            }
            let bar = |g: &Framebuffer| Bar { clock: "3:45 PM".into(), date: "12/15/2026".into(), tray: vec![None, None], seven_glass: Some(g.clone()), ..Bar::default() };
            let mut fb = Framebuffer::new(w1, 40, 0);
            let rec_of = |fb: &mut Framebuffer, g: &Framebuffer| bevel_core::seven4::bar::record(|| paint::paint_bar(fb, theme, &fonts, &bar(g))).1.unwrap();
            let (ra, rb) = (rec_of(&mut fb, &glass_a), rec_of(&mut fb, &glass_b));
            let mut flip = false;
            // (since 2026-12-16 as the bar paints: `upscale_shown`, the record handed over as the
            // paint does; before, `upscale`, which copied the picture in and out)
            let paint = |rec: &bevel_core::seven4::bar::Recorded| {
                bevel_core::seven4::bar::upscale_shown(rec.clone(), s, bevel_core::seven4::bar::Letters::Smooth, |shown| {
                    let pic = shown.picture();
                    std::hint::black_box(pic.pixels[pic.pixels.len() / 2]);
                });
            };
            paint(&ra);
            let moving = median(41, || {
                flip = !flip;
                paint(if flip { &rb } else { &ra });
            });
            let still = median(41, || paint(if flip { &rb } else { &ra }));
            println!("{screen_w} wide, size {s}: the glass changed in 60 1x columns {moving} us; nothing new {still} us ({} x {} picture)", s.len(w1), s.len(40));
        }
    }
}

/// 7's Start menu drawn from its masters (`seven4::menu::upscale`) with Aero at 1.5, 2 and 4: the
/// first drawing (every master sampled, the body laid on its glass) and a drawing after it (a part
/// under the pointer changed: the body kept).
#[test]
#[ignore = "timings, by hand"]
fn the_start_menu_from_its_masters() {
    use bevel_core::paint::MenuStyle;
    let theme = &bevel_core::theme::WIN7;
    let font = bevel_core::text::stored("Tahoma", 11, false).unwrap();
    let fonts = Fonts { regular: &font, bold: &font };
    for q in [6, 8, 16] {
        let s = Scale::from_quarters(q);
        let mut menu = bevel_core::seven_start::menu("User", &[("Notes".to_string(), None)], 4000, bevel_core::seven::Dpi::P100);
        if let Some(m) = menu.seven.as_mut() {
            m.aero = true;
        }
        let layout = bevel_core::seven_start::layout(&menu);
        let body = bevel_core::seven_start::glass_rect(&menu).unwrap();
        let g = Framebuffer::new(body.w, body.h, 0xFF40_6080);
        let mut fb = Framebuffer::new(layout.width, layout.height, 0);
        let mut draw = |hover: Option<usize>| {
            menu.hover = hover;
            let ((), rec) = bevel_core::seven4::menu::record(|| paint::paint_menu(&mut fb, theme, &fonts, &menu, MenuStyle::SevenStart, &layout));
            let glass = bevel_core::seven4::menu::OnGlass { glass: &g, at: (0, 400), screen: (2560, 1440) };
            let t = Instant::now();
            std::hint::black_box(bevel_core::seven4::menu::upscale(&rec.unwrap(), s, bevel_core::seven4::bar::Letters::Smooth, (layout.width, layout.height), &[], Some(glass)));
            t.elapsed().as_micros()
        };
        let first = draw(None);
        let again = median(11, || {
            std::hint::black_box(draw(Some(3)));
        });
        println!("size {s}: the Start menu ({} x {}) drawn first {first} us, again with a part under the pointer {again} us", s.len(layout.width), s.len(layout.height));
    }
}

#[test]
#[ignore = "timings, by hand"]
fn the_glass_before_and_after() {
    let sky = glass::Colorization::default();
    let screen_w = 2560;
    let theme = &bevel_core::theme::WIN7;
    let font = bevel_core::text::stored("Tahoma", 11, false).unwrap();
    let fonts = Fonts { regular: &font, bold: &font };
    // Before, size 2: the 200% bar, 72 rows, blurred at the screen's pixels.
    let around = backdrop(screen_w + 2 * glass::REACH_X, 72 + 2 * glass::REACH_Y);
    let before2 = median(21, || {
        std::hint::black_box(glass::glass(&around, glass::REACH_X, glass::REACH_Y, screen_w, 72, &sky));
    });
    // Before, size 4: the 200% bar's glass reduced by 2 and the bar enlarged 2x.
    let f2 = Scale::whole(2);
    let (rx, ry) = glass::reach_on_screen(f2);
    let around4 = backdrop(screen_w + 2 * rx, 144 + 2 * ry);
    let small72 = Framebuffer::new(1280, 72, 0xFF20_4060);
    let before4 = median(21, || {
        std::hint::black_box(glass::glass_enlarged(&around4, (rx, ry), 1280, 72, f2, &sky));
        std::hint::black_box(f2.enlarge(&small72));
    });
    println!("before: size 2 glass at the screen's pixels {before2} us; size 4 glass reduced to 200% and the bar enlarged 2x {before4} us");
    for q in [8, 16] {
        let s = Scale::from_quarters(q);
        let (rx, ry) = glass::reach_on_screen(s);
        let h = s.len(40);
        let around = backdrop(screen_w + 2 * rx, h + 2 * ry);
        let w1 = s.old_cover(screen_w);
        let glass_us = median(21, || {
            std::hint::black_box(glass::glass_enlarged(&around, (rx, ry), w1, 40, s, &sky));
        });
        let g = glass::glass_enlarged(&around, (rx, ry), w1, 40, s, &sky);
        let bar = Bar { clock: "3:45 PM".into(), date: "12/15/2026".into(), tray: vec![None, None], seven_glass: Some(g), ..Bar::default() };
        let mut fb = Framebuffer::new(w1, 40, 0);
        let (_, rec) = bevel_core::seven4::bar::record(|| paint::paint_bar(&mut fb, theme, &fonts, &bar));
        let rec = rec.unwrap();
        // (the first draw makes and keeps the parts; the timings are of a paint after it)
        let _ = bevel_core::seven4::bar::upscale(&rec, s, bevel_core::seven4::bar::Letters::Smooth);
        let draw_us = median(21, || {
            std::hint::black_box(bevel_core::seven4::bar::upscale(&rec, s, bevel_core::seven4::bar::Letters::Smooth));
        });
        let exact_us = median(21, || {
            std::hint::black_box(s.enlarge(&fb));
        });
        println!(
            "now: size {}: glass reduced to the 100% bar ({w1} x 40) and blurred {glass_us} us; the bar drawn from the masters {draw_us} us (the 1x picture enlarged exactly {exact_us} us); parts kept {} bytes",
            s,
            bevel_core::seven4::bar::kept_bytes()
        );
    }
}
