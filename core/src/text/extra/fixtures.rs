//! Test-only measurements and golden letters from one Windows font set. The layout tests
//! need only the advance and ink bounds. Only the golden pictures keep actual pixels.
//! Regeneration order is documented in core/tests/translated/mod.rs.

use super::{Fetched, Font, Glyph, Language, Smoothing, Source, Want, with_source};
use crate::{language, text};
use std::collections::{BTreeMap, BTreeSet, HashMap};
use std::path::{Path, PathBuf};
use std::sync::{Arc, LazyLock, Mutex};

fn samples() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/fixtures/translated")
}

fn requests(lang: Language) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR")).join("../private").join(format!("letters-{}.txt", lang.code()))
}

fn tag(w: &Want) -> String {
    format!("{}|{}|{}|{}|{}|{}|{:?}", w.language.code(), w.face, w.em, w.height, w.ascent, w.bold, w.smoothing)
}

fn faces() -> Vec<Font> {
    let mut all: Vec<_> = text::stored_list()
        .filter(|(f, _, _)| matches!(*f, "MS Sans Serif" | "Tahoma" | "System" | "Verdana"))
        .map(|(f, px, bold)| text::stored(f, px, bold).unwrap())
        .collect();
    // Caption and regular 12 have identical requests. Visit the shorter sheet first so we
    // measure the Russian and Polish letters only it needs.
    all.push(text::segoe_caption().clone());
    for px in [12, 15, 18, 21, 24] {
        all.extend([text::segoe(px, false), text::segoe(px, true), text::segoe_bold(px)].into_iter().cloned());
    }
    all.extend(
        [text::tahoma_cleartype(false), text::tahoma_cleartype(true), text::xp_caption(), text::xp_user_name()]
            .into_iter()
            .cloned(),
    );
    all
}

// Five bytes per letter: advance, left bearing (signed), ink width, first and last ink row.
type Bounds = [u8; 5];
type Table = HashMap<String, HashMap<char, Bounds>>;

fn bounds(g: &Glyph) -> Bounds {
    let w = g.ink_w.max(1) as usize;
    let first = g.ink.iter().position(|&b| b).unwrap_or(0) / w;
    let last = g.ink.iter().rposition(|&b| b).unwrap_or(0) / w;
    [g.advance as u8, g.ink_x as u8, g.ink_w as u8, first as u8, last as u8]
}

fn characters(lang: Language) -> BTreeSet<char> {
    // Include both alphabets, the date units and sample account names used by the pictures.
    let extra = match lang {
        Language::Ru => "Ёё",
        Language::Pl => "ĄĆĘŁŃÓŚŹŻąćęłńóśźż",
        Language::Ja => "田中年月日月火水木金土曜日",
        Language::ZhCn => "王伟年月日星期一二三四五六",
        Language::ZhTw => "陳怡君年月日星期一二三四五六",
        Language::Es | Language::PtBr | Language::PtPt => "áéíóúñü¿¡ãõâêôçàÁÉÍÓÚÑÜÃÕÂÊÔÇÀ",
        Language::Sv => "ÅÄÖåäö",
        _ => "",
    };
    language::phrases(lang)
        .chain(Language::ALL.map(Language::name))
        .flat_map(str::chars)
        .chain(extra.chars())
        .chain(('А'..='я').filter(|_| lang == Language::Ru))
        .filter(|&ch| super::fetchable(ch))
        .collect()
}

/// Called from the Windows-only ignored test. The table groups characters that share their
/// metrics. It contains no glyph pixels and is used only in headless tests.
pub fn write_metrics(source: &dyn Source) {
    let mut out = Vec::new();
    let fonts = faces();
    for lang in [Language::En].into_iter().chain(Language::TRANSLATED) {
        language::with_language(lang, || {
            let chars = characters(lang);
            let mut seen = BTreeSet::new();
            for font in &fonts {
                let want = font.want();
                let key = tag(&want);
                if !seen.insert(key.clone()) {
                    continue;
                }
                let mut groups: BTreeMap<Bounds, String> = BTreeMap::new();
                for &ch in &chars {
                    if font.glyphs.binary_search_by_key(&ch, |g| g.ch).is_ok() {
                        continue;
                    }
                    let found = source.fetch(&want, ch).unwrap_or_else(|| panic!("missing {ch} in {key}"));
                    assert!(ch.is_whitespace() || found.glyph.ink.iter().any(|&b| b), "blank {ch} in {key}");
                    groups.entry(bounds(&found.glyph)).or_default().push(ch);
                }
                if !groups.is_empty() {
                    out.extend(format!("[{key}]\n").bytes());
                    for ([a, x, w, y, z], letters) in groups {
                        out.extend(format!("{a} {x} {w} {y} {z} {letters}\n").bytes());
                    }
                }
            }
        });
    }
    std::fs::create_dir_all(samples()).unwrap();
    std::fs::write(samples().join("metrics.txt"), out).unwrap();
}

static METRICS: LazyLock<Table> = LazyLock::new(|| {
    let mut table = Table::new();
    let file = std::fs::read_to_string(samples().join("metrics.txt")).unwrap();
    let mut key = "";
    for row in file.lines() {
        if let Some(k) = row.strip_prefix('[').and_then(|s| s.strip_suffix(']')) {
            key = k;
        } else {
            let mut parts = row.splitn(6, ' ');
            let bounds = std::array::from_fn(|_| parts.next().unwrap().parse().unwrap());
            let face = table.entry(key.to_string()).or_default();
            for ch in parts.next().unwrap().chars() {
                face.insert(ch, bounds);
            }
        }
    }
    table
});

#[derive(Default)]
struct Measured {
    requests: Option<Mutex<BTreeSet<String>>>,
}

impl Source for Measured {
    fn fetch(&self, want: &Want, ch: char) -> Option<Fetched> {
        let key = tag(want);
        if let Some(requests) = &self.requests {
            requests.lock().unwrap().insert(format!("{key}|{ch}\n"));
        }
        let &[a, x, w, y, z] = METRICS.get(&key)?.get(&ch)?;
        let ink = (0..want.height as u8)
            .flat_map(|row| std::iter::repeat_n((y..=z).contains(&row), usize::from(w)))
            .collect();
        let glyph = Glyph { ch, advance: i32::from(a), ink_x: i32::from(x as i8), ink_w: i32::from(w), ink };
        Some(Fetched { glyph, levels: Vec::new() })
    }
}

/// Full measured bounds for layout tests. Ink is a rectangle. For comparing pixels use
/// `language_fixture` instead.
pub fn with_metrics<R>(lang: Language, paint: impl FnOnce() -> R) -> R {
    language::with_language(lang, || with_source(Arc::new(Measured::default()), paint))
}

pub fn record<R>(lang: Language, paint: impl FnOnce() -> R) -> R {
    let src = Arc::new(Measured { requests: Some(Mutex::default()) });
    let result = language::with_language(lang, || with_source(src.clone(), paint));
    let list = src.requests.as_ref().unwrap().lock().unwrap();
    let file = requests(lang);
    std::fs::create_dir_all(file.parent().unwrap()).unwrap();
    std::fs::write(file, list.iter().cloned().collect::<String>()).unwrap();
    result
}

/// Store each requested face in the same format as the regular sheets. Each record starts
/// with its UTF-8 key length (one byte), key and sheet length (little-endian u32).
pub fn write_glyphs(source: &dyn Source) {
    let fonts = faces();
    let mut data = Vec::new();
    for lang in Language::TRANSLATED {
        language::with_language(lang, || {
            let list = std::fs::read_to_string(requests(lang)).unwrap();
            let mut needed: BTreeMap<&str, Vec<char>> = BTreeMap::new();
            for line in list.lines() {
                let (key, ch) = line.rsplit_once('|').unwrap();
                needed.entry(key).or_default().push(ch.parse().unwrap());
            }
            for font in &fonts {
                let want = font.want();
                let key = tag(&want);
                let Some(chars) = needed.remove(key.as_str()) else { continue };
                // Font's sheet reader requires a question mark, even on a partial sheet.
                let mut letters =
                    vec![(Glyph { ch: '?', advance: 0, ink_x: 0, ink_w: 0, ink: Vec::new() }, Vec::new())];
                for ch in chars {
                    let f = source.fetch(&want, ch).unwrap_or_else(|| panic!("missing {ch} for {key}"));
                    assert_eq!(
                        Some(&bounds(&f.glyph)),
                        METRICS.get(&key).and_then(|t| t.get(&ch)),
                        "{ch} in {key}: regenerate metrics"
                    );
                    letters.push((f.glyph, f.levels));
                }
                let sheet = if want.smoothing == Smoothing::ClearType {
                    Font::new_smooth(key.clone(), want.height, want.ascent, letters)
                        .unwrap()
                        .to_stored_smooth()
                        .unwrap()
                } else {
                    let glyphs = letters.into_iter().map(|(g, _)| g).collect();
                    Font::new(key.clone(), want.bold, want.height, want.ascent, glyphs).unwrap().to_stored().unwrap()
                };
                data.push(u8::try_from(key.len()).unwrap());
                data.extend(key.as_bytes());
                data.extend((sheet.len() as u32).to_le_bytes());
                data.extend(sheet);
            }
            assert!(needed.is_empty(), "missing faces {needed:?}");
        });
    }
    std::fs::write(samples().join("golden.glyphs"), data).unwrap();
}

struct Sheets(HashMap<String, Font>);

impl Source for Sheets {
    fn fetch(&self, want: &Want, ch: char) -> Option<Fetched> {
        let key = tag(want);
        let font = self.0.get(&key).unwrap_or_else(|| panic!("missing golden face {key}"));
        let i =
            font.glyphs.binary_search_by_key(&ch, |g| g.ch).unwrap_or_else(|_| panic!("missing golden {ch} in {key}"));
        Some(Fetched { glyph: font.glyphs[i].clone(), levels: font.levels.get(i).cloned().unwrap_or_default() })
    }
}

pub fn language_fixture<R>(lang: Language, paint: impl FnOnce() -> R) -> R {
    static SOURCE: LazyLock<Arc<Sheets>> = LazyLock::new(|| {
        let bytes = std::fs::read(samples().join("golden.glyphs")).unwrap();
        let mut sheets = HashMap::new();
        let mut rest = &bytes[..];
        while let Some((&len, body)) = rest.split_first() {
            let (name, body) = body.split_at(usize::from(len));
            let key = std::str::from_utf8(name).unwrap();
            let (len, body) = body.split_at(4);
            let (sheet, tail) = body.split_at(u32::from_le_bytes(len.try_into().unwrap()) as usize);
            let font = if sheet[0] == b'C' {
                Font::from_stored_smooth(sheet, key)
            } else {
                Font::from_stored(sheet, key, false)
            }
            .unwrap();
            sheets.insert(key.to_string(), font);
            rest = tail;
        }
        Arc::new(Sheets(sheets))
    });
    language::with_language(lang, || with_source(SOURCE.clone(), paint))
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A new translation may need an extra letter. Do not let an old table measure a "?"
    /// for it and make a too-narrow button appear to fit. No fonts on the test PC are used.
    #[test]
    fn all_missing_letters_of_the_translations_have_measurements() {
        let fonts = faces();
        for lang in [Language::En].into_iter().chain(Language::TRANSLATED) {
            language::with_language(lang, || {
                let chars = characters(lang);
                for font in &fonts {
                    let key = tag(&font.want());
                    let measured = METRICS.get(&key);
                    for &ch in &chars {
                        if font.glyphs.binary_search_by_key(&ch, |g| g.ch).is_err() {
                            let Some(&[advance, _, width, top, bottom]) = measured.and_then(|m| m.get(&ch)) else {
                                panic!("missing {ch} in {key}, run regenerate_translation_metrics");
                            };
                            assert!(top <= bottom && i32::from(bottom) < font.height, "{ch} in {key}");
                            assert!(ch.is_whitespace() || (advance > 0 && width > 0), "{ch} in {key}");
                        }
                    }
                }
            });
        }
    }

    #[test]
    fn russian_and_polish_letters_have_ink_in_each_ui_face() {
        let fonts = faces();
        for lang in [Language::Ru, Language::Pl] {
            with_metrics(lang, || {
                for font in &fonts {
                    for ch in "ĄĆĘŁŃÓŚŹŻąćęłńóśźż"
                        .chars()
                        .filter(|_| lang == Language::Pl)
                        .chain("Ёё".chars().chain('А'..='я').filter(|_| lang == Language::Ru))
                    {
                        let g = font.glyph(ch);
                        assert_eq!(g.ch, ch, "{} at {} px", font.name, font.em_pixels());
                        assert!(g.advance > 0 && g.ink.iter().any(|&b| b));
                        assert_eq!(g.ink.len(), (g.ink_w * font.height) as usize);
                        if matches!(ch, 'А' | 'Р' | 'Е' | 'Ё') {
                            assert_eq!(i32::from(bounds(&g)[4]) + 1, font.ascent, "{ch} in {}", font.name);
                        }
                    }
                }
            });
        }
    }
}
