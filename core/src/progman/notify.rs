//! Program Manager's "Notification Area" group (2026-12-10; the person's decision: "Yes, a group"):
//! under the Windows 3.1 style, which has no notification area, the programs that live only beside
//! Windows' clock are reached through one more group, holding one item per icon the bar's stand-in
//! notification area holds. The bar owns that list (it owns the stand-in) and hands it to its own
//! copy's Program Manager; an item acted on goes back to the bar, which passes the click on to the
//! icon's program as a click beside the clock is passed on in the other looks.
//!
//! What is here is the pure part: which icons become items (`listed`), their labels (`label`), their
//! pictures (`picture_32`), how an item names its icon (`target`, `parse_target`: by the icon's
//! identity, its owner window and number, never by its place in the group), and the list's form on
//! its way between the two programs (`encode`, `decode`).

use crate::fb::{Icon, Rect};
use crate::language::tr;

use super::state::{self, SavedGroup};
use super::{Desk, Item};

/// The group's name.
pub const GROUP: &str = "Notification Area";
/// An item's target names its icon: `bevel95:notify:<owner window>:<icon number>` (hexadecimal).
pub const TARGET_PREFIX: &str = "bevel95:notify:";
/// The list's first bytes (`encode`); version 1.
const MAGIC: &[u8; 8] = b"B95NOTI1";
/// At most this many items are handed over (a list from a broken program cannot grow without end).
pub const MOST: usize = 256;
/// A picture handed over is at most this many pixels across.
const PICTURE_MOST: i32 = 64;

/// What to do with an icon, as Program Manager asks the bar.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Act {
    /// Enter on the item: the icon's left click.
    Click,
    /// A double-click on the item: the icon's double-click (a click, then the double-click, as a
    /// double-click beside the clock reaches it in the other looks).
    DoubleClick,
    /// A right click on the item: the icon's right click (its program's own menu at the pointer).
    /// The one liberty against 3.1, which had no right click on its items, and only in this group.
    RightClick,
}

impl Act {
    pub fn code(self) -> u32 {
        match self {
            Act::Click => 1,
            Act::DoubleClick => 2,
            Act::RightClick => 3,
        }
    }
    pub fn from_code(code: u32) -> Option<Act> {
        match code {
            1 => Some(Act::Click),
            2 => Some(Act::DoubleClick),
            3 => Some(Act::RightClick),
            _ => None,
        }
    }
}

/// One icon of the stand-in, as the bar sees it.
#[derive(Clone, Debug, PartialEq)]
pub struct Source {
    /// The icon's identity: its owner window and its number.
    pub hwnd: u64,
    pub uid: u32,
    /// Its program asked for it to be hidden (NIS_HIDDEN): no look shows it.
    pub hidden: bool,
    /// Windows' own speaker (Bevel95 shows its own speaker in its place in the other looks).
    pub volume: bool,
    /// Its tooltip text (empty when it has none, or draws its own).
    pub tip: String,
    /// The owning program's file (its name stands in for a missing tooltip).
    pub program: String,
    pub picture: Option<Icon>,
}

/// One item of the group, as handed to Program Manager.
#[derive(Clone, Debug, PartialEq)]
pub struct Entry {
    pub hwnd: u64,
    pub uid: u32,
    pub label: String,
    /// 32 x 32 in 3.1's 16 colours (`picture_32`); None: 3.1's plain picture.
    pub picture: Option<Icon>,
}

/// The item's label: the tooltip's first line, trimmed; without one, the owning program's name
/// (its file's name without the folder and ".exe"); without that, "Notification icon".
pub fn label(tip: &str, program: &str) -> String {
    let first = tip.lines().map(str::trim).find(|l| !l.is_empty()).unwrap_or("");
    if !first.is_empty() {
        return first.to_string();
    }
    let file = program.rsplit(['\\', '/']).next().unwrap_or("").trim();
    let name = match file.rfind('.') {
        Some(dot) if file[dot..].eq_ignore_ascii_case(".exe") => &file[..dot],
        _ => file,
    };
    if name.is_empty() { tr("Notification icon").to_string() } else { name.to_string() }
}

/// An icon's picture as an item's: brought to 32 x 32 (a 16 x 16 one doubled pixel for pixel, any
/// other size averaged), then reduced to 3.1's 16 colours as the minimized windows' pictures are
/// (`win31::desktop::sixteen`).
pub fn picture_32(icon: &Icon) -> Icon {
    let big = if icon.width * 2 == 32 && icon.height * 2 == 32 {
        let mut pixels = vec![0u32; 32 * 32];
        for y in 0..32 {
            for x in 0..32 {
                pixels[(y * 32 + x) as usize] = icon.pixels[((y / 2) * icon.width + x / 2) as usize];
            }
        }
        Icon { width: 32, height: 32, pixels }
    } else {
        icon.downscaled(32)
    };
    crate::win31::desktop::sixteen(&big)
}

/// The icons that become items, in the stand-in's order: every icon the other looks draw beside the
/// clock, the ones they hide as inactive included, but not those their programs hid themselves, and
/// not Windows' speaker (Bevel95's own speaker, network, battery and clock are the bar's drawing,
/// not icons of the stand-in, and are left out: their clicks open the bar's own windows, which
/// belong to a taskbar 3.1 did not have; the Control Panel in Main reaches the same settings).
pub fn listed(icons: &[Source]) -> Vec<Entry> {
    icons
        .iter()
        .filter(|i| !i.hidden && !i.volume)
        .take(MOST)
        .map(|i| Entry { hwnd: i.hwnd, uid: i.uid, label: label(&i.tip, &i.program), picture: i.picture.as_ref().map(picture_32) })
        .collect()
}

/// The target of an item for the icon (`hwnd`, `uid`).
pub fn target(hwnd: u64, uid: u32) -> String {
    format!("{TARGET_PREFIX}{hwnd:x}:{uid:x}")
}

/// The icon an item's target names; None for any other target.
pub fn parse_target(target: &str) -> Option<(u64, u32)> {
    let rest = target.strip_prefix(TARGET_PREFIX)?;
    let (h, u) = rest.split_once(':')?;
    Some((u64::from_str_radix(h, 16).ok()?, u32::from_str_radix(u, 16).ok()?))
}

/// The group's items for `entries`.
pub fn items(entries: &[Entry]) -> Vec<Item> {
    entries.iter().map(|e| Item::new(&e.label, &target(e.hwnd, e.uid), e.picture.clone())).collect()
}

/// The group as it stands in `desk` (its window, icon or open, chosen item, columns): kept while the
/// group is not shown, so it comes back where it was and is written to progman.txt meanwhile.
pub fn remembered(desk: &Desk) -> Option<SavedGroup> {
    let g = &desk.all[desk.by_name(GROUP)?];
    Some(SavedGroup { name: GROUP.to_string(), rect: g.rect, minimized: g.minimized, selected: g.selected, cols: g.cols })
}

/// `desk` with the group showing `entries` (None: the group taken out). A group shown already keeps
/// its place and only its items change, its chosen item kept by identity while it is there; a group
/// put in comes where `kept` remembers it, else as an icon after the others (as 3.1's Setup added a
/// group). Every other group stays as it was.
pub fn with_group(desk: &Desk, entries: Option<&[Entry]>, kept: Option<&SavedGroup>) -> Desk {
    let present = desk.by_name(GROUP);
    match (entries, present) {
        (None, None) => return desk.clone(),
        (Some(list), Some(g)) => {
            let mut d = desk.clone();
            let group = &mut d.all[g];
            let chosen = group.items.get(group.selected).map(|i| i.target.clone());
            group.items = items(list);
            group.selected = chosen.and_then(|t| group.items.iter().position(|i| i.target == t)).unwrap_or(0);
            if !group.minimized {
                d.clamp_scroll(g);
            }
            return d;
        }
        _ => {}
    }
    // Put in or taken out: the desk rebuilt by its own saved form, so every other group keeps its
    // window, place among the others, chosen item and columns (`state::apply`).
    let mut saved = state::parse(&state::to_text(desk, Rect::new(0, 0, 1, 1), false));
    let mut groups: Vec<(String, Vec<Item>)> = desk.all.iter().filter(|g| g.name != GROUP).map(|g| (g.name.clone(), g.items.clone())).collect();
    if let Some(list) = entries {
        if let Some(k) = kept {
            saved.groups.push(k.clone());
            if k.minimized {
                saved.icons.push(GROUP.to_string());
            }
            saved.front.push(GROUP.to_string());
        }
        groups.push((GROUP.to_string(), items(list)));
    }
    let mut d = state::apply(&saved, groups);
    d.shell = desk.shell;
    d.options = desk.options;
    d
}

/// Whether the icon (`hwnd`, `uid`) acted on is still one of `now`'s (an icon gone does nothing).
pub fn still_there(now: &[(u64, u32)], hwnd: u64, uid: u32) -> bool {
    now.contains(&(hwnd, uid))
}

/// The list as bytes (little-endian): the magic, the count, then each entry's window, number,
/// label (length and UTF-8) and picture (width, height, then the pixels; 0 x 0 for none).
pub fn encode(entries: &[Entry]) -> Vec<u8> {
    let mut out = MAGIC.to_vec();
    let n = entries.len().min(MOST);
    out.extend((n as u32).to_le_bytes());
    for e in &entries[..n] {
        out.extend(e.hwnd.to_le_bytes());
        out.extend(e.uid.to_le_bytes());
        let label = e.label.as_bytes();
        let label = &label[..label.len().min(1024)];
        out.extend((label.len() as u32).to_le_bytes());
        out.extend(label);
        match e.picture.as_ref().filter(|p| p.width > 0 && p.height > 0 && p.width <= PICTURE_MOST && p.height <= PICTURE_MOST && p.pixels.len() == (p.width * p.height) as usize) {
            Some(p) => {
                out.extend(p.width.to_le_bytes());
                out.extend(p.height.to_le_bytes());
                for px in &p.pixels {
                    out.extend(px.to_le_bytes());
                }
            }
            None => out.extend([0u8; 8]),
        }
    }
    out
}

/// The list from `encode`'s bytes; None for anything else (a wrong magic, a short or long buffer,
/// a label that is not UTF-8, a picture of an impossible size).
pub fn decode(bytes: &[u8]) -> Option<Vec<Entry>> {
    let mut at = 0usize;
    let mut take = |n: usize| -> Option<&[u8]> {
        let s = bytes.get(at..at.checked_add(n)?)?;
        at += n;
        Some(s)
    };
    if take(8)? != MAGIC {
        return None;
    }
    let u32_of = |b: &[u8]| u32::from_le_bytes(b.try_into().unwrap_or([0; 4]));
    let count = u32_of(take(4)?) as usize;
    if count > MOST {
        return None;
    }
    let mut out = Vec::with_capacity(count);
    for _ in 0..count {
        let hwnd = u64::from_le_bytes(take(8)?.try_into().ok()?);
        let uid = u32_of(take(4)?);
        let len = u32_of(take(4)?) as usize;
        if len > 1024 {
            return None;
        }
        let label = String::from_utf8(take(len)?.to_vec()).ok()?;
        let w = u32_of(take(4)?) as i32;
        let h = u32_of(take(4)?) as i32;
        let picture = if w == 0 && h == 0 {
            None
        } else {
            if !(1..=PICTURE_MOST).contains(&w) || !(1..=PICTURE_MOST).contains(&h) {
                return None;
            }
            let raw = take((w * h * 4) as usize)?;
            Some(Icon { width: w, height: h, pixels: raw.as_chunks::<4>().0.iter().map(|c| u32::from_le_bytes(*c)).collect() })
        };
        out.push(Entry { hwnd, uid, label, picture });
    }
    (at == bytes.len()).then_some(out)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn source(hwnd: u64, uid: u32, tip: &str) -> Source {
        Source { hwnd, uid, hidden: false, volume: false, tip: tip.into(), program: "C:\\Apps\\Sync Tool\\synctool.exe".into(), picture: None }
    }

    #[test]
    fn every_icon_the_other_looks_draw_becomes_an_item() {
        let mut hidden = source(3, 1, "Hidden");
        hidden.hidden = true;
        let mut speaker = source(4, 100, "Speakers: 50%");
        speaker.volume = true;
        let list = listed(&[source(1, 1, "Sync Tool - up to date"), hidden, speaker, source(2, 7, "")]);
        assert_eq!(list.iter().map(|e| (e.hwnd, e.uid)).collect::<Vec<_>>(), vec![(1, 1), (2, 7)], "the hidden one and Windows' speaker are left out");
        assert_eq!(list[0].label, "Sync Tool - up to date");
        assert_eq!(list[1].label, "synctool", "a missing tooltip: the program's name");
    }

    #[test]
    fn the_label_is_the_tooltips_first_line_or_the_programs_name() {
        assert_eq!(label("  Battery\n80% left ", "x.exe"), "Battery");
        assert_eq!(label("\n\nSecond", "x.exe"), "Second");
        assert_eq!(label("", "C:\\Program Files\\Tool\\Tool.EXE"), "Tool");
        assert_eq!(label("", "/usr/bin/agent"), "agent");
        assert_eq!(label("   ", ""), "Notification icon");
    }

    #[test]
    fn an_item_names_its_icon_by_identity_not_place() {
        let t = target(0x1234_abcd, 0xBE95_7E57);
        assert_eq!(parse_target(&t), Some((0x1234_abcd, 0xBE95_7E57)));
        assert_eq!(parse_target("C:\\Windows\\notepad.exe"), None);
        assert_eq!(parse_target("bevel95:notify:zz:1"), None);
        assert_eq!(parse_target("bevel95:settings"), None);
        let now = [(5, 1), (6, 2)];
        assert!(still_there(&now, 6, 2));
        assert!(!still_there(&now, 6, 3), "another icon of the same program");
        assert!(!still_there(&now, 7, 2), "gone");
        // The items carry the identity whatever their order.
        let items = items(&[Entry { hwnd: 6, uid: 2, label: "B".into(), picture: None }, Entry { hwnd: 5, uid: 1, label: "A".into(), picture: None }]);
        assert_eq!(parse_target(&items[1].target), Some((5, 1)));
    }

    #[test]
    fn a_small_picture_is_doubled_and_brought_to_16_colours() {
        let mut pixels = vec![0u32; 256];
        pixels[0] = 0xFF00_00FF;
        pixels[17] = 0x2000_0000;
        let big = picture_32(&Icon { width: 16, height: 16, pixels });
        assert_eq!((big.width, big.height), (32, 32));
        assert_eq!(big.pixels[0], big.pixels[33], "doubled pixel for pixel");
        assert_eq!(big.pixels[0] >> 24, 0xFF);
        assert_eq!(big.pixels[2 * 32 + 2], 0, "see-through below half alpha");
        let odd = picture_32(&Icon { width: 24, height: 24, pixels: vec![0xFFFF_FFFF; 576] });
        assert_eq!((odd.width, odd.height), (32, 32));
    }

    fn desk() -> Desk {
        crate::progman::first_desk(vec![
            ("Main".into(), vec![Item::new("File Manager", "a", None), Item::new("Control Panel", "b", None)]),
            ("Accessories".into(), vec![Item::new("Notepad", "c", None)]),
            ("Games".into(), Vec::new()),
        ])
    }

    fn entry(hwnd: u64, uid: u32, label: &str) -> Entry {
        Entry { hwnd, uid, label: label.into(), picture: None }
    }

    #[test]
    fn the_group_comes_as_an_icon_after_the_others_and_leaves_them_as_they_were() {
        let mut before = desk();
        let main = before.by_name("Main").unwrap();
        before.all[main].selected = 1;
        let d = with_group(&before, Some(&[entry(1, 1, "Sync"), entry(2, 5, "Chat")]), None);
        let g = d.by_name(GROUP).expect("the group is in");
        assert!(d.all[g].minimized, "it starts as an icon along the bottom");
        assert_eq!(d.icons.last(), Some(&g));
        assert_eq!(d.all[g].items.iter().map(|i| i.name.as_str()).collect::<Vec<_>>(), ["Sync", "Chat"]);
        for name in ["Main", "Accessories", "Games"] {
            let (a, b) = (&before.all[before.by_name(name).unwrap()], &d.all[d.by_name(name).unwrap()]);
            assert_eq!((a.rect, a.minimized, a.selected), (b.rect, b.minimized, b.selected), "{name} as it was");
        }
        assert_eq!(d.active(), before.active());
        // Out again: the others still as they were, the group gone.
        let out = with_group(&d, None, None);
        assert!(out.by_name(GROUP).is_none());
        assert_eq!(out.all.len(), 3);
    }

    #[test]
    fn a_changed_list_keeps_the_groups_place_and_its_chosen_icon_by_identity() {
        let mut d = with_group(&desk(), Some(&[entry(1, 1, "A"), entry(2, 2, "B")]), None);
        let g = d.by_name(GROUP).unwrap();
        d.restore(g);
        d.all[g].rect = Rect::new(40, 30, 300, 150);
        d.all[g].selected = 1;
        let d = with_group(&d, Some(&[entry(9, 9, "New"), entry(2, 2, "B"), entry(1, 1, "A")]), None);
        let g = d.by_name(GROUP).unwrap();
        assert_eq!(d.all[g].rect, Rect::new(40, 30, 300, 150));
        assert!(!d.all[g].minimized);
        assert_eq!(parse_target(&d.all[g].items[d.all[g].selected].target), Some((2, 2)), "B stays chosen though it moved");
        let d = with_group(&d, Some(&[entry(9, 9, "New")]), None);
        let g = d.by_name(GROUP).unwrap();
        assert_eq!(d.all[g].selected, 0, "the chosen icon gone: the first");
    }

    #[test]
    fn a_group_taken_out_comes_back_where_it_was_and_is_saved_meanwhile() {
        let mut d = with_group(&desk(), Some(&[entry(1, 1, "A")]), None);
        let g = d.by_name(GROUP).unwrap();
        d.restore(g);
        d.all[g].rect = Rect::new(50, 60, 250, 120);
        let kept = remembered(&d).unwrap();
        let out = with_group(&d, None, None);
        // Saved while it is out: its line is written as remembered.
        let text = state::to_text_keeping(&out, Rect::new(0, 0, 400, 300), false, Some(&kept));
        let saved = state::parse(&text);
        assert!(saved.groups.iter().any(|s| s.name == GROUP && s.rect == Rect::new(50, 60, 250, 120) && !s.minimized));
        assert_eq!(state::to_text(&d, Rect::new(0, 0, 1, 1), false).matches(GROUP).count(), 2, "shown: written once (and in front)");
        let back = with_group(&out, Some(&[entry(1, 1, "A")]), Some(&kept));
        let g = back.by_name(GROUP).unwrap();
        assert_eq!(back.all[g].rect, Rect::new(50, 60, 250, 120));
        assert!(!back.all[g].minimized);
    }

    #[test]
    fn the_list_travels_whole_and_nothing_else_is_taken() {
        let list = vec![
            Entry { hwnd: 0x10, uid: 1, label: "Tool \u{2013} läuft".into(), picture: Some(Icon { width: 2, height: 1, pixels: vec![0xFF11_2233, 0] }) },
            Entry { hwnd: 0x20, uid: 9, label: String::new(), picture: None },
        ];
        let bytes = encode(&list);
        assert_eq!(decode(&bytes), Some(list.clone()));
        assert_eq!(decode(&encode(&[])), Some(Vec::new()));
        assert_eq!(decode(&bytes[..bytes.len() - 1]), None, "cut short");
        let mut longer = bytes.clone();
        longer.push(0);
        assert_eq!(decode(&longer), None, "extra bytes");
        assert_eq!(decode(b"NOTOURS!\0\0\0\0"), None);
        let mut huge = MAGIC.to_vec();
        huge.extend(10_000u32.to_le_bytes());
        assert_eq!(decode(&huge), None);
    }
}
