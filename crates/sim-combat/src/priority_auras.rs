//! The spells of `C_Spell.IsPriorityAura`. `tools/gen_priority_auras.py` writes them from the client tables.

use crate::client_profile::{ACTIVE, ClientProfile};
use std::collections::HashSet;
use std::sync::LazyLock;

const PRIORITY_AURAS: &str = include_str!("../../../data/blizzard/priority_auras.tsv");

pub(crate) fn contains(spell_id: u32) -> bool {
    static SPELLS: LazyLock<HashSet<u32>> = LazyLock::new(read_spells);
    SPELLS.contains(&spell_id)
}

/// The spells of this client. Anniversary has those of Era.
fn read_spells() -> HashSet<u32> {
    let client = match ACTIVE {
        ClientProfile::Anniversary => ClientProfile::Era,
        client => client,
    };
    let row = PRIORITY_AURAS
        .lines()
        .filter_map(|line| line.split_once('\t'))
        .find(|(name, _)| *name == client.cache_subdir());
    let (_, spells) = row.expect("row of the client in priority_auras.tsv");
    spells
        .split(',')
        .filter(|spell| !spell.is_empty())
        .map(|spell| spell.parse().expect("spell of priority_auras.tsv"))
        .collect()
}
