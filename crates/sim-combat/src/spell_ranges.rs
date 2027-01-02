//! The range of a spell in its tooltip and the rules of its cost line, from the tables of each client
//! (`tools/gen_spell_ranges.py`, which has the layout). See `docs/specs/spell-tooltip-cost.md`.

use sim_base::client_profile::ACTIVE;
use sim_base::lua_api::SimState;
use sim_base::spell_amounts::AmountKey;
use sim_base::spell_description_resolver::conditions::has_aura;
use sim_base::spell_description_resolver::{Reader, Talents};
pub use sim_base::spell_ranges::SpellRange;
pub use sim_base::spell_ranges::SpellRangeRule;
pub use sim_base::spell_ranges::YardRange;
use std::collections::HashMap;
use std::sync::LazyLock;

#[cfg(feature = "client-retail")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../data/blizzard/spell_ranges/retail.bin");
#[cfg(feature = "client-ptr")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../data/blizzard/spell_ranges/ptr.bin");
#[cfg(feature = "client-wowforever")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../data/blizzard/spell_ranges/wowforever.bin");
#[cfg(feature = "client-wrath")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../data/blizzard/spell_ranges/wrath.bin");
#[cfg(feature = "client-mists")]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../data/blizzard/spell_ranges/mists.bin");
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
static CLIENT_BYTES: &[u8] = include_bytes!("../../../data/blizzard/spell_ranges/era.bin");

const HEADER_BYTES: usize = 8;
const RECORD_BYTES: usize = 4;
const SET_BYTES: usize = 10;
/// The low bits of a record.
const SET_BITS: u32 = 11;

fn records() -> &'static [[u8; RECORD_BYTES]] {
    let (count, _) = CLIENT_BYTES.split_first_chunk().unwrap();
    let count = u32::from_le_bytes(*count) as usize;
    let bytes = &CLIENT_BYTES[HEADER_BYTES..HEADER_BYTES + count * RECORD_BYTES];
    bytes.as_chunks().0
}

fn sets() -> &'static [[u8; SET_BYTES]] {
    let start = HEADER_BYTES + records().len() * RECORD_BYTES;
    CLIENT_BYTES[start..].as_chunks().0
}

fn decode_set(set: &[u8; SET_BYTES]) -> SpellRange {
    let word = |index: usize| u16::from_le_bytes([set[2 * index], set[2 * index + 1]]);
    let range = |index| YardRange {
        minimum: word(index),
        maximum: word(index + 1),
    };
    SpellRange {
        rules: word(0),
        hostile: range(1),
        friendly: range(3),
    }
}

/// The range and the rules of the spell; nothing of both for a spell without a record.
pub fn spell_range(spell_id: u32) -> SpellRange {
    let records = records();
    let spell_of = |record: &[u8; RECORD_BYTES]| u32::from_le_bytes(*record) >> SET_BITS;
    let Ok(position) = records.binary_search_by_key(&spell_id, spell_of) else {
        return SpellRange::default();
    };
    let set = u32::from_le_bytes(records[position]) & ((1 << SET_BITS) - 1);
    decode_set(&sets()[set as usize])
}

/// A spell that changes the range of others, with the number of its effect.
struct Modifier {
    spell: u32,
    effect: u32,
    is_percent: bool,
}

/// The modifiers of each spell (`tools/gen_range_modifiers.py`). Only Retail, PTR and Forever have rows.
static MODIFIERS: LazyLock<HashMap<u32, Vec<Modifier>>> = LazyLock::new(read_modifiers);

fn read_modifiers() -> HashMap<u32, Vec<Modifier>> {
    let number = |cell: &str| -> u32 { cell.parse().expect("number of range_modifiers.tsv") };
    let mut found: HashMap<u32, Vec<Modifier>> = HashMap::new();
    for line in include_str!("../../../data/blizzard/range_modifiers.tsv").lines() {
        let cells: Vec<&str> = line.split('\t').collect();
        let [client, spell, effect, kind, changed @ ..] = &cells[..] else {
            continue;
        };
        if *client != ACTIVE.cache_subdir() {
            continue;
        }
        for target in changed {
            found.entry(number(target)).or_default().push(Modifier {
                spell: number(spell),
                effect: number(effect),
                is_percent: *kind == "percent",
            });
        }
    }
    found
}

/// What the talents, the passive spells and the buffs of the player do to the range of a spell.
#[derive(Clone, Copy)]
pub struct RangeChange {
    flat: f32,
    factor: f32,
}

impl RangeChange {
    /// VERIFIED (clean room answers 321, F3 and 501, 2): first the yards, then the factor.
    pub fn apply(self, yards: u16) -> f32 {
        (f32::from(yards) + self.flat) * self.factor
    }
}

/// None without a modifier of the player.
pub fn range_change(sim: &SimState, spell_id: u32) -> Option<RangeChange> {
    let active = MODIFIERS.get(&spell_id)?.iter();
    let mut active = active
        .filter(|modifier| has_aura(sim, modifier.spell))
        .peekable();
    active.peek()?;
    let reader = Reader {
        talents: Talents::Learned,
        ..Reader::new(sim)
    };
    let unchanged = RangeChange {
        flat: 0.0,
        factor: 1.0,
    };
    Some(active.fold(unchanged, |mut change, modifier| {
        let key = AmountKey::Effect(modifier.spell, modifier.effect);
        let points = reader.amount(key, 's').map_or(0.0, |(points, _)| points);
        if modifier.is_percent {
            change.factor *= 1.0 + points / 100.0;
        } else {
            change.flat += points;
        }
        change
    }))
}

/// `minRange` and `maxRange` of `C_Spell.GetSpellInfo`. VERIFIED on Retail and Forever (answer 720): a modifier changes
/// only the second one. INFERRED: they are the range for an enemy, and for a spell without one that for a friend.
pub fn info_range(sim: &SimState, spell_id: u32) -> (f32, f32) {
    let range = spell_range(spell_id);
    let yards = if range.hostile.maximum == 0 {
        range.friendly
    } else {
        range.hostile
    };
    let is_fixed = yards.maximum == 0 || yards.is_unlimited();
    let maximum = range_change(sim, spell_id)
        .filter(|_| !is_fixed)
        .map_or(f32::from(yards.maximum), |change| {
            change.apply(yards.maximum)
        });
    (f32::from(yards.minimum), maximum)
}

/// The range of the tooltip row. VERIFIED (answer 321, F): a melee range with a modifier is a number of yards, and the
/// numbers are rounded. INFERRED: a modifier does not change the smallest range or a range without a limit.
pub fn player_range(sim: &SimState, spell_id: u32) -> SpellRange {
    let range = spell_range(spell_id);
    let Some(change) = range_change(sim, spell_id) else {
        return range;
    };
    let changed = |yards: YardRange| {
        if yards.maximum == 0 || yards.is_unlimited() {
            return yards;
        }
        let maximum = change.apply(yards.maximum).round() as u16;
        YardRange { maximum, ..yards }
    };
    SpellRange {
        rules: range.rules & !(SpellRangeRule::Melee as u16),
        hostile: changed(range.hostile),
        friendly: changed(range.friendly),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_file_is_complete_and_sorted() {
        let (_, header) = CLIENT_BYTES.split_at(4);
        let set_count = u32::from_le_bytes(*header.first_chunk().unwrap()) as usize;
        assert_eq!(sets().len(), set_count);
        let bytes = HEADER_BYTES + records().len() * RECORD_BYTES + set_count * SET_BYTES;
        assert_eq!(CLIENT_BYTES.len(), bytes);
        assert!(records().is_sorted_by_key(|record| u32::from_le_bytes(*record)));
    }

    #[test]
    fn the_ranges_are_those_of_the_client() {
        let charge = YardRange {
            minimum: 8,
            maximum: 25,
        };
        assert_eq!(spell_range(100).hostile, charge);
        assert!(spell_range(408).has(SpellRangeRule::Melee), "Kidney Shot");
        assert_eq!(spell_range(1454).hostile, YardRange::default(), "Life Tap");
        assert!(spell_range(5003).has(SpellRangeRule::UsesAllPower));
        assert!(!spell_range(133).has(SpellRangeRule::HidesCost), "Fireball");
        let hidden = spell_range(78);
        if ACTIVE.is_classic() {
            assert!(hidden.has(SpellRangeRule::HidesRange), "Heroic Strike");
            assert_eq!(hidden.hostile.maximum, 5, "Heroic Strike");
        }
        assert_eq!(spell_range(999_999_999).hostile, YardRange::default());
    }
}
