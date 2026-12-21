//! Characters the stored letters do not have (Chinese, Japanese, Korean, Thai and the rest), fetched
//! from today's Windows when first needed (2026-12-09; decisions.md, "Characters the old fonts do not
//! have").
//!
//! The core knows no Windows: a program's Windows side installs a `Source` once at its start
//! (`install`), and `Font::glyph`, the one place every width and every drawing goes through, asks it
//! for a character the font lacks. What comes back is kept in one store per process (`find`), so each
//! character of each face is fetched once, on whatever thread first needs it, and every later
//! measuring and drawing, on every thread, gets the same glyph. Without a source (the headless tests,
//! a source that fails) everything is as before: Windows 95's best fit, else "?".
//!
//! A fetched glyph is cut to the font's own cell (its height and baseline), so a line of mixed text
//! keeps the look's line height; it is a plain 1-bit glyph for the classic looks, ClearType levels
//! for the 7 and Vista styles' Segoe UI (`Smoothing::ClearType`), and full ink for XP's smoothed
//! caption letters (East Asian screen fonts at that size are bitmap strikes, never smoothed).

use std::cell::RefCell;
use std::collections::{HashMap, HashSet};
use std::hash::{Hash, Hasher};
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, LazyLock, Mutex, OnceLock};

use super::{Font, Glyph};
use crate::language::Language;

#[cfg(any(test, feature = "builtin-art"))]
pub mod fixtures;
#[cfg(any(test, feature = "builtin-art"))]
pub use fixtures::with_metrics;

/// How the look draws its letters, and so how a fetched glyph must come.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum Smoothing {
    /// Plain 1-bit letters (95, 98, 2000, XP's bar and windows; also XP's smoothed captions: see the
    /// module's note).
    None,
    /// ClearType, as the 7 and Vista styles' stored Segoe UI: per pixel a level 0..=6 of red, green
    /// and blue (`Fetched::levels`).
    ClearType,
}

/// What a fetched glyph must fit: the look's font it stands beside.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Want<'a> {
    /// Which interface language to prefer for Han forms. The request and cache key must agree
    /// even if the setting changes while a glyph is being drawn.
    pub language: Language,
    /// The look's face ("MS Sans Serif", "Tahoma", "Segoe UI", "Trebuchet MS", "Verdana", ...): the
    /// Windows side picks its list of fonts by it.
    pub face: &'a str,
    /// Pixels per em to draw the character at (`Font::fallback_em`).
    pub em: i32,
    /// The font's cell: the glyph's ink is `height` rows, from the cell's top.
    pub height: i32,
    /// The cell's top to the baseline: the fetched character stands on the same baseline.
    pub ascent: i32,
    /// Whether the look's letters here are bold (title bars, the default menu entry).
    pub bold: bool,
    pub smoothing: Smoothing,
}

/// One fetched character.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Fetched {
    /// Its advance, ink box and ink (`ink_w` × `Want::height`), as the stored letters' glyphs.
    pub glyph: Glyph,
    /// For `Smoothing::ClearType`: the coverage level (0..=6) of red, green and blue of each pixel
    /// of the ink box (`ink_w` × height × 3); empty otherwise (taken from the ink if missing).
    pub levels: Vec<u8>,
}

/// Where fetched characters come from: the Windows side's drawing (bevel-winkit's `font::extra`),
/// or a test's stand-in. Called from any thread that measures or draws; it should answer in well
/// under a millisecond (it is asked once per character and face, while a line is measured).
pub trait Source: Send + Sync {
    /// `ch` drawn to fit `want`, or `None` when no font of the PC has it (it stays "?").
    fn fetch(&self, want: &Want, ch: char) -> Option<Fetched>;
    /// Told once per program when the store first fills and begins to let go of the least recently
    /// used characters (the Windows side logs it; no character is told).
    fn store_filled(&self) {}
}

/// What the store keeps for one character of one face. Shared (`Arc`): the store may let go of it
/// while a measuring or a drawing still holds it; it is freed when the last holder lets go.
#[derive(Debug)]
pub struct Extra {
    pub glyph: Glyph,
    /// ClearType levels (ClearType fonts only).
    pub(super) levels: Vec<u8>,
    /// Shares of ink, 0..=255 (smoothed fonts only: full where the glyph has ink).
    pub(super) gray: Vec<u8>,
}

/// The most characters one program keeps found (every face counted apart). A folder of names in
/// one script needs a few hundred; this is room for every common Han character of two faces. A
/// glyph keeps a byte a pixel of its ink box (a 12 × 13 box: 156) and, for ClearType letters,
/// three more (468), with the bookkeeping about 0.3 KB for plain letters and 0.8 KB for ClearType
/// ones: at most about 5 and 13 MB. When full, the least recently used quarter is let go
/// (`Store::make_room`), so the store recovers: a run of characters seen once (a title cycling
/// through them) cannot shut out the names shown every paint.
pub const LIMIT: usize = 16_384;

/// The most "no font has it" answers kept (apart from the glyphs, so they never take a glyph's
/// place); when full they are forgotten all at once (asking again is cheap and gives the same).
pub const MISS_LIMIT: usize = 4_096;

static NEXT_SOURCE: AtomicU64 = AtomicU64::new(1);

/// A source in force: its id (its store), itself, and its store's limit.
#[derive(Clone)]
struct Entry {
    id: u64,
    source: Arc<dyn Source>,
    limit: usize,
}

static INSTALLED: OnceLock<Entry> = OnceLock::new();

thread_local! {
    /// A test's own source on its own thread (`with_source`), before the installed one.
    static OVERRIDE: RefCell<Option<Entry>> = const { RefCell::new(None) };
}

/// One source's kept characters. `used` is a counter of lookups: the least recently used have
/// the smallest.
#[derive(Default)]
struct Store {
    glyphs: HashMap<(u64, char), (Arc<Extra>, u64)>,
    misses: HashSet<(u64, char)>,
    tick: u64,
    filled: bool,
}

impl Store {
    /// Room for one more glyph within `limit`: the least recently used quarter let go. True the
    /// first time it was needed (to be told once).
    fn make_room(&mut self, limit: usize) -> bool {
        if self.glyphs.len() < limit.max(1) {
            return false;
        }
        let mut used: Vec<u64> = self.glyphs.values().map(|&(_, u)| u).collect();
        let k = (used.len() / 4).max(1) - 1;
        let (_, &mut line, _) = used.select_nth_unstable(k);
        self.glyphs.retain(|_, &mut (_, u)| u > line);
        !std::mem::replace(&mut self.filled, true)
    }
}

static STORES: LazyLock<Mutex<HashMap<u64, Store>>> = LazyLock::new(|| Mutex::new(HashMap::new()));

/// Installs the program's source, once, at its start (a second call changes nothing: false).
pub fn install(source: Arc<dyn Source>) -> bool {
    INSTALLED.set(Entry { id: NEXT_SOURCE.fetch_add(1, Ordering::Relaxed), source, limit: LIMIT }).is_ok()
}

/// Whether a source is installed (or a test's is in force on this thread).
pub fn installed() -> bool {
    current().is_some()
}

/// Runs `work` with `source` in force on this thread only (the tests: each test's source apart,
/// the installed one and the other threads untouched). Its glyphs are kept apart from every other
/// source's.
pub fn with_source<R>(source: Arc<dyn Source>, work: impl FnOnce() -> R) -> R {
    with_source_limited(source, LIMIT, work)
}

/// `with_source` with a store of `limit` glyphs (the tests of a full store).
pub fn with_source_limited<R>(source: Arc<dyn Source>, limit: usize, work: impl FnOnce() -> R) -> R {
    with_entry(Entry { id: NEXT_SOURCE.fetch_add(1, Ordering::Relaxed), source, limit }, work)
}

fn with_entry<R>(entry: Entry, work: impl FnOnce() -> R) -> R {
    let before = OVERRIDE.with(|o| o.borrow_mut().replace(entry));
    struct Restore(Option<Entry>);
    impl Drop for Restore {
        fn drop(&mut self) {
            let before = self.0.take();
            OVERRIDE.with(|o| *o.borrow_mut() = before);
        }
    }
    let _restore = Restore(before);
    work()
}

fn current() -> Option<Entry> {
    OVERRIDE.with(|o| o.borrow().clone()).or_else(|| INSTALLED.get().cloned())
}

/// How many glyphs the store of the source in force keeps now, and how many "no font has it"
/// answers.
pub fn kept() -> (usize, usize) {
    let Some(entry) = current() else { return (0, 0) };
    STORES.lock().ok().and_then(|s| s.get(&entry.id).map(|s| (s.glyphs.len(), s.misses.len()))).unwrap_or((0, 0))
}

/// The precomposed character a display group stands for: a Hangul leading consonant and vowel
/// (U+1100.., U+1161..) as their syllable, a syllable without a final and a final consonant
/// (U+11A8..) as the syllable with it (the standard arithmetic of Unicode's Hangul), and a kana
/// with the combining voiced or semi-voiced mark (U+3099, U+309A) as the voiced kana (names from
/// macOS and many zip archives come so decomposed). `None`: they do not compose.
pub fn compose(a: char, b: char) -> Option<char> {
    let (a32, b32) = (a as u32, b as u32);
    if (0x1100..=0x1112).contains(&a32) && (0x1161..=0x1175).contains(&b32) {
        return char::from_u32(0xAC00 + ((a32 - 0x1100) * 21 + (b32 - 0x1161)) * 28);
    }
    if (0xAC00..=0xD7A3).contains(&a32) && (a32 - 0xAC00) % 28 == 0 && (0x11A8..=0x11C2).contains(&b32) {
        return char::from_u32(a32 + (b32 - 0x11A7));
    }
    let voiced = |base: u32| -> Option<u32> {
        // Hiragana, then katakana 0x60 above with a few of their own.
        let h = if (0x30A1..=0x30FE).contains(&base) { base - 0x60 } else { base };
        let katakana = h != base;
        let plain = matches!(h, 0x304B | 0x304D | 0x304F | 0x3051 | 0x3053 | 0x3055 | 0x3057 | 0x3059 | 0x305B | 0x305D | 0x305F | 0x3061 | 0x3064 | 0x3066 | 0x3068 | 0x306F | 0x3072 | 0x3075 | 0x3078 | 0x307B | 0x309D);
        let k = if katakana { 0x60 } else { 0 };
        if plain {
            Some(h + 1 + k)
        } else if h == 0x3046 {
            Some(if katakana { 0x30F4 } else { 0x3094 })
        } else if katakana && (0x30EF..=0x30F2).contains(&base) {
            Some(base + 8)
        } else {
            None
        }
    };
    match b32 {
        0x3099 => voiced(a32).and_then(char::from_u32),
        0x309A => {
            let h = if (0x30A1..=0x30FE).contains(&a32) { a32 - 0x60 } else { a32 };
            let k = if h == a32 { 0 } else { 0x60 };
            matches!(h, 0x306F | 0x3072 | 0x3075 | 0x3078 | 0x307B).then(|| h + 2 + k).and_then(char::from_u32)
        }
        _ => None,
    }
}

/// Whether `ch` may join the character before it into one display group (`compose`): a Hangul
/// vowel or final consonant, or a combining voiced mark. Text without one is one group per
/// character, the fast and usual case.
pub fn joiner(ch: char) -> bool {
    matches!(ch as u32, 0x1161..=0x1175 | 0x11A8..=0x11C2 | 0x3099 | 0x309A)
}

/// The display groups of `text`, each as (the character shown, how many characters of `text` it
/// stands for): composed where `compose` composes, else one per character. Only for showing: the
/// text itself (the name on disk, comparisons, sorting, typing) keeps its own characters.
pub fn groups(text: &str) -> Groups<'_> {
    Groups { chars: text.chars().peekable() }
}

pub struct Groups<'a> {
    chars: std::iter::Peekable<std::str::Chars<'a>>,
}

impl Iterator for Groups<'_> {
    type Item = (char, usize);
    fn next(&mut self) -> Option<(char, usize)> {
        let mut shown = self.chars.next()?;
        let mut n = 1;
        while let Some(&next) = self.chars.peek() {
            match joiner(next).then(|| compose(shown, next)).flatten() {
                Some(c) => {
                    shown = c;
                    n += 1;
                    self.chars.next();
                }
                None => break,
            }
        }
        Some((shown, n))
    }
}

/// The character positions in `text` where a display group begins, and its end (`text`'s length
/// in characters): the only places for a caret.
pub fn stops(text: &str) -> Vec<usize> {
    let mut out = vec![0];
    let mut at = 0;
    for (_, n) in groups(text) {
        at += n;
        out.push(at);
    }
    out
}

/// Whether `text` holds a character that can join its neighbour (`joiner`).
pub fn has_joiners(text: &str) -> bool {
    text.chars().any(joiner)
}

/// Characters of East Asian writing (Han, kana, Hangul, Bopomofo, Yi, the CJK symbols and the
/// fullwidth forms): fetched before Windows 95's best fit is tried (a fullwidth "Ａ" in a Japanese
/// name stays fullwidth), and a line may break between any two of them (`break_before`).
pub fn east_asian(ch: char) -> bool {
    matches!(
        ch as u32,
        0x1100..=0x11FF
            | 0x2E80..=0x2FDF
            | 0x2FF0..=0x303F
            | 0x3041..=0x33FF
            | 0x3400..=0x4DBF
            | 0x4E00..=0x9FFF
            | 0xA000..=0xA4CF
            | 0xA960..=0xA97F
            | 0xAC00..=0xD7AF
            | 0xD7B0..=0xD7FF
            | 0xF900..=0xFAFF
            | 0xFE30..=0xFE4F
            | 0xFF00..=0xFF60
            | 0xFFE0..=0xFFE6
    )
}

/// Whether a character the font lacks is asked of the source at all. Not: ASCII and controls; the
/// right-to-left scripts (Hebrew, Arabic, Syriac, Thaana, N'Ko and their presentation forms) and the
/// scripts whose letters must be shaped or reordered (the Indic scripts, Tibetan, Myanmar, Khmer,
/// Mongolian and the like): drawn letter by letter, left to right and unshaped, they would read
/// wrong, which is worse than the honest "?" (decisions.md); private-use characters; and everything
/// beyond the Basic Multilingual Plane (emoji, the rare Han of the extensions).
pub fn fetchable(ch: char) -> bool {
    let c = ch as u32;
    let complex = matches!(
        c,
        0x0590..=0x08FF
            | 0x0900..=0x0DFF
            | 0x0F00..=0x0FFF
            | 0x1000..=0x109F
            | 0x1700..=0x18AF
            | 0x1900..=0x1AFF
            | 0x1B00..=0x1CFF
            | 0xA800..=0xA95F
            | 0xA980..=0xAAFF
            | 0xABC0..=0xABFF
            | 0xFB1D..=0xFDFF
            | 0xFE70..=0xFEFF
            // Hangul's conjoining letters and the combining voiced marks left over where they do not
            // compose (`groups`: old Hangul letters, a mark after a character without a voiced
            // form): drawn alone they stand apart from their syllable, so "?" too.
            | 0x1100..=0x11FF
            | 0xA960..=0xA97F
            | 0xD7B0..=0xD7FF
            | 0x3099..=0x309A
    );
    (0x80..=0xFFFF).contains(&c) && !complex && !(0xE000..=0xF8FF).contains(&c) && !(0xFFF0..=0xFFFF).contains(&c)
}

/// Characters that must not begin a line (closing marks, the small kana, the long-vowel mark,
/// punctuation): kept with the character before (`break_before`). A short form of the Japanese
/// rule (kinsoku), enough for names.
fn no_line_start(ch: char) -> bool {
    matches!(
        ch,
        '、' | '。' | '，' | '．' | '・' | '：' | '；' | '？' | '！' | 'ー' | '）' | '」' | '』' | '】' | '〕' | '〉' | '》' | '｝' | '］'
            | '〟' | '’' | '”' | '々' | 'ゝ' | 'ゞ' | 'ヽ' | 'ヾ' | 'ぁ' | 'ぃ' | 'ぅ' | 'ぇ' | 'ぉ' | 'っ' | 'ゃ' | 'ゅ' | 'ょ' | 'ゎ'
            | 'ァ' | 'ィ' | 'ゥ' | 'ェ' | 'ォ' | 'ッ' | 'ャ' | 'ュ' | 'ョ' | 'ヮ' | 'ヵ' | 'ヶ' | ')' | ']' | '}' | '.' | ',' | ':' | ';'
            | '!' | '?' | '\u{3099}' | '\u{309A}'
    )
}

/// Characters that must not end a line (opening marks): kept with the character after.
fn no_line_end(ch: char) -> bool {
    matches!(ch, '（' | '「' | '『' | '【' | '〔' | '〈' | '《' | '｛' | '［' | '〝' | '‘' | '“' | '(' | '[' | '{')
}

/// Whether a line may break between `before` and `ch` with no space between them: where either is
/// East Asian (`east_asian`), as East Asian Windows broke names, but never before a closing mark or
/// after an opening one (`no_line_start`, `no_line_end`). Latin words stay whole.
pub fn break_before(before: char, ch: char) -> bool {
    (east_asian(before) || east_asian(ch)) && !no_line_start(ch) && !no_line_end(before) && !joiner(ch)
}

impl Font {
    /// Whether characters this font lacks are fetched. Not for Notepad's letters (Fixedsys, Lucida
    /// Console): its editor counts every character as one cell 8 wide, so a wider glyph would spill
    /// over its neighbour; there they stay "?" (decisions.md).
    fn fetches(&self) -> bool {
        !(self.name.eq_ignore_ascii_case("Fixedsys") || self.name.eq_ignore_ascii_case("Lucida Console"))
    }

    /// The pixels per em a fetched character is drawn at. Beside the classic looks' 8 pt letters (11
    /// px) and anything up to 13 px, 12 px: 9 pt, the size the East Asian editions of Windows 95, 98,
    /// 2000 and XP drew their screens in (MS UI Gothic, SimSun, PMingLiU, Gulim 9 pt), and the
    /// smallest size at which those fonts carry bitmap strikes for every script (SimSun has none at
    /// 11). Larger letters scaled alike (12/11). Beside ClearType letters (7, Vista: Segoe UI 9 pt at
    /// the DPI), the same em: their East Asian editions drew Meiryo UI, Microsoft YaHei, JhengHei and
    /// Malgun Gothic at 9 pt too.
    pub fn fallback_em(&self) -> i32 {
        let em = self.em_px();
        if self.is_smooth() {
            em
        } else if em <= 13 {
            12
        } else {
            (em * 12 + 5) / 11
        }
    }

    fn want(&self) -> Want<'_> {
        Want {
            language: crate::language::current(),
            face: &self.name,
            em: self.fallback_em(),
            height: self.height,
            ascent: self.ascent,
            // System is a single weight, bold by design, without a separate bold sheet.
            bold: self.bold || self.name == "System",
            smoothing: if self.is_smooth() { Smoothing::ClearType } else { Smoothing::None },
        }
    }

    /// The fetched glyph for `ch` (`None`: no source, not fetched for this font, no font of the PC
    /// has it, or the store is full).
    pub(super) fn extra(&self, ch: char) -> Option<Arc<Extra>> {
        if !self.fetches() || !fetchable(ch) {
            return None;
        }
        let entry = current()?;
        let want = self.want();
        let face = {
            let mut h = std::hash::DefaultHasher::new();
            (want.language, want.face, want.em, want.height, want.ascent, want.bold, want.smoothing, !self.gray.is_empty()).hash(&mut h);
            h.finish()
        };
        let key = (face, ch);
        {
            let mut stores = STORES.lock().ok()?;
            let store = stores.entry(entry.id).or_default();
            store.tick += 1;
            let tick = store.tick;
            if let Some((glyph, used)) = store.glyphs.get_mut(&key) {
                *used = tick;
                return Some(glyph.clone());
            }
            if store.misses.contains(&key) {
                return None;
            }
        }
        // Fetched without holding the store: another thread may measure meanwhile. The same
        // character of the same face always comes back the same (the same font, size and cell), so
        // a glyph let go between a measuring and a drawing is fetched again identical: the two
        // never disagree.
        let made = entry.source.fetch(&want, ch).and_then(|f| self.accept(f, ch)).map(Arc::new);
        let mut stores = STORES.lock().ok()?;
        let store = stores.entry(entry.id).or_default();
        if let Some((glyph, _)) = store.glyphs.get(&key) {
            return Some(glyph.clone());
        }
        let Some(glyph) = made else {
            if store.misses.len() >= MISS_LIMIT {
                store.misses.clear();
            }
            store.misses.insert(key);
            return None;
        };
        let first_full = store.make_room(entry.limit);
        store.tick += 1;
        let tick = store.tick;
        store.glyphs.insert(key, (glyph.clone(), tick));
        drop(stores);
        if first_full {
            entry.source.store_filled();
        }
        Some(glyph)
    }

    /// A fetched glyph checked against this font's cell (an ink of the wrong size is refused, never
    /// drawn out of place), with its levels or shares made where this font needs them.
    fn accept(&self, f: Fetched, ch: char) -> Option<Extra> {
        let Fetched { mut glyph, levels } = f;
        glyph.ch = ch;
        let pixels = (glyph.ink_w.max(0) * self.height) as usize;
        if glyph.ink_w < 0 || glyph.ink.len() != pixels || glyph.advance < 0 {
            return None;
        }
        let levels = if !self.is_smooth() {
            Vec::new()
        } else if levels.len() == pixels * 3 && levels.iter().all(|&v| v <= 6) {
            levels
        } else {
            glyph.ink.iter().flat_map(|&on| [if on { 6 } else { 0 }; 3]).collect()
        };
        let gray = if self.gray.is_empty() { Vec::new() } else { glyph.ink.iter().map(|&on| if on { 255 } else { 0 }).collect() };
        Some(Extra { glyph, levels, gray })
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fb::Framebuffer;
    use std::sync::atomic::AtomicUsize;

    /// A stand-in for the Windows side: an East Asian character is a hollow box `em` wide on the
    /// baseline, the Thai and Korean ones too, anything else "not found"; counts its fetches.
    struct Boxes {
        asked: AtomicUsize,
    }

    impl Source for Boxes {
        fn fetch(&self, want: &Want, ch: char) -> Option<Fetched> {
            self.asked.fetch_add(1, Ordering::SeqCst);
            if !(east_asian(ch) || ('\u{0E00}'..='\u{0E7F}').contains(&ch)) {
                return None;
            }
            let w = want.em - 1 + i32::from(want.bold);
            let top = (want.ascent - want.em + 2).max(0);
            let ink = (0..want.height)
                .flat_map(|y| (0..w).map(move |x| (y == top || y == want.ascent || x == 0 || x == w - 1) && y >= top && y <= want.ascent))
                .collect();
            Some(Fetched { glyph: Glyph { ch, advance: want.em, ink_x: 0, ink_w: w, ink }, levels: Vec::new() })
        }
    }

    fn boxes() -> Arc<Boxes> {
        Arc::new(Boxes { asked: AtomicUsize::new(0) })
    }

    fn sans() -> &'static Font {
        super::super::ms_sans_serif()
    }

    #[test]
    fn without_a_source_everything_is_as_before() {
        let f = sans();
        assert_eq!(f.glyph('中').ch, '?');
        assert_eq!(f.measure("中文"), 2 * f.glyph('?').advance);
        assert_eq!(f.glyph('\u{FF21}'), f.glyph('A'), "Windows 95's best fit");
    }

    #[test]
    fn a_fetched_character_is_measured_and_drawn_as_fetched() {
        let src = boxes();
        with_source(src.clone(), || {
            let f = sans();
            assert_eq!(f.fallback_em(), 12);
            assert_eq!(f.glyph('中').ch, '中');
            assert_eq!(f.glyph('中').advance, 12);
            assert_eq!(f.measure("C中文 (C:)"), f.measure("C") + 24 + f.measure(" (C:)"));
            let mut fb = Framebuffer::new(40, f.height, 0);
            assert_eq!(f.draw(&mut fb, 0, 0, "中", 9), 12);
            assert_eq!(fb.get(0, f.ascent), 9, "on the baseline");
            assert_eq!(fb.get(12, f.ascent), 0, "within its advance");
            // Each character fetched once, however often it is measured.
            let before = src.asked.load(Ordering::SeqCst);
            for _ in 0..10 {
                f.measure("中文中文");
            }
            assert_eq!(src.asked.load(Ordering::SeqCst), before);
        });
    }

    #[test]
    fn fullwidth_forms_are_fetched_before_the_best_fit_but_latin_ones_keep_it() {
        with_source(boxes(), || {
            let f = sans();
            assert_eq!(f.glyph('\u{FF21}').ch, '\u{FF21}', "a fullwidth A stays fullwidth");
            // U+2011 (a non-breaking hyphen) is not stored and not East Asian: Windows 95's best
            // fit, as before.
            assert_eq!(f.glyph('\u{2011}'), f.glyph('-'));
            // What the source does not have: the best fit, else "?".
            assert_eq!(f.glyph('\u{2192}').ch, '?');
        });
    }

    #[test]
    fn right_to_left_and_shaped_scripts_stay_as_before() {
        let src = boxes();
        with_source(src.clone(), || {
            let f = sans();
            for ch in ['\u{05D0}', '\u{0627}', '\u{0915}', '\u{1F600}', '\u{E000}'] {
                assert_eq!(f.glyph(ch).ch, '?', "U+{:04X}", ch as u32);
            }
            assert_eq!(src.asked.load(Ordering::SeqCst), 0, "never asked");
            assert_eq!(f.glyph('\u{0E01}').ch, '\u{0E01}', "Thai is fetched");
            assert_eq!(f.glyph('\u{D55C}').ch, '\u{D55C}', "Korean is fetched");
        });
    }

    #[test]
    fn notepads_cells_are_not_fetched_into() {
        with_source(boxes(), || {
            let fixedsys = crate::notepad::fixedsys();
            assert_eq!(fixedsys.glyph('中').ch, '?');
            assert_eq!(fixedsys.glyph('中').advance, 8);
        });
    }

    #[test]
    fn a_source_that_has_nothing_leaves_question_marks() {
        struct Nothing;
        impl Source for Nothing {
            fn fetch(&self, _: &Want, _: char) -> Option<Fetched> {
                None
            }
        }
        with_source(Arc::new(Nothing), || assert_eq!(sans().glyph('中').ch, '?'));
    }

    #[test]
    fn a_glyph_of_the_wrong_size_is_refused() {
        struct Wrong;
        impl Source for Wrong {
            fn fetch(&self, _: &Want, ch: char) -> Option<Fetched> {
                Some(Fetched { glyph: Glyph { ch, advance: 12, ink_x: 0, ink_w: 3, ink: vec![true; 5] }, levels: Vec::new() })
            }
        }
        with_source(Arc::new(Wrong), || assert_eq!(sans().glyph('中').ch, '?'));
    }

    #[test]
    fn bold_and_regular_are_fetched_apart() {
        with_source(boxes(), || {
            let (r, b) = (sans(), super::super::ms_sans_serif_bold());
            assert_eq!(r.glyph('中').ink_w, 11);
            assert_eq!(b.glyph('中').ink_w, 12);
        });
    }

    #[test]
    fn a_language_switch_can_change_the_same_han_glyph() {
        let src = boxes();
        with_source(src.clone(), || {
            for lang in [Language::ZhCn, Language::Ja, Language::ZhTw, Language::ZhCn] {
                crate::language::with_language(lang, || assert_eq!(sans().glyph('直').ch, '直'));
            }
            assert_eq!(src.asked.load(Ordering::SeqCst), 3);
        });
    }

    #[test]
    fn the_extra_letters_keep_the_sheets_size_and_weight() {
        use super::super::{segoe, segoe_bold, segoe_caption, tahoma_cleartype};
        for px in (12..=48).step_by(3) {
            assert_eq!(segoe_bold(px).want().em, px);
            assert!(segoe_bold(px).want().bold);
            assert_eq!(segoe(px, true).want().em, px);
        }
        assert_eq!(segoe_caption().want().em, 12);
        assert_eq!(tahoma_cleartype(true).want().em, 11);
        assert!(tahoma_cleartype(true).want().bold);
        assert!(crate::win31::system().want().bold);
    }

    #[test]
    fn clear_type_and_smoothed_letters_get_their_own_kind() {
        with_source(boxes(), || {
            let segoe = super::super::segoe(12, false);
            assert_eq!(segoe.fallback_em(), 12);
            let mut fb = Framebuffer::new(40, segoe.height, 0xFFFF_FFFF);
            segoe.draw(&mut fb, 0, 0, "中", 0xFF00_0000);
            assert_eq!(fb.get(0, segoe.ascent) & 0xFF_FFFF, 0, "full ink: black");
            let xp = super::super::xp_caption();
            let mut fb = Framebuffer::new(40, xp.height, 0xFF00_00FF);
            assert_eq!(xp.draw(&mut fb, 0, 0, "中", 0xFFFF_FFFF), xp.glyph('中').advance);
            assert_eq!(fb.get(0, xp.ascent), 0xFFFF_FFFF);
        });
    }

    /// One source on eight threads at once (the bar, the desktop's thread, a folder's reader): every
    /// thread measures the same and draws the very same kept glyph.
    #[test]
    fn every_thread_gets_the_same_glyph() {
        let src: Arc<dyn Source> = boxes();
        let id = NEXT_SOURCE.fetch_add(1, Ordering::Relaxed);
        let seen: Vec<(i32, usize)> = std::thread::scope(|s| {
            let hands: Vec<_> = (0..8)
                .map(|_| {
                    let entry = Entry { id, source: src.clone(), limit: LIMIT };
                    s.spawn(move || {
                        with_entry(entry, || {
                            let at = match sans().glyph('語') {
                                crate::text::GlyphRef::Fetched(e) => Arc::as_ptr(&e) as usize,
                                crate::text::GlyphRef::Own(g) => std::ptr::from_ref(g) as usize,
                            };
                            (sans().measure("日本語のフォルダ"), at)
                        })
                    })
                })
                .collect();
            hands.into_iter().map(|h| h.join().unwrap()).collect()
        });
        assert!(seen.windows(2).all(|w| w[0] == w[1]), "{seen:?}");
    }

    /// Han characters U+4E00.. as junk (each seen once), a name of other characters.
    fn junk(k: u32) -> char {
        char::from_u32(0x4E00 + k).unwrap()
    }

    /// A store filled by junk (a title cycling through characters) lets go of the least recently
    /// used: a name shown every paint keeps its glyphs and shows; the junk is fetched once each.
    #[test]
    fn a_store_filled_by_junk_still_shows_a_real_name() {
        let src = boxes();
        with_source_limited(src.clone(), 64, || {
            let f = sans();
            let name = "日本語のフォルダ";
            let width = f.measure(name);
            for k in 0..1_000 {
                f.measure(&junk(1_000 + k).to_string());
                if k % 10 == 0 {
                    assert_eq!(f.measure(name), width, "the name keeps its width at {k}");
                }
            }
            assert!(name.chars().all(|c| f.glyph(c).ch == c), "the name shows, no \"?\"");
            assert!(kept().0 <= 64, "within its limit");
            // A junk character seen once, long ago, is let go; asked again, it comes again the same.
            assert_eq!(f.glyph(junk(1_000)).ch, junk(1_000));
        });
    }

    /// "No font has it" answers have their own room: any number of them never takes a glyph's
    /// place, and a full store of glyphs asks the source only for characters it has not kept.
    #[test]
    fn misses_never_take_a_glyphs_place() {
        let src = boxes();
        with_source_limited(src.clone(), 16, || {
            let f = sans();
            let name = "中文";
            f.measure(name);
            let asked = src.asked.load(Ordering::SeqCst);
            // Greek extended and arrows: the stand-in has none of them.
            for c in (0x1F00..0x1FFF).chain(0x2190..0x21FF).filter_map(char::from_u32) {
                f.measure(&c.to_string());
            }
            let after_misses = src.asked.load(Ordering::SeqCst);
            assert!(after_misses > asked);
            f.measure(name);
            f.measure(name);
            assert_eq!(src.asked.load(Ordering::SeqCst), after_misses, "the name's glyphs are still kept: not asked again");
            // And a miss already known is not asked again either.
            f.measure("\u{2190}");
            assert_eq!(src.asked.load(Ordering::SeqCst), after_misses);
        });
    }

    /// Measuring and drawing agree even when glyphs are let go in between (a store of 4 for a line
    /// of 10 characters: every character is let go and fetched again within one line).
    #[test]
    fn measure_and_draw_agree_across_an_eviction() {
        let line = "一二三四五六七八九十";
        let (big_w, big) = with_source(boxes(), || {
            let mut fb = Framebuffer::new(200, 13, 0);
            (sans().draw(&mut fb, 0, 0, line, 9), fb)
        });
        with_source_limited(boxes(), 4, || {
            let f = sans();
            let w = f.measure(line);
            let mut fb = Framebuffer::new(200, 13, 0);
            assert_eq!(f.draw(&mut fb, 0, 0, line, 9), w);
            assert_eq!(w, big_w);
            assert_eq!(fb.pixels, big.pixels, "the same pixels as with room for all");
        });
    }

    /// The Windows side is told once when the store first fills.
    #[test]
    fn a_full_store_is_told_once() {
        struct Told(AtomicUsize, Boxes);
        impl Source for Told {
            fn fetch(&self, want: &Want, ch: char) -> Option<Fetched> {
                self.1.fetch(want, ch)
            }
            fn store_filled(&self) {
                self.0.fetch_add(1, Ordering::SeqCst);
            }
        }
        let src = Arc::new(Told(AtomicUsize::new(0), Boxes { asked: AtomicUsize::new(0) }));
        with_source_limited(src.clone(), 8, || {
            for k in 0..100 {
                sans().measure(&junk(k).to_string());
            }
        });
        assert_eq!(src.0.load(Ordering::SeqCst), 1);
    }

    /// Decomposed names (macOS, zip archives): a Hangul syllable as its letters and "が" as "か"
    /// and the voiced mark show as the composed characters, one unit for width, the caret, "..."
    /// and breaking; the text keeps its own characters.
    #[test]
    fn decomposed_names_show_composed() {
        let korean = "\u{1112}\u{1161}\u{11AB}\u{1100}\u{116E}\u{11A8}"; // 한국 as six letters
        let ga = "\u{304B}\u{3099}"; // が as two characters
        assert_eq!(groups(korean).collect::<Vec<_>>(), [('한', 3), ('국', 3)]);
        assert_eq!(groups(ga).collect::<Vec<_>>(), [('が', 2)]);
        assert_eq!(compose('\u{30CF}', '\u{309A}'), Some('パ'));
        assert_eq!(compose('\u{30A6}', '\u{3099}'), Some('ヴ'));
        assert_eq!(compose('a', '\u{3099}'), None);
        assert_eq!(stops(korean), [0, 3, 6]);
        with_source(boxes(), || {
            let f = sans();
            assert_eq!(f.measure(korean), f.measure("한국"));
            assert_eq!(f.measure(ga), f.measure("が"));
            let (mut a, mut b) = (Framebuffer::new(60, 13, 0), Framebuffer::new(60, 13, 0));
            f.draw(&mut a, 0, 0, korean, 9);
            f.draw(&mut b, 0, 0, "한국", 9);
            assert_eq!(a.pixels, b.pixels);
            assert_eq!(f.advances(korean), [12, 0, 0, 12, 0, 0]);
            // "..." keeps whole syllables, in their own characters.
            let short = f.elide(&format!("{korean}{korean}{korean}"), 40);
            assert!(short.starts_with(korean) && short.ends_with("..."), "{short:?}");
            assert_eq!((short.chars().count() - 3) % 3, 0, "never a syllable cut");
            // A leftover letter or mark (nothing to compose with) is "?", never drawn apart.
            assert_eq!(f.glyph('\u{1161}').ch, '?');
            assert_eq!(f.glyph('\u{3099}').ch, '?');
        });
        // A line never breaks inside a group.
        assert_eq!(crate::text::pieces(korean), ["\u{1112}\u{1161}\u{11AB}", "\u{1100}\u{116E}\u{11A8}"]);
        // The caret steps over a whole syllable, a Backspace takes it whole.
        let mut e = crate::edit::Edit::new(korean);
        e.apply(crate::edit::Op::End, false);
        e.apply(crate::edit::Op::Left, false);
        assert_eq!(e.caret, 3);
        e.apply(crate::edit::Op::Backspace, false);
        assert_eq!(e.text, "\u{1100}\u{116E}\u{11A8}");
        e.press(1, false);
        assert_eq!(e.caret, 0, "a click inside a syllable puts the caret before it");
    }

    #[test]
    fn breaks_between_east_asian_characters_only() {
        assert!(break_before('日', '本'));
        assert!(break_before('a', '日'));
        assert!(break_before('日', 'a'));
        assert!(!break_before('a', 'b'));
        assert!(!break_before('日', '。'), "never before a closing mark");
        assert!(!break_before('「', '日'), "never after an opening one");
        assert!(!break_before('フ', 'ォ'), "a small kana stays with the one before");
    }
}
