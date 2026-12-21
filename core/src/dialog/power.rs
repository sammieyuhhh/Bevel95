//! Room for translated Shut Down and Log Off dialogs. English uses the measured layouts
//! and XP's whole pictures in `dialog`.

use std::sync::LazyLock;

use super::{
    Dialog, DialogKind, DialogLayout, Part, XP_PICTURE_Y, XP_PICTURES_X, XP_SIZE, focus_dots, shut_down_choices, wrap,
    xp_choices,
};
use crate::fb::{Framebuffer, Rect};
use crate::language::tr;
use crate::text::{self, Font, Fonts};
use crate::theme::{Era, rgb};

// layout() is also used before the window is opened and has its own fonts.
fn fonts(era: Era) -> Fonts<'static> {
    static REGULAR: LazyLock<Font> = LazyLock::new(|| text::stored("Tahoma", 11, false).unwrap());
    static BOLD: LazyLock<Font> = LazyLock::new(|| text::stored("Tahoma", 11, true).unwrap());
    if era == Era::Win2000 {
        Fonts { regular: &REGULAR, bold: &BOLD }
    } else {
        Fonts { regular: text::ms_sans_serif(), bold: text::ms_sans_serif_bold() }
    }
}

pub(super) fn question(era: Era) -> &'static str {
    match era {
        Era::Win95 => tr("Are you sure you want to:"),
        Era::Win98 => tr("What do you want the computer to do?"),
        Era::Win2000 => tr("&What do you want the computer to do?"),
    }
}

pub(super) fn fit_classic(d: &Dialog, l: &mut DialogLayout) {
    let f = fonts(d.era);
    let mut width = l.width.max(30 + f.bold.measure(l.title));
    let log_off = d.kind == DialogKind::LogOff;
    let mut below = 0;
    if log_off {
        width = width.max(77 + f.regular.measure(tr("Are you sure you want to log off?")) + 14);
    } else {
        let list = d.era == Era::Win2000;
        let x = if list { 69 } else { 60 };
        width = width.max(x + f.regular.measure_label(question(d.era)) + 14);
        for &(_, label, description) in shut_down_choices(d.era) {
            if list {
                // Reserve the most lines any choice needs, so a change of choice never moves OK.
                let lines = wrap(f.regular, tr(description), 260);
                below = below.max(164 + 13 * lines.len() as i32 + 12 - 232);
            } else if let Some(r) = l.rect(Part::Option(0)) {
                width = width.max(l.width + 17 + f.regular.measure_label(tr(label)) + 2 - r.w);
            }
        }
    }
    let right = width - l.width;
    for (part, r) in &mut l.parts {
        match part {
            Part::Option(_) => r.w += right,
            Part::Choice => {}
            _ => {
                r.x += if log_off { right / 2 } else { right };
                r.y += below;
            }
        }
    }
    l.width = width;
    l.height += below;
}

// XP's title is part of the picture. The larger bold Tahoma in the XP look is a
// stand-in for that title, and the small bold Tahoma is the buttons' original face.
static XP_TITLE: LazyLock<Font> = LazyLock::new(|| text::stored("Tahoma", 17, true).unwrap());
const TITLE_X: i32 = 13;
const FLAG_W: i32 = 48;
const PICTURE_W: i32 = 33;

pub(super) fn fit_xp(kind: DialogKind, l: &mut DialogLayout) {
    let f = fonts(Era::Win2000);
    let mut extra = 0;
    for (part, r) in &mut l.parts {
        if let Part::Option(i) = *part {
            r.x += extra;
            let need = f.bold.measure_label(tr(xp_choices(kind)[i].1)) + 6;
            extra += (need - r.w).max(0);
            r.w = r.w.max(need);
        }
    }
    let title_w = TITLE_X + XP_TITLE.measure(l.title) + 8 + FLAG_W;
    l.width = (XP_SIZE.0 + extra).max(title_w);
    for (part, r) in &mut l.parts {
        if *part == Part::Cancel {
            r.w = r.w.max(f.regular.measure_label(tr("Cancel")) + 14);
            r.x = l.width - 11 - r.w;
        } else {
            r.x += (l.width - XP_SIZE.0 - extra) / 2;
        }
    }
}

// The Japanese bitmap face beside bold Tahoma gives the title two-pixel stems but
// single-pixel crossbars. Give the latter a second row only where a clear row
// will still separate them from the next stroke (especially in 電 and 源).
fn thicken_japanese_title(fb: &mut Framebuffer, title: &str, top: i32, white: u32) {
    let mut pen = TITLE_X;
    for (ch, _) in text::extra::groups(title) {
        let g = XP_TITLE.glyph(ch);
        if matches!(g, text::GlyphRef::Fetched(_)) {
            for x in 0..g.ink_w {
                let ink = |y: i32| (0..XP_TITLE.height).contains(&y) && g.ink[(y * g.ink_w + x) as usize];
                for y in 0..XP_TITLE.height - 1 {
                    if ink(y) && !ink(y - 1) && !ink(y + 1) && !ink(y + 2) {
                        fb.set(pen + g.ink_x + x, top + y + 1, white);
                    }
                }
            }
        }
        pen += g.advance;
    }
}

/// Keep XP's own flag, symbols and blue bands. Use clean rows of the same gradient
/// behind the moved symbols and their labels, stretching only the background.
pub(super) fn paint_xp(fb: &mut Framebuffer, fonts: &Fonts, d: &Dialog, l: &DialogLayout, picture: crate::art::Pic) {
    let source = crate::luna::icon_of(picture, XP_SIZE.0);
    let src = Framebuffer { width: source.width, height: source.height, pixels: source.pixels };
    let edge = Rect::new(0, 0, l.width, l.height);
    fb.fill(edge, src.get(1, 1));
    fb.frame(edge, rgb(0), rgb(0));
    fb.blit_part(&src, Rect::new(XP_SIZE.0 - FLAG_W, 1, FLAG_W, 43), l.width - FLAG_W, 1);
    for y in 44..158 {
        let sy = match y {
            81..=113 => 80,
            120..=134 => 119,
            _ => y,
        };
        for x in 1..l.width - 1 {
            let sx = 1 + (x - 1) * (XP_SIZE.0 - 2) / (l.width - 2);
            fb.set(x, y, src.get(sx, sy));
        }
    }
    let white = rgb(0xFFFFFF);
    let top = (44 - XP_TITLE.height) / 2;
    XP_TITLE.draw(fb, TITLE_X, top, l.title, white);
    if d.kind == DialogKind::ShutDown && crate::language::current() == crate::language::Language::Ja {
        thicken_japanese_title(fb, l.title, top, white);
    }
    let row = usize::from(d.kind == DialogKind::LogOff);
    for (i, &(_, english)) in xp_choices(d.kind).iter().enumerate() {
        let part = Part::Option(i);
        let Some(r) = l.rect(part) else { continue };
        let picture = Rect::new(XP_PICTURES_X[row][i], XP_PICTURE_Y, PICTURE_W, PICTURE_W);
        fb.blit_part(&src, picture, r.x + (r.w - PICTURE_W) / 2, XP_PICTURE_Y);
        let label = tr(english);
        let w = fonts.bold.measure_label(label);
        let at = (r.x + (r.w - w) / 2, r.y + 42);
        fonts.bold.draw_label(fb, at, label, r.w, white, d.show_keys);
        if d.show_keys && d.focus == part {
            let focus = Rect::new(at.0 - 2, at.1 - 1, w + 4, fonts.bold.height + 2);
            focus_dots(fb, focus, (focus.x, focus.y), white);
        }
    }
    if let Some(cancel) = l.rect(Part::Cancel) {
        let held = d.pressed == Some(Part::Cancel);
        let focused = d.show_keys && d.focus == Part::Cancel;
        crate::luna_controls::push_button(
            fb,
            fonts.regular,
            cancel,
            tr("Cancel"),
            false,
            held,
            focused,
            true,
            d.show_keys,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::dialog::{access_key, layout, paint_dialog};
    use crate::language::Language;
    use crate::scale::Scale;

    fn fits(width: i32, room: i32, label: &str) {
        for q in [4, 6, 8] {
            let scale = Scale::from_quarters(q);
            assert!(scale.len(width) <= scale.len(room), "{label} at {scale} needs {width}, has {room}");
        }
    }

    fn check(d: Dialog) {
        let l = layout(&d);
        let f = fonts(d.era);
        let mut keys = Vec::new();
        if d.xp {
            fits(XP_TITLE.measure(l.title), l.width - TITLE_X - FLAG_W - 8, l.title);
        } else {
            fits(f.bold.measure(l.title), l.width - 30, l.title);
            let (x, prompt) = if d.kind == DialogKind::LogOff {
                (77, tr("Are you sure you want to log off?"))
            } else {
                (if d.era == Era::Win2000 { 69 } else { 60 }, question(d.era))
            };
            fits(f.regular.measure_label(prompt), l.width - x - 14, prompt);
        }
        let mut last = 0;
        for &(part, r) in &l.parts {
            assert!(r.x >= 0 && r.right() <= l.width && r.bottom() <= l.height);
            assert_eq!(l.hit(&d, r.x + r.w / 2, r.y + r.h / 2), Some(part));
            if matches!(part, Part::Option(_) | Part::Choice | Part::Yes | Part::No | Part::Help) {
                let key = access_key(&d, part).expect("the control keeps an access key");
                assert!(!keys.contains(&key), "duplicate {key} for {part:?} in {d:?}");
                keys.push(key);
            }
            let button = match part {
                Part::Yes => tr("&Yes"),
                Part::No => tr("&No"),
                Part::Help => tr("&Help"),
                Part::Ok => tr("OK"),
                Part::Cancel => tr("Cancel"),
                Part::Option(i) if d.xp => {
                    let label = tr(xp_choices(d.kind)[i].1);
                    fits(f.bold.measure_label(label), r.w - 6, label);
                    assert!(r.x > last && 42 + f.bold.height <= r.h);
                    last = r.right();
                    continue;
                }
                Part::Option(i) => {
                    let label = tr(shut_down_choices(d.era)[i].1);
                    fits(f.regular.measure_label(label), r.w - 19, label);
                    continue;
                }
                Part::Choice => {
                    for &(_, name, description) in shut_down_choices(d.era) {
                        fits(f.regular.measure(tr(name)), r.w - 24, name);
                        let lines = wrap(f.regular, tr(description), r.w);
                        for line in &lines {
                            fits(f.regular.measure(line), r.w, line);
                        }
                        assert!(164 + 13 * lines.len() as i32 + 12 <= l.rect(Part::Ok).unwrap().y);
                    }
                    continue;
                }
                _ => continue,
            };
            fits(f.regular.measure_label(button), r.w - 12, button);
        }
        let theme = if d.xp { &crate::theme::WINXP_DIALOGS } else { crate::theme::theme(d.era) };
        let mut fb = Framebuffer::new(l.width, l.height, 0);
        paint_dialog(&mut fb, theme, &f, &d, &l);
    }

    #[test]
    fn japanese_turn_off_title_has_heavier_strokes_without_closing_the_gaps() {
        text::extra::fixtures::language_fixture(Language::Ja, || {
            let d = Dialog::new_xp(DialogKind::ShutDown);
            let l = layout(&d);
            let mut fb = Framebuffer::new(l.width, l.height, 0);
            paint_dialog(&mut fb, &crate::theme::WINXP_DIALOGS, &fonts(d.era), &d, &l);
            let white = rgb(0xFFFFFF);
            let mut original = Framebuffer::new(l.width, 44, 0);
            let width = XP_TITLE.draw(&mut original, TITLE_X, (44 - XP_TITLE.height) / 2, l.title, white);
            let mut added = 0;
            for x in TITLE_X..TITLE_X + width {
                for y in 1..43 {
                    if original.get(x, y) == white {
                        assert_eq!(fb.get(x, y), white);
                    } else if fb.get(x, y) == white {
                        assert_eq!(original.get(x, y - 1), white);
                        assert_ne!(original.get(x, y + 1), white);
                        added += 1;
                    }
                }
            }
            assert!(added > 0);
        });
    }

    #[test]
    fn spanish_windows_95_keeps_the_earlier_exit_title() {
        crate::language::with_language(Language::Es, || {
            let title = |era| layout(&Dialog::new(DialogKind::ShutDown, era)).title;
            assert_eq!(title(Era::Win95), "Salir de Windows");
            assert_eq!(title(Era::Win98), "Cerrar Windows");
        });
    }

    #[test]
    fn translated_choices_fit_their_hit_areas_and_have_distinct_keys() {
        for lang in Language::TRANSLATED {
            text::extra::with_metrics(lang, || {
                for era in [Era::Win95, Era::Win98, Era::Win2000] {
                    check(Dialog::new(DialogKind::ShutDown, era));
                    if era != Era::Win95 {
                        check(Dialog::new(DialogKind::LogOff, era));
                    }
                }
                for kind in [DialogKind::ShutDown, DialogKind::LogOff] {
                    let mut d = Dialog::new_xp(kind);
                    d.show_keys = true;
                    check(d);
                }
            });
        }
    }
}
