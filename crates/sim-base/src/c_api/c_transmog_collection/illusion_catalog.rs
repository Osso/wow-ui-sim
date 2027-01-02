//! The weapon illusions of the client tables, `tools/gen_illusions.py`. See
//! `docs/specs/transmog-illusion-source-display.md`.
use super::IllusionInfo;
use std::sync::LazyLock;
const HIDE_VISUAL: u32 = 8;

pub struct Illusion {
    pub id: u32,
    visual_id: u32,
    icon: u32,
    pub flags: u32,
    unconditional: bool,
    pub name: &'static str,
    pub source_text: &'static str,
}

pub static ILLUSIONS: LazyLock<Vec<Illusion>> = LazyLock::new(|| {
    let rows = include_str!("../../../../../data/blizzard/illusions.tsv").lines();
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
