//! The labels in a popup have to end before the arrow or shortcut, even when the
//! 1x layout is used to draw a different sheet of letters at the final size.

use super::*;
use crate::fb::{Framebuffer, Rect};
use crate::language::Language;
use crate::paint::{EntryKind, MenuStyle, layout_menu};
use crate::seven::{Dpi, overflow, popup};
use crate::seven4::bar::Letters;
use crate::seven4::menu::{Limit, letters_within_at};
use crate::text::{self, Fonts, extra::with_metrics};
use crate::theme::{self, BarStyle};
use crate::{status, tray_icon, volume};

const SIZES: [Scale; 3] = [Scale::ONE, Scale::from_quarters(6), Scale::whole(2)];

fn menus(era: Era, style: BarStyle) -> Vec<Menu> {
    let mut menus = vec![
        menu_in(era, true, true, None),
        toolbars_menu_in(true, style),
        own_menu_in(Own { desktop: true, desktop_key: true, find_key: true }, style),
        own_menu_in(Own { desktop_key: true, ..Own::default() }, style),
        colors_menu(Depth::TrueColor),
        monitor_lines_menu(Strength::Off, Scale::whole(2)),
        status::network_menu(era, true),
        status::power_menu(era, true),
        volume::speaker_menu(true),
        tray_icon::menu(),
    ];
    if style == BarStyle::Seven {
        menus.extend([seven_orb_menu(), seven_show_desktop_menu(true, true), volume::seven_speaker_menu(), status::seven_network_menu()]);
        for undo in [Arrange::Cascade, Arrange::Stacked, Arrange::SideBySide] {
            for desktop_shown in [false, true] {
                let state = Seven { undo: Some(undo), desktop_shown };
                menus.push(menu_in(era, true, true, Some(state)));
            }
        }
    }
    menus
}

#[test]
fn shortcuts_arrows_and_access_keys_fit_the_translated_menus() {
    for lang in Language::TRANSLATED {
        with_metrics(lang, || {
            assert!(tr(tray_icon::TOOLTIP).encode_utf16().count() < 128);
            for (era, style) in theme::ALL_SEVEN_LOOKS {
                if style.is_bar_less() {
                    continue;
                }
                let theme = theme::bar_theme(era, Depth::TrueColor, style);
                let face = |bold| text::stored(theme.font_face, theme.font_px, bold).unwrap();
                let fonts = Fonts { regular: &face(false), bold: &face(true) };
                for menu in menus(era, style) {
                    let mut keys = std::collections::HashSet::new();
                    for e in &menu.entries {
                        if let Some(key) = text::access_letter(e.parts().0) {
                            assert!(keys.insert(key), "{lang:?} {style:?}: duplicate {key} at {}", e.label);
                        }
                    }
                    if style.is_seven_like() {
                        check_segoe_menu(&menu, style == BarStyle::Vista);
                        continue;
                    }
                    let p = theme.popup;
                    let l = layout_menu(theme, &fonts, &menu, MenuStyle::Popup, 600);
                    for (e, r) in menu.entries.iter().zip(&l.rects) {
                        if e.kind == EntryKind::Separator {
                            continue;
                        }
                        let (label, shortcut) = e.parts();
                        let font = if e.bold { fonts.bold } else { fonts.regular };
                        let right = match shortcut {
                            Some(_) => l.shortcut_x,
                            None if e.kind == EntryKind::Submenu => r.w - p.arrow.right - 4,
                            None => r.w,
                        };
                        for s in SIZES {
                            let end = s.at(p.text_x) + s.len(font.measure_label(label) + font.overhang);
                            assert!(end <= s.at(right), "{lang:?} {era:?} {s}: {label}");
                            assert!(s.at(p.text_y + font.height) <= s.at(r.h));
                            if let Some(hint) = shortcut {
                                assert!(s.at(l.shortcut_x + font.measure(hint)) <= s.at(r.w));
                            }
                        }
                    }
                }
            }
        });
    }
}

fn check_segoe_menu(menu: &Menu, vista: bool) {
    let dpi = Dpi::P100;
    let g = popup::Geo::of(dpi);
    let font = dpi.letters(false);
    let l = popup::layout(menu, dpi);
    let hint_end = l.width - if vista { popup::VISTA_SHORTCUT_RIGHT } else { g.border + 22 };
    for e in menu.entries.iter().filter(|e| e.kind != EntryKind::Separator) {
        let (text, shortcut) = e.parts();
        let (label, _) = text::split_access_key(text);
        let right = match shortcut {
            Some(hint) => hint_end - font.measure(hint) - 4,
            None if e.kind == EntryKind::Submenu => l.width - 21,
            None => l.width - g.border - 2,
        };
        for s in SIZES {
            check_line(s, g.text_x, &label, right);
            if let Some(hint) = shortcut {
                check_line(s, hint_end - font.measure(hint), hint, l.width - g.border);
            }
        }
    }
}

fn check_line(s: Scale, x: i32, text: &str, right: i32) {
    let dpi = Dpi::P100;
    let font = dpi.letters(false);
    assert!(s.at(x + font.measure(text)) <= s.at(right), "{text} at {s}");
    // An empty clip skips painting, but still uses the actual cut and advance of the final letters.
    let drawn = letters_within_at(
        &mut Framebuffer::default(), s, Letters::Smooth, font, dpi.segoe_px(), false, (x, 0),
        text, 0, false, Rect::default(), Limit::at(right),
    );
    assert!(!drawn.cut && drawn.end <= s.at(right), "{text} at {s}");
}

#[test]
fn the_translated_link_and_its_clickable_area_fit_even_with_one_icon() {
    for lang in Language::TRANSLATED {
        with_metrics(lang, || {
            for aero in [false, true] {
                for n in [1, 2, 5] {
                    let l = overflow::layout(Dpi::P100, n, aero);
                    for s in SIZES {
                        let band = s.rect(l.band);
                        let hit = s.rect(l.customize);
                        assert!(band.contains(hit.x, hit.y) && band.contains(hit.right() - 1, hit.bottom() - 1));
                        check_line(s, l.customize_at.0, l.link, l.customize.right());
                    }
                    for (i, r) in l.icons.iter().enumerate() {
                        assert_eq!(overflow::icon_at(&l, r.x, r.y), Some(i));
                    }
                }
            }
        });
    }
}

#[test]
fn translated_status_lines_fit_and_the_connection_name_is_opaque() {
    let n = status::Network {
        connected: true, name: "A&B {count}".into(), speed_bps: 123_000_000,
        sent_packets: 1_234_567, received_packets: 12_345_678, ..status::Network::default()
    };
    for lang in Language::TRANSLATED {
        with_metrics(lang, || {
            assert!(status::network_tooltip(Era::Win95, &n).contains(&n.name));
            let network = status::network_tooltip(Era::Win2000, &n);
            assert_eq!(network.lines().next(), Some(n.name.as_str()));
            assert_eq!(network.lines().count(), 4);
            let power = status::Power { percent: Some(89), seconds_left: Some(5_400), ..status::Power::default() };
            let battery = status::power_tooltip(Era::Win2000, &power);
            assert!(battery.contains("1:30") && battery.contains("89"));
            for text in [network.as_str(), &battery, tr("Volume"), tr("Show desktop"), tr("Show hidden icons")] {
                for font in [text::ms_sans_serif(), &text::stored("Tahoma", 11, false).unwrap()] {
                    let (w, h) = crate::tooltip::size(font, text);
                    for s in SIZES {
                        assert!(text.lines().all(|line| s.len(font.measure(line)) < s.len(w)));
                        assert!(s.len(font.height * text.lines().count() as i32) < s.len(h));
                    }
                }
                let dpi = Dpi::P100;
                let font = dpi.letters(false);
                for (w, h) in [popup::tooltip_size(dpi, text), popup::tooltip_size_vista(text)] {
                    assert_eq!(popup::tip_rows(font, text, h).count(), text.lines().count());
                    for (y, line) in popup::tip_rows(font, text, h) {
                        for s in SIZES {
                            assert!(s.at(6 + font.measure(line)) < s.len(w));
                            assert!(y >= 0 && s.at(y + font.height) <= s.len(h));
                        }
                    }
                }
            }
        });
    }
}
