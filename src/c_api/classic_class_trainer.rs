//! Class trainer of Vanilla, TBC and Wrath, and the spells it teaches.
//!
//! Spells and levels come from the client tables (`tools/gen_classic_class_trainers.py`), names,
//! icons and ranks from the spell table.
//! Prices and the selection of trainer spells are inferred. See `docs/specs/classic-trainers.md`.

use crate::c_api::classic_professions::list::{List, Row};
use crate::c_api::classic_professions::trainer::{self, Filters};
use crate::lua_api::state::SimState;
use crate::spell_description_resolver::resolve_spell_description;
use crate::spell_lookup::get_spell;
use std::collections::{BTreeMap, HashMap, HashSet};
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
    /// For a spell without a spell text only, with `?` for a value that the simulator does not have.
    text: Option<&'static str>,
}

pub(super) static SPELLS: LazyLock<Vec<ClassSpell>> = LazyLock::new(|| {
    TABLE
        .lines()
        .filter(|line| !line.starts_with('#'))
        .map(parse_row)
        .collect()
});

static BY_ID: LazyLock<HashMap<u32, &'static ClassSpell>> =
    LazyLock::new(|| SPELLS.iter().map(|entry| (entry.spell, entry)).collect());

fn parse_row(row: &'static str) -> ClassSpell {
    let mut fields = row.split('\t');
    let mut next = || fields.next().expect("class trainer row field");
    let class = number(next());
    let spell = number(next());
    let record = get_spell(spell).expect("class trainer spell in the client spell table");
    ClassSpell {
        class,
        spell,
        level: number(next()),
        requires: number(next()),
        requires_talent: next() == "talent",
        race_mask: number(next()),
        line: next(),
        icon: record.icon_file_data_id,
        name: record.name,
        rank: record.subtext,
        text: fields.next(),
    }
}

fn number<T: std::str::FromStr>(field: &str) -> T {
    field
        .parse()
        .unwrap_or_else(|_| panic!("class trainer number {field:?}"))
}

/// The spell text with the amounts of the character.
pub fn description(sim: &SimState, entry: &ClassSpell) -> String {
    match entry.text {
        Some(text) => text.replace("\\n", "\n"),
        None => resolve_spell_description(sim, entry.spell),
    }
}

pub fn spell(id: u32) -> Option<&'static ClassSpell> {
    BY_ID.get(&id).copied()
}

/// The known spells and each lower rank that they replace.
fn known_ranks(sim: &SimState) -> HashSet<u32> {
    let mut ranks = HashSet::new();
    for &known in &sim.known_spells {
        let mut id = known;
        while id != 0 && ranks.insert(id) {
            id = spell(id).map_or(0, |entry| entry.requires);
        }
    }
    ranks
}

/// Known itself, or replaced by a known higher rank.
pub fn knows(sim: &SimState, id: u32) -> bool {
    known_ranks(sim).contains(&id)
}

pub fn service_type(sim: &SimState, entry: &ClassSpell) -> &'static str {
    type_with(sim, &known_ranks(sim), entry)
}

fn type_with(sim: &SimState, known: &HashSet<u32>, entry: &ClassSpell) -> &'static str {
    let requirement_met = entry.requires == 0 || known.contains(&entry.requires);
    if known.contains(&entry.spell) {
        "used"
    } else if sim.player.level >= entry.level && requirement_met {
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
fn services(sim: &SimState, known: &HashSet<u32>) -> impl Iterator<Item = &'static ClassSpell> {
    let class = sim.player.class_index;
    SPELLS.iter().filter(move |entry| {
        entry.class == class
            && entry.race_mask == 0
            && (!entry.requires_talent || known.contains(&entry.requires))
    })
}

type Groups = BTreeMap<&'static str, Vec<&'static ClassSpell>>;

fn shown_groups(sim: &SimState, known: &HashSet<u32>, filters: Filters) -> Groups {
    let mut groups = Groups::new();
    for entry in services(sim, known) {
        if trainer::shows(filters, type_with(sim, known, entry)) {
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
    let known = known_ranks(sim);
    let mut rows = Vec::new();
    for (name, entries) in shown_groups(sim, &known, filters) {
        let expanded = !sim.classic_professions.trainer.collapsed.contains(name);
        rows.push(Row::Header {
            name: name.to_string(),
            expanded,
        });
        if expanded {
            rows.extend(entries.into_iter().map(Row::Recipe));
        }
    }
    with_hidden(rows, services(sim, &known))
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
    let known = known_ranks(sim);
    services(sim, &known)
        .filter(|entry| type_with(sim, &known, entry) == "available")
        .min_by_key(|entry| (entry.level, entry.name))
        .map(|entry| entry.spell)
}

/// Pay for an available service and learn its spell. Returns the slots of `learn_spell`.
pub fn learn(sim: &mut SimState, entry: &ClassSpell) -> Option<Vec<u32>> {
    let price = i64::from(cost(entry));
    if service_type(sim, entry) != "available" || sim.player.money < price {
        return None;
    }
    sim.player.money -= price;
    sim.learn_spell(entry.spell)
}
