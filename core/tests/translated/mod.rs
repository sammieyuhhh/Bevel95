//! The translated golden pictures use the programs' stored alphabets and fixed samples of the
//! extra characters Windows draws on demand. Comparing them needs no fonts from the test PC.
//! Their writer is separate so changing a translation never redraws an English golden.
//!
//! To update these pictures on request, run the following from the repository root. The first
//! three commands are needed only for new letters or changed fonts, on Windows with those fonts.
//!
//! ```text
//! cargo test -p bevel-winkit --lib regenerate_translation_metrics -- --ignored
//! cargo test -p bevel-core --test golden -- --ignored --exact translated::request_translated_letters
//! cargo test -p bevel-winkit --lib regenerate_translation_glyphs -- --ignored
//! cargo test -p bevel-core --test golden -- --ignored --exact translated::write_translated_goldens
//! cargo test -p bevel-core --test golden -- --ignored --exact write_the_preview_page_only
//! ```

mod letters;

use super::*;
use bevel_core::language::{Language, tr};
use bevel_core::seven4::bar::Letters;
use bevel_core::theme::{BarStyle, WIN7, WINXP, WINXP_DIALOGS};
use bevel_core::{
    kit_corners, luna_masters, seven, seven_start, seven4, style_pictures, text, vista, xp_icons, xp_start, xp4,
};

/// Unlike the old 1252 fixtures, these include the Polish and Russian letters.
fn stored(theme: &Theme) -> (Font, Font) {
    let face = |bold| text::stored(theme.font_face, theme.font_px, bold).unwrap().with_period_glyphs();
    (face(false), face(true))
}

/// Crop the real bar to the button the painter laid out. XP's translated word can make it wider.
fn button(theme: &Theme, fonts: &Fonts, scale: Scale) -> Framebuffer {
    let mut fb = Framebuffer::new(WIDTH, theme.bar.height, 0);
    let bar = Bar::default();
    let mut draw = || paint::paint_bar(&mut fb, theme, fonts, &bar).start;
    let (place, painted) = match theme.bar_style {
        BarStyle::Xp if scale != Scale::ONE => {
            let (place, ops) = xp4::record(draw);
            (place, xp4::upscale(&fb, &ops, scale))
        }
        BarStyle::Seven if scale != Scale::ONE => {
            let (place, rec) = seven4::bar::record(draw);
            (place, seven4::bar::upscale(&rec.unwrap(), scale, Letters::Smooth))
        }
        _ => (draw(), scale.enlarge(&fb)),
    };
    part_of(&painted, scale.rect(place))
}

/// Vista's orb projects above its bar. Keep the cap too.
fn vista_button(scale: Scale) -> Framebuffer {
    let bar = vista_bar_scene(scale.quarters(), None, false);
    let h = scale.len(vista::H + vista::ORB_TOP_H);
    part_of(&bar, Rect::new(0, bar.height - h, scale.len(vista::ORB_W), h))
}

fn xp_menu(user: &str, fonts: &Fonts, scale: Scale) -> Framebuffer {
    use xp_icons::XpIcon;
    let program = |name: &str, which| (name.to_string(), Some(xp_icons::icon(which, 32)));
    let pinned =
        [program("Internet Explorer", XpIcon::InternetExplorer), program("Outlook Express", XpIcon::OutlookExpress)];
    let often = [
        program(tr("Windows Explorer"), XpIcon::WindowsExplorer),
        program(tr("Notepad"), XpIcon::Notepad),
        program(tr("Calculator"), XpIcon::Calculator),
        program(tr("Paint"), XpIcon::Paint),
        program(tr("Minesweeper"), XpIcon::Minesweeper),
        program(tr("Solitaire"), XpIcon::Solitaire),
    ];
    let mut menu = xp_start::menu(user, &pinned, &often);
    menu.show_keys = true;
    let layout = xp_start::layout(&menu);
    let under = Framebuffer::new(layout.width, layout.height, rgb(0x5791F5));
    let mut fb = under.clone();
    let ((), ops) = xp4::record(|| xp_start::paint(&mut fb, fonts, &menu, &layout));
    if scale == Scale::ONE { fb } else { xp4::upscale_on(&fb, &under, &ops, scale) }
}

fn seven_menu(user: &str, fonts: &Fonts, scale: Scale) -> Framebuffer {
    let programs = [
        (tr("Windows Explorer").into(), Some(style_pictures::seven_window(ClassicWindow::Folder, 32))),
        (tr("Notepad").into(), Some(style_pictures::seven_window(ClassicWindow::Notepad, 32))),
        ("Windows Media Player".into(), Some(style_pictures::seven_media_player(32))),
    ];
    let menu = seven_start::menu(user, &programs, 560, seven::Dpi::P100);
    let layout = seven_start::layout(&menu);
    let size = (layout.width, layout.height);
    let blue = rgb(0x3A6EA5);
    let mut fb = Framebuffer::new(size.0, size.1, blue);
    let ((), rec) = seven4::menu::record(|| seven_start::paint(&mut fb, fonts, &menu, &layout));
    if scale == Scale::ONE {
        return fb;
    }
    let (big, shares) = seven4::menu::upscale(&rec.unwrap(), scale, Letters::Smooth, size, &[], None);
    kit_corners::over(&big, &shares, blue)
}

fn xp_shutdown(fonts: &Fonts, scale: Scale) -> Framebuffer {
    let mut d = Dialog::new_xp(DialogKind::ShutDown);
    d.show_keys = true;
    let layout = dialog::layout(&d);
    let mut fb = Framebuffer::new(layout.width, layout.height, 0);
    let ((), ops) = luna_masters::parts(scale != Scale::ONE, || {
        dialog::paint_dialog(&mut fb, &WINXP_DIALOGS, fonts, &d, &layout);
    });
    let mut big = scale.enlarge(&fb);
    luna_masters::lay_masters(&mut big, &fb, &ops, scale);
    big
}

fn pictures(lang: Language) -> Vec<(String, Framebuffer)> {
    // Sample account names exercise XP's smoothed user name as well as the menu fonts.
    let user = match lang {
        Language::Ru => "Анна",
        Language::Pl => "Łukasz",
        Language::ZhCn => "王伟",
        Language::ZhTw => "陳怡君",
        Language::Ja => "田中",
        Language::Es => "Inés",
        Language::PtBr => "João",
        Language::PtPt => "Inês",
        Language::Sv => "Åsa",
        _ => unreachable!(),
    };
    let (ms, ms_bold) = stored(&WIN95);
    let (tahoma, tahoma_bold) = stored(&WIN2000);
    let classic = Fonts { regular: &ms, bold: &ms_bold };
    let later = Fonts { regular: &tahoma, bold: &tahoma_bold };
    let mut menu = start::menu(Era::Win95, StartOptions::default(), user, |e| icons::start_icon(Era::Win95, e));
    menu.show_keys = true;
    let (win95, _) = menu_image(&WIN95, &classic, &menu, MenuStyle::Start);
    let win2000 = dialog_scene(&WIN2000, &later, DialogKind::ShutDown, Era::Win2000);
    let mut images = Vec::new();
    for size in [1, 2] {
        let scale = Scale::whole(size);
        let mut add = |scene: &str, image| images.push((format!("lang-{}-{scene}-{size}", lang.code()), image));
        // 3.1 has no Start button. Vista and 7 have one without lettering.
        let cjk = matches!(lang, Language::Ja | Language::ZhCn | Language::ZhTw);
        add(if cjk { "win95-button-clear" } else { "win95-button" }, button(&WIN95, &classic, scale));
        add(if cjk { "win98-button-clear" } else { "win98-button" }, button(&WIN98, &classic, scale));
        add("win2000-button", button(&WIN2000, &later, scale));
        let xp = if cjk && size == 1 { "winxp-button-clear" } else { "winxp-button" };
        add(xp, button(&WINXP, &later, scale));
        add("vista-button", vista_button(scale));
        add("win7-button", button(&WIN7, &later, scale));
        add("win95-menu", scale.enlarge(&win95));
        add("winxp-menu", xp_menu(user, &later, scale));
        add("win7-menu", seven_menu(user, &later, scale));
        add("win2000-shutdown", scale.enlarge(&win2000));
        let title = if lang == Language::Ja { "winxp-shutdown-bold" } else { "winxp-shutdown" };
        add(title, xp_shutdown(&later, scale));
        add("win7-shutdown", seven_shut_down_scene(scale.quarters(), true, false));
    }
    let (one, two) = images.split_at(12);
    assert_eq!(one.len(), two.len(), "six Start buttons, three menus and three windows at each size");
    for ((name, small), (_, big)) in one.iter().zip(two) {
        assert_eq!((big.width, big.height), (2 * small.width, 2 * small.height), "{name}");
    }
    images
}

/// Retain the earlier pictures to guard the unmodified flag, bevel and XP background.
#[test]
fn the_start_button_changes_stay_within_the_word() {
    for lang in ["ja", "zh-CN", "zh-TW"] {
        for look in ["win95", "win98", "winxp"] {
            let xp = look == "winxp";
            for size in 1..=if xp { 1 } else { 2 } {
                let read = |suffix: &str| {
                    let name = format!("lang-{lang}-{look}-button{suffix}-{size}.png");
                    read_png(&test_dir("golden").join(name)).unwrap()
                };
                let (old, new) = (read(""), read("-clear"));
                let pad = if xp { 0 } else { 2 * size };
                assert_eq!((old.width + 2 * pad, old.height), (new.width, new.height));
                for y in 0..old.height {
                    for x in 0..old.width {
                        let offset = if xp {
                            if x >= 31 && x < old.width - 16 {
                                continue;
                            }
                            0
                        } else if x < 20 * size {
                            0
                        } else if x >= old.width - 3 * size {
                            2 * pad
                        } else {
                            pad
                        };
                        assert_eq!(old.get(x, y), new.get(x + offset, y), "{lang} {look} {x},{y}");
                    }
                }
            }
        }
    }
}

/// Keep the original as a check that only the Japanese title changed.
#[test]
fn the_rest_of_the_japanese_power_dialog_is_unchanged() {
    for size in [1, 2] {
        let read = |suffix: &str| {
            let path = test_dir("golden").join(format!("lang-ja-winxp-shutdown{suffix}-{size}.png"));
            read_png(&path).unwrap()
        };
        let (old, bold) = (read(""), read("-bold"));
        assert_eq!((old.width, old.height), (bold.width, bold.height));
        let title = Scale::whole(size).rect(Rect::new(10, 10, 250, 24));
        for y in 0..old.height {
            for x in 0..old.width {
                if !title.contains(x, y) {
                    assert_eq!(old.get(x, y), bold.get(x, y), "outside the title at {x},{y}");
                }
            }
        }
    }
}

#[test]
fn translated_golden_images_match() {
    let images = Language::TRANSLATED.into_iter().flat_map(|lang| letters::language_fixture(lang, || pictures(lang)));
    compare_golden_images(images, "translated::write_translated_goldens");
}

#[test]
#[ignore = "records the extra characters the translated golden pictures need"]
fn request_translated_letters() {
    for lang in Language::TRANSLATED {
        letters::record(lang, || pictures(lang));
    }
}

#[test]
#[ignore = "writes only the translated golden pictures, on request"]
fn write_translated_goldens() {
    let dir = test_dir("golden");
    for lang in Language::TRANSLATED {
        for (name, fb) in letters::language_fixture(lang, || pictures(lang)) {
            let path = dir.join(format!("{name}.png"));
            if !path.exists() || std::env::var_os("BEVEL95_ONLY_NEW_GOLDENS").is_none() {
                write_png(&path, &fb);
            }
        }
    }
}
