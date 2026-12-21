//! Edit fields under the 7 and Vista dress above size 1 (2026-12-19, the person's photograph of Quick
//! Search at 2 in the 7 look: "the first letter gets barely cut off"): a typed line is drawn at the
//! final size unshrunk, no letter of it clipped on any side, the caret where the next letter goes.
//! Quick Search, Run (7's and Vista's) and the 7 Start menu's search box, at 1.25, 1.5, 1.75, 2 and 3.
//! All inputs are made up.

use std::sync::Arc;

use bevel_core::aero_controls::Glass;
use bevel_core::fb::{Framebuffer, Rect};
use bevel_core::kit::Form;
use bevel_core::kit_letters::{self, LetterOp};
use bevel_core::scale::Scale;
use bevel_core::seven::framed::SevenFramed;
use bevel_core::text::extra::{Fetched, Source, Want, with_source};
use bevel_core::text::{Fonts, Glyph};
use bevel_core::theme::{Era, Theme};

/// Letters that reach left (b, h, W, j with its hook, f, y), capitals with marks above, one CJK
/// character (drawn here as a made-up box: `Boxes`), and pairs.
const TEXTS: [&str; 13] = ["b", "h", "W", "j", "f", "y", "Å", "Ö", "字", "bj", "jb", "Wf", "y字"];
const SIZES: [i32; 5] = [5, 6, 7, 8, 12];

/// A source of characters the stored letters lack: every one a ClearType box as an ideograph stands,
/// its ink from the pen, from 0.88 em above the baseline to 0.12 em below.
struct Boxes;

impl Source for Boxes {
    fn fetch(&self, want: &Want, ch: char) -> Option<Fetched> {
        let w = (want.em - 1).max(2);
        let (top, bottom) = (want.ascent - want.em * 88 / 100, want.ascent + want.em * 12 / 100);
        let rows = |row: i32| row >= top.max(0) && row < bottom.min(want.height);
        let ink = (0..want.height).flat_map(|row| std::iter::repeat_n(rows(row), w as usize)).collect();
        let levels = (0..want.height).flat_map(|row| std::iter::repeat_n(if rows(row) { 6u8 } else { 0 }, 3 * w as usize)).collect();
        Some(Fetched { glyph: Glyph { ch, advance: want.em, ink_x: 0, ink_w: w, ink }, levels })
    }
}

fn fonts() -> Fonts<'static> {
    Fonts { regular: bevel_core::text::tahoma_cleartype(false), bold: bevel_core::text::tahoma_cleartype(true) }
}

/// A window's 1x painting and its size.
type Painted = (Box<dyn FnMut(&mut Framebuffer)>, (i32, i32));

/// A window of the kit typed into (`text`), as the host paints it in the 7 (Aero or Basic) or Vista
/// dress: its 1x painting.
fn window(which: &str, vista: bool, basic: bool, text: &str) -> Painted {
    let f = fonts();
    let theme: &'static Theme = if vista { &bevel_core::theme::VISTA_DIALOGS } else { &bevel_core::theme::WIN7_DIALOGS };
    let glass = Some(Glass { glass: Framebuffer::new(1, 1, 0xFF6F_8DB4), at: (100, 100), screen: (1920, 1080), basic: basic || vista, active: true, vista });
    bevel_core::aero_controls::set_upscaled(true);
    bevel_core::aero_controls::set_vista_upscaled(true);
    fn boxed<F: Form + 'static>(mut w: SevenFramed<F>, text: &str, vista: bool, theme: &'static Theme, f: Fonts<'static>) -> Painted {
        w.layout(&f);
        for ch in text.chars() {
            w.typed(ch);
        }
        w.layout(&f);
        let size = w.size();
        (Box::new(move |fb: &mut Framebuffer| bevel_core::aero_controls::dressed(vista, || w.paint(fb, theme, &f))), size)
    }
    match which {
        "quick-search" => {
            let mut q = bevel_core::find::FindWindow::new(Era::Win2000, Vec::new(), true);
            q.plain_list = true;
            boxed(SevenFramed::new(q, glass), text, vista, theme, f)
        }
        _ => {
            let run = bevel_core::dialog::DialogWindow::new(bevel_core::dialog::Dialog::new_seven_run(), Vec::new());
            boxed(SevenFramed::new(run, glass), text, vista, theme, f)
        }
    }
}

/// Every edit field's line in a window, typed `text` (Quick Search's field, Run's box), at `scale`:
/// the line's letters drawn alone on white with no clip at all are compared with the window's
/// picture: every inked pixel lies inside the field and is there as drawn (the caret's columns left
/// out); the caret stands where the next letter goes.
fn check(name: &str, paint: &mut dyn FnMut(&mut Framebuffer), size: (i32, i32), text: &str, scale: Scale) -> Vec<String> {
    let mut faults = Vec::new();
    let mut one = Framebuffer::new(size.0, size.1, 0xFF00_0000);
    let ((), ops) = kit_letters::record(true, || paint(&mut one));
    let fields: Vec<&LetterOp> = ops.iter().filter(|op| op.field.is_some()).collect();
    let Some(op) = fields.iter().find(|op| op.text == text) else {
        return vec![format!("{name}: no field line \"{text}\" noted ({} fields)", fields.len())];
    };
    let field = op.field.expect("a field");
    let big = kit_letters::sharp(size, scale, true, &mut *paint);
    let inside = scale.rect(op.shown());
    let (_, _, _, caret_x) = kit_letters::laid_field(op, &field, scale);
    // (the letters alone: no clip, no caret, no selection)
    let mut alone_op = (*op).clone();
    alone_op.clip = Rect::new(-10_000, -10_000, 20_000, 20_000);
    alone_op.field = Some(kit_letters::FieldLine { caret: None, selection: None, ..field });
    let mut alone = Framebuffer::new(big.width, big.height, 0xFFFF_FFFF);
    kit_letters::lay(&mut alone, std::slice::from_ref(&alone_op), scale);
    let caret_w = (scale.quarters() / 4).max(1);
    let mut inked = 0;
    for y in 0..alone.height {
        for x in 0..alone.width {
            let a = alone.get(x, y);
            if a == 0xFFFF_FFFF {
                continue;
            }
            inked += 1;
            if !inside.contains(x, y) {
                faults.push(format!("{name} \"{text}\" at {scale}: ink at ({x}, {y}) outside the field {inside:?}"));
                break;
            }
            if (caret_x..caret_x + caret_w).contains(&x) {
                continue;
            }
            if big.get(x, y) != a {
                faults.push(format!("{name} \"{text}\" at {scale}: ink at ({x}, {y}) is {:06X} in the window, {:06X} drawn alone", big.get(x, y) & 0xFF_FFFF, a & 0xFF_FFFF));
                break;
            }
        }
        if !faults.is_empty() {
            return faults;
        }
    }
    if inked == 0 {
        faults.push(format!("{name} \"{text}\" at {scale}: no ink"));
    }
    // The caret: right after the last letter's advance, inside the field, in the line's colour.
    let (font, f, (x, _), _) = kit_letters::laid_field(op, &field, scale);
    let next = x + (f64::from(font.measure(text)) * f).round() as i32;
    if caret_x != next {
        faults.push(format!("{name} \"{text}\" at {scale}: the caret at {caret_x}, the next letter at {next}"));
    }
    let mid = scale.at(op.at.1) + scale.len(field.height) / 2;
    if !inside.contains(caret_x, mid) || big.get(caret_x, mid) & 0xFF_FFFF != op.color & 0xFF_FFFF {
        faults.push(format!("{name} \"{text}\" at {scale}: no caret at ({caret_x}, {mid})"));
    }
    faults
}

#[test]
fn typed_letters_are_never_clipped_in_the_7_and_vista_fields() {
    with_source(Arc::new(Boxes), || {
        let mut faults = Vec::new();
        for which in ["quick-search", "run"] {
            for (vista, basic, tag) in [(false, false, "7 aero"), (false, true, "7 basic"), (true, true, "vista")] {
                for text in TEXTS {
                    let (mut paint, size) = window(which, vista, basic, text);
                    for q in SIZES {
                        faults.extend(check(&format!("{which} ({tag})"), &mut *paint, size, text, Scale::from_quarters(q)));
                    }
                }
            }
        }
        assert!(faults.is_empty(), "{}", faults.join("\n"));
    });
}

/// A long line scrolls at the final size as the 1x one does: the caret at its end stays in the field
/// and the line's last letter shows whole before it.
#[test]
fn a_long_line_keeps_its_caret_in_the_field() {
    let text = "Wjbfy Wjbfy Wjbfy Wjbfy Wjbfy Wjbfy Wjbfy Wjbfy Wjbfy Wjbfy";
    let (mut paint, size) = window("quick-search", false, false, text);
    for q in SIZES {
        let scale = Scale::from_quarters(q);
        let mut one = Framebuffer::new(size.0, size.1, 0xFF00_0000);
        let ((), ops) = kit_letters::record(true, || paint(&mut one));
        let op = ops.iter().find(|op| op.text == text).expect("the field's line");
        let field = op.field.expect("a field");
        assert!(field.scroll > 0, "the 1x line scrolled");
        let (font, f, (x, _), caret) = kit_letters::laid_field(op, &field, scale);
        let inside = scale.rect(op.shown());
        assert!(inside.contains(caret, inside.y + 1), "at {scale}: the caret {caret} in {inside:?}");
        assert_eq!(caret, x + (f64::from(font.measure(text)) * f).round() as i32, "at {scale}");
        assert!(x < inside.x, "at {scale}: the line moved left");
    }
}

/// The 7 Start menu's search box draws its line at the final size with the menu as its only clip
/// (`seven4::menu::searching`): a letter's ink left of its pen (j's hook) is inside the box, every
/// column of it there.
#[test]
fn the_start_menu_search_box_keeps_every_column() {
    use bevel_core::seven::{menu as sm, search::Search};
    use bevel_core::seven4::{self, bar::Letters};
    for q in SIZES {
        let scale = Scale::from_quarters(q);
        let draw = |query: &str| {
            let caret = bevel_core::seven::search::Caret { shown: false, ..Default::default() };
            let menu = sm::SevenMenu { user: "User".into(), aero: false, search: Some(Search { text: query.into(), ..Search::default() }), caret, ..sm::SevenMenu::default() };
            let l = sm::layout(&menu, 2000);
            let size = (l.geo.width, menu.height + l.geo.top);
            let mut fb = Framebuffer::new(size.0, size.1, 0);
            let (_, rec) = seven4::menu::record(|| sm::paint(&mut fb, &menu, &l));
            let (big, _) = seven4::menu::upscale(&rec.expect("recorded"), scale, Letters::Smooth, size, &[], None);
            (big, scale.rect(l.search_box))
        };
        for text in ["j", "b", "W", "f", "y"] {
            let (big, r) = draw(text);
            let (blank, _) = draw(" ");
            // The columns of the box's inside where the letter's ink differs from the blank box.
            let cols: Vec<i32> = (r.x..r.right() - scale.len(30)).filter(|&x| (r.y..r.bottom()).any(|y| big.get(x, y) != blank.get(x, y))).collect();
            let (first, last) = (*cols.first().expect("ink"), *cols.last().expect("ink"));
            assert!(first > r.x + scale.len(1), "{text} at {scale}: ink from {first}, the box from {}", r.x);
            // As many columns as the letter's own coverage at the final size (the sheet unenlarged to 2).
            let (font, f) = seven4::bar::letters_for(scale, Letters::Smooth);
            let cover = font.coverage(text);
            let (x0, x1) = (cover.iter().map(|c| c.0.0).min().unwrap(), cover.iter().map(|c| c.0.0).max().unwrap());
            let want = (f64::from(x1 - x0 + 1) * f).floor() as i32;
            assert!(last - first + 1 >= want, "{text} at {scale}: {} columns drawn, {want} in the letter", last - first + 1);
        }
    }
}
