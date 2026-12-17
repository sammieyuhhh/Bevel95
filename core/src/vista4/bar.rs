//! The Vista bar above size 1, drawn sharp from its masters (2026-12-15).
//!
//! As the 7 bar (`seven4::bar`): the 1x painting runs as always (`vista::paint_bar`); what it was
//! given (the bar, its layout and its width) is recorded (`record`, `note`), and the final picture is
//! drawn anew from that record at the size, every rectangle the 1x one times the size, both edges of
//! every slice on the screen's pixels first:
//! - the bar's body (its one column, `vista4/bar`, 120 rows for 30) repeated across;
//! - Quick Launch's buttons under the pointer and held (`quick-button`, margins 6, 6, 15, 13), its
//!   chevron (three states), Show desktop's picture (its 16 x 13 at 3, 9 in its button);
//! - each task button in its state (`task-button`, six states) or flashing (`task-flash`), margins 7,
//!   7, 15, 13 (the delivery's: the redrawn ends whole even on a 41-wide button), its picture, its
//!   label, a group's marker (`group-arrow`), a pushed-in button's content a pixel right and down;
//! - the page arrows, the hidden icons' arrow (open or not, three states), the notification
//!   pictures and the clock;
//! - the orb last: one sample of its 8x drawing (the limited Lanczos 3 of `seven4::orb`, the scale a
//!   size's quarters over 32, from the drawing's top left), 15 x the quarters wide and its top rows
//!   (2 x the quarters) above the bar: those rows are the orb's own window's (`cap`), the rest is laid
//!   over the bar from its top. Both come from the one sample, kept per size: no seam.
//!
//! Pictures: a program's at its final size where the platform has it (`Bar::drawn_later`, handed to
//! `upscale_with` and drawn with its button), else its 16 x 16 resampled (smoothly, never in blocks); the letters by
//! `vista_letters` (`seven4::bar::Letters`: Segoe UI at the size, or the 100% letters enlarged),
//! each line kept within its 1x line times the size.

use std::cell::RefCell;
use std::rc::Rc;

use crate::fb::{Framebuffer, Rect};
use crate::layout::BarLayout;
use crate::paint::{Bar, LiveIcon, PointerPart};
use crate::quick_launch::Control;
use crate::scale::Scale;
use crate::seven4::bar::Letters;
use crate::seven4::menu::{Limit, Master, lay, letters_fit, letters_within, master, picture, put};
use crate::seven4::{Margins, Pm};
use crate::vista;

/// What the 1x painting of the Vista bar was given.
#[derive(Clone, Debug)]
pub struct Recorded {
    pub bar: Bar,
    pub layout: BarLayout,
    /// The 1x picture's width.
    pub width: i32,
}

thread_local! {
    static RECORD: RefCell<Option<Option<Recorded>>> = const { RefCell::new(None) };
    /// The orb's three states as last sampled, by the size's quarters.
    static ORB: RefCell<Option<(i32, Rc<[Pm; 3]>)>> = const { RefCell::new(None) };
    /// The bar's column as last sampled, by its height.
    static BODY: RefCell<Option<(i32, Rc<Pm>)>> = const { RefCell::new(None) };
}

/// Runs `f` (a 1x painting) and gives back what the last Vista bar painted in it was given.
pub fn record<R>(f: impl FnOnce() -> R) -> (R, Option<Recorded>) {
    RECORD.with(|r| *r.borrow_mut() = Some(None));
    let out = f();
    let rec = RECORD.with(|r| r.borrow_mut().take()).flatten();
    (out, rec)
}

/// Called by `vista::paint_bar`: the bar, its layout and its width kept while a recording runs.
pub(crate) fn note(bar: &Bar, l: &BarLayout, width: i32) {
    RECORD.with(|r| {
        if let Some(slot) = r.borrow_mut().as_mut() {
            *slot = Some(Recorded { bar: bar.clone(), layout: l.clone(), width });
        }
    });
}

// The masters (the delivery's `taskbar`, `bar-details` and `orb`).
const BODY_PIC: Master = master!(Vista, "vista4/bar", 4, 120, 1);
const TASK: Master = master!(Vista, "vista4/task-button", 536, 116, 6);
const FLASH: Master = master!(Vista, "vista4/task-flash", 536, 116, 1);
const QUICK: Master = master!(Vista, "vista4/quick-button", 52, 116, 6);
const CHEVRON: Master = master!(Vista, "vista4/quick-chevron", 68, 120, 3);
const PAGES: Master = master!(Vista, "vista4/page-arrows", 68, 120, 1);
const SHOW_DESKTOP: Master = master!(Vista, "vista4/quick-show-desktop", 64, 52, 1);
const ARROW: Master = master!(Vista, "vista4/tray-arrow", 76, 80, 3);
const ARROW_OPEN: Master = master!(Vista, "vista4/tray-arrow-open", 76, 80, 3);
const GROUP_ARROW: Master = master!(Vista, "vista4/group-arrow", 28, 16, 1);
/// The orb: three 480 x 368 frames, 8x its 60 x 46 drawing.
const ORB_PIC: crate::art::Pic =
    crate::art::pic_exactly::<{ 480 * 368 * 3 * 4 }>("vista4/orb", crate::art::Look::Vista);
const ORB_FRAME: (usize, usize) = (480, 368);

/// The task button's slice margins above size 1 (the delivery's: 7 columns at each end, 15 and 13
/// rows) and Quick Launch's button's (its 1x ones).
const TASK_MARGINS: Margins = (7, 7, 15, 13);
const QUICK_MARGINS: Margins = (6, 6, 15, 13);
const ZERO: Margins = (0, 0, 0, 0);

/// The orb's three states sampled at `scale`: each 15 x the quarters wide, its rows above the bar (2
/// x the quarters, `cap_rows`) and the bar's own rows (`scale.len(vista::H)`), kept per size.
pub fn orb_states(scale: Scale) -> Rc<[Pm; 3]> {
    let q = scale.quarters();
    ORB.with(|o| {
        let mut o = o.borrow_mut();
        if let Some((k, states)) = o.as_ref()
            && *k == q
        {
            return states.clone();
        }
        let (w, h) = (15 * q, cap_rows(scale) + scale.len(vista::H));
        let frame = ORB_FRAME.0 * ORB_FRAME.1 * 4;
        let states = Rc::new([0, 1, 2].map(|state| {
            let src = &ORB_PIC.bytes()[state * frame..(state + 1) * frame];
            let rgba = crate::seven4::orb::sample_frame(
                src,
                ORB_FRAME,
                (w as usize, h as usize),
                f64::from(q) / 32.0,
                (0.0, 0.0),
            );
            let px = rgba
                .chunks(4)
                .map(|p| u32::from(p[3]) << 24 | u32::from(p[0]) << 16 | u32::from(p[1]) << 8 | u32::from(p[2]))
                .collect();
            Pm { w, h, px }
        }));
        *o = Some((q, states.clone()));
        states
    })
}

/// The orb's rows above the bar at `scale`: twice the quarters (`Scale::len(vista::ORB_TOP_H)`).
pub fn cap_rows(scale: Scale) -> i32 {
    scale.len(vista::ORB_TOP_H)
}

/// The orb's rows above the bar in `state` (`vista::orb_state`) at `scale`: the top of the same
/// sample the bar shows the rest of (premultiplied).
pub fn cap(state: i32, scale: Scale) -> Pm {
    let states = orb_states(scale);
    let pic = &states[state.clamp(0, 2) as usize];
    let rows = cap_rows(scale);
    Pm { w: pic.w, h: rows, px: pic.px[..(pic.w * rows) as usize].to_vec() }
}

/// The bar's one column sampled to `h` rows (kept).
fn body(h: i32) -> Rc<Pm> {
    BODY.with(|b| {
        let mut b = b.borrow_mut();
        if let Some((k, pic)) = b.as_ref()
            && *k == h
        {
            return pic.clone();
        }
        let pic = Rc::new(crate::seven4::sample(
            BODY_PIC.pic.bytes(),
            BODY_PIC.w,
            Rect::new(0, 0, BODY_PIC.w, BODY_PIC.h),
            1,
            h,
        ));
        *b = Some((h, pic.clone()));
        pic
    })
}

/// The bar drawn at `scale` (above 1) from what its 1x painting was given (`record`): the final
/// picture, as large as the 1x picture enlarged (`Scale::len` of its width and height).
pub fn upscale(rec: &Recorded, scale: Scale, letters: Letters) -> Framebuffer {
    upscale_with(rec, scale, letters, &[])
}

/// `upscale` with the program pictures the platform has at their final size (`finals`: by their 1x
/// boxes, `vista::live_icon_boxes`; those in `Bar::drawn_later`) drawn each with its own button, in
/// the buttons' order, the dragged one last: a picture laid over the whole bar afterwards showed a
/// neighbour's over the dragged button's label (an outside review of 2026-12-16).
pub fn upscale_with(rec: &Recorded, scale: Scale, letters: Letters, finals: &[(Rect, crate::fb::Icon)]) -> Framebuffer {
    let final_at = |fb: &mut Framebuffer, at: Rect| {
        if let Some((_, icon)) = finals.iter().find(|(r, _)| *r == at) {
            crate::paint::draw_final_icon(fb, scale, at, icon);
        }
    };
    let (bar, l) = (&rec.bar, &rec.layout);
    let (w, h) = (scale.len(rec.width), scale.len(vista::H));
    let mut fb = Framebuffer::new(w, h, 0xFF00_0000);
    let column = body(h);
    for y in 0..h {
        let p = column.px[y as usize] | 0xFF00_0000;
        fb.pixels[(y * w) as usize..((y + 1) * w) as usize].fill(p);
    }
    let clip = Rect::new(0, 0, w, h);
    let later = |which: LiveIcon| bar.drawn_later.contains(&which);
    let font = vista::letters();
    let whole = |x: i32, w1: i32| Rect::new(x, 0, w1, vista::H);
    // Quick Launch.
    if let (Some(band), Some(q)) = (&l.quick, &bar.quick_launch) {
        for (i, r) in band.buttons.iter().enumerate() {
            let state = if q.pressed == Some(i) {
                Some(2)
            } else if q.hot == Some(i) {
                Some(1)
            } else {
                None
            };
            if let Some(state) = state {
                put(&mut fb, QUICK, state, QUICK_MARGINS, whole(r.x, r.w), scale, clip);
            }
            if later(LiveIcon::Quick(i)) {
                final_at(&mut fb, Rect::new(r.x + vista::QUICK_ICON_X, vista::QUICK_ICON_Y, 16, 16));
            } else if let Some(Some(icon)) = q.icons.get(i) {
                let (x, y) = (r.x + vista::QUICK_ICON_X, vista::QUICK_ICON_Y);
                if vista::is_show_desktop(icon) {
                    // (its 16 x 13 cut from the icon's third row: 2 below the icon's top)
                    put(&mut fb, SHOW_DESKTOP, 0, ZERO, Rect::new(x, y + 2, 16, 13), scale, clip);
                } else {
                    picture(&mut fb, icon, scale.rect(Rect::new(x, y, icon.width, icon.height)), clip);
                }
            }
        }
        if let Some(r) = band.chevron {
            let state = if q.pressed_control == Some(Control::Chevron) || q.list_open {
                2
            } else if q.hot_control == Some(Control::Chevron) {
                1
            } else {
                0
            };
            put(&mut fb, CHEVRON, state, ZERO, whole(r.x, vista::CHEVRON_W), scale, clip);
        }
    }
    // The task buttons, the one dragged on top last (as the 1x painting).
    let shown: Vec<(usize, &crate::paint::Task, Rect)> = bar
        .tasks
        .iter()
        .skip(l.first_task)
        .zip(&l.tasks)
        .enumerate()
        .map(|(i, (task, &r))| (i, task, Rect { x: bar.task_x.get(i).copied().unwrap_or(r.x), ..r }))
        .collect();
    let on_top = |i: usize| bar.task_on_top == Some(i);
    for &(i, task, r) in shown.iter().filter(|s| !on_top(s.0)).chain(shown.iter().filter(|s| on_top(s.0))) {
        let index = l.first_task + i;
        let hot = bar.pointer == Some(PointerPart::Task(index));
        let look = vista::task_look(task, hot, hot && bar.pointer_down);
        match look {
            None => put(&mut fb, FLASH, 0, TASK_MARGINS, whole(r.x, r.w), scale, clip),
            Some(state) => put(&mut fb, TASK, state, TASK_MARGINS, whole(r.x, r.w), scale, clip),
        }
        let d = vista::content_shift(look);
        let x = match &task.icon {
            Some(icon) => {
                let at = Rect::new(r.x + vista::TASK_ICON_X + d, vista::TASK_ICON_Y + d, 16, 16);
                if later(LiveIcon::Task(index)) {
                    final_at(&mut fb, at);
                } else {
                    picture(&mut fb, icon, scale.rect(at), clip);
                }
                r.x + vista::TASK_LABEL_X + d
            }
            None => r.x + vista::TASK_ICON_X + d,
        };
        let windows = bar.task_windows.get(index).copied().unwrap_or(1);
        let group = windows > 1;
        let right = r.right() - vista::TASK_LABEL_RIGHT + d - if group { vista::GROUP_ARROW_ROOM } else { 0 };
        if right > x {
            // Every label the same letters at the final size (the person's report of 2026-12-16: a
            // label made smaller to its 1x width, one with a dash or cut with "...", looked softer
            // than its neighbour): the whole title, cut with "..." at the final size where it passes
            // its room, never resampled. The 100% letters enlarged (`original`) as their 1x line.
            match letters {
                Letters::Smooth => {
                    let limit = Limit { right, whole: Some(&task.title), from_start: false };
                    letters_within(&mut fb, scale, letters, font, 12, false, (x, vista::text_y(font) + d), &task.title, vista::WHITE, false, clip, limit);
                }
                Letters::Original => {
                    let text = font.elide(&task.title, right - x);
                    letters_fit(&mut fb, scale, letters, font, 12, false, (x, vista::text_y(font) + d), &text, vista::WHITE, false, clip, true);
                }
            }
        }
        if group && r.w >= vista::TASK_LABEL_X + vista::GROUP_ARROW_ROOM {
            let ax = r.right() - vista::GROUP_ARROW_RIGHT - 7 + d;
            put(&mut fb, GROUP_ARROW, 0, ZERO, Rect::new(ax, vista::GROUP_ARROW_Y + d, 7, 4), scale, clip);
        }
    }
    if let Some(s) = l.scroll {
        put(&mut fb, PAGES, 0, ZERO, whole(s.up.x, 17), scale, clip);
    }
    // The notification area: the arrow, the pictures, the clock.
    if l.well.w > 0 {
        if let (Some(open), Some(r)) = (bar.xp_arrow, l.tray_arrow) {
            let hot = bar.pointer == Some(PointerPart::TrayArrow);
            let state = if hot && bar.pointer_down { 2 } else { i32::from(hot) };
            put(
                &mut fb,
                if open { ARROW_OPEN } else { ARROW },
                state,
                ZERO,
                Rect::new(r.x, r.y, vista::ARROW_W, vista::ARROW_H),
                scale,
                clip,
            );
        }
        for (icon, r) in bar.tray.iter().zip(&l.tray) {
            if let Some(icon) = icon {
                picture(&mut fb, icon, scale.rect(*r), clip);
            }
        }
        if !bar.clock.is_empty() {
            let x = l.well.right() - vista::CLOCK_RIGHT - font.measure(&bar.clock);
            letters_fit(
                &mut fb,
                scale,
                letters,
                font,
                12,
                false,
                (x, vista::text_y(font)),
                &bar.clock,
                vista::WHITE,
                false,
                clip,
                true,
            );
        }
    }
    // The orb last: its rows below the cap's, from the bar's top.
    let states = orb_states(scale);
    lay(&mut fb, &states[vista::orb_state(bar) as usize], 0, -cap_rows(scale), clip);
    fb
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The orb's sample: 15 x the quarters wide, its cap twice the quarters high and the bar's rows
    /// under it (the delivery's table: 375% gives 225 x 143, 30 rows above the bar and 113 on it).
    #[test]
    fn the_orb_is_one_sample_split_at_the_bars_top() {
        let s = Scale::from_quarters(15);
        let states = orb_states(s);
        assert_eq!((states[0].w, states[0].h, cap_rows(s), s.len(vista::H)), (225, 143, 30, 113));
        for q in [5, 6, 8, 12, 16] {
            let s = Scale::from_quarters(q);
            let all = &orb_states(s)[1];
            let top = cap(1, s);
            assert_eq!((top.w, top.h), (15 * q, 2 * q));
            assert_eq!(top.px[..], all.px[..(15 * q * 2 * q) as usize], "the cap is the sample's top rows");
            // The bar's top row is the sample's next row: the two windows meet without a seam.
            let mut fb = Framebuffer::new(all.w, s.len(vista::H), 0);
            let clip = Rect::new(0, 0, fb.width, fb.height);
            lay(&mut fb, all, 0, -cap_rows(s), clip);
            for x in 0..all.w {
                assert_eq!(fb.get(x, 0), all.get(x, 2 * q), "q {q} column {x}");
            }
        }
    }

    /// The orb's sample equals the delivery's reference (its `Sizes.csv` widths and heights; its
    /// round centre in the middle of the 60 x 46 drawing's width).
    #[test]
    fn the_orbs_disc_is_centred_on_its_drawing() {
        for q in [6, 8, 16] {
            let p = &orb_states(Scale::from_quarters(q))[0];
            let y = 2 * q + 15 * q / 4;
            let first = (0..p.w).find(|&x| p.get(x, y) >> 24 > 127).unwrap() as f64;
            let last = (0..p.w).rev().find(|&x| p.get(x, y) >> 24 > 127).unwrap() as f64 + 1.0;
            assert!(((first + last) / 2.0 - 7.5 * f64::from(q)).abs() <= f64::from(q) / 2.0, "q {q}: {first}..{last}");
        }
    }
}
