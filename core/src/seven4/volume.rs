//! Windows 7's volume flyout above size 1, drawn sharp (stage 6, 2026-12-15): its 100% layout
//! (`seven::volume::layout` at 100%) times the size, inside DWM's frame from the new material under
//! Aero (`frame`), the Basic one-pixel frame a pixel times the size otherwise.
//!
//! From the masters (the hand-off's `flyouts` and `volume-symbols`): the device and mute buttons'
//! boxes (hover, pressed; fading in over the white face as at 1x), the thumb (focused, hot or held,
//! muted at 128 of 255 of it), the wedge and ticks, the speaker and muted speaker. Drawn at the final
//! size: the face, the link band, the slider's channel (TrackBar's three colours a row and a column,
//! their edges a pixel times the size) and the meter in it (the same colours and the green's fall,
//! counted in the final rows), "Mixer" by `seven_letters` and its line. Not in the art: the device's
//! picture (mmres.dll 3010): from its native sizes (32 to 64) at its final size, the next larger
//! shrunk by area, the largest enlarged smoothly. The pressed button's picture one pixel times the
//! size right.

use super::bar::Letters;
use super::flyout::{frame_line, framed_window as window, paint_band};
use super::frame::Behind;
use super::menu::{Master, fill, framed, letters, master, picture, put};
use crate::art::{Look, Pic};
use crate::fb::{Framebuffer, Icon, Rect};
use crate::scale::Scale;
use crate::seven::overflow as so;
use crate::seven::volume::{self as sv, State, VolumeLayout};
use crate::seven::Press;

const ZERO: super::Margins = (0, 0, 0, 0);

const DEVICE_BOX: Master = master!("seven4/vol-device-box-96", 156, 144, 2);
const MUTE_BOX: Master = master!("seven4/vol-mute-box-96", 128, 120, 2);
const THUMB: Master = master!("seven4/vol-thumb-96", 76, 44, 3);
const WEDGE: Master = master!("seven4/vol-wedge-96", 68, 500, 1);
const SPEAKER: Master = master!("seven4/vol-speaker-16", 64, 64, 1);
const MUTED: Master = master!("seven4/vol-muted-16", 64, 64, 1);

/// The device's picture at its native sizes (not in the art: from these at the final size).
const DEVICE: [(i32, Pic); 5] = [
    (32, crate::art::pic_exactly::<{ 32 * 32 * 4 }>("seven/vol-device-32", Look::Win7)),
    (40, crate::art::pic_exactly::<{ 40 * 40 * 4 }>("seven/vol-device-40", Look::Win7)),
    (48, crate::art::pic_exactly::<{ 48 * 48 * 4 }>("seven/vol-device-48", Look::Win7)),
    (56, crate::art::pic_exactly::<{ 56 * 56 * 4 }>("seven/vol-device-56", Look::Win7)),
    (64, crate::art::pic_exactly::<{ 64 * 64 * 4 }>("seven/vol-device-64", Look::Win7)),
];

/// A picture of native sizes `all` (straight RGBA, ascending) at `n` square: a native size as it
/// is, the next larger shrunk by area, past the largest that one enlarged smoothly (None).
pub(super) fn from_natives(all: &[(i32, Pic)], n: i32) -> (Icon, bool) {
    let (size, pic) = all.iter().copied().find(|&(s, _)| s >= n).unwrap_or(all[all.len() - 1]);
    let native = crate::luna::icon_of(pic.bytes(), size);
    if size == n {
        (native, true)
    } else if size > n {
        (native.downscaled(n), true)
    } else {
        (native, false)
    }
}

/// `icon` of native sizes drawn into the final square `r` (enlarged smoothly past its largest).
pub(super) fn native_in(fb: &mut Framebuffer, all: &[(i32, Pic)], r: Rect) {
    let (icon, fits) = from_natives(all, r.w);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    if fits {
        super::menu::fb_icon(fb, &icon, r.x + (r.w - icon.width) / 2, r.y + (r.h - icon.height) / 2);
    } else {
        picture(fb, &icon, r, clip);
    }
}

/// The final pixels' edges of a 1x span with one-pixel edges at both ends.
fn edged(scale: Scale, x: i32, w: i32) -> [i32; 4] {
    super::snapped_edges(scale, x, w, 1, 1)
}

/// The slider's channel and the meter in it, at the final size (`seven::volume`'s colours).
fn channel(fb: &mut Framebuffer, ch: Rect, s: &State, scale: Scale) {
    let (xs, ys) = (edged(scale, ch.x, ch.w), edged(scale, ch.y, ch.h));
    let pick = |v: i32, e: [i32; 4], c: [u32; 3]| if v < e[1] { c[0] } else if v >= e[2] { c[2] } else { c[1] };
    for y in ys[0].max(0)..ys[3].min(fb.height) {
        let row = if y < ys[1] { sv::CHANNEL_TOP } else if y >= ys[2] { sv::CHANNEL_BOTTOM } else { sv::CHANNEL_MIDDLE };
        for x in xs[0].max(0)..xs[3].min(fb.width) {
            fb.set(x, y, pick(x, xs, row));
        }
    }
    if s.peak <= 0.0 {
        return;
    }
    // The meter: over the inner rows, counted in final rows; its columns the first inner one, the
    // middle and the right edge (as at 1x).
    let inner = ys[2] - ys[1];
    let rows = |v: f32| (v.clamp(0.0, 1.0) * inner as f32).round() as i32;
    let pre = rows(s.peak);
    let post = if s.muted { 0 } else { rows(s.peak * s.level).min(pre) };
    let left_end = scale.at(ch.x + 2);
    let cols = |x: i32, c: [u32; 3]| if x < left_end { c[0] } else if x >= xs[2] { c[2] } else { c[1] };
    for y in ys[2] - pre..ys[2] - post {
        for x in xs[1]..xs[3] {
            fb.set(x, y, cols(x, sv::GREYED));
        }
    }
    for k in 0..post {
        let g = sv::GREEN_TOP - ((sv::GREEN_TOP - sv::GREEN_BOTTOM) * k * 2 + (post - 1).max(1)) / (2 * (post - 1).max(1));
        let g = if post == 1 { sv::GREEN_BOTTOM } else { g } as u32;
        let green = [0xFF84_0085 | g << 8, 0xFF33_0033 | g << 8, 0xFF8D_008D | ((g + 231) / 2) << 8];
        for x in xs[1]..xs[3] {
            fb.set(x, ys[2] - post + k, cols(x, green));
        }
    }
    if post > 0 {
        for y in ys[2]..ys[3] {
            for x in xs[1]..xs[3] {
                fb.set(x, y, cols(x, sv::GREEN_FOOT));
            }
        }
    }
}

/// A button's box (`m`: hover above pressed) over the white face, `lit` of 255 of it.
fn button_box(fb: &mut Framebuffer, m: Master, r: Rect, (press, lit): (Press, u8), scale: Scale) {
    let frame = match press {
        Press::Normal => return,
        Press::Hot => 0,
        Press::Pressed => 1,
    };
    let (x, y, pic) = framed(m, frame, ZERO, r, scale);
    super::lay(fb, &pic, x, y, lit, Rect::new(0, 0, fb.width, fb.height));
}

/// The volume flyout at `scale` (above 1) for its 100% layout `l` and what it shows (`s`): the
/// picture over black and its shares, as large as its window (with DWM's shadow round it when
/// `behind` is given).
pub fn paint(l: &VolumeLayout, s: &State, scale: Scale, how: Letters, behind: Option<Behind<'_>>) -> (Framebuffer, Vec<u8>) {
    let mut fb = Framebuffer::new(scale.len(l.width), scale.len(l.height), so::FACE);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    paint_band(&mut fb, l.band, scale);
    put(&mut fb, WEDGE, 0, ZERO, l.wedge, scale, clip);
    channel(&mut fb, l.channel, s, scale);
    // The thumb: focused, hot or held, or the muted one at half its strength.
    let thumb = sv::thumb_at(l, s.level);
    let (frame, share) = match (s.muted, s.thumb_hot) {
        (true, _) => (2, 128),
        (false, true) => (1, 255),
        (false, false) => (0, 255),
    };
    let (x, y, pic) = framed(THUMB, frame, ZERO, thumb, scale);
    super::lay(&mut fb, &pic, x, y, share, clip);
    // The buttons and their pictures (one pixel times the size right when pressed).
    let shift = |b: (Press, u8)| i32::from(b.0 == Press::Pressed);
    button_box(&mut fb, DEVICE_BOX, l.device, s.device, scale);
    let device = 32;
    let at = scale.rect(Rect::new(l.device.x + 3 + shift(s.device), l.device.y + 2, device, device));
    native_in(&mut fb, &DEVICE, at);
    button_box(&mut fb, MUTE_BOX, l.mute, s.mute, scale);
    let speaker = 16;
    let r = Rect::new(l.mute.x + 8 + shift(s.mute), l.mute.y + 7, speaker, speaker);
    put(&mut fb, if s.muted { MUTED } else { SPEAKER }, 0, ZERO, r, scale, clip);
    // "Mixer", underlined under the pointer.
    let font = l.dpi.letters(false);
    letters(&mut fb, scale, how, font, l.dpi.segoe_px(), false, l.mixer_at, sv::MIXER, so::LINK, false, clip);
    if s.mixer_hot {
        fill(&mut fb, Rect::new(l.mixer.x, l.underline_y, l.mixer.w, 1), scale, so::LINK, clip);
    }
    if l.edge == 1 {
        frame_line(&mut fb, Rect::new(0, 0, l.width, l.height), scale, so::FRAME);
    }
    window(l.width, l.height, scale, fb, behind)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_master_has_its_frames() {
        for (m, frames) in [(DEVICE_BOX, 2), (MUTE_BOX, 2), (THUMB, 3), (WEDGE, 1), (SPEAKER, 1), (MUTED, 1)] {
            assert_eq!(m.pic.bytes().len() as i32, m.w * m.h * 4 * frames, "{}", m.key);
        }
    }

    /// At every quarter size the flyout is its layout times the size, the channel's middle light,
    /// the meter green at its foot while a sound plays at full volume.
    #[test]
    fn the_flyout_is_its_layout_times_the_size() {
        let l = sv::layout(crate::seven::Dpi::P100, 1);
        for q in 5..=16 {
            let s = Scale::from_quarters(q);
            // (the thumb at the top, the meter in the bottom third)
            let state = State { level: 1.0, peak: 0.3, ..State::default() };
            let (pic, shares) = paint(&l, &state, s, Letters::Smooth, None);
            assert_eq!((pic.width, pic.height), (s.len(l.width), s.len(l.height)));
            assert!(shares.iter().all(|&a| a == 255));
            let ch = s.rect(l.channel);
            let foot = pic.get(ch.x + ch.w / 2, ch.bottom() - s.len(2));
            assert!((foot >> 8) & 255 > (foot >> 16) & 255, "q {q}: green near the foot, {foot:08X}");
            assert_eq!(pic.get(ch.x + ch.w / 2, ch.y + ch.h / 2) & 0xFF_FFFF, 0xE7EAEA, "q {q}: the channel's inside");
        }
    }

    #[test]
    fn the_device_comes_from_its_natives() {
        for n in [32, 40, 44, 64, 80, 128] {
            let (icon, fits) = from_natives(&DEVICE, n);
            assert_eq!((icon.width == n, fits), (n <= 64, n <= 64), "{n}");
        }
    }
}
