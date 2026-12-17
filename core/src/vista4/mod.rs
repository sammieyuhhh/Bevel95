//! The Vista style above size 1 drawn sharp from its masters (2026-12-15), as the 7 style is
//! (`seven4`): the masters are Bevel95's own, drawn new for Bevel95 from Windows Vista Basic's 100%
//! pictures (`art` keys `vista4/...`, four times their 1x picture, the orb eight times), kept in the
//! shared art file. At every size the Vista style keeps its 100% layout, times the size; each part
//! is drawn from its master straight into its final rectangle, both edges of every slice put on the
//! screen's pixels first. The tools are the 7 style's (`seven4`: the premultiplied sampler, the
//! nine-slice, the orb's limited Lanczos 3, the store of made pictures, the letters at the size),
//! shared, not copied; what Vista draws is its own:
//! - [`bar`]: the taskbar and the orb, with the rows of the orb above the bar for its own window
//!   (`orb_cap.rs`), both from one sample so the two meet without a seam;
//! - [`menu`]: the Start menu.
//!
//! Vista's popup menus, its group list and its tooltips are `seven4::popup`'s, from Vista's own
//! masters (its `Recorded::Vista*`). Where Vista's 100% picture is byte for byte Windows 7's (the
//! popup's border, face, gutter, check, arrow and window commands; the scroll bar; the search box,
//! All Programs' and Back's arrows) the 7 style's masters are drawn: the same pictures.
//!
//! Nothing here runs at size 1 or with `vista_drawn = exact`: the platform enlarges the 1x picture
//! then, as before.

pub mod bar;
pub mod menu;

use crate::fb::Icon;

/// One of Vista's own notification pictures (`vista4/tray-*`), drawn at `side` square from its
/// 64-pixel master (shrunk by area, grown smoothly), as a straight-alpha picture: the speaker by
/// the volume (`muted`, else 0, a third, two thirds, more: Windows 7's thresholds kept), the network
/// by its state, the battery by its cell.
pub fn tray_picture(which: TrayPicture, side: i32) -> Icon {
    let (pic, frames, frame, horizontal) = match which {
        TrayPicture::Speaker(i) => (SPEAKERS[i.min(5)], 1, 0, false),
        TrayPicture::NetworkOff => (NET_OFF, 1, 0, false),
        TrayPicture::NetworkLocal => (NET_LOCAL, 4, 0, false),
        TrayPicture::NetworkInternet => (NET_INTERNET, 4, 0, false),
        TrayPicture::NetworkLimited => (NET_LIMITED, 4, 0, false),
        TrayPicture::Battery(cell) => (BATTERY, 43, cell.min(42), true),
    };
    let (stride, part) = if horizontal {
        (64 * frames, crate::fb::Rect::new(64 * frame, 0, 64, 64))
    } else {
        (64, crate::fb::Rect::new(0, 64 * frame, 64, 64))
    };
    let side = side.max(1);
    let pm = crate::seven4::sample(pic.bytes(), stride, part, side, side);
    straight(&pm)
}

/// A premultiplied picture as a straight-alpha one (an `Icon`, as the bar's pictures are).
pub fn straight(pm: &crate::seven4::Pm) -> Icon {
    let pixels = pm
        .px
        .iter()
        .map(|&p| {
            let a = p >> 24;
            if a == 0 {
                return 0;
            }
            let c = |s: u32| ((((p >> s) & 255) * 255 + a / 2) / a).min(255);
            a << 24 | c(16) << 16 | c(8) << 8 | c(0)
        })
        .collect();
    Icon { width: pm.w, height: pm.h, pixels }
}

/// Which of Vista's own notification pictures (`tray_picture`).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum TrayPicture {
    /// 0 none (volume 0), 1..3 by the level, 4 muted, 5 unavailable.
    Speaker(usize),
    NetworkOff,
    NetworkLocal,
    NetworkInternet,
    NetworkLimited,
    /// The battery's cell (the delivery's README: 0..9 by the level, 19..28 on the mains, 29 and 31
    /// inactive).
    Battery(i32),
}

impl TrayPicture {
    /// The speaker for the volume (0..1) and `muted`, by the 7 style's thresholds
    /// (`style_pictures::seven_speaker_index`: none, a third, two thirds, more, muted).
    pub fn speaker(volume: f32, muted: bool) -> TrayPicture {
        TrayPicture::Speaker(crate::style_pictures::seven_speaker_index(volume, muted))
    }

    /// The network: Vista's two monitors while connected (its idle frame; the globe only with known
    /// Internet connectivity, which Bevel95 does not read), the red cross when not.
    pub fn network(n: &crate::status::Network) -> TrayPicture {
        if n.connected { TrayPicture::NetworkLocal } else { TrayPicture::NetworkOff }
    }

    /// The battery's cell and the warning drawn over it (the delivery's mapping: L = round(9 x
    /// percent / 100); L on the battery, 19 + L on the mains; with a warning (the 7 style's
    /// thresholds: 10% low, 5% critical) 10 + min(L, 5) with 16 or 17 over it; 29 or 31 without a
    /// reading).
    pub fn battery(p: &crate::status::Power) -> (TrayPicture, Option<TrayPicture>) {
        let mains = p.on_ac == Some(true);
        match p.percent.map(|v| u32::from(v.min(100))) {
            None => (TrayPicture::Battery(if mains { 31 } else { 29 }), None),
            Some(v) => {
                let l = ((9 * v + 50) / 100) as i32;
                match (mains, v) {
                    (true, _) => (TrayPicture::Battery(19 + l), None),
                    (false, v) if v <= 5 => (TrayPicture::Battery(10 + l.min(5)), Some(TrayPicture::Battery(17))),
                    (false, v) if v <= 10 => (TrayPicture::Battery(10 + l.min(5)), Some(TrayPicture::Battery(16))),
                    (false, _) => (TrayPicture::Battery(l), None),
                }
            }
        }
    }
}

/// Vista's battery at `side` square (`TrayPicture::battery`, the warning laid over its cell).
pub fn battery_picture(p: &crate::status::Power, side: i32) -> Icon {
    let (cell, over) = TrayPicture::battery(p);
    let mut icon = tray_picture(cell, side);
    if let Some(o) = over {
        let top = tray_picture(o, side);
        for (d, &s) in icon.pixels.iter_mut().zip(&top.pixels) {
            *d = crate::style_pictures::over_straight(*d, s);
        }
    }
    icon
}

const fn tray_pic(key: &'static str, frames: usize) -> crate::art::Pic {
    // (`pic_exactly` wants its size as a constant: the four sizes the pictures have)
    match frames {
        1 => crate::art::pic_exactly::<{ 64 * 64 * 4 }>(key, crate::art::Look::Vista),
        4 => crate::art::pic_exactly::<{ 64 * 64 * 4 * 4 }>(key, crate::art::Look::Vista),
        _ => crate::art::pic_exactly::<{ 64 * 64 * 4 * 43 }>(key, crate::art::Look::Vista),
    }
}

const SPEAKERS: [crate::art::Pic; 6] = [
    tray_pic("vista4/tray-speaker-0-16", 1),
    tray_pic("vista4/tray-speaker-1-16", 1),
    tray_pic("vista4/tray-speaker-2-16", 1),
    tray_pic("vista4/tray-speaker-3-16", 1),
    tray_pic("vista4/tray-speaker-muted-16", 1),
    tray_pic("vista4/tray-speaker-unavailable-16", 1),
];
const NET_OFF: crate::art::Pic = tray_pic("vista4/tray-net-off", 1);
const NET_LOCAL: crate::art::Pic = tray_pic("vista4/tray-net-local", 4);
const NET_INTERNET: crate::art::Pic = tray_pic("vista4/tray-net-internet", 4);
const NET_LIMITED: crate::art::Pic = tray_pic("vista4/tray-net-limited", 4);
const BATTERY: crate::art::Pic = tray_pic("vista4/tray-battery-16", 43);

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_tray_pictures_come_at_the_size_asked() {
        for side in [20, 24, 32, 64] {
            for which in [TrayPicture::Speaker(2), TrayPicture::NetworkInternet, TrayPicture::Battery(5)] {
                let p = tray_picture(which, side);
                assert_eq!((p.width, p.height), (side, side));
                assert!(p.pixels.iter().any(|&c| c >> 24 == 255), "{which:?} at {side}: something opaque");
            }
        }
    }

    #[test]
    fn the_speaker_and_battery_follow_their_readings() {
        assert_eq!(TrayPicture::speaker(0.5, true), TrayPicture::Speaker(4));
        let s = |v: f32| TrayPicture::speaker(v, false);
        assert_eq!(
            (s(0.0), s(0.2), s(0.6), s(0.9)),
            (TrayPicture::Speaker(0), TrayPicture::Speaker(1), TrayPicture::Speaker(2), TrayPicture::Speaker(3))
        );
        let p = |percent: Option<u8>, ac: bool| crate::status::Power {
            battery: true,
            on_ac: Some(ac),
            percent,
            ..Default::default()
        };
        assert_eq!(TrayPicture::battery(&p(Some(100), false)), (TrayPicture::Battery(9), None));
        assert_eq!(TrayPicture::battery(&p(Some(0), true)), (TrayPicture::Battery(19), None));
        assert_eq!(
            TrayPicture::battery(&p(Some(8), false)),
            (TrayPicture::Battery(11), Some(TrayPicture::Battery(16)))
        );
        assert_eq!(
            TrayPicture::battery(&p(Some(3), false)),
            (TrayPicture::Battery(10), Some(TrayPicture::Battery(17)))
        );
        assert_eq!(TrayPicture::battery(&p(None, false)), (TrayPicture::Battery(29), None));
        let net = |connected: bool| crate::status::Network { connected, ..Default::default() };
        assert_eq!(
            (TrayPicture::network(&net(true)), TrayPicture::network(&net(false))),
            (TrayPicture::NetworkLocal, TrayPicture::NetworkOff)
        );
    }
}
