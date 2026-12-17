//! The look's own mouse pointers for the whole screen while Bevel95 runs (decisions.md, "The look's
//! mouse pointers"): which Windows' pointers a look shows (`Set`), each role's picture enlarged by a
//! whole factor (`picture`), the bytes Windows makes a pointer from (`resource_bytes`, `ani_bytes`),
//! and whether Bevel95 may put them on at all (`decide`: the person's own pointer scheme and
//! Windows' accessibility pointers are respected). The pictures are each Windows' own defaults,
//! cut into `bevel_art` (`art/src/system_pointers.rs`). The Windows side (`platform/win`'s
//! `pointers.rs`) makes the pointers and hands them to Windows; this module has no Windows types.

use crate::art::{self, Look, Pic, Rows};
use crate::theme::{BarStyle, Era};

/// The roles Windows has system pointers for (`SetSystemCursor`'s OCR_ numbers).
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Role {
    Arrow,
    IBeam,
    Wait,
    Cross,
    Up,
    SizeNwse,
    SizeNesw,
    SizeWe,
    SizeNs,
    SizeAll,
    No,
    Hand,
    AppStarting,
    Help,
}

impl Role {
    pub const ALL: [Role; 14] = [
        Role::Arrow,
        Role::IBeam,
        Role::Wait,
        Role::Cross,
        Role::Up,
        Role::SizeNwse,
        Role::SizeNesw,
        Role::SizeWe,
        Role::SizeNs,
        Role::SizeAll,
        Role::No,
        Role::Hand,
        Role::AppStarting,
        Role::Help,
    ];

    /// Windows' number for the role (OCR_NORMAL ... OCR_HELP).
    pub const fn ocr(self) -> u32 {
        match self {
            Role::Arrow => 32512,
            Role::IBeam => 32513,
            Role::Wait => 32514,
            Role::Cross => 32515,
            Role::Up => 32516,
            Role::SizeNwse => 32642,
            Role::SizeNesw => 32643,
            Role::SizeWe => 32644,
            Role::SizeNs => 32645,
            Role::SizeAll => 32646,
            Role::No => 32648,
            Role::Hand => 32649,
            Role::AppStarting => 32650,
            Role::Help => 32651,
        }
    }

    /// Its name in `bevel_art` and in the log.
    pub const fn name(self) -> &'static str {
        match self {
            Role::Arrow => "arrow",
            Role::IBeam => "ibeam",
            Role::Wait => "wait",
            Role::Cross => "cross",
            Role::Up => "up",
            Role::SizeNwse => "size-nwse",
            Role::SizeNesw => "size-nesw",
            Role::SizeWe => "size-we",
            Role::SizeNs => "size-ns",
            Role::SizeAll => "size-all",
            Role::No => "no",
            Role::Hand => "hand",
            Role::AppStarting => "app-starting",
            Role::Help => "help",
        }
    }
}

/// Whose pointers: one of the five Windows.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Set {
    Win95,
    Win98,
    Win2000,
    WinXp,
    Win7,
    /// Windows 3.1's (2026-12-10): VGA.DRV's ten; where it had none (no, hand, the arrow with the
    /// hourglass, the arrow with the question mark) its arrow.
    Win31,
}

impl Set {
    pub const ALL: [Set; 6] = [Set::Win95, Set::Win98, Set::Win2000, Set::WinXp, Set::Win7, Set::Win31];

    pub const fn title(self) -> &'static str {
        match self {
            Set::Win95 => "Windows 95",
            Set::Win98 => "Windows 98",
            Set::Win2000 => "Windows 2000",
            Set::WinXp => "Windows XP",
            Set::Win7 => "Windows 7",
            Set::Win31 => "Windows 3.1",
        }
    }

    const fn look(self) -> Look {
        match self {
            Set::Win95 => Look::Win95,
            Set::Win98 => Look::Win98,
            Set::Win2000 => Look::Win2000,
            Set::WinXp => Look::WinXp,
            Set::Win7 => Look::Win7,
            Set::Win31 => Look::Win31,
        }
    }

    const fn index(self) -> usize {
        self as usize
    }
}

/// The pointers of the look as the person picked it: XP's and 7's under their bar styles, else
/// the classic look's own.
pub const fn set_for(era: Era, style: BarStyle) -> Set {
    match (style, era) {
        (BarStyle::Xp, _) => Set::WinXp,
        // Vista (2026-12-09): 7's set, borrowed (Vista's own pointers not cut from its PC yet).
        (BarStyle::Seven | BarStyle::Vista, _) => Set::Win7,
        (BarStyle::Win31, _) => Set::Win31,
        (BarStyle::Classic, Era::Win95) => Set::Win95,
        (BarStyle::Classic, Era::Win98) => Set::Win98,
        (BarStyle::Classic, Era::Win2000) => Set::Win2000,
    }
}

/// The whole factor a pointer is enlarged by at the size `quarters`/4: the size rounded to the
/// nearest whole number (halfway: the larger), at least 1. Every pixel becomes a block.
pub const fn factor(quarters: i32) -> i32 {
    let f = (quarters + 2) / 4;
    if f < 1 { 1 } else { f }
}

/// A hot spot at `factor`: the middle of its enlarged block (as the kit's drawn pointers,
/// `winkit::pointer`).
pub const fn hot_at(hot: (i32, i32), factor: i32) -> (i32, i32) {
    (hot.0 * factor + factor / 2, hot.1 * factor + factor / 2)
}

/// One pixel of a pointer.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Px {
    Clear,
    /// The screen under it inverted.
    Invert,
    /// A color, 0xAARRGGBB with straight alpha (0xFF000000 black, 0xFFFFFFFF white).
    Argb(u32),
}

/// A pointer as Windows is to show it: its frames (one for a still picture), each `w` x `h`, its
/// hot spot, and for an animation its steps (frame, time in 1/60 s).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Picture {
    pub w: i32,
    pub h: i32,
    pub hot: (i32, i32),
    pub frames: Vec<Vec<Px>>,
    pub steps: Vec<(usize, u32)>,
}

impl Picture {
    pub fn px(&self, frame: usize, x: i32, y: i32) -> Px {
        self.frames[frame][(y * self.w + x) as usize]
    }

    /// Black, white, see-through and inverted only (Windows' one-bit pointers).
    pub fn is_one_bit(&self) -> bool {
        self.frames
            .iter()
            .flatten()
            .all(|p| matches!(p, Px::Clear | Px::Invert | Px::Argb(0xFF00_0000) | Px::Argb(0xFFFF_FFFF)))
    }

    pub fn is_animated(&self) -> bool {
        !self.steps.is_empty()
    }

    /// Each pixel a `factor` x `factor` block, the hot spot in the middle of its block.
    pub fn enlarged(&self, factor: i32) -> Picture {
        let k = factor.max(1);
        if k == 1 {
            return self.clone();
        }
        let (w, h) = (self.w * k, self.h * k);
        let frames = (0..self.frames.len())
            .map(|f| (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| self.px(f, x / k, y / k)).collect())
            .collect();
        Picture { w, h, hot: hot_at(self.hot, k), frames, steps: self.steps.clone() }
    }
}

/// Where a role's picture is kept: rows of one bit (95 to XP, 7's I-beam and cross), or 7's
/// R G B A frames in the shared art file. `hot`: 0xWWHH_XXYY (art/src/system_pointers.rs).
#[derive(Clone, Copy)]
enum Source {
    Rows { rows: &'static Rows, hot: u32 },
    Rgba { pic: Pic, hot: u32, steps: &'static [u32] },
}

/// Windows 7's roles that are its Aero scheme's files (the others are its user32.dll's rows).
const fn is_aero(role: Role) -> bool {
    !matches!(role, Role::IBeam | Role::Cross)
}

const fn hot_name(role: Role, aero: bool) -> &'static str {
    // Spelled out: the lookups run while the core is built, where strings cannot be joined.
    macro_rules! names {
        ($($r:ident => $n:literal),* $(,)?) => {
            match role { $(Role::$r => if aero { concat!("seven/pointer/", $n, "/hot") } else { concat!("pointer/", $n, "/hot") }),* }
        };
    }
    names!(Arrow => "arrow", IBeam => "ibeam", Wait => "wait", Cross => "cross", Up => "up", SizeNwse => "size-nwse",
        SizeNesw => "size-nesw", SizeWe => "size-we", SizeNs => "size-ns", SizeAll => "size-all", No => "no", Hand => "hand",
        AppStarting => "app-starting", Help => "help")
}

const fn pic_name(role: Role, aero: bool) -> &'static str {
    macro_rules! names {
        ($($r:ident => $n:literal),* $(,)?) => {
            match role { $(Role::$r => if aero { concat!("seven/pointer/", $n) } else { concat!("pointer/", $n) }),* }
        };
    }
    names!(Arrow => "arrow", IBeam => "ibeam", Wait => "wait", Cross => "cross", Up => "up", SizeNwse => "size-nwse",
        SizeNesw => "size-nesw", SizeWe => "size-we", SizeNs => "size-ns", SizeAll => "size-all", No => "no", Hand => "hand",
        AppStarting => "app-starting", Help => "help")
}

/// The role's picture in `set`. Windows 95 had no hand: it showed its arrow there (each look stays
/// pure: never another Windows' hand).
const fn source(set: Set, role: Role) -> Source {
    let role = if matches!(set, Set::Win95) && matches!(role, Role::Hand) { Role::Arrow } else { role };
    // Windows 3.1 had none of these four: its arrow.
    let role = if matches!(set, Set::Win31) && matches!(role, Role::No | Role::Hand | Role::AppStarting | Role::Help) {
        Role::Arrow
    } else {
        role
    };
    let look = set.look();
    if matches!(set, Set::Win7) && is_aero(role) {
        let steps: &'static [u32] = match role {
            Role::Wait => art::colors("seven/pointer/wait/steps", Look::Win7),
            Role::AppStarting => art::colors("seven/pointer/app-starting/steps", Look::Win7),
            _ => &[],
        };
        return Source::Rgba {
            pic: art::pic(pic_name(role, true), look),
            hot: art::colors(hot_name(role, true), look)[0],
            steps,
        };
    }
    Source::Rows { rows: art::rows(pic_name(role, false), look), hot: art::colors(hot_name(role, false), look)[0] }
}

/// Every set's every role, looked up while the core is built.
static SOURCES: [[Source; 14]; 6] = {
    let placeholder = Source::Rows { rows: art::rows("pointer/arrow", Look::Win95), hot: 0 };
    let mut out = [[placeholder; 14]; 6];
    let mut s = 0;
    while s < 6 {
        let mut r = 0;
        while r < 14 {
            out[s][r] = source(Set::ALL[s], Role::ALL[r]);
            r += 1;
        }
        s += 1;
    }
    out
};

/// The size and hot spot packed as 0xWWHH_XXYY.
const fn unpack(hot: u32) -> (i32, i32, (i32, i32)) {
    ((hot >> 24) as i32, ((hot >> 16) & 0xFF) as i32, (((hot >> 8) & 0xFF) as i32, (hot & 0xFF) as i32))
}

fn row_px(rows: &Rows, x: i32, y: i32) -> Px {
    let ch = rows.rows[y as usize].as_bytes()[x as usize];
    match ch {
        b'#' => Px::Argb(0xFF00_0000),
        b'o' => Px::Argb(0xFFFF_FFFF),
        b'~' => Px::Invert,
        b'.' => Px::Clear,
        c => match rows.palette.iter().find(|(k, _)| *k == c) {
            Some((_, rgb)) => Px::Argb(0xFF00_0000 | rgb),
            None => Px::Clear,
        },
    }
}

/// The role's picture in `set` at 1x, as cut (needs the art file for Windows 7's).
pub fn original(set: Set, role: Role) -> Picture {
    let r = Role::ALL.iter().position(|&x| x == role).unwrap_or(0);
    match SOURCES[set.index()][r] {
        Source::Rows { rows, hot } => {
            let (_, _, hot) = unpack(hot);
            let frame =
                (0..rows.h).flat_map(|y| (0..rows.w).map(move |x| (x, y))).map(|(x, y)| row_px(rows, x, y)).collect();
            Picture { w: rows.w, h: rows.h, hot, frames: vec![frame], steps: Vec::new() }
        }
        Source::Rgba { pic, hot, steps } => {
            let (w, h, hot) = unpack(hot);
            let bytes = pic.bytes();
            let size = (w * h * 4) as usize;
            let frames =
                bytes
                    .chunks_exact(size)
                    .map(|f| {
                        f.as_chunks::<4>()
                            .0
                            .iter()
                            .map(|c| {
                                if c[3] == 0 {
                                    Px::Clear
                                } else {
                                    Px::Argb(u32::from_be_bytes([c[3], c[0], c[1], c[2]]))
                                }
                            })
                            .collect()
                    })
                    .collect();
            let steps = steps.iter().map(|s| ((s >> 16) as usize, s & 0xFFFF)).collect();
            Picture { w, h, hot, frames, steps }
        }
    }
}

/// The 48-pixel picture's name (Windows 7's files hold 32 and 48 pixels, nothing larger).
const fn pic48_name(role: Role, aero: bool) -> &'static str {
    macro_rules! names {
        ($($r:ident => $n:literal),* $(,)?) => {
            match role { $(Role::$r => if aero { concat!("seven/pointer/", $n, "-48") } else { concat!("pointer/", $n, "-48") }),* }
        };
    }
    names!(Arrow => "arrow", IBeam => "ibeam", Wait => "wait", Cross => "cross", Up => "up", SizeNwse => "size-nwse",
        SizeNesw => "size-nesw", SizeWe => "size-we", SizeNs => "size-ns", SizeAll => "size-all", No => "no", Hand => "hand",
        AppStarting => "app-starting", Help => "help")
}

/// Windows 7's 48-pixel pictures (its Aero files' second frame, its user32's 48-pixel I-beam and
/// cross), looked up while the core is built; their hot spots are the second of each role's two.
static SOURCES_48: [Source; 14] = {
    let placeholder = Source::Rows { rows: art::rows("pointer/arrow", Look::Win95), hot: 0 };
    let mut out = [placeholder; 14];
    let mut r = 0;
    while r < 14 {
        let role = Role::ALL[r];
        let aero = is_aero(role);
        out[r] = if aero {
            let steps: &'static [u32] = match role {
                Role::Wait => art::colors("seven/pointer/wait/steps", Look::Win7),
                Role::AppStarting => art::colors("seven/pointer/app-starting/steps", Look::Win7),
                _ => &[],
            };
            Source::Rgba { pic: art::pic(pic48_name(role, true), Look::Win7), hot: art::colors(hot_name(role, true), Look::Win7)[1], steps }
        } else {
            Source::Rows { rows: art::rows(pic48_name(role, false), Look::Win7), hot: art::colors(hot_name(role, false), Look::Win7)[1] }
        };
        r += 1;
    }
    out
};

/// A source's picture (`original`'s reading).
fn read(source: Source) -> Picture {
    match source {
        Source::Rows { rows, hot } => {
            let (_, _, hot) = unpack(hot);
            let frame = (0..rows.h).flat_map(|y| (0..rows.w).map(move |x| (x, y))).map(|(x, y)| row_px(rows, x, y)).collect();
            Picture { w: rows.w, h: rows.h, hot, frames: vec![frame], steps: Vec::new() }
        }
        Source::Rgba { pic, hot, steps } => {
            let (w, h, hot) = unpack(hot);
            let size = (w * h * 4) as usize;
            let frames = pic
                .bytes()
                .chunks_exact(size)
                .map(|f| f.as_chunks::<4>().0.iter().map(|c| if c[3] == 0 { Px::Clear } else { Px::Argb(u32::from_be_bytes([c[3], c[0], c[1], c[2]])) }).collect())
                .collect();
            Picture { w, h, hot, frames, steps: steps.iter().map(|s| ((s >> 16) as usize, s & 0xFFFF)).collect() }
        }
    }
}

/// Windows 7's 48-pixel picture of `role` (Vista's pointers are Windows 7's).
pub fn original_48(role: Role) -> Picture {
    let r = Role::ALL.iter().position(|&x| x == role).unwrap_or(0);
    read(SOURCES_48[r])
}

impl Picture {
    /// The picture resized smoothly by `k` (straight alpha, mixed premultiplied, bilinear between the
    /// pixels' middles), the hot spot at its place times `k`, rounded. For colour pictures only (one-bit pictures, with inverted pixels, are
    /// enlarged by whole factors: `enlarged`).
    pub fn resized(&self, k: f64) -> Picture {
        let (w, h) = (((f64::from(self.w)) * k).round() as i32, (f64::from(self.h) * k).round() as i32);
        let premultiplied = |p: Px| -> [f64; 4] {
            match p {
                Px::Argb(c) => {
                    let a = f64::from(c >> 24) / 255.0;
                    [f64::from((c >> 16) & 255) * a, f64::from((c >> 8) & 255) * a, f64::from(c & 255) * a, a * 255.0]
                }
                _ => [0.0; 4],
            }
        };
        let frames = (0..self.frames.len())
            .map(|f| {
                let at = |x: i32, y: i32| if x < 0 || y < 0 || x >= self.w || y >= self.h { [0.0; 4] } else { premultiplied(self.px(f, x, y)) };
                (0..h)
                    .flat_map(|y| (0..w).map(move |x| (x, y)))
                    .map(|(x, y)| {
                        let (u, v) = ((f64::from(x) + 0.5) / k - 0.5, (f64::from(y) + 0.5) / k - 0.5);
                        let (u0, v0) = (u.floor(), v.floor());
                        let (tu, tv) = (u - u0, v - v0);
                        let (u0, v0) = (u0 as i32, v0 as i32);
                        let (a, b, c, d) = (at(u0, v0), at(u0 + 1, v0), at(u0, v0 + 1), at(u0 + 1, v0 + 1));
                        let m: Vec<f64> = (0..4).map(|i| (a[i] * (1.0 - tu) + b[i] * tu) * (1.0 - tv) + (c[i] * (1.0 - tu) + d[i] * tu) * tv).collect();
                        let alpha = m[3].round().clamp(0.0, 255.0);
                        if alpha < 1.0 {
                            return Px::Clear;
                        }
                        let ch = |v: f64| ((v * 255.0 / alpha).round().clamp(0.0, 255.0)) as u32;
                        Px::Argb((alpha as u32) << 24 | ch(m[0]) << 16 | ch(m[1]) << 8 | ch(m[2]))
                    })
                    .collect()
            })
            .collect();
        let hot = ((f64::from(self.hot.0) * k).round() as i32, (f64::from(self.hot.1) * k).round() as i32);
        Picture { w, h, hot: (hot.0.clamp(0, w - 1), hot.1.clamp(0, h - 1)), frames, steps: self.steps.clone() }
    }
}

/// The role's picture in `set` at `factor` (the size rounded to a whole number: the pointer
/// 32 x `factor` pixels). Windows 95 to XP's one-bit pointers: every pixel a block. Windows 7's (and
/// Vista's, which are 7's), since the person's report of 2026-12-16 ("in high res 7 mode I have a
/// pixelated mouse"): never its 32-pixel picture enlarged in blocks above 1. Its files hold 32 and 48
/// pixels only (read from the person's own Windows 7 files: two frames each), so its colour pointers
/// are its 48-pixel picture resized smoothly to 32 x `factor` (enlarged from 48: nothing larger
/// exists); its one-bit I-beam and cross (inverted pixels cannot be mixed) the 48-pixel one doubled
/// at 3 and its 32-pixel one enlarged by whole factors at 2 and 4 (the nearest native size that
/// divides the size wanted).
/// Since 2026-12-17 a pointer `grade` of `SHARP` and more is Windows 7's drawn sharp at the size
/// (`grade`, `sharp_picture`); below it the factor, as before.
pub fn picture(set: Set, role: Role, factor: i32) -> Picture {
    if factor >= SHARP {
        return sharp_picture(role, factor - SHARP);
    }
    if !matches!(set, Set::Win7) || factor < 2 {
        return original(set, role).enlarged(factor);
    }
    let big = original_48(role);
    if big.is_one_bit() {
        return if (32 * factor) % 48 == 0 { big.enlarged(32 * factor / 48) } else { original(set, role).enlarged(factor) };
    }
    big.resized(f64::from(32 * factor) / 48.0)
}

// ---------------------------------------------------------------------------------------------
// Windows 7's (and Vista's) pointers drawn sharp above size 1 (2026-12-17): from masters of 64, 96 and
// 128 pixels drawn new for Bevel95 from Windows 7's own 32 and 48 pixel pictures (`art/src/
// seven_pointers.rs`, `tools/dev/pointers-kit.ps1`), at the final size: 32 x the size (40 at 1.25, 48
// at 1.5, 64 at 2), each reduced smoothly from the next larger master (never a smaller one enlarged:
// above 4, where none is larger, the 128 one is enlarged), the hot spot the master's own scaled.

/// The grades from here up are Windows 7's pointers drawn sharp: `SHARP` + the size in quarters.
pub const SHARP: i32 = 1000;

/// The grade a pointer of `set` is made at, at the size `quarters`/4: Windows 7's (and Vista's)
/// drawn sharp from the masters above size 1 where the style draws sharp (`sharp`: `seven_drawn` /
/// `vista_drawn = upscaled`), `SHARP` + `quarters`; everywhere else the whole factor (`factor`), as
/// before.
pub const fn grade(set: Set, quarters: i32, sharp: bool) -> i32 {
    if matches!(set, Set::Win7) && sharp && quarters > 4 { SHARP + quarters } else { factor(quarters) }
}

/// The masters' sides.
pub const MASTER_SIDES: [i32; 3] = [64, 96, 128];

const fn hd_name(role: Role, side: usize, aero: bool) -> &'static str {
    macro_rules! names {
        ($($r:ident => $n:literal),* $(,)?) => {
            match role { $(Role::$r => match (aero, side) {
                (true, 0) => concat!("seven/pointer/hd/", $n, "-64"),
                (true, 1) => concat!("seven/pointer/hd/", $n, "-96"),
                (true, _) => concat!("seven/pointer/hd/", $n, "-128"),
                (false, 0) => concat!("pointer/hd/", $n, "-64"),
                (false, 1) => concat!("pointer/hd/", $n, "-96"),
                (false, _) => concat!("pointer/hd/", $n, "-128"),
            }),* }
        };
    }
    names!(Arrow => "arrow", IBeam => "ibeam", Wait => "wait", Cross => "cross", Up => "up", SizeNwse => "size-nwse",
        SizeNesw => "size-nesw", SizeWe => "size-we", SizeNs => "size-ns", SizeAll => "size-all", No => "no", Hand => "hand",
        AppStarting => "app-starting", Help => "help")
}

const fn hd_hot_name(role: Role, side: usize, aero: bool) -> &'static str {
    macro_rules! names {
        ($($r:ident => $n:literal),* $(,)?) => {
            match role { $(Role::$r => match (aero, side) {
                (true, 0) => concat!("seven/pointer/hd/", $n, "-64/hot"),
                (true, 1) => concat!("seven/pointer/hd/", $n, "-96/hot"),
                (true, _) => concat!("seven/pointer/hd/", $n, "-128/hot"),
                (false, 0) => concat!("pointer/hd/", $n, "-64/hot"),
                (false, 1) => concat!("pointer/hd/", $n, "-96/hot"),
                (false, _) => concat!("pointer/hd/", $n, "-128/hot"),
            }),* }
        };
    }
    names!(Arrow => "arrow", IBeam => "ibeam", Wait => "wait", Cross => "cross", Up => "up", SizeNwse => "size-nwse",
        SizeNesw => "size-nesw", SizeWe => "size-we", SizeNs => "size-ns", SizeAll => "size-all", No => "no", Hand => "hand",
        AppStarting => "app-starting", Help => "help")
}

/// The masters, by side (64, 96, 128) and role, looked up while the core is built; the animations'
/// steps Windows 7's own.
static MASTERS: [[Source; 14]; 3] = {
    let placeholder = Source::Rows { rows: art::rows("pointer/arrow", Look::Win95), hot: 0 };
    let mut out = [[placeholder; 14]; 3];
    let mut s = 0;
    while s < 3 {
        let mut r = 0;
        while r < 14 {
            let role = Role::ALL[r];
            let aero = is_aero(role);
            out[s][r] = if aero {
                let steps: &'static [u32] = match role {
                    Role::Wait => art::colors("seven/pointer/wait/steps", Look::Win7),
                    Role::AppStarting => art::colors("seven/pointer/app-starting/steps", Look::Win7),
                    _ => &[],
                };
                Source::Rgba { pic: art::pic(hd_name(role, s, true), Look::Win7), hot: art::colors(hd_hot_name(role, s, true), Look::Win7)[0], steps }
            } else {
                Source::Rows { rows: art::rows(hd_name(role, s, false), Look::Win7), hot: art::colors(hd_hot_name(role, s, false), Look::Win7)[0] }
            };
            r += 1;
        }
        s += 1;
    }
    out
};

/// The master of `role` `side` pixels (64, 96 or 128) as drawn: its frames, its hot spot, its steps.
pub fn master(role: Role, side: i32) -> Picture {
    let s = MASTER_SIDES.iter().position(|&m| m == side).unwrap_or(2);
    let r = Role::ALL.iter().position(|&x| x == role).unwrap_or(0);
    read(MASTERS[s][r])
}

/// The master a pointer `target` pixels large is made from: the smallest one at least as large, or
/// the largest when none is.
pub fn master_for(target: i32) -> i32 {
    MASTER_SIDES.iter().copied().find(|&m| m >= target).unwrap_or(MASTER_SIDES[2])
}

/// A hot spot `hot` of a picture drawn `k` times as large: the pixel its middle falls in.
pub fn hot_scaled(hot: (i32, i32), k: f64) -> (i32, i32) {
    (((f64::from(hot.0) + 0.5) * k).floor() as i32, ((f64::from(hot.1) + 0.5) * k).floor() as i32)
}

/// Windows 7's `role` drawn sharp at the size `quarters`/4: 32 x the size pixels (8 x `quarters`), its
/// master of that size as it is, else the next larger master reduced smoothly by area (colour, mixed
/// premultiplied) or by the pixel under each new pixel's middle (the one-bit I-beam and cross: an
/// inverted pixel cannot be mixed); the hot spot scaled (`hot_scaled`); an animation's every frame, its
/// steps kept.
pub fn sharp_picture(role: Role, quarters: i32) -> Picture {
    let target = 8 * quarters.max(1);
    let side = master_for(target);
    let m = master(role, side);
    if target == side {
        return m;
    }
    let k = f64::from(target) / f64::from(side);
    if k > 1.0 && !m.is_one_bit() {
        return m.resized(k);
    }
    if m.is_one_bit() { m.sampled(k) } else { m.reduced(k) }
}

/// The area of source pixels `[i / k, (i + 1) / k)` each output pixel `i` of `n_out` covers, as
/// (source pixel, share) pairs; past the source's last pixel nothing (see-through), so a pixel the
/// rounded size reaches past it is only partly covered.
fn area_taps(n_in: i32, n_out: i32, k: f64) -> Vec<Vec<(i32, f64)>> {
    (0..n_out)
        .map(|i| {
            let (a, b) = (f64::from(i) / k, f64::from(i + 1) / k);
            (a.floor() as i32..b.ceil() as i32)
                .filter(|&j| (0..n_in).contains(&j))
                .map(|j| (j, (b.min(f64::from(j + 1)) - a.max(f64::from(j))).max(0.0) * k))
                .filter(|&(_, w)| w > 0.0)
                .collect()
        })
        .collect()
}

impl Picture {
    /// The picture `k` (below 1) times as large, each new pixel the mean of the source area it covers
    /// (colours mixed premultiplied), its size rounded, the hot spot `hot_scaled`. Colour only.
    pub fn reduced(&self, k: f64) -> Picture {
        let (w, h) = ((f64::from(self.w) * k).round().max(1.0) as i32, (f64::from(self.h) * k).round().max(1.0) as i32);
        let (xt, yt) = (area_taps(self.w, w, k), area_taps(self.h, h, k));
        let frames = (0..self.frames.len())
            .map(|f| {
                let pm: Vec<[f64; 4]> = self.frames[f]
                    .iter()
                    .map(|&p| match p {
                        Px::Argb(c) => {
                            let a = f64::from(c >> 24) / 255.0;
                            [f64::from((c >> 16) & 255) * a, f64::from((c >> 8) & 255) * a, f64::from(c & 255) * a, a * 255.0]
                        }
                        _ => [0.0; 4],
                    })
                    .collect();
                (0..h)
                    .flat_map(|y| (0..w).map(move |x| (x, y)))
                    .map(|(x, y)| {
                        let mut m = [0.0f64; 4];
                        for &(sy, wy) in &yt[y as usize] {
                            for &(sx, wx) in &xt[x as usize] {
                                let p = pm[(sy * self.w + sx) as usize];
                                for i in 0..4 {
                                    m[i] += p[i] * wx * wy;
                                }
                            }
                        }
                        let alpha = m[3].round().clamp(0.0, 255.0);
                        if alpha < 1.0 {
                            return Px::Clear;
                        }
                        let ch = |v: f64| ((v * 255.0 / alpha).round().clamp(0.0, 255.0)) as u32;
                        Px::Argb((alpha as u32) << 24 | ch(m[0]) << 16 | ch(m[1]) << 8 | ch(m[2]))
                    })
                    .collect()
            })
            .collect();
        let hot = hot_scaled(self.hot, k);
        Picture { w, h, hot: (hot.0.clamp(0, w - 1), hot.1.clamp(0, h - 1)), frames, steps: self.steps.clone() }
    }

    /// The picture `k` times as large, each new pixel the source pixel under its middle (one-bit
    /// pictures: nothing mixed), its size rounded, the hot spot `hot_scaled`.
    pub fn sampled(&self, k: f64) -> Picture {
        let (w, h) = ((f64::from(self.w) * k).round().max(1.0) as i32, (f64::from(self.h) * k).round().max(1.0) as i32);
        let at = |i: i32, n: i32| (((f64::from(i) + 0.5) / k).floor() as i32).clamp(0, n - 1);
        let frames = (0..self.frames.len())
            .map(|f| (0..h).flat_map(|y| (0..w).map(move |x| (x, y))).map(|(x, y)| self.px(f, at(x, self.w), at(y, self.h))).collect())
            .collect();
        let hot = hot_scaled(self.hot, k);
        Picture { w, h, hot: (hot.0.clamp(0, w - 1), hot.1.clamp(0, h - 1)), frames, steps: self.steps.clone() }
    }
}

/// The side of the square a pointer is made in: a multiple of 32 holding the picture.
pub fn canvas(p: &Picture) -> i32 {
    ((p.w.max(p.h) + 31) / 32 * 32).max(32)
}

fn push16(out: &mut Vec<u8>, v: u16) {
    out.extend_from_slice(&v.to_le_bytes());
}

fn push32(out: &mut Vec<u8>, v: u32) {
    out.extend_from_slice(&v.to_le_bytes());
}

/// One frame as a device-independent bitmap of a cursor (BITMAPINFOHEADER of the doubled height,
/// palette, the color bits, the AND mask, both bottom-up), in the `canvas` square: one bit for a
/// black-and-white pointer (inverted pixels kept as Windows draws them), else 32 bits with alpha.
pub fn dib_bytes(p: &Picture, frame: usize) -> Vec<u8> {
    let side = canvas(p);
    let one_bit = p.is_one_bit();
    let bpp: u16 = if one_bit { 1 } else { 32 };
    let xor_stride = ((side * bpp as i32 + 31) / 32 * 4) as usize;
    let and_stride = ((side + 31) / 32 * 4) as usize;
    let mut out = Vec::new();
    push32(&mut out, 40);
    push32(&mut out, side as u32);
    push32(&mut out, (side * 2) as u32);
    push16(&mut out, 1);
    push16(&mut out, bpp);
    push32(&mut out, 0);
    push32(&mut out, ((xor_stride + and_stride) * side as usize) as u32);
    push32(&mut out, 0);
    push32(&mut out, 0);
    push32(&mut out, if one_bit { 2 } else { 0 });
    push32(&mut out, 0);
    if one_bit {
        out.extend_from_slice(&[0, 0, 0, 0, 0xFF, 0xFF, 0xFF, 0]);
    }
    let at = |x: i32, y: i32| if x < p.w && y < p.h { p.px(frame, x, y) } else { Px::Clear };
    let mut xor = vec![0u8; xor_stride * side as usize];
    let mut and = vec![0u8; and_stride * side as usize];
    for y in 0..side {
        let row = (side - 1 - y) as usize;
        for x in 0..side {
            let px = at(x, y);
            let (mask, white, argb) = match px {
                Px::Clear => (true, false, 0),
                Px::Invert => (true, true, 0),
                Px::Argb(c) if one_bit => (false, c == 0xFFFF_FFFF, c),
                Px::Argb(c) => (c >> 24 == 0, false, c),
            };
            if mask {
                and[row * and_stride + (x / 8) as usize] |= 0x80 >> (x % 8);
            }
            if one_bit {
                if white {
                    xor[row * xor_stride + (x / 8) as usize] |= 0x80 >> (x % 8);
                }
            } else {
                assert!(px != Px::Invert, "an inverted pixel in a pointer with alpha");
                let o = row * xor_stride + x as usize * 4;
                xor[o..o + 4].copy_from_slice(&[argb as u8, (argb >> 8) as u8, (argb >> 16) as u8, (argb >> 24) as u8]);
            }
        }
    }
    out.extend_from_slice(&xor);
    out.extend_from_slice(&and);
    out
}

/// A cursor resource for one frame (the hot spot, then `dib_bytes`): what Windows'
/// CreateIconFromResourceEx makes a pointer of.
pub fn resource_bytes(p: &Picture, frame: usize) -> Vec<u8> {
    let mut out = Vec::new();
    push16(&mut out, p.hot.0 as u16);
    push16(&mut out, p.hot.1 as u16);
    out.extend_from_slice(&dib_bytes(p, frame));
    out
}

/// One frame as a cursor file (.cur): the directory of one picture, then `dib_bytes`.
fn cur_file(p: &Picture, frame: usize) -> Vec<u8> {
    let dib = dib_bytes(p, frame);
    let side = canvas(p);
    let side_byte = if side >= 256 { 0 } else { side as u8 };
    let mut out = Vec::new();
    push16(&mut out, 0);
    push16(&mut out, 2);
    push16(&mut out, 1);
    out.extend_from_slice(&[side_byte, side_byte, 0, 0]);
    push16(&mut out, p.hot.0 as u16);
    push16(&mut out, p.hot.1 as u16);
    push32(&mut out, dib.len() as u32);
    push32(&mut out, 22);
    out.extend_from_slice(&dib);
    out
}

fn chunk(out: &mut Vec<u8>, id: &[u8; 4], body: &[u8]) {
    out.extend_from_slice(id);
    push32(out, body.len() as u32);
    out.extend_from_slice(body);
    if body.len() % 2 == 1 {
        out.push(0);
    }
}

/// An animated pointer as Windows' .ani format (RIFF "ACON": the header, each step's time and frame,
/// the frames as cursor files), which CreateIconFromResourceEx also takes.
pub fn ani_bytes(p: &Picture) -> Vec<u8> {
    let mut body = Vec::new();
    body.extend_from_slice(b"ACON");
    let mut anih = Vec::new();
    for v in [36, p.frames.len() as u32, p.steps.len() as u32, 0, 0, 0, 0, p.steps.first().map_or(1, |s| s.1), 3] {
        push32(&mut anih, v);
    }
    chunk(&mut body, b"anih", &anih);
    let mut rate = Vec::new();
    let mut seq = Vec::new();
    for (frame, jiffies) in &p.steps {
        push32(&mut rate, *jiffies);
        push32(&mut seq, *frame as u32);
    }
    chunk(&mut body, b"rate", &rate);
    chunk(&mut body, b"seq ", &seq);
    let mut list = Vec::new();
    list.extend_from_slice(b"fram");
    for f in 0..p.frames.len() {
        chunk(&mut list, b"icon", &cur_file(p, f));
    }
    chunk(&mut body, b"LIST", &list);
    let mut out = Vec::new();
    chunk(&mut out, b"RIFF", &body);
    out
}

/// What settings.txt says (`pointers`): nothing (`None`), yes or no.
pub type Setting = Option<bool>;

/// What Windows' own pointer settings are now (read, never written, by the Windows side).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Facts {
    /// Windows' pointers are larger than standard or not white (its accessibility settings).
    pub accessibility: bool,
    /// A pointer scheme of the person's own (anything but Windows' standard pointers).
    pub own_scheme: bool,
}

/// Whether the look's pointers go on, and if not, why.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Decision {
    On,
    /// Windows' larger or colored pointers: never touched, whatever the setting says.
    Accessibility,
    /// The person's own scheme, with the setting at its default: left alone.
    OwnScheme,
    /// The setting says no.
    Off,
}

impl Decision {
    pub fn is_on(self) -> bool {
        self == Decision::On
    }

    /// The word for the log.
    pub fn word(self) -> &'static str {
        match self {
            Decision::On => "on",
            Decision::Accessibility => "left alone (accessibility pointers)",
            Decision::OwnScheme => "left alone (a scheme of the person's own)",
            Decision::Off => "off",
        }
    }
}

/// The rule: accessibility pointers are never touched; the person's own scheme only when they
/// ticked the box themselves (`Some(true)`); otherwise on unless switched off.
pub fn decide(setting: Setting, facts: Facts) -> Decision {
    if facts.accessibility {
        return Decision::Accessibility;
    }
    match setting {
        Some(false) => Decision::Off,
        Some(true) => Decision::On,
        None if facts.own_scheme => Decision::OwnScheme,
        None => Decision::On,
    }
}

/// Whether Windows' accessibility pointer settings are in use: `cursor_size` (HKCU\Software\
/// Microsoft\Accessibility CursorSize: 1 standard, up to 15), `cursor_type` (its CursorType: 0 white,
/// the standard; 1 black, 2 inverted, 6 a color) and `base_size` (HKCU\Control Panel\Cursors
/// CursorBaseSize: 32 standard). A value that is not there is the standard.
pub fn accessibility(cursor_size: Option<u32>, cursor_type: Option<u32>, base_size: Option<u32>) -> bool {
    cursor_size.is_some_and(|s| s > 1) || cursor_type.is_some_and(|t| t != 0) || base_size.is_some_and(|b| b != 32)
}

/// The standard pointers' files of today's Windows (its "Windows Default" scheme), by the role's
/// value name under HKCU\Control Panel\Cursors; "" where the standard is no file (user32's own).
const STANDARD_FILES: [(&str, &str); 17] = [
    ("Arrow", "aero_arrow.cur"),
    ("Help", "aero_helpsel.cur"),
    ("AppStarting", "aero_working.ani"),
    ("Wait", "aero_busy.ani"),
    ("Crosshair", ""),
    ("IBeam", ""),
    ("NWPen", "aero_pen.cur"),
    ("No", "aero_unavail.cur"),
    ("SizeNS", "aero_ns.cur"),
    ("SizeWE", "aero_ew.cur"),
    ("SizeNWSE", "aero_nwse.cur"),
    ("SizeNESW", "aero_nesw.cur"),
    ("SizeAll", "aero_move.cur"),
    ("UpArrow", "aero_up.cur"),
    ("Hand", "aero_link.cur"),
    ("Pin", "aero_pin.cur"),
    ("Person", "aero_person.cur"),
];

/// What the person's pointer scheme is (the values under HKCU\Control Panel\Cursors).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Scheme {
    /// Windows' standard pointers (every role its standard file, or empty: user32's own).
    Standard,
    /// One of Windows' own accessibility pointer sets chosen in the old Mouse Properties (its large,
    /// extra large, black, inverted or magnified schemes), or the per-user files Windows 11 writes
    /// for a coloured or sized pointer: never touched, whatever the setting says.
    Accessibility,
    /// A scheme of the person's own (any other file).
    Own,
}

/// A path as stored, lower case, with `%SystemRoot%` or `%windir%` at its start written out as
/// Windows' folder (`windows_dir`): an expanded and an unexpanded path compare alike.
pub fn normal_path(value: &str, windows_dir: &str) -> String {
    let v = value.trim().to_ascii_lowercase();
    let dir = windows_dir.trim_end_matches('\\').to_ascii_lowercase();
    for var in ["%systemroot%", "%windir%"] {
        if let Some(rest) = v.strip_prefix(var) {
            return format!("{dir}{rest}");
        }
    }
    v
}

/// The file names (lower case) in Windows' own Cursors folder that Windows' registered pointer
/// schemes name, other than the standard ones: `schemes` are the values under HKLM\SOFTWARE\
/// Microsoft\Windows\CurrentVersion\Control Panel\Cursors\Schemes as stored (each a list of paths
/// separated by commas; read, never written). On Windows 10 and 11 every such scheme is an
/// accessibility one (read on this PC 2026-12-08: Magnified, Windows Aero L and XL, Windows Black,
/// Inverted and Standard each in large and extra large; "Windows Aero" is the standard).
pub fn windows_scheme_files(schemes: &[String], windows_dir: &str) -> Vec<String> {
    let folder = format!("{}\\cursors\\", windows_dir.trim_end_matches('\\').to_ascii_lowercase());
    let mut out: Vec<String> = Vec::new();
    for scheme in schemes {
        for part in scheme.split(',') {
            let p = normal_path(part, windows_dir);
            let Some(name) = p.strip_prefix(&folder) else { continue };
            if name.is_empty() || name.contains('\\') || STANDARD_FILES.iter().any(|(_, f)| *f == name) {
                continue;
            }
            if !out.iter().any(|n| n == name) {
                out.push(name.to_string());
            }
        }
    }
    out
}

/// Windows' accessibility pointer files by their names as Windows 10 and 11 name them (read on this
/// PC's registry 2026-12-08; the fallback when the registered schemes cannot be read): the stems'
/// endings of the large, extra large, black and inverted sets, and the magnified set's own names.
fn named_like_accessibility(name: &str) -> bool {
    let Some((stem, ext)) = name.rsplit_once('.') else { return false };
    if ext != "cur" && ext != "ani" {
        return false;
    }
    const ENDINGS: [&str; 9] = ["_l", "_xl", "_m", "_r", "_rl", "_rm", "_i", "_il", "_im"];
    const MAGNIFIED: [&str; 13] =
        ["larrow", "lappstrt", "lwait", "lcross", "libeam", "lnodrop", "lns", "lwe", "lnwse", "lnesw", "lmove", "lpin", "lperson"];
    ENDINGS.iter().any(|e| stem.ends_with(e)) || MAGNIFIED.contains(&stem)
}

/// What the values under HKCU\Control Panel\Cursors (`values`: name, text as stored) are: roles only
/// (the scheme's name, Scheme Source, CursorBaseSize, ... do not count). A role whose file is one of
/// Windows' accessibility sets (in `windows_files`, from `windows_scheme_files`, or named as those
/// are) or a per-user generated pointer makes it `Accessibility`, which wins; any other file, a
/// scheme of the person's own; else Windows' standard. `windows_dir`: e.g. "C:\Windows".
pub fn scheme(values: &[(String, String)], windows_dir: &str, windows_files: &[String]) -> Scheme {
    let folder = format!("{}\\cursors\\", windows_dir.trim_end_matches('\\').to_ascii_lowercase());
    let mut own = false;
    for (name, value) in values {
        let Some((_, standard)) = STANDARD_FILES.iter().find(|(n, _)| n.eq_ignore_ascii_case(name)) else {
            continue;
        };
        let v = normal_path(value, windows_dir);
        if v.is_empty() {
            continue;
        }
        // Windows 11's own coloured or sized pointers: files it writes for the person.
        if v.contains("\\appdata\\local\\microsoft\\windows\\cursors\\") || v.starts_with("%localappdata%\\microsoft\\windows\\cursors\\") {
            return Scheme::Accessibility;
        }
        if let Some(file) = v.strip_prefix(&folder) {
            if windows_files.iter().any(|f| f == file) || named_like_accessibility(file) {
                return Scheme::Accessibility;
            }
            if !standard.is_empty() && file == *standard {
                continue;
            }
        }
        own = true;
    }
    if own { Scheme::Own } else { Scheme::Standard }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn s(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs.iter().map(|(a, b)| (a.to_string(), b.to_string())).collect()
    }

    #[test]
    fn each_look_has_its_own_windows_pointers() {
        assert_eq!(set_for(Era::Win95, BarStyle::Classic), Set::Win95);
        assert_eq!(set_for(Era::Win98, BarStyle::Classic), Set::Win98);
        assert_eq!(set_for(Era::Win2000, BarStyle::Classic), Set::Win2000);
        assert_eq!(set_for(Era::Win2000, BarStyle::Xp), Set::WinXp);
        assert_eq!(set_for(Era::Win2000, BarStyle::Seven), Set::Win7);
    }

    /// The person's report of 2026-12-16 ("in high res 7 mode I have a pixelated mouse"): above size 1
    /// Windows 7's colour pointers are its 48-pixel pictures resized smoothly to 32 x the factor, never
    /// its 32-pixel ones enlarged in blocks; the hot spot follows; the one-bit I-beam and cross stay
    /// one bit, from the native size that divides the size wanted.
    #[test]
    fn sevens_pointers_above_size_1_are_never_blocks() {
        for f in [2, 3, 4] {
            for role in Role::ALL {
                let p = picture(Set::Win7, role, f);
                assert!(canvas(&p) <= 32 * f, "{role:?} at {f}: canvas {}", canvas(&p));
                assert!(p.hot.0 < p.w && p.hot.1 < p.h);
                let blocks = original(Set::Win7, role).enlarged(f);
                if matches!(role, Role::IBeam | Role::Cross) {
                    assert!(p.is_one_bit(), "{role:?}: one bit stays one bit");
                    if f == 3 {
                        assert_eq!(p, original_48(role).enlarged(2), "{role:?} at 3: the 48-pixel picture doubled");
                    }
                    continue;
                }
                assert_ne!(p, blocks, "{role:?} at {f}: not the 32-pixel picture in blocks");
                // Smooth: the drawing's edges hold partly covered pixels, and the picture is about the
                // 48-pixel one's size times 32 f / 48.
                let big = original_48(role);
                assert_eq!(p.w, (f64::from(big.w) * f64::from(32 * f) / 48.0).round() as i32, "{role:?}");
                assert_eq!(p.frames.len(), big.frames.len());
                assert_eq!(p.steps, big.steps, "{role:?}: the animation's steps kept");
            }
        }
        // The arrow at 2: its hot spot at the tip (Windows 7's 48-pixel arrow's (1, 0) times 4/3).
        assert_eq!(picture(Set::Win7, Role::Arrow, 2).hot, (1, 0));
        // At size 1 and in every other look: as before.
        assert_eq!(picture(Set::Win7, Role::Arrow, 1), original(Set::Win7, Role::Arrow));
        assert_eq!(picture(Set::Win2000, Role::Arrow, 2), original(Set::Win2000, Role::Arrow).enlarged(2));
    }

    /// The masters' frame sizes and hot spots as the delivery's manifest gives them (Import.csv), the
    /// animations' 18 frames with Windows 7's own steps (busy 3 ticks a frame, working 2).
    #[test]
    fn the_masters_are_as_delivered() {
        #[rustfmt::skip]
        let manifest: [(Role, [u32; 3]); 14] = [
            (Role::Arrow, [0x1824_0100, 0x2436_0100, 0x3048_0100]),
            (Role::IBeam, [0x1321_060F, 0x1C32_0917, 0x2543_0B1E]),
            (Role::Wait, [0x2525_1212, 0x3838_1C1C, 0x4B4B_2525]),
            (Role::Cross, [0x2626_1311, 0x3A3A_1D1B, 0x4E4E_2724]),
            (Role::Up, [0x1425_0A00, 0x1E38_0F00, 0x284B_1400]),
            (Role::SizeNwse, [0x2121_1010, 0x3232_1919, 0x4343_2121]),
            (Role::SizeNesw, [0x2121_1010, 0x3232_1919, 0x4343_2121]),
            (Role::SizeWe, [0x2E14_170A, 0x461E_230F, 0x5E28_2F14]),
            (Role::SizeNs, [0x142E_0A17, 0x1E46_0F23, 0x285E_142F]),
            (Role::SizeAll, [0x2E2E_1717, 0x4646_2323, 0x5E5E_2F2F]),
            (Role::No, [0x2020_0F0F, 0x3030_1717, 0x4040_1E1E]),
            (Role::Hand, [0x1F2C_0C00, 0x2E42_1200, 0x3D58_1800]),
            (Role::AppStarting, [0x2C38_010E, 0x4253_0115, 0x586F_011C]),
            (Role::Help, [0x282C_0100, 0x3C42_0100, 0x5058_0100]),
        ];
        for (role, packed) in manifest {
            for (i, side) in MASTER_SIDES.into_iter().enumerate() {
                let m = master(role, side);
                let (w, h, hot) = unpack(packed[i]);
                assert_eq!((m.w, m.h, m.hot), (w, h, hot), "{role:?} {side}");
                assert!(m.w <= side && m.h <= side);
                assert_eq!(m.is_one_bit(), matches!(role, Role::IBeam | Role::Cross), "{role:?} {side}");
                let (frames, ticks) = match role {
                    Role::Wait => (18, 3),
                    Role::AppStarting => (18, 2),
                    _ => (1, 0),
                };
                assert_eq!(m.frames.len(), frames, "{role:?} {side}");
                assert_eq!(m.steps, (0..frames).filter(|_| ticks > 0).map(|f| (f, ticks)).collect::<Vec<_>>(), "{role:?} {side}");
                assert_eq!(m.steps, original_48(role).steps, "{role:?}: Windows 7's own steps");
            }
        }
    }

    /// A naive reference for `reduced`: each new pixel the mean of its source area, measured on a grid
    /// of 16 x 16 points per new pixel (premultiplied), for comparing within a level or two.
    fn reference(p: &Picture, k: f64, frame: usize, x: i32, y: i32) -> [f64; 4] {
        let mut m = [0.0; 4];
        for j in 0..16 {
            for i in 0..16 {
                let (u, v) = ((f64::from(x) + (f64::from(i) + 0.5) / 16.0) / k, (f64::from(y) + (f64::from(j) + 0.5) / 16.0) / k);
                let (u, v) = (u.floor() as i32, v.floor() as i32);
                if u >= p.w || v >= p.h {
                    continue;
                }
                if let Px::Argb(c) = p.px(frame, u, v) {
                    let a = f64::from(c >> 24) / 255.0;
                    let add = [f64::from((c >> 16) & 255) * a, f64::from((c >> 8) & 255) * a, f64::from(c & 255) * a, a * 255.0];
                    for n in 0..4 {
                        m[n] += add[n] / 256.0;
                    }
                }
            }
        }
        m
    }

    /// Windows 7's pointers drawn sharp (2026-12-17), every role at 1.25, 1.5, 2 and 3: 32 x the size
    /// pixels from the next larger master (never a smaller one enlarged): at 2 and 3 the 64 and 96
    /// masters themselves; at 1.25 and 1.5 the 64 master reduced by area (within two levels of a
    /// plain reference, premultiplied), the one-bit ones by the pixel under each new pixel's middle;
    /// the hot spot the master's own scaled exactly (`hot_scaled`), every frame and step kept.
    #[test]
    fn sharp_pointers_come_from_their_masters() {
        for role in Role::ALL {
            for q in [5, 6, 8, 12] {
                let p = picture(Set::Win7, role, grade(Set::Win7, q, true));
                let target = 8 * q;
                let side = master_for(target);
                assert!(side >= target, "{role:?} at {q}: from a larger master");
                let m = master(role, side);
                let k = f64::from(target) / f64::from(side);
                assert_eq!(p.hot, hot_scaled(m.hot, k), "{role:?} at {q}: the hot spot");
                assert_eq!((p.w, p.h), ((f64::from(m.w) * k).round() as i32, (f64::from(m.h) * k).round() as i32), "{role:?} at {q}");
                assert_eq!((p.frames.len(), &p.steps), (m.frames.len(), &m.steps), "{role:?} at {q}");
                assert!(canvas(&p) <= 32 * factor(q).max(2), "{role:?} at {q}: canvas {}", canvas(&p));
                if target == side {
                    assert_eq!(p, m, "{role:?} at {q}: the master itself");
                    continue;
                }
                for f in [0, p.frames.len() - 1] {
                    for y in 0..p.h {
                        for x in 0..p.w {
                            let got = p.px(f, x, y);
                            if m.is_one_bit() {
                                let (u, v) = (((f64::from(x) + 0.5) / k) as i32, ((f64::from(y) + 0.5) / k) as i32);
                                assert_eq!(got, m.px(f, u.min(m.w - 1), v.min(m.h - 1)), "{role:?} at {q} ({x}, {y})");
                                continue;
                            }
                            let want = reference(&m, k, f, x, y);
                            let a = match got {
                                Px::Argb(c) => f64::from(c >> 24),
                                _ => 0.0,
                            };
                            assert!((a - want[3]).abs() <= 2.0, "{role:?} at {q} ({x}, {y}) frame {f}: alpha {a} against {}", want[3]);
                        }
                    }
                }
            }
        }
        // Grades: size 1 and every other look and the exact way as before; Windows 7's at 1 its own.
        assert_eq!(grade(Set::Win7, 4, true), 1);
        assert_eq!(grade(Set::Win7, 8, false), 2);
        assert_eq!(grade(Set::Win2000, 8, true), 2);
        assert_eq!(grade(Set::Win7, 6, true), SHARP + 6);
        for role in Role::ALL {
            assert_eq!(picture(Set::Win7, role, grade(Set::Win7, 4, true)), original(Set::Win7, role), "{role:?}: size 1 byte for byte");
        }
        // Above 4 no master is larger: the 128 one enlarged (colour smoothly, one bit by its pixels).
        let big = picture(Set::Win7, Role::Arrow, grade(Set::Win7, 20, true));
        assert_eq!((big.w, big.h), (60, 90));
    }

    /// For the record (run on request, `--ignored --nocapture`): every master reduced to 32 and 48
    /// pixels against Windows 7's own pictures of those sizes: their sizes, hot spots (scaled) and the
    /// mean difference of their premultiplied pixels where both have them.
    #[test]
    #[ignore]
    fn masters_against_windows_own() {
        for role in Role::ALL {
            for (native, target) in [(original(Set::Win7, role), 32), (original_48(role), 48)] {
                let m = master(role, 64);
                let k = f64::from(target) / 64.0;
                let r = if m.is_one_bit() { m.sampled(k) } else { m.reduced(k) };
                let pm = |p: Px| match p {
                    Px::Argb(c) => {
                        let a = f64::from(c >> 24) / 255.0;
                        [f64::from((c >> 16) & 255) * a, f64::from((c >> 8) & 255) * a, f64::from(c & 255) * a, a * 255.0]
                    }
                    Px::Invert => [0.0, 0.0, 0.0, -255.0],
                    Px::Clear => [0.0; 4],
                };
                let (mut sum, mut n, mut cover_r, mut cover_n) = (0.0, 0, 0.0, 0.0);
                for y in 0..native.h.max(r.h) {
                    for x in 0..native.w.max(r.w) {
                        let a = if x < r.w && y < r.h { pm(r.px(0, x, y)) } else { [0.0; 4] };
                        let b = if x < native.w && y < native.h { pm(native.px(0, x, y)) } else { [0.0; 4] };
                        cover_r += a[3].abs() / 255.0;
                        cover_n += b[3].abs() / 255.0;
                        sum += (0..4).map(|i| (a[i] - b[i]).abs()).sum::<f64>() / 4.0;
                        n += 1;
                    }
                }
                println!(
                    "{:<12} {target}: the master reduced {}x{} hot {:?}; Windows' own {}x{} hot {:?}; mean |difference| {:.1}; coverage {:.0} against {:.0}",
                    role.name(),
                    r.w,
                    r.h,
                    r.hot,
                    native.w,
                    native.h,
                    native.hot,
                    sum / f64::from(n.max(1)),
                    cover_r,
                    cover_n
                );
            }
        }
    }

    #[test]
    fn the_factor_is_the_size_rounded_to_a_whole_number() {
        assert_eq!([4, 5, 6, 7, 8, 9, 10, 12, 16].map(factor), [1, 1, 2, 2, 2, 2, 3, 3, 4]);
        assert_eq!(factor(0), 1);
        assert_eq!(factor(2), 1);
    }

    #[test]
    fn the_hot_spot_is_the_middle_of_its_block() {
        assert_eq!(hot_at((0, 0), 1), (0, 0));
        assert_eq!(hot_at((0, 0), 2), (1, 1));
        assert_eq!(hot_at((9, 9), 2), (19, 19));
        assert_eq!(hot_at((3, 8), 3), (10, 25));
        let p = picture(Set::Win95, Role::IBeam, 1);
        let q = picture(Set::Win95, Role::IBeam, 3);
        assert_eq!((q.w, q.h, q.hot), (p.w * 3, p.h * 3, hot_at(p.hot, 3)));
        assert_eq!(q.px(0, q.hot.0, q.hot.1), p.px(0, p.hot.0, p.hot.1));
    }

    #[test]
    fn every_role_of_every_set_is_there() {
        for set in Set::ALL {
            for role in Role::ALL {
                let p = original(set, role);
                assert!(p.w > 0 && p.h > 0 && p.w <= 32 && p.h <= 32, "{set:?} {role:?}");
                assert!(p.hot.0 < p.w && p.hot.1 < p.h, "{set:?} {role:?} hot spot inside");
                assert!(p.frames.iter().all(|f| f.len() == (p.w * p.h) as usize));
                assert_eq!(
                    p.is_one_bit(),
                    set != Set::Win7 || matches!(role, Role::IBeam | Role::Cross),
                    "{set:?} {role:?}"
                );
                assert_eq!(p.is_animated(), set == Set::Win7 && matches!(role, Role::Wait | Role::AppStarting));
            }
        }
        // 95 had no hand: its arrow.
        assert_eq!(original(Set::Win95, Role::Hand), original(Set::Win95, Role::Arrow));
        assert_ne!(original(Set::Win98, Role::Hand), original(Set::Win98, Role::Arrow));
        // 3.1 had no hand, "no", busy arrow or help arrow: its arrow; its four-headed arrow is its own.
        for role in [Role::Hand, Role::No, Role::AppStarting, Role::Help] {
            assert_eq!(original(Set::Win31, role), original(Set::Win31, Role::Arrow));
        }
        assert_ne!(original(Set::Win31, Role::SizeAll), original(Set::Win31, Role::Arrow));
        assert_ne!(original(Set::Win31, Role::Arrow), original(Set::Win95, Role::Arrow));
        // The animations: 18 frames, 3/60 and 2/60 s a step.
        let busy = original(Set::Win7, Role::Wait);
        assert_eq!((busy.frames.len(), busy.steps.len(), busy.steps[0].1), (18, 18, 3));
        assert_eq!(original(Set::Win7, Role::AppStarting).steps[5], (5, 2));
    }

    #[test]
    fn the_arrow_tips_are_their_hot_spots() {
        for set in Set::ALL {
            let p = original(set, Role::Arrow);
            let tip = p.px(0, p.hot.0, p.hot.1);
            match set {
                // Aero's arrow is smoothed: its tip a nearly opaque dark pixel.
                Set::Win7 => {
                    assert!(matches!(tip, Px::Argb(c) if c >> 24 > 0xC0 && c & 0xFF_FFFF < 0x40_4040), "{tip:?}")
                }
                _ => assert_eq!(tip, Px::Argb(0xFF00_0000), "{set:?}"),
            }
        }
    }

    #[test]
    fn the_decision_respects_the_person() {
        let plain = Facts::default();
        let own = Facts { own_scheme: true, accessibility: false };
        let access = Facts { own_scheme: false, accessibility: true };
        assert_eq!(decide(None, plain), Decision::On);
        assert_eq!(decide(Some(true), plain), Decision::On);
        assert_eq!(decide(Some(false), plain), Decision::Off);
        assert_eq!(decide(None, own), Decision::OwnScheme);
        assert_eq!(decide(Some(true), own), Decision::On, "ticked by the person: theirs to choose");
        assert_eq!(decide(Some(false), own), Decision::Off);
        for setting in [None, Some(true), Some(false)] {
            assert_eq!(decide(setting, access), Decision::Accessibility);
            assert_eq!(decide(setting, Facts { own_scheme: true, accessibility: true }), Decision::Accessibility);
        }
    }

    #[test]
    fn accessibility_is_size_or_color() {
        assert!(!accessibility(None, None, None));
        assert!(!accessibility(Some(1), Some(0), Some(32)));
        assert!(accessibility(Some(2), None, None));
        assert!(accessibility(None, Some(1), None));
        assert!(accessibility(None, Some(6), None));
        assert!(accessibility(None, None, Some(48)));
    }

    #[test]
    fn only_a_scheme_other_than_windows_standard_is_the_persons_own() {
        let win = "C:\\Windows";
        // Windows 11's own standard, as this PC had it (read 2026-12-08).
        let standard = s(&[
            ("", "Windows Default"),
            ("Scheme Source", "2"),
            ("CursorBaseSize", "32"),
            ("AppStarting", "C:\\Windows\\cursors\\aero_working.ani"),
            ("Arrow", "C:\\Windows\\cursors\\aero_arrow.cur"),
            ("Crosshair", ""),
            ("Hand", "C:\\Windows\\cursors\\aero_link.cur"),
            ("Help", "C:\\Windows\\cursors\\aero_helpsel.cur"),
            ("IBeam", ""),
            ("No", "C:\\Windows\\cursors\\aero_unavail.cur"),
            ("NWPen", "C:\\Windows\\cursors\\aero_pen.cur"),
            ("SizeAll", "C:\\Windows\\cursors\\aero_move.cur"),
            ("SizeNESW", "C:\\Windows\\cursors\\aero_nesw.cur"),
            ("SizeNS", "C:\\Windows\\cursors\\aero_ns.cur"),
            ("SizeNWSE", "C:\\Windows\\cursors\\aero_nwse.cur"),
            ("SizeWE", "C:\\Windows\\cursors\\aero_ew.cur"),
            ("UpArrow", "C:\\Windows\\cursors\\aero_up.cur"),
            ("Wait", "C:\\Windows\\cursors\\aero_busy.ani"),
        ]);
        let none: &[String] = &[];
        assert_eq!(scheme(&standard, win, none), Scheme::Standard);
        assert_eq!(scheme(&[], win, none), Scheme::Standard, "no values: user32's own");
        // %SystemRoot%, %windir% and the expanded path compare alike.
        assert_eq!(scheme(&s(&[("Arrow", "%SystemRoot%\\cursors\\aero_arrow.cur"), ("IBeam", "")]), win, none), Scheme::Standard);
        assert_eq!(scheme(&s(&[("Arrow", "%windir%\\Cursors\\aero_arrow.cur")]), win, none), Scheme::Standard);
        assert_eq!(scheme(&s(&[("arrow", "c:\\windows\\Cursors\\AERO_ARROW.CUR")]), "C:\\Windows\\", none), Scheme::Standard);
        // A downloaded set, an I-beam of one's own: the person's.
        assert_eq!(scheme(&s(&[("Arrow", "D:\\Pointers\\aero_arrow.cur")]), win, none), Scheme::Own);
        assert_eq!(scheme(&s(&[("IBeam", "C:\\Windows\\cursors\\my_beam.cur")]), win, none), Scheme::Own);
        assert_eq!(scheme(&s(&[("Crosshair", "%windir%\\cursors\\cross.cur")]), win, none), Scheme::Own);
        // Windows' own accessibility sets, by the names this Windows gives them (read from the
        // registered schemes, and by their pattern when those cannot be read).
        for file in ["aero_arrow_l.cur", "aero_busy_xl.ani", "arrow_rl.cur", "beam_r.cur", "arrow_im.cur", "help_m.cur", "larrow.cur", "lnodrop.cur"] {
            for dir in ["C:\\Windows\\cursors\\", "%SystemRoot%\\cursors\\", "%windir%\\Cursors\\"] {
                let v = s(&[("Arrow", "C:\\Windows\\cursors\\aero_arrow.cur"), ("IBeam", &format!("{dir}{file}"))]);
                assert_eq!(scheme(&v, win, none), Scheme::Accessibility, "{dir}{file}");
            }
        }
        // Accessibility wins over a file of one's own beside it.
        let mixed = s(&[("Arrow", "D:\\Pointers\\a.cur"), ("Hand", "%SystemRoot%\\cursors\\aero_link_i.cur")]);
        assert_eq!(scheme(&mixed, win, none), Scheme::Accessibility);
        // Windows 11's generated coloured or sized pointers.
        assert_eq!(
            scheme(&s(&[("Hand", "C:\\Users\\x\\AppData\\Local\\Microsoft\\Windows\\Cursors\\hand_eoa.cur")]), win, none),
            Scheme::Accessibility
        );
        assert_eq!(scheme(&s(&[("Arrow", "%LOCALAPPDATA%\\Microsoft\\Windows\\Cursors\\arrow_eoa.cur")]), win, none), Scheme::Accessibility);
        // A registered scheme's file of a name the pattern does not know counts by the registry.
        let registered = windows_scheme_files(&["%SystemRoot%\\cursors\\odd.cur,,%SystemRoot%\\cursors\\aero_arrow.cur,@main.cpl,-1".to_string()], win);
        assert_eq!(registered, vec!["odd.cur".to_string()], "the standard files are not among them");
        assert_eq!(scheme(&s(&[("Arrow", "C:\\Windows\\cursors\\odd.cur")]), win, &registered), Scheme::Accessibility);
        assert_eq!(scheme(&s(&[("Arrow", "C:\\Windows\\cursors\\odd.cur")]), win, none), Scheme::Own);
    }

    /// This PC's registered schemes (read 2026-12-08, HKLM ... Control Panel\Cursors\Schemes, two of
    /// them abridged): every file but the standard ones is an accessibility one, and the pattern
    /// knows each of them too.
    #[test]
    fn this_pcs_registered_schemes_are_accessibility_sets() {
        let win = "C:\\Windows";
        let schemes = [
            "%SystemRoot%\\cursors\\larrow.cur,,%SystemRoot%\\cursors\\lappstrt.cur,%SystemRoot%\\cursors\\lwait.cur,%SystemRoot%\\cursors\\lcross.cur,%SystemRoot%\\cursors\\libeam.cur,,%SystemRoot%\\cursors\\lnodrop.cur,%SystemRoot%\\cursors\\lns.cur,%SystemRoot%\\cursors\\lwe.cur,%SystemRoot%\\cursors\\lnwse.cur,%SystemRoot%\\cursors\\lnesw.cur,%SystemRoot%\\cursors\\lmove.cur,,,%SystemRoot%\\cursors\\lpin.cur,%SystemRoot%\\cursors\\lperson.cur,@%systemroot%\\system32\\main.cpl,-1007",
            "%SystemRoot%\\cursors\\aero_arrow.cur,%SystemRoot%\\cursors\\aero_helpsel.cur,%SystemRoot%\\cursors\\aero_working.ani,%SystemRoot%\\cursors\\aero_busy.ani,,,%SystemRoot%\\cursors\\aero_pen.cur,%SystemRoot%\\cursors\\aero_unavail.cur,%SystemRoot%\\cursors\\aero_ns.cur,%SystemRoot%\\cursors\\aero_ew.cur,%SystemRoot%\\cursors\\aero_nwse.cur,%SystemRoot%\\cursors\\aero_nesw.cur,%SystemRoot%\\cursors\\aero_move.cur,%SystemRoot%\\cursors\\aero_up.cur,%SystemRoot%\\cursors\\aero_link.cur,%SystemRoot%\\cursors\\aero_pin.cur,%SystemRoot%\\cursors\\aero_person.cur,@%systemroot%\\system32\\main.cpl,-1020",
            "%SystemRoot%\\cursors\\aero_arrow_xl.cur,%SystemRoot%\\cursors\\aero_helpsel_xl.cur,%SystemRoot%\\cursors\\aero_working_xl.ani,%SystemRoot%\\cursors\\aero_busy_xl.ani",
            "%SystemRoot%\\cursors\\arrow_r.cur,%SystemRoot%\\cursors\\help_r.cur,%SystemRoot%\\cursors\\wait_r.cur,%SystemRoot%\\cursors\\busy_r.cur,%SystemRoot%\\cursors\\cross_r.cur,%SystemRoot%\\cursors\\beam_r.cur,%SystemRoot%\\cursors\\size4_r.cur",
            "%SystemRoot%\\cursors\\arrow_il.cur,%SystemRoot%\\cursors\\aero_link_il.cur,%SystemRoot%\\cursors\\person_im.cur,%SystemRoot%\\cursors\\up_l.cur,%SystemRoot%\\cursors\\size1_m.cur,%SystemRoot%\\cursors\\no_rm.cur",
        ]
        .map(String::from);
        let files = windows_scheme_files(&schemes, win);
        assert!(!files.is_empty() && !files.iter().any(|f| f.starts_with("aero_") && !f.contains("_xl") && !f.contains("_i")));
        for f in &files {
            assert!(named_like_accessibility(f), "{f}");
        }
        for (_, standard) in STANDARD_FILES {
            assert!(standard.is_empty() || !named_like_accessibility(standard), "{standard}");
        }
    }

    #[test]
    fn a_one_bit_pointer_keeps_its_inverted_pixels() {
        let p = picture(Set::Win95, Role::IBeam, 1);
        assert!(p.frames[0].contains(&Px::Invert));
        let d = resource_bytes(&p, 0);
        assert_eq!((u16::from_le_bytes([d[0], d[1]]) as i32, u16::from_le_bytes([d[2], d[3]]) as i32), p.hot);
        let dib = &d[4..];
        assert_eq!(u32::from_le_bytes(dib[4..8].try_into().unwrap()), 32);
        assert_eq!(u32::from_le_bytes(dib[8..12].try_into().unwrap()), 64, "the doubled height");
        assert_eq!(u16::from_le_bytes([dib[14], dib[15]]), 1);
        // 40 + palette 8 + XOR 32 rows x 4 + AND 32 rows x 4.
        assert_eq!(dib.len(), 40 + 8 + 128 + 128);
        // The I-beam's hot spot pixel: inverted = AND 1, XOR 1.
        let (x, y) = p.hot;
        let row = (31 - y) as usize;
        let xor = dib[48 + row * 4 + (x / 8) as usize] & (0x80 >> (x % 8));
        let and = dib[48 + 128 + row * 4 + (x / 8) as usize] & (0x80 >> (x % 8));
        assert!(xor != 0 && and != 0);
    }

    #[test]
    fn a_larger_pointer_is_made_in_a_larger_square() {
        let p = picture(Set::Win2000, Role::Arrow, 2);
        assert_eq!(canvas(&p), 64);
        assert_eq!(canvas(&picture(Set::Win2000, Role::Arrow, 1)), 32);
        assert_eq!(canvas(&picture(Set::Win7, Role::AppStarting, 3)), 96);
        let d = dib_bytes(&picture(Set::Win7, Role::Arrow, 1), 0);
        assert_eq!(u16::from_le_bytes([d[14], d[15]]), 32);
        assert_eq!(d.len(), 40 + 32 * 32 * 4 + 32 * 4);
    }

    #[test]
    fn an_animation_becomes_an_ani_file() {
        let p = picture(Set::Win7, Role::Wait, 1);
        let a = ani_bytes(&p);
        assert_eq!(&a[0..4], b"RIFF");
        assert_eq!(u32::from_le_bytes(a[4..8].try_into().unwrap()) as usize, a.len() - 8);
        assert_eq!(&a[8..12], b"ACON");
        assert_eq!(&a[12..16], b"anih");
        // nFrames, nSteps, the default rate.
        assert_eq!(u32::from_le_bytes(a[24..28].try_into().unwrap()), 18);
        assert_eq!(u32::from_le_bytes(a[28..32].try_into().unwrap()), 18);
        assert_eq!(u32::from_le_bytes(a[48..52].try_into().unwrap()), 3);
        let icons = a.windows(4).filter(|w| w == b"icon").count();
        assert_eq!(icons, 18);
    }
}
