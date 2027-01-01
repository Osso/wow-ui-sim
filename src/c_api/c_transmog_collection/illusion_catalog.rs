//! The weapon illusions of the client tables, `tools/gen_illusions.py`. See
//! `docs/specs/transmog-illusion-source-display.md`.
use super::IllusionInfo;
use std::sync::LazyLock;

/// Bits of `TransmogIllusion.Flags`, INFERRED from the rows that have them.
const HIDDEN_UNTIL_COLLECTED: u32 = 1;
const HIDE_VISUAL: u32 = 8;

struct Illusion {
    id: u32,
    visual_id: u32,
    icon: u32,
    flags: u32,
    unconditional: bool,
    name: &'static str,
    source_text: &'static str,
}

static ILLUSIONS: LazyLock<Vec<Illusion>> = LazyLock::new(|| {
    let rows = include_str!("../../../data/illusions.tsv").lines();
    rows.filter(|line| !line.starts_with('#'))
        .map(|line| parse_row(line).expect("generated illusion row"))
        .collect()
});

fn parse_row(line: &'static str) -> Option<Illusion> {
    let mut columns = line.split('\t');
    Some(Illusion {
        id: columns.next()?.parse().ok()?,
        visual_id: columns.next()?.parse().ok()?,
        icon: columns.next()?.parse().ok()?,
        flags: columns.next()?.parse().ok()?,
        unconditional: columns.next()? == "1",
        name: columns.next()?,
        source_text: columns.next()?,
    })
}

fn find(id: u32) -> Option<&'static Illusion> {
    ILLUSIONS.iter().find(|illusion| illusion.id == id)
}

/// The illusions of a character that has collected those without a condition and no other ones.
pub(crate) fn records() -> Vec<IllusionInfo> {
    let record = |illusion: &Illusion| IllusionInfo {
        category: None,
        visual_id: illusion.visual_id,
        source_id: illusion.id,
        icon: illusion.icon,
        is_collected: illusion.unconditional,
        is_usable: illusion.unconditional,
        is_hide_visual: illusion.flags & HIDE_VISUAL != 0,
    };
    ILLUSIONS.iter().map(record).collect()
}

/// The collection does not list these before the character has them.
pub(super) fn is_hidden_until_collected(id: u32) -> bool {
    find(id).is_some_and(|illusion| illusion.flags & HIDDEN_UNTIL_COLLECTED != 0)
}

pub(crate) struct Texts {
    pub name: String,
    pub hyperlink: String,
    pub source_text: Option<String>,
}

pub(crate) fn texts(id: u32) -> Option<Texts> {
    let illusion = find(id)?;
    let (name, source) = (illusion.name, illusion.source_text);
    Some(Texts {
        name: name.to_string(),
        hyperlink: format!("|cffff80ff|Htransmogillusion:{id}|h[{name}]|h|r"),
        source_text: (!source.is_empty()).then(|| source.to_string()),
    })
}
