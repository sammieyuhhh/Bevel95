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
//! size from the stored sheets (9 pt = 12 px at 100%, 3 px per quarter through 400%),
//! its ink's left and capitals' top on the 1x
//! ones times the size, bold and italic as drawn, on glass as Windows 7 draws letters there. A line
//! drawn at 1x in Segoe UI (the Explorer's) or in a column is never made smaller (since 2026-12-20:
//! a Details list's dates showed crisp and soft row by row, each resampled or not to its 1x width
//! times the size); a column's line that does not fit its column is cut with "..." (`laid_text`).
//! A line laid out in Tahoma whose Segoe UI would be wider than its 1x line times the size is still
//! made smaller to that width (the fitting form: those windows' layout was made for Tahoma). With original letters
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
    /// Such a rectangle whose dots are set rather than inverted (`datetime::item_focus`, over a
    /// highlighted item: a list's or tree's row): the dots' colour (the rest black) and whether its
    /// first pixel is a dot (its place on the screen decides at 1x). None: inverted by `color`.
    pub dots: Option<(u32, bool)>,
    /// The line of an edit field (`edit::paint_line_in`): `at` is the start of the text's room (the
    /// pen before any scroll), `width` that room's width, `clip` the field's inside; laid at the final
    /// size unshrunk, with its own scroll, selection and caret (`lay_field`).
    pub field: Option<FieldLine>,
    /// Not letters: a small picture whose box is `width` x this height (1x) at `at`, and its picture at
    /// the final size (`note_picture`), laid centred in the box times the size (2026-12-19: Quick
    /// Search's rows above size 1, until then their 16 px pictures enlarged in blocks).
    pub picture: Option<(crate::fb::Icon, i32)>,
    /// A column's line (`cell`: a Details list's cell, a header): `width` is the column's room, and
    /// a line that does not fit it at the final size is cut there with "..." (`laid_text`).
    column: bool,
    /// Drawn at 1x in Windows 7's own Segoe UI (the Explorer's lines): its sheets at the final size
    /// are only a few per cent wider, and the line is never made smaller (`laid_text`).
    segoe: bool,
}

/// What an edit field's line shows besides its letters, as its 1x painting knew it.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct FieldLine {
    /// The text's room (1x) and the line's height.
    pub width: i32,
    pub height: i32,
    /// How far the 1x text was moved left so the caret shows (`Edit::fit`).
    pub scroll: i32,
    /// The caret (a place between characters) while it shows, and its 1x column from the pen.
    pub caret: Option<usize>,
    pub caret_x: i32,
    /// The caret's place whether it shows or not: the line is laid by it, so a blink never moves the
    /// letters (2026-12-20: a long line, laid by the caret only while it showed, jumped back to its
    /// start at every blink).
    pub caret_at: usize,
    /// The selection (characters `s..e`) while the field has the keyboard, and its colours (ground,
    /// letters).
    pub selection: Option<(usize, usize)>,
    pub selection_colors: (u32, u32),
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
    static COVERS: RefCell<Option<Vec<Cover>>> = const { RefCell::new(None) };
    /// Lines of letters are noted (not only pictures: `record_parts`).
    static LETTERS: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

/// Something opaque a window's 1x painting laid over what it had painted before (an open drop-down
/// list, Run's list of earlier commands; the outside review of 2026-12-17: the letters noted under an
/// open list were drawn again over it at the final size). The rule of the notes: whatever is laid
/// again at the final size from a note made BEFORE the cover (a line of letters, a part from its
/// master, the frame from its master) does not show inside the cover's rectangle, nor dims it where
/// the cover casts a shadow; what was noted after it (the list's own rows) does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Cover {
    /// Its rectangle in the window's 1x picture.
    pub rect: Rect,
    /// How many lines of letters (`record`) and parts (`luna_masters::parts`) were noted before it.
    pub lines: usize,
    pub parts: usize,
    /// Windows 7's drop shadow round it (`aero_controls::list_shadow`): a line noted before it that
    /// falls in the shadow is dimmed as the 1x picture there was.
    pub shade: bool,
    /// The picture it was painted in (as `LetterOp::on`).
    on: usize,
}

impl Cover {
    /// A cover at `rect` (the window's 1x picture) laid after `lines` lines and every part (Run's
    /// list, painted apart after the window and copied over it).
    pub fn after(rect: Rect, lines: usize) -> Cover {
        Cover { rect, lines, parts: usize::MAX, shade: false, on: 0 }
    }

    /// The same cover moved by (`dx`, `dy`) 1x pixels.
    pub fn moved(mut self, dx: i32, dy: i32) -> Cover {
        self.rect = Rect::new(self.rect.x + dx, self.rect.y + dy, self.rect.w, self.rect.h);
        self
    }
}

/// Runs `f` (a window's 1x painting) and, when `on`, notes every opaque part it lays over what it
/// painted before (`cover`), in order. Off: `f` as it is.
pub fn covered<R>(on: bool, f: impl FnOnce() -> R) -> (R, Vec<Cover>) {
    if !on {
        return (f(), Vec::new());
    }
    let outer = COVERS.with(|n| n.borrow_mut().replace(Vec::new()));
    let out = f();
    let got = COVERS.with(|n| std::mem::replace(&mut *n.borrow_mut(), outer)).unwrap_or_default();
    (out, got)
}

/// Whether covers are being noted now.
pub(crate) fn covering() -> bool {
    COVERS.with(|n| n.borrow().is_some())
}

/// Called by a painter that lays something opaque over the window (an open list, `r` in `fb`;
/// `shade`: with Windows 7's drop shadow round it) while covers are noted: see `Cover`.
pub(crate) fn cover(fb: &Framebuffer, r: Rect, shade: bool) {
    if !covering() {
        return;
    }
    let ((ox, oy), outer) = crate::luna_masters::place();
    let own = Rect::new(ox, oy, fb.width, fb.height);
    let mut rect = crate::luna_masters::meet(Rect::new(r.x + ox, r.y + oy, r.w, r.h), own);
    if let Some(o) = outer {
        rect = crate::luna_masters::meet(rect, o);
    }
    let lines = NOTED.with(|n| n.borrow().as_ref().map_or(0, Vec::len));
    let parts = crate::luna_masters::noted_count();
    let c = Cover { rect, lines, parts, shade, on: fb.pixels.as_ptr() as usize };
    COVERS.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            list.push(c);
        }
    });
}

/// The screen pixels of `r` (1x) at `scale` in a picture `total` 1x pixels large enlarged into
/// `big`: to the picture's last screen pixel where `r` reaches its edge.
fn on_screen(r: Rect, scale: Scale, total: (i32, i32), big: &Framebuffer) -> Rect {
    let (x0, y0) = (scale.at(r.x).max(0), scale.at(r.y).max(0));
    let x1 = if r.right() >= total.0 { big.width } else { scale.at(r.right()).min(big.width) };
    let y1 = if r.bottom() >= total.1 { big.height } else { scale.at(r.bottom()).min(big.height) };
    Rect::new(x0, y0, (x1 - x0).max(0), (y1 - y0).max(0))
}

/// Runs `lay` (something laid again at the final size into `big`, the enlarged picture of a window
/// `total` 1x pixels large) so that it shows nowhere inside `covers` (each cover's pixels kept as
/// they were) and is dimmed in a cover's shadow as the 1x picture was.
pub fn kept_under(big: &mut Framebuffer, covers: &[Cover], scale: Scale, total: (i32, i32), lay: impl FnOnce(&mut Framebuffer)) {
    if covers.is_empty() {
        lay(big);
        return;
    }
    // (each cover's rectangle, and its shadow's reach, as they are before `lay`)
    let mut kept: Vec<(Rect, Vec<u32>)> = Vec::new();
    let keep = |big: &Framebuffer, r: Rect, kept: &mut Vec<(Rect, Vec<u32>)>| {
        let mut px = Vec::with_capacity((r.w * r.h) as usize);
        for y in r.y..r.bottom() {
            let row = (y * big.width) as usize;
            px.extend_from_slice(&big.pixels[row + r.x as usize..row + r.right() as usize]);
        }
        kept.push((r, px));
    };
    let shadows: Vec<Rect> = covers.iter().filter(|c| c.shade).map(|c| crate::aero_controls::list_shadow_reach(c.rect)).collect();
    for c in covers {
        keep(big, on_screen(c.rect, scale, total, big), &mut kept);
    }
    let first_shadow = kept.len();
    for &s in &shadows {
        keep(big, on_screen(s, scale, total, big), &mut kept);
    }
    lay(big);
    // The shadows first: a pixel `lay` changed there is dimmed by the shadow over its 1x pixel.
    let shaded: Vec<&Cover> = covers.iter().filter(|c| c.shade).collect();
    for (i, (r, px)) in kept[first_shadow..].iter().enumerate() {
        let frame = shaded[i].rect;
        for y in r.y..r.bottom() {
            for x in r.x..r.right() {
                let was = px[((y - r.y) * r.w + x - r.x) as usize];
                let now = big.get(x, y);
                if now == was {
                    continue;
                }
                let alpha = crate::aero_controls::list_shadow(frame, scale.old(x), scale.old(y));
                if alpha > 0.0 {
                    let dim = |s: u32| ((((now >> s) & 255) as f32 * (1.0 - alpha) + 0.5) as u32) << s;
                    big.set(x, y, 0xFF00_0000 | dim(16) | dim(8) | dim(0));
                }
            }
        }
    }
    // Then every cover as it was (a later cover over an earlier one's shadow wins).
    for (r, px) in kept[..first_shadow].iter() {
        for y in r.y..r.bottom() {
            let row = (y * big.width) as usize;
            big.pixels[row + r.x as usize..row + r.right() as usize].copy_from_slice(&px[((y - r.y) * r.w) as usize..((y - r.y + 1) * r.w) as usize]);
        }
    }
}

/// Runs `lay` for the pieces of `count` things noted in order (lines, parts), each piece laid kept
/// under the covers noted after it (`index`: how many of the things were noted before a cover).
pub fn in_order(
    big: &mut Framebuffer,
    covers: &[Cover],
    scale: Scale,
    total: (i32, i32),
    count: usize,
    index: impl Fn(&Cover) -> usize,
    mut lay: impl FnMut(&mut Framebuffer, std::ops::Range<usize>),
) {
    // (the pieces end where a cover was noted; a piece is kept under every cover noted after its end)
    let mut ends: Vec<usize> = covers.iter().map(|c| index(c).min(count)).filter(|&i| i > 0 && i < count).collect();
    ends.push(count);
    ends.sort_unstable();
    ends.dedup();
    let mut start = 0;
    for end in ends {
        if end > start {
            let after: Vec<Cover> = covers.iter().filter(|c| index(c).min(count) >= end).copied().collect();
            kept_under(big, &after, scale, total, |big| lay(big, start..end));
        }
        start = end;
    }
}

/// Runs `f` (a window's 1x painting) and, when `on`, notes every line of ClearType letters it draws
/// instead of drawing it (the lines in order). Off: `f` as it is, nothing noted.
/// Small pictures are noted with them (`note_picture`).
pub fn record<R>(on: bool, f: impl FnOnce() -> R) -> (R, Vec<LetterOp>) {
    record_parts(on, on, f)
}

/// `record` noting the lines of letters only with `letters`, and the small pictures at the final size
/// (`note_picture`) with `pictures`: the 7 and Vista dress drawn from the masters with the 100%
/// letters enlarged (`seven_letters = original`) still lays its pictures sharp.
pub fn record_parts<R>(letters: bool, pictures: bool, f: impl FnOnce() -> R) -> (R, Vec<LetterOp>) {
    if !letters && !pictures {
        return (f(), Vec::new());
    }
    let outer = NOTED.with(|n| n.borrow_mut().replace(Vec::new()));
    let outer_letters = LETTERS.with(|l| l.replace(letters));
    let out = f();
    LETTERS.with(|l| l.set(outer_letters));
    let got = NOTED.with(|n| std::mem::replace(&mut *n.borrow_mut(), outer)).unwrap_or_default();
    (out, got)
}

/// Whether lines are being noted now.
pub(crate) fn noting() -> bool {
    LETTERS.with(std::cell::Cell::get) && NOTED.with(|n| n.borrow().is_some())
}

/// Whether small pictures are noted at the final size now (`note_picture`).
pub fn picturing() -> bool {
    NOTED.with(|n| n.borrow().is_some())
}

/// Notes a small picture's box `w` x `h` at (`x`, `y`) in `fb` and its picture at the final size,
/// `big`, while pictures are noted (the caller then draws nothing there at 1x); false otherwise.
pub fn note_picture(fb: &Framebuffer, x: i32, y: i32, w: i32, h: i32, big: &crate::fb::Icon) -> bool {
    if !picturing() {
        return false;
    }
    let ((ox, oy), outer) = crate::luna_masters::place();
    let op = LetterOp {
        at: (x + ox, y + oy),
        text: String::new(),
        color: 0,
        clip: Rect::new(ox, oy, fb.width, fb.height),
        bold: false,
        italic: false,
        composited: false,
        width: w,
        ink_left: 0,
        // (`carried` finds a line by its middle: the box's)
        caps_top: h / 2 - 1,
        on: fb.pixels.as_ptr() as usize,
        outer,
        focus: None,
        dots: None,
        field: None,
        picture: Some((big.clone(), h)),
        column: false,
        segoe: false,
    };
    NOTED.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            list.push(op);
        }
    });
    true
}

/// A noted picture laid centred in its box `r` (1x) at `scale`, straight alpha over what is there,
/// within `clip` (screen pixels).
fn lay_picture(big: &mut Framebuffer, pic: &crate::fb::Icon, r: Rect, scale: Scale, clip: Rect) {
    let b = scale.rect(r);
    let (x0, y0) = (b.x + (b.w - pic.width) / 2, b.y + (b.h - pic.height) / 2);
    let area = crate::luna_masters::meet(clip, Rect::new(0, 0, big.width, big.height));
    for y in 0..pic.height {
        for x in 0..pic.width {
            let (px, py) = (x0 + x, y0 + y);
            let p = pic.pixels[(y * pic.width + x) as usize];
            let a = p >> 24;
            if a == 0 || !area.contains(px, py) {
                continue;
            }
            let back = big.get(px, py);
            let mix = |s: u32| ((((p >> s) & 255) * a + ((back >> s) & 255) * (255 - a) + 127) / 255) << s;
            big.set(px, py, (back & 0xFF00_0000) | mix(16) | mix(8) | mix(0));
        }
    }
}

/// Called by `Font`'s smooth drawing: notes the line (and the caller then draws nothing) while a
/// window's letters are noted; false otherwise. `clip_left`: the first column the line may show in
/// `fb` (a list box's row).
#[allow(clippy::too_many_arguments)] // a line of letters as `Font` draws it, and where it may show
pub(crate) fn note(fb: &Framebuffer, font: &Font, x: i32, y: i32, text: &str, color: u32, clip_left: i32, composited: bool) -> bool {
    note_line(fb, font, x, y, text, color, clip_left, composited, None)
}

/// A label in a fixed column has the whole cell available. Noted whole: drawn again at the final
/// size from the sheet of that size and cut there with "..." where it does not fit the cell
/// (`laid_text`; 2026-12-20, the person's Details list: some dates crisp, some soft, as each was
/// made smaller or not to fit its 1x width); drawn at 1x cut to the cell otherwise.
pub(crate) fn cell(fb: &mut Framebuffer, font: &Font, room: Rect, text: &str, color: u32) {
    if notes(font) && note_line(fb, font, room.x, room.y, text, color, 0, false, Some(room.w)) {
        return;
    }
    font.draw(fb, room.x, room.y, &font.elide(text, room.w), color);
}

#[allow(clippy::too_many_arguments)] // Font's line arguments and its optional column width.
fn note_line(fb: &Framebuffer, font: &Font, x: i32, y: i32, text: &str, color: u32, clip_left: i32, composited: bool, room: Option<i32>) -> bool {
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
        width: room.unwrap_or_else(|| font.measure(text)),
        ink_left: crate::seven::ink(font, text).0,
        caps_top: crate::seven::menu::capitals(font).0,
        on: fb.pixels.as_ptr() as usize,
        outer,
        focus: None,
        dots: None,
        field: None,
        picture: None,
        column: room.is_some(),
        segoe: name.starts_with("Segoe UI"),
    };
    NOTED.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            list.push(op);
        }
    });
    true
}

/// Whether a line of `font` is noted now rather than drawn (its smooth letters while a window's
/// letters are noted): an edit field then notes its whole line (`note_field`).
pub(crate) fn notes(font: &Font) -> bool {
    noting() && font.is_smooth() && !font.is_gray()
}

/// Called by `edit::paint_line_in` while `notes(font)`: notes an edit field's line, its text's room
/// starting at (`x`, `y`) in `fb`, the field's inside `room` (in `fb`), as `field` says (the caller
/// then draws nothing: neither letters nor selection nor caret at 1x).
#[allow(clippy::too_many_arguments)] // a field's line as `paint_line_in` has it
pub(crate) fn note_field(fb: &Framebuffer, font: &Font, x: i32, y: i32, text: &str, color: u32, room: Rect, field: FieldLine) {
    let ((ox, oy), outer) = crate::luna_masters::place();
    let own = Rect::new(0, 0, fb.width, fb.height);
    let r = crate::luna_masters::meet(room, own);
    let name = font.name.as_str();
    let op = LetterOp {
        at: (x + ox, y + oy),
        text: text.to_string(),
        color,
        clip: Rect::new(r.x + ox, r.y + oy, r.w, r.h),
        bold: name.contains("Bold"),
        italic: name.contains("Italic"),
        composited: false,
        width: field.width,
        ink_left: 0,
        caps_top: crate::seven::menu::capitals(font).0,
        on: fb.pixels.as_ptr() as usize,
        outer,
        focus: None,
        dots: None,
        field: Some(field),
        picture: None,
        column: false,
        segoe: false,
    };
    NOTED.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            list.push(op);
        }
    });
}

/// Where an edit field's line `op` (`field`) stands at `scale`: the stored sheet and its factor
/// (never made smaller: a field's letters are the window's letters' size whatever their 1x width),
/// the pen's start (the text's room's start times the size, less the field's own scroll at that
/// size) and the cell's top, and the caret's column on the screen.
pub fn laid_field(op: &LetterOp, field: &FieldLine, scale: Scale) -> (&'static Font, f64, (i32, i32), i32) {
    let s = f64::from(scale.quarters()) / 4.0;
    let (font, f) = sheet(scale, op.bold, op.italic);
    let measure = |t: &str| f64::from(font.measure(t)) * f;
    let room = s * f64::from(field.width);
    let total = measure(&op.text);
    let before: String = op.text.chars().take(field.caret_at).collect();
    let caret = measure(&before);
    // The whole text fits: from its start. Else the caret where the 1x picture shows it in the room
    // (times the size), kept within what the text can be moved, and always in sight.
    let mut scroll = 0.0;
    if total > room - 1.0 {
        let want = s * f64::from(field.caret_x - field.scroll);
        scroll = (caret - want).clamp(0.0, total - room + 1.0);
        if caret - scroll > room - 1.0 {
            scroll = caret - room + 1.0;
        }
        if caret < scroll {
            scroll = caret;
        }
    }
    let pen = (s * f64::from(op.at.0)).round() - scroll.round();
    let top = f64::from(crate::seven::menu::capitals(font).0);
    let y = (s * f64::from(op.at.1 + op.caps_top) - top * f).round() as i32;
    (font, f, (pen as i32, y), (pen + caret.round()) as i32)
}

/// Draws an edit field's line at the final size (`laid_field`) within `clip` (the field's inside on
/// the screen): the letters, the selection's ground and letters, the caret (as wide as one 1x pixel
/// at the size, rounded down, at least one) over the line's height times the size.
fn lay_field(big: &mut Framebuffer, op: &LetterOp, field: &FieldLine, scale: Scale, clip: Rect) {
    let (font, f, (x, y), caret_x) = laid_field(op, field, scale);
    let measure = |t: &str| (f64::from(font.measure(t)) * f).round() as i32;
    let line = scale.rect(Rect::new(op.at.0, op.at.1, field.width, field.height));
    let fill = |big: &mut Framebuffer, r: Rect, color: u32| {
        let r = crate::luna_masters::meet(crate::luna_masters::meet(r, clip), Rect::new(0, 0, big.width, big.height));
        big.fill(r, color);
    };
    crate::seven4::bar::draw_letters_as(big, font, f, false, &op.text, (x, y), op.color, clip, false);
    if let Some((s, e)) = field.selection {
        let upto = |n: usize| -> String { op.text.chars().take(n).collect() };
        let (x0, x1) = (x + measure(&upto(s)), x + measure(&upto(e)));
        let r = Rect::new(x0, line.y, x1 - x0, line.h);
        fill(big, r, field.selection_colors.0);
        let inside = crate::luna_masters::meet(r, clip);
        crate::seven4::bar::draw_letters_as(big, font, f, false, &op.text, (x, y), field.selection_colors.1, inside, false);
    }
    if field.caret.is_some() {
        let w = (scale.quarters() / 4).max(1);
        fill(big, Rect::new(caret_x, line.y, w, line.h), op.color);
    }
}

/// Called by `aero_controls::focus`: notes the dotted focus rectangle `r` of `fb` (the caller then
/// draws nothing) while a window's letters are noted; false otherwise.
pub(crate) fn note_focus(fb: &Framebuffer, r: Rect, xor: u32) -> bool {
    note_focus_as(fb, r, xor, None)
}

/// Called by `datetime::item_focus`: notes its dotted rectangle `r` of `fb`, the dots `dot` and the
/// rest black, the first pixel a dot when `first` (the caller then draws nothing) while a window's
/// letters are noted; false otherwise (2026-12-17: a list's focus rectangle under the 7 and Vista
/// dress above size 1, until then its 1x dots enlarged).
pub(crate) fn note_item_focus(fb: &Framebuffer, r: Rect, dot: u32, first: bool) -> bool {
    note_focus_as(fb, r, 0, Some((dot, first)))
}

fn note_focus_as(fb: &Framebuffer, r: Rect, xor: u32, dots: Option<(u32, bool)>) -> bool {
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
        dots,
        field: None,
        picture: None,
        column: false,
        segoe: false,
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
fn focus_at(big: &mut Framebuffer, r: Rect, scale: Scale, clip: Rect, xor: u32, dots: Option<(u32, bool)>) {
    let f = scale.rect(r);
    let mut dot = |x: i32, y: i32| {
        if !(clip.contains(x, y) && x >= 0 && y >= 0 && x < big.width && y < big.height) {
            return;
        }
        match dots {
            // (set: every other pixel the dots' colour, from the first if it is one, the rest black)
            Some((colour, first)) => {
                let is_dot = (x - f.x + y - f.y + i32::from(!first)) % 2 == 0;
                big.set(x, y, if is_dot { colour } else { 0xFF00_0000 });
            }
            None if (x - f.x + y - f.y) % 2 == 1 => big.set(x, y, big.get(x, y) ^ xor),
            None => {}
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
    COVERS.with(|n| {
        if let Some(list) = n.borrow_mut().as_mut() {
            let ((ox, oy), _) = crate::luna_masters::place();
            let shown = Rect::new(part.x + ox, part.y + oy, part.w, part.h);
            // (only a cover wholly in the part copied: a part of the window copied out into a picture
            // apart, a row's background, leaves the window's covers where they are)
            for c in list.iter_mut().filter(|c| c.on == from && crate::luna_masters::meet(c.rect, shown) == c.rect) {
                let r = c.rect;
                c.rect = Rect::new(r.x + x - part.x, r.y + y - part.y, r.w, r.h);
                c.on = to_ptr;
            }
        }
    });
}

/// Regular, italic and bold have a native sheet for every quarter through 400%.
fn sheet(scale: Scale, bold: bool, italic: bool) -> (&'static Font, f64) {
    crate::text::segoe_at(scale, 12, |px| if bold { crate::text::segoe_bold(px) } else { crate::text::segoe(px, italic) })
}

/// Where `op` is drawn at `scale`: the stored sheet and its factor, the pen's start and the cell's
/// top on the screen (`laid_text`).
pub fn laid(op: &LetterOp, scale: Scale) -> (&'static Font, f64, (i32, i32)) {
    let (font, f, at, _) = laid_text(op, scale);
    (font, f, at)
}

/// `laid`, and what of the line is drawn. A line drawn at 1x in Windows 7's own Segoe UI (the
/// Explorer's) and a column's line (`cell`) are the sheet of the final size at its own size, never
/// made smaller (2026-12-20, the person's Details list: dates crisp in some rows and soft in others,
/// each made smaller or not as its digits were wider or not than its 1x width times the size; the
/// bar's labels had the same fault on 2026-12-16), laid at whole screen pixels; a column's line that
/// does not fit its column at that size is cut there with "..." measured at that size. A line laid
/// out at 1x in Tahoma (the 7 dialogs' kit windows: Segoe UI at the final size is about a tenth wider)
/// keeps the fitting form: made smaller to its 1x width times the size, else it would run into its
/// button's or tab's edge (left: those windows' layout at Segoe UI's widths).
pub fn laid_text(op: &LetterOp, scale: Scale) -> (&'static Font, f64, (i32, i32), std::borrow::Cow<'_, str>) {
    let s = f64::from(scale.quarters()) / 4.0;
    let (font, mut f) = sheet(scale, op.bold, op.italic);
    if !(op.column || op.segoe) {
        let (wide, room) = (f64::from(font.measure(&op.text)) * f, f64::from(op.width) * s);
        if wide > room && wide > 0.0 {
            f *= room / wide;
        }
    }
    let ink = f64::from(crate::seven::ink(font, &op.text).0);
    let top = f64::from(crate::seven::menu::capitals(font).0);
    let x = (s * f64::from(op.at.0 + op.ink_left) - ink * f).round() as i32;
    let y = (s * f64::from(op.at.1 + op.caps_top) - top * f).round() as i32;
    let right = (s * f64::from(op.at.0 + op.width)).floor() as i32;
    let text = if op.column && f64::from(x) + f64::from(font.measure(&op.text)) * f > f64::from(right) {
        let whole = op.text.strip_suffix("...").unwrap_or(&op.text);
        std::borrow::Cow::Owned(font.elide(whole, ((f64::from(right - x)) / f).floor().max(0.0) as i32))
    } else {
        std::borrow::Cow::Borrowed(op.text.as_str())
    };
    (font, f, (x, y), text)
}

/// Draws every noted line over `big` (the window's picture at `scale`), each within its clip.
pub fn lay(big: &mut Framebuffer, ops: &[LetterOp], scale: Scale) {
    for op in ops {
        let clip = scale.rect(op.shown());
        if let Some((w, h)) = op.focus {
            focus_at(big, Rect::new(op.at.0, op.at.1, w, h), scale, clip, op.color, op.dots);
            continue;
        }
        if let Some(field) = &op.field {
            lay_field(big, op, field, scale, clip);
            continue;
        }
        if let Some((pic, h)) = &op.picture {
            lay_picture(big, pic, Rect::new(op.at.0, op.at.1, op.width, *h), scale, clip);
            continue;
        }
        let (font, f, at, text) = laid_text(op, scale);
        crate::seven4::bar::draw_letters_as(big, font, f, false, &text, at, op.color, clip, op.composited);
    }
}

/// `lay` with the covers noted while the window painted (`covered`): a line noted before a cover is
/// kept out of it (`Cover`). `total`: the window's 1x picture's size.
pub fn lay_covered(big: &mut Framebuffer, ops: &[LetterOp], covers: &[Cover], scale: Scale, total: (i32, i32)) {
    in_order(big, covers, scale, total, ops.len(), |c| c.lines, |big, r| lay(big, &ops[r], scale));
}

/// `luna_masters::lay_masters_over` with the covers noted while the window painted: a part noted
/// before a cover is kept out of it.
#[allow(clippy::too_many_arguments)] // `lay_masters_over`'s inputs and the covers
pub fn lay_masters_covered(
    big: &mut Framebuffer,
    full: &Framebuffer,
    ops: &[crate::luna_masters::Op],
    covers: &[Cover],
    scale: Scale,
    secret: bool,
    base: Option<&crate::luna_masters::Known>,
) {
    let total = (full.width, full.height);
    in_order(big, covers, scale, total, ops.len(), |c| c.parts, |big, r| {
        crate::luna_masters::lay_masters_over(big, full, &ops[r], scale, secret, base);
    });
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
    let ((((), ops), lines), covers) = covered(true, || record_parts(letters, true, || crate::luna_masters::parts(true, || paint(&mut one))));
    let mut big = scale.enlarge(&one);
    lay_masters_covered(&mut big, &one, &ops, &covers, scale, false, None);
    lay_covered(&mut big, &lines, &covers, scale, (one.width, one.height));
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

    /// An open list over lines of letters, anywhere (opening down, opening up, reaching past the
    /// window's top, left, right or bottom; Windows 7's list with its shadow and the classic one):
    /// above size 1 every pixel inside the list (within the window) is the list's 1x picture enlarged
    /// with its own rows' letters; a line under it shows nowhere there, but still shows beside it; under
    /// the shadow a line is dimmed.
    #[test]
    fn an_open_list_keeps_out_the_lines_under_it() {
        let font = crate::text::tahoma_cleartype(false);
        let size = (160, 90);
        let words = "Under the list these words lie, wide";
        let frames = [
            Rect::new(20, 20, 70, 41),   // down, inside
            Rect::new(30, -25, 70, 41),  // up, past the top
            Rect::new(-10, 30, 60, 41),  // past the left
            Rect::new(110, 50, 70, 54),  // past the right and the bottom
        ];
        for (i, &frame) in frames.iter().enumerate() {
            for seven in [true, false] {
                let paint = |fb: &mut Framebuffer| {
                    fb.fill(Rect::new(0, 0, fb.width, fb.height), 0xFFF0_F0F0);
                    for row in 0..7 {
                        font.draw(fb, 4, 2 + 13 * row, words, 0xFF00_0000);
                    }
                    if seven {
                        crate::aero_controls::open_list(fb, font, frame, &["One", "Two", "Three"], 1);
                    } else {
                        let list = crate::droplist::DropList { frame, rows: (frame.h - 2) as usize / crate::droplist::ROW_H as usize };
                        list.paint(fb, &crate::theme::WIN7_DIALOGS.colors, font, &["One", "Two", "Three", "Four"], (0, Some(1)), None, |_| false);
                    }
                };
                let mut one = Framebuffer::new(size.0, size.1, 0xFF00_0000);
                let ((((), parts), lines), covers) = covered(true, || record(true, || crate::luna_masters::parts(true, || paint(&mut one))));
                assert_eq!(covers.len(), 1);
                let c = covers[0];
                let inside = crate::luna_masters::meet(frame, Rect::new(0, 0, size.0, size.1));
                assert_eq!((c.rect, c.lines, c.shade), (inside, 7, seven), "frame {i}");
                for q in [5, 6, 8, 12] {
                    let s = Scale::from_quarters(q);
                    let big = sharp(size, s, true, paint);
                    // (the list's own parts, its scroll bar's arrows, laid from their masters too)
                    let mut clean = s.enlarge(&one);
                    crate::luna_masters::lay_masters_of(&mut clean, &one, &parts[c.parts.min(parts.len())..], s, false);
                    lay(&mut clean, &lines[c.lines..], s);
                    let r = on_screen(c.rect, s, size, &big);
                    for y in r.y..r.bottom() {
                        for x in r.x..r.right() {
                            assert_eq!(big.get(x, y), clean.get(x, y), "frame {i} seven {seven} at {q}/4: ({x}, {y}) inside the list");
                        }
                    }
                    // Beside the list the lines are drawn at the final size.
                    let bare = s.enlarge(&one);
                    let beside = (0..big.height).any(|y| (0..big.width).any(|x| !r.contains(x, y) && big.get(x, y) != bare.get(x, y)));
                    assert!(beside, "frame {i} at {q}/4: the lines beside the list");
                    // Under the shadow a line's pixel is darker than the same line laid without it.
                    if seven && i == 0 {
                        let mut lit = s.enlarge(&one);
                        lay(&mut lit, &lines, s);
                        let shadow = on_screen(crate::aero_controls::list_shadow_reach(frame), s, size, &big);
                        let darker = (shadow.y..shadow.bottom()).any(|y| {
                            (shadow.x..shadow.right()).any(|x| !r.contains(x, y) && lit.get(x, y) != bare.get(x, y) && (big.get(x, y) & 0xFF) < (lit.get(x, y) & 0xFF))
                        });
                        assert!(darker, "at {q}/4: a line under the shadow is dimmed");
                    }
                }
            }
        }
    }

    #[test]
    fn native_styles_at_every_quarter() {
        for q in 4..=16 {
            let scale = Scale::from_quarters(q);
            for (bold, italic) in [(false, false), (true, false), (false, true)] {
                let (font, f) = sheet(scale, bold, italic);
                assert_eq!((font.em_pixels(), f), (3 * q, 1.0));
                assert_eq!(font.name.contains("Bold"), bold);
                assert_eq!(font.name.contains("Italic"), italic);
            }
        }
    }

    /// At every quarter a line drawn at 1x in Segoe UI is the stored sheet of the final size at its own
    /// size (never enlarged, never made smaller: 2026-12-20, the person's Details list, dates crisp in
    /// one row and soft in the next), never cut. A line laid out in Tahoma keeps the fitting form:
    /// never past its 1x line times the size.
    #[test]
    fn a_segoe_line_is_never_resampled_and_a_tahoma_line_fits_its_room() {
        for (font, segoe) in [(crate::text::segoe(12, false), true), (crate::text::tahoma_cleartype(false), false)] {
            for text in ["OK", "Cancel", "What do you want the computer to do?", "Closes all open programs, shuts down Windows"] {
                let ((), noted) = record(true, || {
                    let mut fb = Framebuffer::new(400, 20, 0);
                    font.draw(&mut fb, 10, 3, text, 0xFF00_0000);
                });
                let op = &noted[0];
                for q in 5..=16 {
                    let scale = Scale::from_quarters(q);
                    let (sheet, f, (x, _), shown) = laid_text(op, scale);
                    assert_eq!(sheet.em_pixels(), 3 * q, "the sheet of the final size");
                    assert_eq!(shown, text, "a line that is not a column's is never cut");
                    if segoe {
                        assert_eq!(f, 1.0, "{text} at {q}");
                    } else {
                        assert!(f <= 1.0 + 1e-9, "{text} at {q}: {f}");
                        let end = f64::from(x) + f64::from(sheet.measure(text)) * f;
                        let room = f64::from(q) / 4.0 * f64::from(op.at.0 + op.width);
                        assert!(end <= room + 2.0, "{text} at {q}: ends at {end}, room {room}");
                    }
                }
            }
        }
    }

    /// 2026-12-20 (the person: Vista above size 2 was "also wrongly 2x"): a line drawn in Vista's dress
    /// takes the sheet of the final size as the 7 look's does, at every quarter to 4, never the 24 px
    /// sheet enlarged (the hold of 33b9e87 undone).
    #[test]
    fn vista_takes_the_sheet_of_the_final_size_above_two() {
        let font = crate::text::segoe(12, false);
        let ((), noted) = record(true, || {
            crate::aero_controls::dressed(true, || {
                let mut fb = Framebuffer::new(200, 20, 0);
                font.draw(&mut fb, 4, 3, "Shut Down Windows", 0xFF00_0000);
            })
        });
        for q in 4..=16 {
            let (sheet, f, _, _) = laid_text(&noted[0], Scale::from_quarters(q));
            assert_eq!((sheet.em_pixels(), f), (3 * q, 1.0), "at {q}/4");
        }
        let (bold, f) = crate::text::segoe_at(Scale::from_quarters(16), 12, crate::text::segoe_bold);
        assert_eq!((bold.em_pixels(), f), (48, 1.0));
    }

    /// A Details list's cells (`cell`) with many dates, sizes and names at 1.25, 1.5, 2 and 3: each
    /// line is the sheet of the final size, its glyphs the sheet's own byte for byte (drawn by the sheet
    /// itself at the same pen they are the same pixels), laid at whole pixels, within its column; a
    /// line too long for its column is cut with "..." at that size.
    #[test]
    fn every_cell_of_a_details_list_is_the_sheets_own_and_fits_its_column() {
        let font = crate::text::segoe(12, false);
        let mut texts: Vec<String> = Vec::new();
        for (m, d, y, h, min, pm) in [(10, 8, 2024, 9, 52, false), (11, 15, 2024, 8, 36, true), (11, 26, 2026, 8, 47, false), (10, 4, 2026, 6, 9, true), (12, 31, 2025, 11, 59, true), (1, 1, 2023, 12, 0, false), (7, 17, 2025, 10, 40, false)] {
            texts.push(format!("{m}/{d}/{y} {h}:{min:02} {}", if pm { "PM" } else { "AM" }));
        }
        texts.extend(["1 KB", "12 KB", "245 KB", "1,024 KB", "3,418 KB", "Text Document", "File folder", "JPEG image"].map(String::from));
        texts.push("A rather long file name that will never fit its column.txt".into());
        for text in &texts {
            for (room_w, q) in [(108, 5), (108, 6), (108, 8), (108, 12), (40, 8)] {
                let room = Rect::new(20, 4, room_w, 16);
                let ((), noted) = record(true, || {
                    let mut fb = Framebuffer::new(300, 24, 0xFFFB_FBFB);
                    cell(&mut fb, font, room, text, 0xff666666);
                });
                assert_eq!(noted.len(), 1);
                let op = &noted[0];
                let scale = Scale::from_quarters(q);
                let (sheet, f, (x, y), shown) = laid_text(op, scale);
                assert_eq!((sheet.em_pixels(), f), (3 * q, 1.0), "{text} at {q}/4");
                let end = x + sheet.measure(&shown);
                let right = (f64::from(q) / 4.0 * f64::from(room.right())).floor() as i32;
                assert!(end <= right, "{text} at {q}/4 in {room_w}: ends at {end}, the column at {right}");
                if shown != text.as_str() {
                    assert!(shown.ends_with("..."), "{text} at {q}/4: cut with \"...\"");
                }
                let mut laid_big = Framebuffer::new(scale.len(300), scale.len(24), 0xFFFB_FBFB);
                lay(&mut laid_big, std::slice::from_ref(op), scale);
                let mut own = Framebuffer::new(scale.len(300), scale.len(24), 0xFFFB_FBFB);
                let whole = Rect::new(0, 0, own.width, own.height);
                crate::seven4::bar::draw_letters_as(&mut own, sheet, 1.0, false, &shown, (x, y), 0xff666666, whole, false);
                assert!(laid_big == own, "{text} at {q}/4: the line's pixels are the sheet's own");
            }
        }
    }
}
