//! Per-window software pictures. Storage can be reused for a full repaint even when
//! the previous contents cannot be used for a partial one.
use super::{Framebuffer, Host, Hosted, Metric, RECT, Scale, perf, scrub};
use bevel_core::fb::Rect;
use bevel_core::kit::Form;
use bevel_core::luna;

/// Kept between paints only while the window is shown: minimized (WM_SIZE SIZE_MINIMIZED)
/// or hidden (WM_SHOWWINDOW false) it gives every picture back (`Host::release_pictures`),
/// and the next paint allocates again. A window holding a secret keeps none at all.
/// Nothing frees them on a timer: an idle window runs nothing.
#[derive(Default)]
pub(super) struct Buffers {
    pub(super) logical: Framebuffer,
    pub(super) scaled: Framebuffer,
    pub(super) expanded: Framebuffer,
    list: Framebuffer,
    /// Only a complete, plain form can serve as the base for paint_part.
    pub(super) valid: bool,
    secret: bool,
    /// A layered window in Aero's frame, as last presented whole: what of its frame shows the glass
    /// alone (`kit_corners::Band`), remade alone from a new glass while the window moves (`refill`).
    pub(super) band: Option<bevel_core::kit_corners::Band>,
}

#[cfg(test)]
impl Buffers {
    /// Every picture's reserved pixels together.
    pub(super) fn held(&self) -> usize {
        [&self.logical, &self.scaled, &self.expanded, &self.list].iter().map(|fb| fb.pixels.capacity()).sum()
    }
}

impl Drop for Buffers {
    fn drop(&mut self) {
        if self.secret {
            for picture in [&mut self.logical, &mut self.scaled, &mut self.expanded, &mut self.list] {
                scrub(picture);
            }
        }
    }
}

/// The parts a window's painting noted for the masters (`luna::parts`); for a window that holds a
/// secret, what each was laid over is wiped when they go.
struct Noted {
    ops: Vec<luna::Op>,
    secret: bool,
}

impl Drop for Noted {
    fn drop(&mut self) {
        if self.secret {
            for op in &mut self.ops {
                scrub(&mut op.under);
            }
        }
    }
}

/// What takes a layered window's whole picture and each pixel's share (`Host::paint_layered`).
type Present<'a> = dyn FnMut(&Framebuffer, &[u8]) + 'a;

fn whole(fb: &Framebuffer) -> Rect {
    Rect::new(0, 0, fb.width, fb.height)
}

/// A restored window should not keep a maximized picture indefinitely. Leave room
/// for ordinary resizing and always compare with the window, never the update clip.
fn release_excess(fb: &mut Framebuffer, w: i32, h: i32) {
    let pixels = (w as usize).saturating_mul(h as usize);
    if fb.pixels.capacity() > pixels.saturating_mul(4).max(256 * 1024) {
        *fb = Framebuffer::default();
    }
}

/// At native size even a clipped presentation reads the original picture directly.
/// Fractional clips use the same absolute source coordinates as a full enlargement.
fn present_part(
    scale: Scale,
    fb: &Framebuffer,
    out: &mut Framebuffer,
    r: Rect,
    show: &mut impl FnMut(&Framebuffer, Rect, i32, i32),
) {
    if scale.whole_number() == Some(1) {
        show(fb, r, r.x, r.y);
    } else {
        scale.enlarge_part_into(fb, r, out);
        show(out, whole(out), r.x, r.y);
    }
}

impl<H: Hosted> Host<H> {
    /// Gives back the window's pictures (1x, enlarged, the expanded window and the list) while
    /// nothing of it is shown. Parts waiting for the kept picture go too: the next paint is whole.
    pub(super) fn release_pictures(&mut self) {
        self.buffers = Buffers::default();
        self.parts.get_mut().clear();
        // (and the picture kept for a moving window's glass: the next presentation is whole)
        super::drop_surface(self.hwnd);
    }

    /// The painter owns the pictures until the final transfer. No borrow of the window
    /// list or of a retained picture spans a display call.
    pub(super) fn paint(&mut self, exact: bool, clip: RECT, mut show: impl FnMut(&Framebuffer, Rect, i32, i32)) {
        let mut buffers = std::mem::take(&mut self.buffers);
        buffers.secret = H::holds_secret();
        let mut paint = Some(perf::timer(Metric::Paint));
        if !self.uses_parts.get() || !self.paint_parts(&mut buffers, exact, &mut paint, &mut show) {
            self.parts.get_mut().clear();
            self.paint_full(&mut buffers, paint, clip, &mut show, None);
        }
        if !buffers.secret {
            self.buffers = buffers;
        }
        // Otherwise Drop wipes every picture, including the list and expanded window.
    }

    /// The whole picture of a window shown as a layered window (`Host::layered`: Windows 7's and
    /// Vista's frame above size 1 drawn from the masters, `kit_corners`), premultiplied as
    /// `UpdateLayeredWindow` takes it, with its size: its round corners the frame master's own, each
    /// pixel's share in its alpha (see-through round the corners and wherever the window is wider for
    /// an open list). None when nothing was drawn.
    pub(super) fn paint_layered(&mut self) -> Option<(Vec<u32>, i32, i32)> {
        let mut buffers = std::mem::take(&mut self.buffers);
        buffers.secret = H::holds_secret();
        self.parts.get_mut().clear();
        let paint = Some(perf::timer(Metric::Paint));
        let everything = RECT { left: 0, top: 0, right: i32::MAX, bottom: i32::MAX };
        let mut out = None;
        let mut present = |big: &Framebuffer, shares: &[u8]| out = Some((bevel_core::fb::premultiplied(big, shares), big.width, big.height));
        self.paint_full(&mut buffers, paint, everything, &mut |_, _, _, _| {}, Some(&mut present));
        if !buffers.secret {
            self.buffers = buffers;
        }
        out
    }

    fn paint_parts(
        &self,
        buffers: &mut Buffers,
        exact: bool,
        paint: &mut Option<perf::Timer>,
        show: &mut impl FnMut(&Framebuffer, Rect, i32, i32),
    ) -> bool {
        let form = self.hosted.form();
        let fb = &mut buffers.logical;
        if !exact || !buffers.valid || (fb.width, fb.height) != form.size() || !self.plain() {
            return false;
        }
        let mut parts = self.parts.borrow_mut();
        if parts.is_empty() {
            return false;
        }
        // A failed part falls back to a cleared full picture before any part is shown.
        let vista = bevel_core::theme::is_vista_dress(self.look.theme);
        for &r in parts.iter() {
            if !bevel_core::aero_controls::dressed(vista, || form.paint_part(fb, self.look.theme, &self.look.fonts(), r)) {
                return false;
            }
        }
        drop(paint.take());
        let _present = perf::timer(Metric::Present);
        for r in parts.drain(..).filter_map(|r| self.screen_part(r)) {
            present_part(self.look.scale, fb, &mut buffers.scaled, r, show);
        }
        true
    }

    fn paint_full(
        &self,
        buffers: &mut Buffers,
        paint: Option<perf::Timer>,
        clip: RECT,
        show: &mut impl FnMut(&Framebuffer, Rect, i32, i32),
        layered: Option<&mut Present<'_>>,
    ) {
        buffers.valid = false;
        buffers.band = None;
        let form = self.hosted.form();
        let (w, h) = form.size();
        let s = self.look.scale;
        let q = s.quarters();
        let factor = if self.luna && q > 4 && q % 4 == 0 { q / 4 } else { 1 };
        // XP's frame and parts in XP's upscaled way; the 7 skin's (Windows 7's dialog look,
        // `aero_controls`) in the 7 style's upscaled way (stage 8 of the 7 style from its masters).
        // (Vista's dress, `VISTA_DIALOGS`, by the Vista style's own choice, `vista_drawn`.)
        let vista = bevel_core::theme::is_vista_dress(self.look.theme);
        let upscaled = if vista { bevel_core::aero_controls::vista_upscaled() } else { bevel_core::aero_controls::upscaled() };
        let seven = self.look.theme.colors.aero && q > 4 && upscaled;
        let masters = (self.luna && q > 4 && luna::upscaled()) || seven;
        let secret = buffers.secret;
        let fb = &mut buffers.logical;
        release_excess(fb, w, h);
        release_excess(&mut buffers.scaled, s.len(self.extent.0), s.len(self.extent.1));
        if self.luna {
            // Leave room for the caption before painting so even the first frame
            // can be extended in place without reallocating the painted pixels.
            fb.pixels.clear();
            // Record::taller adds one more row for a menu bar.
            fb.pixels.reserve_exact((w * (h + luna::TALLER + 1)) as usize);
        }
        fb.reset(w, h, 0);
        // Under the 7 and Vista dress drawn from the masters with smooth letters, the window's lines of
        // letters are noted rather than drawn at 1x and drawn again at the final size (`kit_letters`).
        let letters_on = seven && bevel_core::aero_controls::smooth_letters(vista);
        // (what Aero's frame notes while it paints: its title, for its glow at the final size)
        bevel_core::aero_controls::take_frame_note();
        // (and, under the 7 and Vista dress from the masters, what opaque parts its painting laid over
        // what it had painted before, an open list: nothing noted before shows in them, `kit_letters::Cover`)
        let ((((((), recs), icons), form_ops), mut letters), covers) = bevel_core::kit_letters::covered(seven, || {
            // (and its small pictures at the final size, `kit_letters::note_picture`: Quick Search's rows)
            bevel_core::kit_letters::record_parts(letters_on, seven, || {
                luna::parts(masters, || {
                    luna::with_icons(factor, || {
                        luna::record(|| {
                            bevel_core::luna_controls::with_hot(self.hot_at, || {
                                bevel_core::aero_controls::dressed(vista, || form.paint(fb, self.look.theme, &self.look.fonts()))
                            })
                        })
                    })
                })
            })
        });
        let mut covers = covers;
        let (ox, mut oy) = self.origin;
        // (a window holding a secret: what each part was laid over is wiped when they go)
        let mut ops = Noted { ops: form_ops.into_iter().map(|op| op.moved(ox, oy)).collect(), secret };
        let ops = &mut ops.ops;
        let mut frame_icons = Vec::new();
        if self.luna {
            let rec = luna::window_frame(recs, (w, h));
            if let Some(rec) = &rec {
                let taller = rec.taller();
                if taller > 0 {
                    let offset = (w * taller) as usize;
                    let len = fb.pixels.len();
                    fb.pixels.resize(len + offset, 0);
                    fb.pixels.copy_within(0..len, offset);
                    fb.pixels[..offset].fill(0);
                    fb.height += taller;
                }
                let (frame_ops, caption) =
                    luna::with_icons(factor, || luna::paint(fb, rec, self.luna_hot, &self.look.regular));
                frame_icons = caption;
                oy -= taller;
                ops.extend(frame_ops.into_iter().map(|op| op.moved(ox, oy)));
            }
            *self.luna_rec.borrow_mut() = rec;
        }

        // Shown as a layered window: the frame from its masters at the final size (`kit_corners`: the
        // round corners, and under Aero the whole frame), the window where it lies in its picture.
        let note = bevel_core::aero_controls::take_frame_note();
        let corners = match (&layered, form.frame_glass()) {
            (Some(_), Some(g)) if seven => bevel_core::kit_corners::of(g, w, h, s, self.origin, self.extent, note.as_ref()),
            _ => Vec::new(),
        };

        // An open list may extend past the form. When it fits, draw it directly
        // on the logical picture. Otherwise the larger window has its own stride.
        let fb = if self.extent != (fb.width, fb.height) || (ox, oy) != (0, 0) {
            release_excess(&mut buffers.expanded, self.extent.0, self.extent.1);
            buffers.expanded.reset(self.extent.0, self.extent.1, 0);
            buffers.expanded.blit(fb, ox, oy);
            &mut buffers.expanded
        } else {
            buffers.expanded = Framebuffer::default();
            fb
        };
        if let Some(d) = form.drop_rect() {
            release_excess(&mut buffers.list, d.w, d.h);
            buffers.list.reset(d.w, d.h, 0);
            let list = &mut buffers.list;
            let ((), list_letters) = bevel_core::kit_letters::record(letters_on, || {
                luna::within((d.x, d.y), None, || {
                    bevel_core::aero_controls::dressed(vista, || form.paint_drop(list, self.look.theme, &self.look.fonts()))
                })
            });
            // (the list is copied over the window after everything its painting noted: a cover)
            if seven {
                covers.push(bevel_core::kit_letters::Cover::after(d, letters.len()));
            }
            letters.extend(list_letters);
            fb.blit(&buffers.list, d.x + ox, d.y + self.origin.1);
        } else {
            buffers.list = Framebuffer::default();
        }
        let letters: Vec<_> = letters.into_iter().map(|op| op.moved(ox, self.origin.1)).collect();
        let covers: Vec<_> = covers.into_iter().map(|c| c.moved(ox, self.origin.1)).collect();

        let overlay = (masters && !ops.is_empty()) || !icons.is_empty() || !frame_icons.is_empty() || !letters.is_empty();
        buffers.valid = self.uses_parts.get() && self.plain() && (fb.width, fb.height) == (w, h) && !overlay;
        drop(paint);
        let _present = perf::timer(Metric::Present);
        let (width, height) = (s.len(fb.width), s.len(fb.height));
        let (x, y) = (clip.left.max(0), clip.top.max(0));
        let (right, bottom) = (clip.right.min(width), clip.bottom.min(height));
        let clip = Rect::new(x, y, right - x, bottom - y);
        let clipped = clip.w > 0 && clip.h > 0 && clip != Rect::new(0, 0, width, height);
        let big = &mut buffers.scaled;
        if layered.is_none() && !overlay && clipped {
            present_part(s, fb, big, clip, show);
            return;
        }
        if layered.is_none() && s.whole_number() == Some(1) {
            show(fb, whole(fb), 0, 0);
            return;
        }
        s.enlarge_into(fb, big);
        // (the corners laid first: the parts laid again over them are laid over the master's corner)
        // (everything laid again at the final size is kept out of the covers noted after it: the frame
        // and every part and line under an open list)
        let total = (fb.width, fb.height);
        let mut known = None;
        if !corners.is_empty() {
            bevel_core::kit_letters::kept_under(big, &covers, s, total, |big| known = Some(bevel_core::kit_corners::lay(big, &corners)));
        }
        if masters && !ops.is_empty() {
            bevel_core::kit_letters::lay_masters_covered(big, fb, ops, &covers, s, secret, known.as_ref());
        }
        if !letters.is_empty() {
            bevel_core::kit_letters::lay_covered(big, &letters, &covers, s, total);
        }
        if !icons.is_empty() {
            luna::lay_icons(big, &icons, factor, (ox, self.origin.1));
        }
        if !frame_icons.is_empty() {
            luna::lay_icons(big, &frame_icons, factor, (ox, oy));
        }
        if let Some(present) = layered {
            // (what a new glass changes alone while the window moves: the frame nothing lies over)
            if !secret && let Some(g) = form.frame_glass() {
                buffers.band = bevel_core::kit_corners::band(g, w, h, s, self.origin, self.extent, note.as_ref(), &corners, big);
            }
            // Opaque over the form and an open list reaching past it (to the picture's last screen
            // pixel where they reach the window's edge), see-through elsewhere, the corners' own shares.
            let (total_w, total_h) = (fb.width, fb.height);
            let reach = |r: Rect| {
                let (x0, y0) = (s.at(r.x), s.at(r.y));
                let x1 = if r.right() >= total_w { big.width } else { s.at(r.right()) };
                let y1 = if r.bottom() >= total_h { big.height } else { s.at(r.bottom()) };
                Rect::new(x0, y0, x1 - x0, y1 - y0)
            };
            let (fx, fy) = self.origin;
            let mut shown = vec![reach(Rect::new(fx, fy, w, h))];
            if let Some(d) = form.drop_rect() {
                shown.push(reach(Rect::new(d.x + fx, d.y + fy, d.w, d.h)));
            }
            let mut shares = bevel_core::kit_corners::shares(big.width, big.height, &shown, &corners);
            // (an open list lies over the frame: opaque over the corners' shares too)
            if let Some(d) = form.drop_rect() {
                let r = reach(Rect::new(d.x + fx, d.y + fy, d.w, d.h));
                for y in r.y.max(0)..r.bottom().min(big.height) {
                    let row = (y * big.width) as usize;
                    shares[row + r.x.max(0) as usize..row + r.right().min(big.width).max(r.x.max(0)) as usize].fill(255);
                }
            }
            present(big, &shares);
            return;
        }
        let source = if clipped { clip } else { whole(big) };
        show(big, source, source.x, source.y);
    }
}
