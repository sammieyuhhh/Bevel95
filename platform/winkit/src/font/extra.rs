//! Characters the stored letters do not have, drawn by today's Windows when first needed (2026-12-09;
//! decisions.md, "Characters the old fonts do not have"). The core asks (`bevel_core::text::extra`);
//! this answers with GDI: the character drawn alone, in a font of the PC that really has it, at the
//! size beside the look's letters, without smoothing for the classic looks (the East Asian screen
//! fonts carry bitmap strikes at that size: what the Chinese, Japanese and Korean editions of Windows
//! 95, 98 and 2000 showed) and with ClearType for the 7 and Vista styles.
//!
//! Which font: the list Windows itself links to the look's face for characters that face lacks (its
//! font link, `SystemLink` in the registry: for Tahoma on a Western Windows MS UI Gothic, PMingLiU,
//! SimSun, Gulim, then the newer faces; for Segoe UI the newer faces first), after the face itself and
//! with a built-in copy of the classic list where the registry has none. For Han characters, which
//! Chinese and Japanese share, the selected Chinese or Japanese language comes first. Otherwise the
//! faces of the person's own East Asian language come first (their
//! Windows display language, else the language for programs that are not Unicode, else their region
//! format); without one, Windows' own order stands (Japanese first on a Western Windows). Of that
//! list the first font that has the character (its own character map, `GetFontUnicodeRanges`) draws
//! it; a font that is missing simply has nothing, and no font at all leaves "?". Nothing here is asked
//! at a program's start: only when a character first needs it, so a start can never fail here (issue
//! 6's rule), and every failure is "?", logged once.

use std::collections::HashMap;
use std::sync::{Arc, Mutex};

use bevel_core::language::Language;
use bevel_core::text::Glyph;
use bevel_core::text::extra::{Fetched, Smoothing, Source, Want};
use windows_sys::Win32::Foundation::{ERROR_SUCCESS, SIZE};
use windows_sys::Win32::Globalization::{GetSystemDefaultLCID, GetUserDefaultLCID, GetUserDefaultUILanguage};
use windows_sys::Win32::Graphics::Gdi::{
    BI_RGB, BITMAPINFO, BITMAPINFOHEADER, BLACKNESS, CLEARTYPE_QUALITY, CLIP_DEFAULT_PRECIS, CreateCompatibleDC, CreateDIBSection,
    CreateFontW, DEFAULT_CHARSET, DEFAULT_PITCH, DIB_RGB_COLORS, DeleteDC, DeleteObject, FW_BOLD, FW_NORMAL, GLYPHSET, GdiFlush,
    GetFontData, GetFontUnicodeRanges, GetTextExtentPoint32W, GetTextFaceW, GetTextMetricsW, HBITMAP, HDC, HFONT, HGDIOBJ, NONANTIALIASED_QUALITY,
    OUT_DEFAULT_PRECIS, PatBlt, SelectObject, SetBkMode, SetTextAlign, SetTextColor, TA_BASELINE, TA_LEFT, TEXTMETRICW,
    TRANSPARENT, TextOutW,
};
use windows_sys::Win32::System::Registry::{HKEY_LOCAL_MACHINE, RRF_RT_REG_MULTI_SZ, RegGetValueW};

use crate::log::log;

/// Installs Windows' drawing as this program's source of characters the stored letters lack. Called
/// once at each program's start; it asks Windows nothing until a character first needs it.
pub fn install() {
    bevel_core::text::extra::install(Arc::new(Gdi::new()));
}

/// The East Asian languages whose fonts Han characters may come from.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
enum Lang {
    Japanese,
    Simplified,
    Traditional,
    Korean,
}

fn preference(language: Language, windows: Option<Lang>) -> Option<Lang> {
    match language {
        Language::ZhCn => Some(Lang::Simplified),
        Language::ZhTw => Some(Lang::Traditional),
        Language::Ja => Some(Lang::Japanese),
        _ => windows,
    }
}

/// The faces Windows' classic font link names for Tahoma on a Western Windows 10 and 11 (the
/// registry's `SystemLink`, read on the PC 2026-12-09): used where the registry has no list.
const CLASSIC_LINK: [&str; 9] = [
    "MS UI Gothic",
    "PMingLiU",
    "SimSun",
    "Gulim",
    "Yu Gothic UI",
    "Microsoft JhengHei UI",
    "Microsoft YaHei UI",
    "Malgun Gothic",
    "Segoe UI Symbol",
];

/// Faces tried after the linked ones, for the other scripts (Thai, Georgian, symbols ...).
const AFTER: [&str; 5] = ["Tahoma", "Microsoft Sans Serif", "Segoe UI", "Leelawadee UI", "Segoe UI Symbol"];

/// Which East Asian language a face is of (`None`: none).
fn lang_of(face: &str) -> Option<Lang> {
    let f = face.to_ascii_lowercase();
    if ["ms ui gothic", "ms gothic", "ms pgothic", "meiryo", "meiryo ui", "yu gothic", "yu gothic ui", "ms mincho", "ms pmincho"].contains(&f.as_str()) {
        Some(Lang::Japanese)
    } else if ["simsun", "nsimsun", "microsoft yahei", "microsoft yahei ui", "dengxian", "simhei"].contains(&f.as_str()) {
        Some(Lang::Simplified)
    } else if ["pmingliu", "mingliu", "microsoft jhenghei", "microsoft jhenghei ui", "mingliu_hkscs"].contains(&f.as_str()) {
        Some(Lang::Traditional)
    } else if ["gulim", "gulimche", "dotum", "dotumche", "batang", "batangche", "gungsuh", "malgun gothic"].contains(&f.as_str()) {
        Some(Lang::Korean)
    } else {
        None
    }
}

/// The East Asian language of a Windows language id (LANGID), if it is one.
fn lang_of_id(id: u32) -> Option<Lang> {
    let (primary, sub) = (id & 0x3FF, (id >> 10) & 0x3F);
    match primary {
        0x11 => Some(Lang::Japanese),
        0x12 => Some(Lang::Korean),
        // Chinese: Taiwan (1), Hong Kong (3), Macao (5) and the generic Traditional (0x1F) write
        // Traditional characters; the PRC (2), Singapore (4) and the generic one (0) Simplified.
        0x04 => Some(if matches!(sub, 1 | 3 | 5 | 0x1F) { Lang::Traditional } else { Lang::Simplified }),
        _ => None,
    }
}

/// The person's own East Asian language, if they have one (see the module's note).
fn preferred() -> Option<Lang> {
    // SAFETY: plain queries.
    let (ui, system, user) = unsafe { (u32::from(GetUserDefaultUILanguage()), GetSystemDefaultLCID(), GetUserDefaultLCID()) };
    lang_of_id(ui).or_else(|| lang_of_id(system & 0xFFFF)).or_else(|| lang_of_id(user & 0xFFFF))
}

/// The faces Windows links to `face` (`SystemLink`), in its order; empty where there is no list.
fn system_link(face: &str) -> Vec<String> {
    let key: Vec<u16> = "SOFTWARE\\Microsoft\\Windows NT\\CurrentVersion\\FontLink\\SystemLink\0".encode_utf16().collect();
    let value: Vec<u16> = face.encode_utf16().chain([0]).collect();
    let mut size = 0u32;
    // SAFETY: the size query: valid strings, no buffer.
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_MULTI_SZ, std::ptr::null_mut(), std::ptr::null_mut(), &mut size) };
    if r != ERROR_SUCCESS || size == 0 || size > 64 * 1024 {
        return Vec::new();
    }
    let mut buf = vec![0u16; (size as usize).div_ceil(2)];
    let mut got = (buf.len() * 2) as u32;
    // SAFETY: a buffer of the size given.
    let r = unsafe { RegGetValueW(HKEY_LOCAL_MACHINE, key.as_ptr(), value.as_ptr(), RRF_RT_REG_MULTI_SZ, std::ptr::null_mut(), buf.as_mut_ptr().cast(), &mut got) };
    if r != ERROR_SUCCESS {
        return Vec::new();
    }
    // Each entry "FILE.TTC,Face[,scale,scale]".
    buf[..(got as usize / 2).min(buf.len())]
        .split(|&c| c == 0)
        .filter_map(|e| String::from_utf16(e).ok())
        .filter_map(|e| e.split(',').nth(1).map(|f| f.trim().to_string()))
        .filter(|f| !f.is_empty())
        .collect()
}

/// The faces to try, in order, beside a look whose face is `base` (see the module's note).
fn order(base: &str, link: Vec<String>, pref: Option<Lang>) -> Vec<String> {
    let link = if link.is_empty() { CLASSIC_LINK.iter().map(|s| s.to_string()).collect() } else { link };
    let mut faces: Vec<String> = Vec::new();
    // A local Windows link may omit a different language's face even when it is installed.
    let missing = CLASSIC_LINK.iter().filter(|f| pref.is_some() && lang_of(f) == pref).map(|s| s.to_string());
    for f in std::iter::once(base.to_string()).chain(link).chain(missing).chain(AFTER.iter().map(|s| s.to_string())) {
        if !faces.iter().any(|g| g.eq_ignore_ascii_case(&f)) {
            faces.push(f);
        }
    }
    // The person's language's faces before the other East Asian ones (stable: each keeps Windows'
    // order among its own).
    if let Some(p) = pref {
        let first = faces.iter().position(|f| lang_of(f).is_some()).unwrap_or(faces.len());
        let (head, tail) = faces.split_at(first);
        let (mine, others): (Vec<String>, Vec<String>) = tail.iter().cloned().partition(|f| lang_of(f) == Some(p));
        faces = head.iter().cloned().chain(mine).chain(others).collect();
    }
    faces
}

/// The side of the square Windows draws one character into, and where its pen starts.
const SIDE: i32 = 80;
const PEN: i32 = 16;

/// Windows' drawing, behind one lock: one memory picture, the fonts made so far, each face's
/// character map.
struct Gdi {
    state: Mutex<Option<State>>,
    pref: Option<Lang>,
}

struct State {
    dc: HDC,
    dib: HBITMAP,
    old: HGDIOBJ,
    bits: *mut u32,
    fonts: HashMap<(String, i32, bool, bool, u8), HFONT>,
    /// Each face's characters (as `GetFontUnicodeRanges` gives them: first and count), `None` for
    /// one that could not be asked.
    maps: HashMap<String, Option<Vec<(u16, u16)>>>,
    orders: HashMap<(&'static str, Option<Lang>), Vec<String>>,
    failed: bool,
}

// SAFETY: the handles and the picture's memory belong to this process and are used only behind the
// `Gdi` lock, by one thread at a time; GDI's memory DCs and fonts may be used from any thread.
unsafe impl Send for State {}

impl Drop for State {
    fn drop(&mut self) {
        // SAFETY: the objects this state made, freed once.
        unsafe {
            SelectObject(self.dc, self.old);
            DeleteObject(self.dib);
            for (_, f) in self.fonts.drain() {
                DeleteObject(f);
            }
            DeleteDC(self.dc);
        }
    }
}

impl Gdi {
    fn new() -> Gdi {
        Gdi { state: Mutex::new(None), pref: preferred() }
    }
}

/// A memory picture of `SIDE` × `SIDE`, 32 bits a pixel, with its DC (`None`: Windows refused).
fn make_state() -> Option<State> {
    // SAFETY: a memory DC and a DIB section owned by the state; every handle checked.
    unsafe {
        let dc = CreateCompatibleDC(std::ptr::null_mut());
        if dc.is_null() {
            return None;
        }
        let mut info: BITMAPINFO = std::mem::zeroed();
        info.bmiHeader = BITMAPINFOHEADER {
            biSize: std::mem::size_of::<BITMAPINFOHEADER>() as u32,
            biWidth: SIDE,
            biHeight: -SIDE,
            biPlanes: 1,
            biBitCount: 32,
            biCompression: BI_RGB,
            ..std::mem::zeroed()
        };
        let mut bits: *mut std::ffi::c_void = std::ptr::null_mut();
        let dib = CreateDIBSection(dc, &info, DIB_RGB_COLORS, &mut bits, std::ptr::null_mut(), 0);
        if dib.is_null() || bits.is_null() {
            if !dib.is_null() {
                DeleteObject(dib);
            }
            DeleteDC(dc);
            return None;
        }
        let old = SelectObject(dc, dib);
        SetBkMode(dc, TRANSPARENT as i32);
        SetTextAlign(dc, TA_LEFT | TA_BASELINE);
        SetTextColor(dc, 0x00FF_FFFF);
        Some(State { dc, dib, old, bits: bits.cast(), fonts: HashMap::new(), maps: HashMap::new(), orders: HashMap::new(), failed: false })
    }
}

impl State {
    /// `face` at `em` pixels, regular or bold, of `quality` (made once, kept).
    fn font(&mut self, face: &str, em: i32, bold: bool, italic: bool, quality: u8) -> Option<HFONT> {
        let key = (face.to_string(), em, bold, italic, quality);
        if let Some(&f) = self.fonts.get(&key) {
            return Some(f);
        }
        let name: Vec<u16> = face.encode_utf16().chain([0]).collect();
        let weight = (if bold { FW_BOLD } else { FW_NORMAL }) as i32;
        // SAFETY: a plain call with a NUL-terminated face name.
        let f = unsafe {
            CreateFontW(-em, 0, 0, 0, weight, u32::from(italic), 0, 0, u32::from(DEFAULT_CHARSET), u32::from(OUT_DEFAULT_PRECIS), u32::from(CLIP_DEFAULT_PRECIS), u32::from(quality), u32::from(DEFAULT_PITCH), name.as_ptr())
        };
        if f.is_null() {
            return None;
        }
        self.fonts.insert(key, f);
        Some(f)
    }

    /// Whether `face` has `unit` in its own character map (asked once per face).
    fn has(&mut self, face: &str, unit: u16, em: i32) -> bool {
        if !self.maps.contains_key(face) {
            let map = self.font(face, em, false, false, NONANTIALIASED_QUALITY).and_then(|f| self.map_of(f, face));
            self.maps.insert(face.to_string(), map);
        }
        self.maps.get(face).and_then(|m| m.as_ref()).is_some_and(|ranges| {
            let k = ranges.partition_point(|&(low, _)| low <= unit);
            k > 0 && {
                let (low, n) = ranges[k - 1];
                u32::from(unit) < u32::from(low) + u32::from(n)
            }
        })
    }

    /// The character map of the font Windows gave for `face`, or `None` when Windows gave another
    /// font instead (a face that is not installed is never refused by CreateFontW: a substitute,
    /// usually Arial, comes in its place; it must not count as `face`).
    fn map_of(&mut self, font: HFONT, face: &str) -> Option<Vec<(u16, u16)>> {
        // SAFETY: the font is selected for the calls and the old one put back; every buffer is of
        // the size given or GDI asked for, the GLYPHSET's in u32s so that it is aligned.
        unsafe {
            let old = SelectObject(self.dc, font);
            let mut name = [0u16; 64];
            GetTextFaceW(self.dc, name.len() as i32, name.as_mut_ptr());
            let end = name.iter().position(|&c| c == 0).unwrap_or(name.len());
            let given = String::from_utf16_lossy(&name[..end]);
            // The family's name as Windows gives it, else any of its names (a Japanese Windows may
            // give MS Gothic's Japanese name for the English one asked).
            let is_face = given.eq_ignore_ascii_case(face) || family_names(self.dc).iter().any(|f| f.eq_ignore_ascii_case(face));
            if !is_face {
                SelectObject(self.dc, old);
                return None;
            }
            let size = GetFontUnicodeRanges(self.dc, std::ptr::null_mut());
            let mut ranges = None;
            if size as usize >= std::mem::size_of::<GLYPHSET>() && size < 1 << 20 {
                let mut buf = vec![0u32; (size as usize).div_ceil(4)];
                let set = buf.as_mut_ptr().cast::<GLYPHSET>();
                if GetFontUnicodeRanges(self.dc, set) == size {
                    let n = ((*set).cRanges as usize).min((size as usize - 16) / 4);
                    let first = std::ptr::addr_of!((*set).ranges).cast::<windows_sys::Win32::Graphics::Gdi::WCRANGE>();
                    let mut v: Vec<(u16, u16)> = (0..n).map(|i| { let r = *first.add(i); (r.wcLow, r.cGlyphs) }).collect();
                    v.sort_unstable();
                    ranges = Some(v);
                }
            }
            SelectObject(self.dc, old);
            ranges
        }
    }

    /// `ch` drawn with `face` to fit `want` (`None`: nothing could be drawn).
    fn draw(&mut self, face: &str, want: &Want, ch: char) -> Option<Fetched> {
        let smooth = want.smoothing == Smoothing::ClearType;
        let quality = if smooth { CLEARTYPE_QUALITY } else { NONANTIALIASED_QUALITY };
        let font = self.font(face, want.em, want.bold, want.face == "Segoe UI Italic", quality)?;
        let mut unit = [0u16; 2];
        let unit = ch.encode_utf16(&mut unit);
        let base = PEN + want.ascent;
        // SAFETY: the font selected for the drawing and put back; the picture is SIDE × SIDE pixels
        // of 32 bits, read only after GdiFlush.
        let (advance, pixels) = unsafe {
            let old = SelectObject(self.dc, font);
            let mut tm: TEXTMETRICW = std::mem::zeroed();
            let mut size = SIZE { cx: 0, cy: 0 };
            let ok = GetTextMetricsW(self.dc, &mut tm) != 0 && GetTextExtentPoint32W(self.dc, unit.as_ptr(), unit.len() as i32, &mut size) != 0;
            PatBlt(self.dc, 0, 0, SIDE, SIDE, BLACKNESS);
            let drawn = ok && TextOutW(self.dc, PEN, base, unit.as_ptr(), unit.len() as i32) != 0;
            GdiFlush();
            SelectObject(self.dc, old);
            if !drawn {
                return None;
            }
            (size.cx - tm.tmOverhang, std::slice::from_raw_parts(self.bits, (SIDE * SIDE) as usize).to_vec())
        };
        if !(0..=SIDE - PEN).contains(&advance) {
            return None;
        }
        // The ink's box in the picture.
        let lit = |p: u32| p & 0x00FF_FFFF != 0;
        let (mut x0, mut x1, mut y0, mut y1) = (SIDE, -1, SIDE, -1);
        for y in 0..SIDE {
            for x in 0..SIDE {
                if lit(pixels[(y * SIDE + x) as usize]) {
                    (x0, x1, y0, y1) = (x0.min(x), x1.max(x), y0.min(y), y1.max(y));
                }
            }
        }
        if x1 < 0 {
            return Some(Fetched { glyph: Glyph { ch, advance, ink_x: 0, ink_w: 0, ink: Vec::new() }, levels: Vec::new() });
        }
        // Into the look's cell, on its baseline; ink that would stand above or below the cell is
        // moved in where it fits. For a taller glyph, try a smaller strike before cutting a stroke.
        let (top, bottom) = (PEN, PEN + want.height - 1);
        if y1 - y0 > bottom - top && want.em > 1 {
            return self.draw(face, &Want { em: want.em - 1, ..*want }, ch);
        }
        let shift = if y0 < top {
            top - y0
        } else if y1 > bottom {
            bottom - y1
        } else {
            0
        };
        let w = x1 - x0 + 1;
        let mut ink = Vec::with_capacity((w * want.height) as usize);
        let mut levels = Vec::new();
        for row in 0..want.height {
            let y = top + row - shift;
            for x in x0..=x1 {
                let p = if (0..SIDE).contains(&y) { pixels[(y * SIDE + x) as usize] } else { 0 };
                if smooth {
                    let (r, g, b) = ((p >> 16) & 255, (p >> 8) & 255, p & 255);
                    let l = [level(r), level(g), level(b)];
                    ink.push(l.iter().any(|&v| v >= 3));
                    levels.extend(l);
                } else {
                    ink.push(lit(p) && ((p >> 16) & 255).max((p >> 8) & 255).max(p & 255) >= 128);
                }
            }
        }
        Some(Fetched { glyph: Glyph { ch, advance, ink_x: x0 - PEN, ink_w: w, ink }, levels })
    }
}

/// The family names (name ids 1 and 16, Windows' own records, every language) of the font
/// selected into `dc`, read from its `name` table; empty where it has none (a bitmap font).
fn family_names(dc: HDC) -> Vec<String> {
    const NAME: u32 = u32::from_le_bytes(*b"name");
    // SAFETY: a size query, then a buffer of that size.
    let bytes = unsafe {
        let n = GetFontData(dc, NAME, 0, std::ptr::null_mut(), 0);
        if n == u32::MAX || n == 0 || n > 1 << 20 {
            return Vec::new();
        }
        let mut b = vec![0u8; n as usize];
        if GetFontData(dc, NAME, 0, b.as_mut_ptr().cast(), n) != n {
            return Vec::new();
        }
        b
    };
    let u16_at = |at: usize| bytes.get(at..at + 2).map(|b| u16::from_be_bytes([b[0], b[1]]));
    let (Some(count), Some(strings)) = (u16_at(2), u16_at(4)) else { return Vec::new() };
    let mut out = Vec::new();
    for k in 0..usize::from(count) {
        let r = 6 + k * 12;
        let field = |i: usize| u16_at(r + i * 2);
        let (Some(platform), Some(id), Some(len), Some(off)) = (field(0), field(3), field(4), field(5)) else { break };
        if platform != 3 || !(id == 1 || id == 16) {
            continue;
        }
        let at = usize::from(strings) + usize::from(off);
        if let Some(raw) = bytes.get(at..at + usize::from(len)) {
            let units: Vec<u16> = raw.as_chunks::<2>().0.iter().map(|&c| u16::from_be_bytes(c)).collect();
            out.push(String::from_utf16_lossy(&units));
        }
    }
    out
}

/// A ClearType channel's coverage as one of the stored letters' seven levels: the nearest of the
/// values GDI gives on Windows 11 with its default contrast (white on black, measured by the probe of
/// 2026-12-09: 0, 58, 102, 144, 182, 219, 255; Windows 7's own were others, `text::segoe`).
fn level(v: u32) -> u8 {
    const LEVELS: [u32; 7] = [0, 58, 102, 144, 182, 219, 255];
    LEVELS.iter().enumerate().min_by_key(|&(_, &l)| l.abs_diff(v)).map_or(0, |(k, _)| k as u8)
}

/// The face Windows' own font list starts from beside a look's face: MS Sans Serif (a bitmap font
/// without a font link) has its TrueType successor's; Segoe UI (7, Vista) its own; everything else
/// Tahoma's, the classic list.
fn base_of(want: &Want) -> &'static str {
    if want.smoothing == Smoothing::ClearType && !want.face.starts_with("Tahoma") {
        "Segoe UI"
    } else if want.face.eq_ignore_ascii_case("MS Sans Serif") {
        "Microsoft Sans Serif"
    } else {
        "Tahoma"
    }
}

impl Source for Gdi {
    fn store_filled(&self) {
        log(&format!(
            "extra letters: the store of fetched characters is full ({} kept); the least recently used are let go and fetched again when needed",
            bevel_core::text::extra::LIMIT
        ));
    }

    fn fetch(&self, want: &Want, ch: char) -> Option<Fetched> {
        let mut unit = [0u16; 2];
        if ch.encode_utf16(&mut unit).len() != 1 || want.em <= 0 || want.em > 40 || want.height <= 0 || want.height > 48 {
            return None;
        }
        let mut guard = self.state.lock().ok()?;
        if guard.is_none() {
            match make_state() {
                Some(s) => *guard = Some(s),
                None => {
                    static ONCE: std::sync::Once = std::sync::Once::new();
                    ONCE.call_once(|| log("extra letters: Windows gave no memory picture to draw characters the stored letters lack; they stay \"?\""));
                    return None;
                }
            }
        }
        let state = guard.as_mut()?;
        let base = base_of(want);
        let pref = preference(want.language, self.pref);
        let faces = state.orders.entry((base, pref)).or_insert_with(|| {
            let faces = order(base, system_link(base), pref);
            log(&format!("extra letters: beside {base}, the fonts tried in order: {} (East Asian language first: {pref:?})", faces.join(", ")));
            faces
        }).clone();
        for face in &faces {
            if state.has(face, unit[0], want.em) {
                let got = state.draw(face, want, ch);
                if got.is_none() && !state.failed {
                    state.failed = true;
                    log("extra letters: Windows could not draw a character a font has; it shows as \"?\" (logged once)");
                }
                return got;
            }
        }
        None
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "writes the translated layout measurements from the installed fonts"]
    fn regenerate_translation_metrics() {
        bevel_core::text::extra::fixtures::write_metrics(&Gdi::new());
    }

    #[test]
    #[ignore = "writes only the extra letters requested by the translated golden pictures"]
    fn regenerate_translation_glyphs() {
        bevel_core::text::extra::fixtures::write_glyphs(&Gdi::new());
    }

    fn want(face: &str, bold: bool, smoothing: Smoothing) -> Want<'_> {
        Want { language: Language::En, face, em: 12, height: 13, ascent: 11, bold, smoothing }
    }

    /// The order: the look's face, then Windows' list with the person's language first.
    #[test]
    fn chosen_han_forms_override_the_pc_and_survive_a_sparse_font_link() {
        let pc = Some(Lang::Japanese);
        assert_eq!(preference(Language::ZhCn, pc), Some(Lang::Simplified));
        assert_eq!(preference(Language::ZhTw, pc), Some(Lang::Traditional));
        assert_eq!(preference(Language::Ja, Some(Lang::Korean)), pc);
        assert_eq!(preference(Language::Ru, pc), pc);
        let faces = order("Tahoma", vec!["MS UI Gothic".into()], preference(Language::ZhCn, pc));
        assert_eq!(faces[1], "SimSun");
    }

    #[test]
    fn the_person_s_language_comes_first() {
        let link: Vec<String> = CLASSIC_LINK.iter().map(|s| s.to_string()).collect();
        let none = order("Tahoma", link.clone(), None);
        assert_eq!(&none[..5], ["Tahoma", "MS UI Gothic", "PMingLiU", "SimSun", "Gulim"]);
        let zh = order("Tahoma", link.clone(), Some(Lang::Simplified));
        assert_eq!(&zh[..4], ["Tahoma", "SimSun", "Microsoft YaHei UI", "MS UI Gothic"]);
        let ko = order("Tahoma", link, Some(Lang::Korean));
        assert_eq!(&ko[..3], ["Tahoma", "Gulim", "Malgun Gothic"]);
        assert_eq!(order("Tahoma", Vec::new(), None)[1], "MS UI Gothic", "the built-in list without a registry's");
        assert_eq!(lang_of_id(0x0411), Some(Lang::Japanese));
        assert_eq!(lang_of_id(0x0804), Some(Lang::Simplified));
        assert_eq!(lang_of_id(0x0404), Some(Lang::Traditional));
        assert_eq!(lang_of_id(0x0C04), Some(Lang::Traditional));
        assert_eq!(lang_of_id(0x0409), None);
    }

    /// A face that is not installed has nothing, though Windows hands a substitute for it; an
    /// installed one has its characters.
    #[test]
    fn a_face_that_is_not_installed_has_nothing() {
        let mut state = make_state().expect("a memory picture");
        assert!(!state.has("Bevel95 No Such Face", u16::from(b'A'), 12), "the substitute does not count");
        assert!(state.has("Tahoma", u16::from(b'A'), 12));
    }

    /// Whatever fonts the PC has: a glyph that comes is of the cell's size, the same each time, and
    /// never panics; a character no font has is `None`.
    #[test]
    fn what_comes_fits_the_cell() {
        let gdi = Gdi::new();
        for (face, bold, smoothing) in [("MS Sans Serif", false, Smoothing::None), ("Tahoma", true, Smoothing::None), ("Segoe UI", false, Smoothing::ClearType)] {
            let w = Want { height: if smoothing == Smoothing::ClearType { 16 } else { 13 }, ..want(face, bold, smoothing) };
            for ch in ['中', 'あ', '한', '\u{0E01}', '\u{FFFD}'] {
                let a = gdi.fetch(&w, ch);
                if let Some(f) = &a {
                    assert_eq!(f.glyph.ink.len(), (f.glyph.ink_w * w.height) as usize);
                    if smoothing == Smoothing::ClearType {
                        assert_eq!(f.levels.len(), f.glyph.ink.len() * 3);
                    }
                }
                assert_eq!(a, gdi.fetch(&w, ch), "the same each time");
            }
        }
        assert!(gdi.fetch(&want("Tahoma", false, Smoothing::None), '\u{10FFFF}').is_none());
    }

    /// The probe's timings in Rust (ignored: this PC's fonts): 1, 100 and 3,000 distinct Han
    /// characters fetched through the store, release or debug as built.
    #[test]
    #[ignore = "this PC's fonts; prints timings"]
    fn fetching_timings() {
        for (label, first) in [("first", 0x4E00u32), ("100", 0x5000), ("3000", 0x6000)] {
            let n = match label { "first" => 1, "100" => 100, _ => 3000 };
            let gdi = Gdi::new();
            let w = want("MS Sans Serif", false, Smoothing::None);
            gdi.fetch(&w, 'x');
            let t = std::time::Instant::now();
            let found = (first..first + n).filter_map(char::from_u32).filter(|&c| gdi.fetch(&w, c).is_some()).count();
            println!("{n} characters: {:?} ({found} found, {:.1} us each)", t.elapsed(), t.elapsed().as_secs_f64() * 1e6 / f64::from(n));
        }
    }
}
