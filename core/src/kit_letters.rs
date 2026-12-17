//! The letters of Bevel95's own windows under the 7 and Vista styles above size 1, drawn at the
//! final pixel size (2026-12-16, the person's report: "in 7 (upscaled) the text just looks really
//! bad", Vista's Shut Down Windows "a weird mix"). Until then a kit window's 1x picture was enlarged
//! and its parts laid again from their masters (`luna_masters`), but its letters stayed the 100%
//! letters enlarged in blocks.
//!
//! The rule is the bar's and the Start menu's (`seven_letters` / `vista_letters`): with smooth
//! letters every line of ClearType letters the window's 1x painting draws (`text::Font`'s smooth
//! drawing: the 7 look's Tahoma and Segoe UI) is noted here instead of drawn (`record`), at its place
//! in the window, and drawn again over the enlarged picture as Windows 7's own Segoe UI at the final
//! size from the stored sheets (9 pt = 12 px at 100%: 15, 18, 21, 24 px for 1.25 to 2; above 2 the
//! 24 px sheet enlarged, `seven4::bar::letters_for`), its ink's left and capitals' top on the 1x
//! ones times the size, bold and italic as drawn, on glass as Windows 7 draws letters there. A line
//! whose Segoe UI would be wider than its 1x line times the size is made smaller to that width (the
//! fitting form: the window's layout was made for its 1x letters), never cut. With original letters
//! nothing is noted and the 1x letters are enlarged as before. At size 1 nothing of this runs.

use std::cell::RefCell;

use crate::fb::{Framebuffer, Rect};
use crate::scale::Scale;
use crate::text::Font;

/// One line of letters a window's 1x painting drew, where and how.
#[derive(Clone, Debug, PartialEq)]
pub struct LetterOp {
    /// The pen's start and the cell's top in the window's 1x picture.
    pub at: (i32, i32),
    pub text: String,
    pub color: u32,
    /// What of the window the line may show in (1x).
    pub clip: Rect,
    pub bold: bool,
    pub italic: bool,
    /// Laid onto glass as Windows 7 lays letters there (`Font::draw_composited`).
    pub composited: bool,
    /// The 1x line's width (its advances), its ink's left from the pen, its capitals' top in the cell.
    pub width: i32,
    pub ink_left: i32,
    pub caps_top: i32,
    /// The picture the line was drawn into (its pixels' address): a picture painted apart and then
    /// copied into the window (`Framebuffer::blit`) carries its lines along (`carried`).
    on: usize,
    /// What of the window the picture it was painted in may show (`luna_masters::within`'s clip, in
    /// the window): met with `clip` when the line is laid.
    outer: Option<Rect>,
    /// Not letters: Windows 7's dotted focus rectangle this large (`aero_controls::focus`) with its
    /// top left at `at`, drawn again at the final size with one-pixel dots.
    pub focus: Option<(i32, i32)>,
}

impl LetterOp {
    /// The same line moved by (`dx`, `dy`) 1x pixels.
    pub fn moved(mut self, dx: i32, dy: i32) -> LetterOp {
        self.at = (self.at.0 + dx, self.at.1 + dy);
        self.clip = Rect::new(self.clip.x + dx, self.clip.y + dy, self.clip.w, self.clip.h);
        self.outer = self.outer.map(|c| Rect::new(c.x + dx, c.y + dy, c.w, c.h));
        self
    }

    /// What of the window the line may show in (1x): its picture's extent and the window's clip.
    pub fn shown(&self) -> Rect {
        self.outer.map_or(self.clip, |o| crate::luna_masters::meet(o, self.clip))
    }
}

thread_local! {
    static NOTED: RefCell<Option<Vec<LetterOp>>> = const { RefCell::new(None) };
}

/// Runs `f` (a window's 1x painting) and, when `on`, notes every line of ClearType letters it draws
/// instead of drawing it (the lines in order). Off: `f` as it is, nothing noted.
pub fn record<R>(on: bool, f: impl FnOnce() -> R) -> (R, Vec<LetterOp>) {
    if !on {
        return (f(), Vec::new());
    }
    let outer = NOTED.with(|n| n.borrow_mut().replace(Vec::new()));
    let out = f();
    let got = NOTED.with(|n| std::mem::replace(&mut *n.borrow_mut(), outer)).unwrap_or_default();
    (out, got)
}

/// Whether lines are being noted now.
pub(crate) fn noting() -> bool {
    NOTED.with(|n| n.borrow().is_some())
}

/// Called by `Font`'s smooth drawing: notes the line (and the caller then draws nothing) while a
/// window's letters are noted; false otherwise. `clip_left`: the first column the line may show in
/// `fb` (a list box's row).
#[allow(clippy::too_many_arguments)] // a line of letters as `Font` draws it, and where it may show
pub(crate) fn note(fb: &Framebuffer, font: &Font, x: i32, y: i32, text: &str, color: u32, clip_left: i32, composited: bool) -> bool {
    if !noting() {
        return false;
    }
    let ((ox, oy), outer) = crate::luna_masters::place();
    // (its own picture's extent; what of the window may show, `outer`, is met when it is laid: a
    // picture painted apart is carried to its place first, `carried`)
    let clip = Rect::new(ox + clip_left.max(0), oy, (fb.width - clip_left.max(0)).max(0), fb.height);
    let name = font.name.as_str();
    let op = LetterOp {
        at: (x + ox, y + oy),
        text: text.to_string(),
        color,
        clip,
        bold: name.contains("Bold"),
        italic: name.contains("Italic"),
        composited,
        width: font.measure(text),
        ink_left: crate::seven::ink(font, text).0,
        caps_top: crate::seven::menu::capitals(font).0,
        on: fb.pixels.as_ptr() as usize,
        outer,
        focus: None,
    };
    NOTED.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            list.push(op);
        }
    });
    true
}

/// Called by `aero_controls::focus`: notes the dotted focus rectangle `r` of `fb` (the caller then
/// draws nothing) while a window's letters are noted; false otherwise.
pub(crate) fn note_focus(fb: &Framebuffer, r: Rect, xor: u32) -> bool {
    if !noting() {
        return false;
    }
    let ((ox, oy), outer) = crate::luna_masters::place();
    let op = LetterOp {
        at: (r.x + ox, r.y + oy),
        text: String::new(),
        color: xor,
        clip: Rect::new(ox, oy, fb.width, fb.height),
        bold: false,
        italic: false,
        composited: false,
        width: 0,
        ink_left: 0,
        caps_top: 0,
        on: fb.pixels.as_ptr() as usize,
        outer,
        focus: Some((r.w, r.h)),
    };
    NOTED.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            list.push(op);
        }
    });
    true
}

/// The focus rectangle `r` (1x) at `scale`: its outline at the final size, every other pixel along
/// it inverted as Windows 7 draws it (`aero_controls::focus`: one-pixel dots, not 1x dots enlarged).
fn focus_at(big: &mut Framebuffer, r: Rect, scale: Scale, clip: Rect, xor: u32) {
    let f = scale.rect(r);
    let mut dot = |x: i32, y: i32| {
        if (x - f.x + y - f.y) % 2 == 1 && clip.contains(x, y) && x >= 0 && y >= 0 && x < big.width && y < big.height {
            big.set(x, y, big.get(x, y) ^ xor);
        }
    };
    for x in f.x..f.right() {
        dot(x, f.y);
        dot(x, f.bottom() - 1);
    }
    for y in f.y + 1..f.bottom() - 1 {
        dot(f.x, y);
        dot(f.right() - 1, y);
    }
}

/// A picture `from` painted apart was copied into `to` with its part `part` (its own pixels) at
/// (`x`, `y`): the lines noted in it go with it, moved there and shown only within what was copied
/// (a list's rows painted into a picture of their own, then laid into the window).
pub(crate) fn carried(from: &Framebuffer, to: &Framebuffer, part: Rect, x: i32, y: i32) {
    let (from, to_ptr) = (from.pixels.as_ptr() as usize, to.pixels.as_ptr() as usize);
    if from == to_ptr {
        return;
    }
    NOTED.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            let ((ox, oy), _) = crate::luna_masters::place();
            let shown = Rect::new(part.x + ox, part.y + oy, part.w, part.h);
            // (only the lines in the part copied: a window's own picture copied in part into a
            // picture apart, an edit line's background, keeps its other lines where they are)
            // (a line by its middle at its capitals' top; a focus rectangle by its middle)
            let middle = |op: &LetterOp| match op.focus {
                Some((w, h)) => (op.at.0 + w / 2, op.at.1 + h / 2),
                None => (op.at.0 + op.width / 2, op.at.1 + op.caps_top + 1),
            };
            for op in list.iter_mut().filter(|op| op.on == from && {
                let (mx, my) = middle(op);
                shown.contains(mx, my)
            }) {
                let (dx, dy) = (x - part.x, y - part.y);
                op.clip = crate::luna_masters::meet(op.clip, shown);
                op.at = (op.at.0 + dx, op.at.1 + dy);
                op.clip = Rect::new(op.clip.x + dx, op.clip.y + dy, op.clip.w, op.clip.h);
                op.on = to_ptr;
            }
        }
    });
}

/// The stored Segoe UI sheet for a line at `scale` and the factor it is enlarged by (the bar's rule,
/// `seven4::bar::letters_for`), bold or italic as the line.
fn sheet(scale: Scale, bold: bool, italic: bool) -> (&'static Font, f64) {
    let (regular, f) = crate::seven4::bar::letters_for(scale, crate::seven4::bar::Letters::Smooth);
    let px = regular.em_pixels();
    let font = if bold { crate::text::segoe_bold(px) } else { crate::text::segoe(px, italic) };
    (font, f)
}

/// Where `op` is drawn at `scale`: the stored sheet, its factor (made smaller where the line would be
/// wider than its 1x line times the size), the pen's start and the cell's top on the screen.
pub fn laid(op: &LetterOp, scale: Scale) -> (&'static Font, f64, (i32, i32)) {
    let s = f64::from(scale.quarters()) / 4.0;
    let (font, mut f) = sheet(scale, op.bold, op.italic);
    let wide = f64::from(font.measure(&op.text)) * f;
    let room = f64::from(op.width) * s;
    if wide > room && wide > 0.0 {
        f *= room / wide;
    }
    let ink = f64::from(crate::seven::ink(font, &op.text).0);
    let top = f64::from(crate::seven::menu::capitals(font).0);
    let x = (s * f64::from(op.at.0 + op.ink_left) - ink * f).round() as i32;
    let y = (s * f64::from(op.at.1 + op.caps_top) - top * f).round() as i32;
    (font, f, (x, y))
}

/// Draws every noted line over `big` (the window's picture at `scale`), each within its clip.
pub fn lay(big: &mut Framebuffer, ops: &[LetterOp], scale: Scale) {
    for op in ops {
        let clip = scale.rect(op.shown());
        if let Some((w, h)) = op.focus {
            focus_at(big, Rect::new(op.at.0, op.at.1, w, h), scale, clip, op.color);
            continue;
        }
        let (font, f, at) = laid(op, scale);
        crate::seven4::bar::draw_letters_as(big, font, f, false, &op.text, at, op.color, clip, op.composited);
    }
}

/// A kit window `size` (1x) drawn at `scale` as the kit's host draws it in the 7 or Vista dress from
/// the masters (`paint`: its 1x painting): at 1x as it is; above, the 1x picture painted while its
/// parts and (with `letters`) its lines of letters are noted, enlarged, the parts laid again from
/// their masters and the letters drawn at the final size. For the tests and golden pictures (the host
/// itself does the same in `bevel_winkit`'s `kit/paint.rs`, with a window's frame and open list).
pub fn sharp(size: (i32, i32), scale: Scale, letters: bool, paint: impl FnOnce(&mut Framebuffer)) -> Framebuffer {
    let mut one = Framebuffer::new(size.0, size.1, 0xFF00_0000);
    if scale.quarters() <= 4 {
        paint(&mut one);
        return one;
    }
    let (((), ops), lines) = record(letters, || crate::luna_masters::parts(true, || paint(&mut one)));
    let mut big = scale.enlarge(&one);
    crate::luna_masters::lay_masters_of(&mut big, &one, &ops, scale, false);
    lay(&mut big, &lines, scale);
    big
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Off, nothing is noted and the letters are drawn; on, they are noted at their place in the
    /// window (`luna_masters::within`) and not drawn.
    #[test]
    fn lines_are_noted_instead_of_drawn() {
        let font = crate::text::tahoma_cleartype(false);
        let mut fb = Framebuffer::new(80, 20, 0xFFFF_FFFF);
        let ((), none) = record(false, || {
            font.draw(&mut fb, 2, 2, "OK", 0xFF00_0000);
        });
        assert!(none.is_empty());
        assert!(fb.pixels.iter().any(|&p| p != 0xFFFF_FFFF));
        let mut fb = Framebuffer::new(80, 20, 0xFFFF_FFFF);
        let ((), noted) = record(true, || {
            crate::luna_masters::within((5, 7), None, || font.draw(&mut fb, 2, 2, "Cancel", 0xFF00_0000));
        });
        assert!(fb.pixels.iter().all(|&p| p == 0xFFFF_FFFF), "nothing drawn at 1x");
        assert_eq!(noted.len(), 1);
        assert_eq!((noted[0].at, noted[0].text.as_str(), noted[0].bold), ((7, 9), "Cancel", false));
        assert_eq!(noted[0].clip, Rect::new(5, 7, 80, 20));
    }

    /// At 1.25, 1.5 and 2 the stored sheet is drawn at its own size where the line fits (never
    /// enlarged); bold lines take Segoe UI Bold; a line never ends past its 1x line times the size.
    #[test]
    fn a_line_is_segoe_at_the_final_size_within_its_room() {
        let font = crate::text::tahoma_cleartype(false);
        for text in ["OK", "Cancel", "What do you want the computer to do?", "Closes all open programs, shuts down Windows"] {
            let ((), noted) = record(true, || {
                let mut fb = Framebuffer::new(400, 20, 0);
                font.draw(&mut fb, 10, 3, text, 0xFF00_0000);
            });
            let op = &noted[0];
            for q in [5, 6, 8, 12] {
                let scale = Scale::from_quarters(q);
                let (sheet, f, (x, _)) = laid(op, scale);
                assert!(f <= 1.0 + 1e-9 || q > 8, "{text} at {q}: {f}");
                if q <= 8 {
                    assert_eq!(sheet.em_pixels(), 3 * q, "the sheet of the final size");
                }
                let end = f64::from(x) + f64::from(sheet.measure(text)) * f;
                let room = f64::from(scale.quarters()) / 4.0 * f64::from(op.at.0 + op.width);
                assert!(end <= room + 2.0, "{text} at {q}: ends at {end}, room {room}");
            }
        }
    }
}
