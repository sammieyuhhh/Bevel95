//! Windows 7's network flyout above size 1, drawn sharp (stage 6, 2026-12-15): its 100% layout
//! (`seven::network::layout` at 100%) times the size, inside DWM's frame from the new material under
//! Aero (`frame`), the Basic one-pixel frame a pixel times the size otherwise.
//!
//! From the masters (the hand-off's `flyouts` and `network-symbols`): the refresh symbol and its hot
//! and pressed buttons (each with its symbol, the pressed one's moved), the list's highlights (hot,
//! selected, selected and hot; their 3-pixel edges kept), the expando buttons (folded and unfolded,
//! normal, hot, pressed), the check boxes, the Connect button (normal, hot, pressed), the signal
//! pictures (secured and open, 0 to 5 bars). Drawn at the final size: the face, the link band, the
//! adapter's line, the letters by `seven_letters` (a connected network's name in Segoe UI Bold), the
//! links' lines. Not in the art: the networks' kinds' pictures (pnidui.dll's home, work, public):
//! from their native 32 and 48 at the final size.

use super::bar::Letters;
use super::flyout::{frame_line, framed_window, paint_band};
use super::frame::Behind;
use super::menu::{Limit, Master, fill, framed, letters, letters_bold, letters_bold_within, letters_within, master, put};
use super::volume::native_in;
use crate::art::{Look, Pic};
use crate::fb::{Framebuffer, Rect};
use crate::scale::Scale;
use crate::seven::Press;
use crate::seven::network::{self as sn, Connected, InRange, Kind, NetworkLayout, State, WifiLayout};
use crate::seven::overflow as so;
use crate::text::Font;

const ZERO: super::Margins = (0, 0, 0, 0);

const REFRESH: Master = master!("seven4/net-refresh-16", 64, 64, 1);
const REFRESH_BOX: Master = master!("seven4/net-refresh-box-96", 96, 96, 2);
const ITEM: [Master; 3] = [master!("seven4/wifi-item-2", 28, 296, 1), master!("seven4/wifi-item-3", 28, 296, 1), master!("seven4/wifi-item-6", 28, 296, 1)];
/// Folded (LISTVIEW 8) and unfolded (9), each normal, hot, pressed.
const EXPANDO: [[Master; 3]; 2] = [
    [master!("seven4/wifi-expando-8-1-15", 60, 60, 1), master!("seven4/wifi-expando-8-2-15", 60, 60, 1), master!("seven4/wifi-expando-8-3-15", 60, 60, 1)],
    [master!("seven4/wifi-expando-15", 60, 60, 1), master!("seven4/wifi-expando-9-2-15", 60, 60, 1), master!("seven4/wifi-expando-9-3-15", 60, 60, 1)],
];
/// Unchecked normal, hot, pressed; checked normal, hot, pressed.
const CHECK: [Master; 6] = [
    master!("seven4/wifi-check-1-13", 52, 52, 1),
    master!("seven4/wifi-check-2-13", 52, 52, 1),
    master!("seven4/wifi-check-3-13", 52, 52, 1),
    master!("seven4/wifi-check-5-13", 52, 52, 1),
    master!("seven4/wifi-check-6-13", 52, 52, 1),
    master!("seven4/wifi-check-7-13", 52, 52, 1),
];
/// Hot, pressed, normal (the 1x painting's order).
const BUTTON: [Master; 3] = [master!("seven4/wifi-button-2-96", 276, 92, 1), master!("seven4/wifi-button-3-96", 276, 92, 1), master!("seven4/wifi-button-5-96", 276, 92, 1)];
/// Secured, then open (its shield in), 0 to 5 bars.
const SIGNAL: [[Master; 6]; 2] = [
    [
        master!("seven4/wifi-signal-0-24", 96, 96, 1),
        master!("seven4/wifi-signal-1-24", 96, 96, 1),
        master!("seven4/wifi-signal-2-24", 96, 96, 1),
        master!("seven4/wifi-signal-3-24", 96, 96, 1),
        master!("seven4/wifi-signal-4-24", 96, 96, 1),
        master!("seven4/wifi-signal-5-24", 96, 96, 1),
    ],
    [
        master!("seven4/wifi-signal-open-0-24", 96, 96, 1),
        master!("seven4/wifi-signal-open-1-24", 96, 96, 1),
        master!("seven4/wifi-signal-open-2-24", 96, 96, 1),
        master!("seven4/wifi-signal-open-3-24", 96, 96, 1),
        master!("seven4/wifi-signal-open-4-24", 96, 96, 1),
        master!("seven4/wifi-signal-open-5-24", 96, 96, 1),
    ],
];
/// The kinds' pictures at their native sizes (not in the art).
const HOME: [(i32, Pic); 2] = [
    (32, crate::art::pic_exactly::<{ 32 * 32 * 4 }>("seven/net-home-32", Look::Win7)),
    (48, crate::art::pic_exactly::<{ 48 * 48 * 4 }>("seven/net-home-48", Look::Win7)),
];
const WORK: [(i32, Pic); 2] = [
    (32, crate::art::pic_exactly::<{ 32 * 32 * 4 }>("seven/net-work-32", Look::Win7)),
    (48, crate::art::pic_exactly::<{ 48 * 48 * 4 }>("seven/net-work-48", Look::Win7)),
];
const PUBLIC: [(i32, Pic); 2] = [
    (32, crate::art::pic_exactly::<{ 32 * 32 * 4 }>("seven/net-public-32", Look::Win7)),
    (48, crate::art::pic_exactly::<{ 48 * 48 * 4 }>("seven/net-public-48", Look::Win7)),
];

/// The letters of a line whose ink the 1x painting puts at (x, y) as `measured`'s (`draw_from_ink`).
#[allow(clippy::too_many_arguments)]
fn from_ink(fb: &mut Framebuffer, scale: Scale, how: Letters, font: &Font, px: i32, (x, y): (i32, i32), measured: &str, text: &str, color: u32, bold: bool) {
    let (dx, dy) = so::ink_offset(font, measured);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    if bold {
        letters_bold(fb, scale, how, font, px, (x - dx, y - dy), text, color, clip);
    } else {
        letters(fb, scale, how, font, px, false, (x - dx, y - dy), text, color, false, clip);
    }
}

/// The network flyout at `scale` (above 1) for its 100% layout `l`: the networks connected, the
/// Wi-Fi networks in range and what it shows (`s`); the picture over black and its shares, as large
/// as its window (with DWM's shadow round it when `behind` is given).
pub fn paint(l: &NetworkLayout, networks: &[Connected], wifi: &[InRange], s: &State, scale: Scale, how: Letters, behind: Option<Behind<'_>>) -> (Framebuffer, Vec<u8>) {
    let e = l.edge;
    let mut fb = Framebuffer::new(scale.len(l.width), scale.len(l.height), so::FACE);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    paint_band(&mut fb, l.band, scale);
    let font = l.dpi.letters(false);
    let bold = crate::text::segoe_bold(l.dpi.segoe_px());
    let px = l.dpi.segoe_px();
    let header = if networks.is_empty() { sn::NOT_CONNECTED } else { sn::HEADER };
    from_ink(&mut fb, scale, how, font, px, (e + sn::HEADER_INK.0, e + sn::HEADER_INK.1), sn::HEADER, header, sn::INK, false);
    if networks.is_empty() {
        let line = if wifi.is_empty() { sn::NONE_AVAILABLE } else { sn::AVAILABLE };
        let (x, y) = sn::ACCESS_INK;
        from_ink(&mut fb, scale, how, font, px, (e + x, e + sn::LIST_TOP + y), "Internet access", line, sn::INK, false);
    }
    if let Some(w) = l.wifi {
        paint_wifi(&mut fb, l, &w, wifi, s, scale, how);
    }
    // The refresh button: its symbol on the face, the whole hot or pressed button over it.
    let r = l.refresh;
    put(&mut fb, REFRESH, 0, ZERO, Rect::new(r.x + 4, r.y + 4, 16, 16), scale, clip);
    let (press, lit) = s.refresh;
    if press != Press::Normal {
        let (x, y, pic) = framed(REFRESH_BOX, i32::from(press == Press::Pressed), ZERO, r, scale);
        super::lay(&mut fb, &pic, x, y, lit, clip);
    }
    // The networks.
    for (k, n) in networks.iter().enumerate() {
        let top = e + sn::LIST_TOP + sn::PITCH * k as i32;
        let natives: &[(i32, Pic)] = match n.kind {
            Kind::Home => &HOME,
            // PROVISIONAL: a domain network as a work one (as at 1x).
            Kind::Work | Kind::Domain => &WORK,
            Kind::Public => &PUBLIC,
        };
        let side = 32;
        native_in(&mut fb, natives, scale.rect(Rect::new(e + sn::PICTURE_AT.0, top + sn::PICTURE_AT.1, side, side)));
        let (nx, ny) = sn::NAME_INK;
        from_ink(&mut fb, scale, how, bold, px, (e + nx, top + ny), "Network", &n.name, sn::INK, true);
        let (ax, ay) = sn::ACCESS_INK;
        from_ink(&mut fb, scale, how, font, px, (e + ax, top + ay), "Internet access", n.access.words(), sn::INK, false);
    }
    // The link, underlined under the pointer.
    letters(&mut fb, scale, how, font, px, false, l.link_at, sn::LINK, so::LINK, false, clip);
    if s.link_hot {
        fill(&mut fb, l.underline, scale, so::LINK, clip);
    }
    if e == 1 {
        frame_line(&mut fb, Rect::new(0, 0, l.width, l.height), scale, so::FRAME);
    }
    framed_window(l.width, l.height, scale, fb, behind)
}

/// The Wi-Fi list at the size: the adapter's entry, its networks, the selected one opened.
fn paint_wifi(fb: &mut Framebuffer, l: &NetworkLayout, w: &WifiLayout, wifi: &[InRange], s: &State, scale: Scale, how: Letters) {
    let (e, face_w) = (l.edge, sn::FACE_W);
    let clip = Rect::new(0, 0, fb.width, fb.height);
    let font = l.dpi.letters(false);
    let bold = crate::text::segoe_bold(l.dpi.segoe_px());
    let px = l.dpi.segoe_px();
    let rp = sn::rp;
    fill(fb, Rect::new(e, w.top, face_w, rp(1)), scale, sn::ADAPTER_LINE, clip);
    let tile = w.top + rp(1);
    let press = match s.adapter {
        Press::Normal => 0,
        Press::Hot => 1,
        Press::Pressed => 2,
    };
    if press > 0 {
        put(fb, ITEM[if press == 1 { 0 } else { 2 }], 0, (3, 3, 3, 3), w.header, scale, clip);
    }
    let ex = sn::EXPANDO;
    let expando_x = e + face_w - rp(8) - ex;
    let name_x = e + rp(8) + rp(3);
    letters(fb, scale, how, font, px, false, (name_x, tile + rp(8)), &sn::ellipsized(font, sn::ADAPTER, expando_x - name_x), sn::ADAPTER_INK, false, clip);
    put(fb, EXPANDO[usize::from(!w.folded)][press], 0, ZERO, Rect::new(expando_x, tile + rp(8) + (font.height.max(ex) - ex) / 2, ex, ex), scale, clip);
    if let Some(r) = w.turn_on {
        let (why, link) = if w.denied { (sn::DENIED, sn::OPEN_LIST) } else { (sn::TURNED_OFF, sn::TURN_ON) };
        letters(fb, scale, how, font, px, false, (r.x, r.y - font.height - rp(4)), why, sn::INK, false, clip);
        letters(fb, scale, how, font, px, false, (r.x, r.y), link, so::LINK, false, clip);
        if s.turn_on_hot {
            fill(fb, Rect::new(r.x, r.y + font.height - 1, r.w, 1), scale, so::LINK, clip);
        }
    }
    let signal = sn::SIGNAL;
    let line = (rp(4) + font.height).max(signal);
    let content = rp(24).max(line);
    for (k, n) in wifi.iter().enumerate().skip(w.first).take(w.shown) {
        let r = sn::wifi_row(l, w, k);
        let selected = w.selected == Some(k);
        let hot = s.wifi_hot == Some(k);
        let item = match (selected, hot) {
            (true, true) => Some(2),
            (true, false) => Some(1),
            (false, true) => Some(0),
            (false, false) => None,
        };
        if let Some(item) = item {
            put(fb, ITEM[item], 0, (3, 3, 3, 3), r, scale, clip);
        }
        let icon_y = r.y + rp(3) + (content - line) / 2;
        let gap = rp(10) + signal + rp(6);
        put(fb, SIGNAL[usize::from(!n.secured)][usize::from(n.bars.min(5))], 0, ZERO, Rect::new(e + face_w - rp(10) - signal, icon_y, signal, signal), scale, clip);
        let status_w = if n.connected { font.measure(sn::CONNECTED) } else { 0 };
        if n.connected {
            letters(fb, scale, how, font, px, false, (e + face_w - gap - status_w, icon_y + rp(4)), sn::CONNECTED, sn::INK, false, clip);
        }
        let face = if n.connected { bold } else { font };
        let name_x = e + rp(8);
        let room = e + face_w - gap - status_w - rp(6) - name_x;
        let name = sn::ellipsized(face, &n.name, room);
        let cell = (name_x, r.y + rp(3) + (rp(24) - face.height) / 2);
        // The name measured and cut at the final size before the status and the signal (an outside
        // review of 2026-12-16: the bold name that fits at 1x ran over "Connected" at 2).
        let limit = Limit { right: name_x + room, whole: Some(&n.name), from_start: false };
        if n.connected {
            letters_bold_within(fb, scale, how, face, px, cell, &name, so::LINK, clip, limit);
        } else {
            letters_within(fb, scale, how, face, px, false, cell, &name, so::LINK, false, clip, limit);
        }
        if !selected {
            continue;
        }
        if !n.connected {
            let a = w.auto;
            let ck = sn::CHECK;
            let look = 3 * usize::from(s.auto) + match s.auto_press {
                Press::Normal => 0,
                Press::Hot => 1,
                Press::Pressed => 2,
            };
            put(fb, CHECK[look], 0, ZERO, Rect::new(a.x, a.y + (a.h - ck) / 2, ck, ck), scale, clip);
            letters(fb, scale, how, font, px, false, (a.x + ck + rp(3), a.y + (a.h - font.height) / 2), sn::AUTO, sn::INK, false, clip);
        }
        let b = w.button;
        let look = match s.button {
            Press::Hot => 0,
            Press::Pressed => 1,
            Press::Normal => 2,
        };
        put(fb, BUTTON[look], 0, (3, 3, 3, 3), b, scale, clip);
        let label = if n.connected { sn::DISCONNECT } else { sn::CONNECT };
        letters(fb, scale, how, font, px, false, (b.x + (b.w - font.measure(label)) / 2, b.y + rp(4)), label, sn::INK, false, clip);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::seven::network::{Access, WifiList};

    #[test]
    fn every_master_has_its_frames() {
        let all = [REFRESH, ITEM[0], ITEM[1], ITEM[2], BUTTON[0], BUTTON[1], BUTTON[2]].into_iter().chain(EXPANDO.into_iter().flatten()).chain(CHECK).chain(SIGNAL.into_iter().flatten());
        for m in all {
            assert_eq!(m.pic.bytes().len() as i32, m.w * m.h * 4, "{}", m.key);
        }
        assert_eq!(REFRESH_BOX.pic.bytes().len() as i32, 96 * 96 * 4 * 2);
    }

    /// At every quarter size with a connected network and a Wi-Fi list (made-up names), one network
    /// selected: the flyout is its layout times the size.
    #[test]
    fn the_flyout_is_its_layout_times_the_size() {
        let networks = [Connected { name: "Home".into(), kind: Kind::Home, access: Access::Internet }];
        let wifi = [InRange { name: "Home".into(), bars: 5, secured: true, connected: true }, InRange { name: "Cafe".into(), bars: 2, secured: false, connected: false }];
        let list = WifiList { networks: &wifi, selected: Some(1), ..WifiList::default() };
        let l = sn::layout(crate::seven::Dpi::P100, 1, 1, Some(list), i32::MAX);
        for q in 5..=16 {
            let s = Scale::from_quarters(q);
            let (pic, shares) = paint(&l, &networks, &wifi, &State { wifi_hot: Some(0), ..State::default() }, s, Letters::Smooth, None);
            assert_eq!((pic.width, pic.height), (s.len(l.width), s.len(l.height)), "q {q}");
            assert!(shares.iter().all(|&a| a == 255));
            assert_eq!(pic.get(0, 0) & 0xFF_FFFF, so::FRAME & 0xFF_FFFF);
        }
    }
}
