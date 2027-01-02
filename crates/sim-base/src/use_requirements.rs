//! What a player must have to use an item, a set or an enchantment. See `docs/specs/tooltip-item-requirement-rows.md`;
//! `tools/gen_use_requirements.py` writes the files and has their layout.

use crate::item_effect_texts::row;

macro_rules! tables {
    ($client:literal) => {
        tables!(@files $client, ITEMS "items", SETS "sets", ENCHANTMENTS "enchantments", RACES "races",
            SKILLS "skills", ABILITIES "abilities", FACTIONS "factions");
    };
    (@files $client:literal, $($table:ident $file:literal),*) => {
        $(pub const $table: &str =
            include_str!(concat!("../../../data/blizzard/use_requirements/", $client, "-", $file, ".tsv"));)*
    };
}

#[cfg(feature = "client-retail")]
tables!("retail");
#[cfg(feature = "client-ptr")]
tables!("ptr");
#[cfg(feature = "client-wowforever")]
tables!("wowforever");
#[cfg(feature = "client-mists")]
tables!("mists");
#[cfg(feature = "client-wrath")]
tables!("wrath");
// The Anniversary client is the same 1.15.9 product and build as Era.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
tables!("era");

#[derive(Debug, PartialEq, Eq)]
pub enum AllowedRaces {
    Side {
        faction: &'static str,
        /// A flag gives the side: only a player of the other side sees the row.
        by_flag: bool,
    },
    /// Races by their `ChrRaces.PlayableRaceBit`.
    Mask(u64),
}

#[derive(Debug, PartialEq, Eq)]
pub struct SkillRequirement {
    pub line: u32,
    pub rank: u32,
    pub name: &'static str,
    pub is_riding: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub struct AbilityRequirement {
    pub spell: u32,
    pub name: &'static str,
    /// The riding skill that the spell gives.
    pub riding_skill: Option<u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub struct StandingRequirement {
    pub faction: u32,
    pub name: &'static str,
    /// 1 is hated, 8 is exalted.
    pub standing: u32,
}

pub struct Race {
    pub bit: u32,
    /// `None`: both sides.
    pub faction: Option<&'static str>,
    pub name: &'static str,
}

/// The skill and the level (0: none) that an enchantment needs.
pub fn of_enchantment(enchantment: u32) -> (Option<SkillRequirement>, u32) {
    let Some((_, values)) = row(ENCHANTMENTS, enchantment) else {
        return (None, 0);
    };
    let [line, rank, level] = numbers(values);
    (skill(line, rank), level)
}

/// The races of the client in the order of their bits.
pub fn races() -> impl Iterator<Item = Race> {
    RACES.lines().map(|line| {
        let mut columns = line.split('\t');
        let mut column = || columns.next().expect("a race has three columns");
        Race {
            bit: column().parse().expect("the first column is the bit"),
            faction: match column() {
                "A" => Some("Alliance"),
                "H" => Some("Horde"),
                _ => None,
            },
            name: column(),
        }
    })
}

/// If the race and the side of the player have a bit in the mask.
pub fn player_is_of_races(sim: &crate::lua_api::state::SimState, mask: u64) -> bool {
    let faction = sim.player.faction();
    let name = crate::lua_api::game_data::RACE_DATA
        .get(sim.player.race_index)
        .map(|race| race.0);
    races()
        .filter(|race| Some(race.name) == name)
        .filter(|race| race.faction.is_none_or(|side| side == faction))
        .any(|race| mask & (1 << race.bit) != 0)
}

pub fn skill(line: u32, rank: u32) -> Option<SkillRequirement> {
    let (flag, name) = row(SKILLS, line)?;
    Some(SkillRequirement {
        line,
        rank,
        name,
        is_riding: flag == "r",
    })
}

pub fn numbers<const COUNT: usize>(column: &str) -> [u32; COUNT] {
    let mut parts = column.split(' ');
    std::array::from_fn(|_| {
        let part = parts.next().expect("the generator writes each number");
        part.parse().expect("the values are numbers")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_race_has_its_side() {
        let tauren = races().find(|race| race.bit == 5).unwrap();
        assert_eq!((tauren.name, tauren.faction), ("Tauren", Some("Horde")));
    }
}
