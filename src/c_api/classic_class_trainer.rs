//! Class trainer of Vanilla, TBC and Wrath, and the spells it teaches.
//!
//! Spells, levels, ranks and texts come from the client tables
//! (`tools/gen_classic_class_trainers.py`). Prices and the selection of trainer
//! spells are inferred. See `docs/specs/classic-trainers.md`.

use crate::c_api::classic_professions::list::{List, Row};
use crate::c_api::classic_professions::trainer::{self, Filters};
use crate::lua_api::state::SimState;
use crate::spells::SpellInfo;
use std::collections::{BTreeMap, HashMap};
use std::sync::LazyLock;

#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
const TABLE: &str = include_str!("../../data/class_trainers/era.tsv");
/// Mists characters learn class spells by level; no trainer sells them.
#[cfg(feature = "client-mists")]
const TABLE: &str = "";
#[cfg(feature = "client-wrath")]
const TABLE: &str = include_str!("../../data/class_trainers/wrath.tsv");

/// INFERRED: copper for each square of the required level.
const COPPER_PER_SQUARE_LEVEL: u32 = 12;

#[derive(Debug)]
pub struct ClassSpell {
    pub class: i32,
    pub spell: u32,
    pub level: i32,
    /// Spell that must be known first; zero for none.
    pub requires: u32,
    pub requires_talent: bool,
    pub race_mask: u64,
    pub line: &'static str,
    pub icon: u32,
    pub name: &'static str,
    pub rank: &'static str,
    pub description: String,
}

pub(super) static SPELLS: LazyLock<Vec<ClassSpell>> = LazyLock::new(|| {
    TABLE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(parse_row)
        .collect()
});

fn parse_row(row: &'static str) -> ClassSpell {
    let mut fields = row.split('\t');
    let mut next = || fields.next().expect("class trainer row field");
    ClassSpell {
        class: number(next()),
        spell: number(next()),
        level: number(next()),
        requires: number(next()),
        requires_talent: next() == "talent",
        race_mask: number(next()),
        line: next(),
        icon: number(next()),
        name: next(),
        rank: next(),
        description: next().replace("\\n", "\n"),
    }
}

fn number<T: std::str::FromStr>(field: &str) -> T {
    field
        .parse()
        .unwrap_or_else(|_| panic!("class trainer number {field:?}"))
}

/// Spell metadata of the class spells, for the generic spell lookup. School and
/// target come from the shared spell table where it has the spell.
static SPELL_INFO: LazyLock<HashMap<u32, SpellInfo>> = LazyLock::new(|| {
    SPELLS
        .iter()
        .map(|entry| (entry.spell, spell_info_of(entry)))
        .collect()
});

fn spell_info_of(entry: &ClassSpell) -> SpellInfo {
    let shared = sim_data::spells::get_spell(entry.spell);
    SpellInfo {
        name: entry.name,
        subtext: entry.rank,
        icon_file_data_id: entry.icon,
        school_mask: shared.map_or(0, |spell| spell.school_mask),
        implicit_target: shared.map_or(0, |spell| spell.implicit_target),
        attributes_9: None,
    }
}

pub fn spell_info(id: u32) -> Option<&'static SpellInfo> {
    SPELL_INFO.get(&id)
}

pub fn spell(id: u32) -> Option<&'static ClassSpell> {
    SPELLS.iter().find(|entry| entry.spell == id)
}

/// Known itself, or replaced by a known higher rank.
pub fn knows(sim: &SimState, id: u32) -> bool {
    sim.known_spells.contains(&id)
        || sim.known_spells.iter().any(|&known| {
            std::iter::successors(spell(known), |entry| spell(entry.requires))
                .any(|entry| entry.requires == id)
        })
}

fn requirement_met(sim: &SimState, entry: &ClassSpell) -> bool {
    entry.requires == 0 || knows(sim, entry.requires)
}

pub fn service_type(sim: &SimState, entry: &ClassSpell) -> &'static str {
    if knows(sim, entry.spell) {
        "used"
    } else if sim.player.level >= entry.level && requirement_met(sim, entry) {
        "available"
    } else {
        "unavailable"
    }
}

pub fn cost(entry: &ClassSpell) -> u32 {
    let level = entry.level.unsigned_abs();
    level * level * COPPER_PER_SQUARE_LEVEL
}

/// Spells of the character's class. Race-restricted spells are not modeled, and
/// ranks of a talent ability appear once the talent is known.
fn services(sim: &SimState) -> impl Iterator<Item = &'static ClassSpell> {
    let class = sim.player.class_index;
    SPELLS.iter().filter(move |entry| {
        entry.class == class
            && entry.race_mask == 0
            && (!entry.requires_talent || knows(sim, entry.requires))
    })
}

/// Vanilla has no spellbook table, so the trainer spells of the level are the known
/// class spells. Talent ranks bought from the trainer stay.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) fn learn_class_spells(sim: &mut SimState) {
    sim.known_spells
        .retain(|&id| spell(id).is_none_or(|entry| entry.requires_talent));
    let learned: Vec<_> = services(sim)
        .filter(|entry| !entry.requires_talent && entry.level <= sim.player.level)
        .map(|entry| entry.spell)
        .collect();
    sim.known_spells.extend(learned);
}

/// `(level, spell, name)` of the known trainer spells. The table has no passive flag;
/// the name of an internal passive spell says so.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) fn bar_candidates(sim: &SimState) -> Vec<(i32, u32, &'static str)> {
    services(sim)
        .filter(|entry| sim.known_spells.contains(&entry.spell))
        .filter(|entry| !entry.name.ends_with(" Passive"))
        .map(|entry| (entry.level, entry.spell, entry.name))
        .collect()
}

type Groups = BTreeMap<&'static str, Vec<&'static ClassSpell>>;

fn shown_groups(sim: &SimState, filters: Filters) -> Groups {
    let mut groups = Groups::new();
    for entry in services(sim) {
        if trainer::shows(filters, service_type(sim, entry)) {
            groups.entry(entry.line).or_default().push(entry);
        }
    }
    for entries in groups.values_mut() {
        entries.sort_by_key(|entry| (entry.level, entry.name, entry.spell));
    }
    groups
}

/// Services under skill line headers, lowest level first.
pub fn services_list(sim: &SimState, filters: Filters) -> List<&'static ClassSpell> {
    let mut rows = Vec::new();
    for (name, entries) in shown_groups(sim, filters) {
        let expanded = !sim.classic_professions.trainer.collapsed.contains(name);
        rows.push(Row::Header {
            name: name.to_string(),
            expanded,
        });
        if expanded {
            rows.extend(entries.into_iter().map(Row::Recipe));
        }
    }
    with_hidden(rows, services(sim))
}

/// Hidden services follow the visible rows, so that the selection keeps an index.
fn with_hidden(
    mut rows: Vec<Row<&'static ClassSpell>>,
    all: impl Iterator<Item = &'static ClassSpell>,
) -> List<&'static ClassSpell> {
    let shown = rows.len();
    let hidden: Vec<_> = all
        .filter(|entry| {
            !rows
                .iter()
                .any(|row| matches!(row, Row::Recipe(other) if other.spell == entry.spell))
        })
        .collect();
    rows.extend(hidden.into_iter().map(Row::Recipe));
    List { rows, shown }
}

/// The first available service, to select when the trainer opens.
pub fn first_available(sim: &SimState) -> Option<u32> {
    services(sim)
        .filter(|entry| service_type(sim, entry) == "available")
        .min_by_key(|entry| (entry.level, entry.name))
        .map(|entry| entry.spell)
}

/// Pay for an available service and learn its spell.
pub fn learn(sim: &mut SimState, entry: &ClassSpell) -> bool {
    let price = i64::from(cost(entry));
    if service_type(sim, entry) != "available" || sim.player.money < price {
        return false;
    }
    sim.player.money -= price;
    sim.known_spells.insert(entry.spell);
    true
}
