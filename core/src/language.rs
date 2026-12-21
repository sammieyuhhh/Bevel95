//! The shell's built-in words. Only explicitly marked interface text passes through
//! this module. Names read from the computer, file paths and command IDs never do.
//!
//! English stays at the point of use. A file can omit any line. Include bytes so
//! even a bad UTF-8 sequence loses just that line instead of failing the build.

use std::cell::Cell;
use std::collections::HashMap;
use std::sync::OnceLock;
use std::sync::atomic::{AtomicU8, Ordering};

#[derive(Clone, Copy, Debug, Default, PartialEq, Eq, Hash)]
#[repr(u8)]
pub enum Language {
    #[default]
    Auto,
    En,
    Ru,
    Pl,
    ZhCn,
    ZhTw,
    Ja,
    Es,
    PtBr,
    PtPt,
    Sv,
}

impl Language {
    pub const ALL: [Self; 11] = [
        Self::Auto, Self::En, Self::Ru, Self::Pl, Self::ZhCn, Self::ZhTw, Self::Ja, Self::Es, Self::PtBr, Self::PtPt,
        Self::Sv,
    ];
    pub const TRANSLATED: [Self; 9] =
        [Self::Ru, Self::Pl, Self::ZhCn, Self::ZhTw, Self::Ja, Self::Es, Self::PtBr, Self::PtPt, Self::Sv];

    pub fn code(self) -> &'static str {
        match self {
            Self::Auto => "auto",
            Self::En => "en",
            Self::Ru => "ru",
            Self::Pl => "pl",
            Self::ZhCn => "zh-CN",
            Self::ZhTw => "zh-TW",
            Self::Ja => "ja",
            Self::Es => "es",
            Self::PtBr => "pt-BR",
            Self::PtPt => "pt-PT",
            Self::Sv => "sv",
        }
    }

    pub fn name(self) -> &'static str {
        match self {
            Self::Auto => tr("Automatic (Windows)"),
            Self::En => "English",
            Self::Ru => "Русский",
            Self::Pl => "Polski",
            Self::ZhCn => "简体中文",
            Self::ZhTw => "繁體中文",
            Self::Ja => "日本語",
            Self::Es => "Español",
            Self::PtBr => "Português (Brasil)",
            Self::PtPt => "Português (Portugal)",
            Self::Sv => "Svenska",
        }
    }

    pub fn parse(code: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|l| code.trim().eq_ignore_ascii_case(l.code()))
    }

    /// A display LANGID, not a keyboard layout, code page or country setting.
    pub fn from_windows(lang_id: u16) -> Self {
        match lang_id & 0x03ff {
            0x19 => Self::Ru,
            0x15 => Self::Pl,
            0x11 => Self::Ja,
            0x0a => Self::Es,
            0x16 if lang_id == 0x0416 => Self::PtBr,
            0x16 => Self::PtPt,
            0x1d => Self::Sv,
            0x04 => match lang_id {
                0x0404 | 0x0c04 | 0x1404 | 0x7c04 => Self::ZhTw,
                0x0004 | 0x0804 | 0x1004 => Self::ZhCn,
                _ => Self::En,
            },
            _ => Self::En,
        }
    }

    fn bytes(self) -> &'static [u8] {
        match self {
            Self::Ru => include_bytes!("../../languages/ru.txt"),
            Self::Pl => include_bytes!("../../languages/pl.txt"),
            Self::ZhCn => include_bytes!("../../languages/zh-CN.txt"),
            Self::ZhTw => include_bytes!("../../languages/zh-TW.txt"),
            Self::Ja => include_bytes!("../../languages/ja.txt"),
            Self::Es => include_bytes!("../../languages/es.txt"),
            Self::PtBr => include_bytes!("../../languages/pt-BR.txt"),
            Self::PtPt => include_bytes!("../../languages/pt-PT.txt"),
            Self::Sv => include_bytes!("../../languages/sv.txt"),
            Self::En | Self::Auto => &[],
        }
    }

    fn words(self) -> &'static Words {
        static TABLES: [OnceLock<Words>; Language::ALL.len()] = [const { OnceLock::new() }; Language::ALL.len()];
        TABLES[self as usize].get_or_init(|| read(self.bytes()))
    }
}

// The bar and its windows run on several threads. The tables never change.
// The only shared mutable state is the index of the active language.
static ACTIVE: AtomicU8 = AtomicU8::new(Language::En as u8);
thread_local! { static OVERRIDE: Cell<Option<Language>> = const { Cell::new(None) }; }

fn resolved(requested: Language, windows: Language) -> Language {
    match (requested, windows) {
        (Language::Auto, Language::Auto) => Language::En,
        (Language::Auto, lang) => lang,
        (lang, _) => lang,
    }
}

pub fn select(requested: Language, windows: Language) {
    ACTIVE.store(resolved(requested, windows) as u8, Ordering::Relaxed);
}

pub fn current() -> Language {
    OVERRIDE.get().unwrap_or_else(|| Language::ALL[ACTIVE.load(Ordering::Relaxed) as usize])
}

/// Select the language of one drawing without affecting other tests or windows.
pub fn with_language<R>(lang: Language, draw: impl FnOnce() -> R) -> R {
    struct Restore(Option<Language>);
    impl Drop for Restore {
        fn drop(&mut self) {
            OVERRIDE.set(self.0);
        }
    }
    let _restore = Restore(OVERRIDE.replace(Some(resolved(lang, Language::En))));
    draw()
}

fn english(key: &str) -> &str {
    match key.split_once(": ") {
        Some(("3.1" | "95" | "95/98" | "2000", words)) => words,
        _ => key,
    }
}

/// A few phrases have a look prefix where localized editions used different words.
pub fn tr(key: &'static str) -> &'static str {
    let lang = current();
    if lang != Language::En
        && let Some(value) = lang.words().entries.get(key)
    {
        return value;
    }
    english(key)
}

/// Text needed when recording reproducible glyph measurements for the tests.
pub fn phrases(lang: Language) -> impl Iterator<Item = &'static str> {
    lang.words().entries.values().copied()
}

/// Report locations only, never the text from a malformed line.
pub fn report_errors(mut log: impl FnMut(&str)) {
    for lang in Language::TRANSLATED {
        for (line, reason) in &lang.words().errors {
            log(&format!("languages/{}.txt line {line} skipped ({reason})", lang.code()));
        }
    }
}

#[derive(Default)]
struct Words {
    entries: HashMap<&'static str, &'static str>,
    errors: Vec<(usize, &'static str)>,
}

fn read(data: &'static [u8]) -> Words {
    let mut words = Words::default();
    let data = data.strip_prefix(b"\xef\xbb\xbf").unwrap_or(data);
    for (i, line) in data.split(|&b| b == b'\n').enumerate() {
        if let Err(why) = add(&mut words.entries, line) {
            words.errors.push((i + 1, why));
        }
    }
    words
}

fn add(entries: &mut HashMap<&'static str, &'static str>, line: &'static [u8]) -> Result<(), &'static str> {
    let line = std::str::from_utf8(line).map_err(|_| "invalid UTF-8")?.trim();
    if line.is_empty() || line.starts_with('#') {
        return Ok(());
    }
    let (left, right) = line.split_once('=').ok_or("expected an equals sign")?;
    let (key, value) = (left.trim(), right.trim());
    if key.is_empty() || key.contains(char::is_control) || value.contains(char::is_control) {
        return Err("empty key or control character");
    }
    if value.is_empty() {
        return Ok(());
    }
    if value.contains('=') {
        return Err("unexpected text after phrase");
    }
    if value.chars().count() > longest(key) {
        return Err("phrase too long");
    }
    if !same_fields(key, value) {
        return Err("wrong placeholders");
    }
    if markers(key)? != markers(value)? {
        return Err("wrong number of access keys");
    }
    if entries.contains_key(key) {
        return Err("duplicate key");
    }
    entries.insert(key, value);
    Ok(())
}

/// The most characters a translation of `key` may have: four times its English, at least 32 and at
/// most 256. Menus and windows grow to fit their words, so without a limit one line of a file could
/// make a menu thousands of pixels wide (a review of 2026-12-18). The longest phrase in the files
/// then was 114 characters.
fn longest(key: &str) -> usize {
    (english(key).chars().count() * 4).clamp(32, 256)
}

fn markers(text: &str) -> Result<usize, &'static str> {
    let mut n = 0;
    let mut chars = text.chars();
    while let Some(c) = chars.next() {
        if c == '&' {
            match chars.next() {
                Some('&') => (),
                Some(k) if k.is_alphanumeric() => n += 1,
                _ => return Err("bad access key"),
            }
        }
    }
    Ok(n)
}

// Translations may change word order, but must preserve every named field.
fn same_fields(a: &str, b: &str) -> bool {
    fn fields(mut s: &str) -> Option<Vec<&str>> {
        let mut names = Vec::new();
        while let Some((before, rest)) = s.split_once('{') {
            let (name, after) = rest.split_once('}')?;
            if before.contains('}') || name.is_empty() || name.contains('{') {
                return None;
            }
            names.push(name);
            s = after;
        }
        names.sort_unstable();
        (!s.contains('}')).then_some(names)
    }
    fields(a).is_some_and(|names| Some(names) == fields(b))
}

#[cfg(test)]
mod tests;
