//! What a player must have to use an item, a set or an enchantment. See `docs/specs/tooltip-item-requirement-rows.md`;
//! `tools/gen_use_requirements.py` writes the files and has their layout.

use crate::item_effect_texts::row;

macro_rules! tables {
    ($client:literal) => {
        tables!(@files $client, ITEMS "items", SETS "sets", ENCHANTMENTS "enchantments", RACES "races",
            SKILLS "skills", ABILITIES "abilities", FACTIONS "factions");
    };
    (@files $client:literal, $($table:ident $file:literal),*) => {
        $(const $table: &str =
            include_str!(concat!("../data/use_requirements/", $client, "-", $file, ".tsv"));)*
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
pub(crate) enum AllowedRaces {
    Side {
        faction: &'static str,
        /// A flag gives the side: only a player of the other side sees the row.
        by_flag: bool,
    },
    /// Races by their `ChrRaces.PlayableRaceBit`.
    Mask(u64),
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct SkillRequirement {
    pub(crate) line: u32,
    pub(crate) rank: u32,
    pub(crate) name: &'static str,
    pub(crate) is_riding: bool,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct AbilityRequirement {
    pub(crate) spell: u32,
    pub(crate) name: &'static str,
    /// The riding skill that the spell gives.
    pub(crate) riding_skill: Option<u32>,
}

#[derive(Debug, PartialEq, Eq)]
pub(crate) struct StandingRequirement {
    pub(crate) faction: u32,
    pub(crate) name: &'static str,
    /// 1 is hated, 8 is exalted.
    pub(crate) standing: u32,
}

/// The default has no requirement.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct ItemRequirements {
    pub(crate) races: Option<AllowedRaces>,
    pub(crate) skill: Option<SkillRequirement>,
    pub(crate) ability: Option<AbilityRequirement>,
    pub(crate) standing: Option<StandingRequirement>,
}

pub(crate) struct Race {
    pub(crate) bit: u32,
    /// `None`: both sides.
    pub(crate) faction: Option<&'static str>,
    pub(crate) name: &'static str,
}

pub(crate) fn of_item(item_id: u32) -> ItemRequirements {
    let Some((races, values)) = row(ITEMS, item_id) else {
        return ItemRequirements::default();
    };
    let [line, rank, spell, faction, reputation] = numbers(values);
    ItemRequirements {
        races: allowed_races(races),
        skill: skill(line, rank),
        ability: row(ABILITIES, spell).map(|(riding, name)| AbilityRequirement {
            spell,
            name,
            riding_skill: riding.parse().ok(),
        }),
        standing: row(FACTIONS, faction).map(|(_, name)| StandingRequirement {
            faction,
            name,
            standing: reputation + 1,
        }),
    }
}

/// The skill that the bonuses of a set need.
pub(crate) fn of_set(set_id: u32) -> Option<SkillRequirement> {
    let [line, rank] = numbers(row(SETS, set_id)?.1);
    skill(line, rank)
}

/// The skill and the level (0: none) that an enchantment needs.
pub(crate) fn of_enchantment(enchantment: u32) -> (Option<SkillRequirement>, u32) {
    let Some((_, values)) = row(ENCHANTMENTS, enchantment) else {
        return (None, 0);
    };
    let [line, rank, level] = numbers(values);
    (skill(line, rank), level)
}

/// The races of the client in the order of their bits.
pub(crate) fn races() -> impl Iterator<Item = Race> {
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

fn allowed_races(column: &str) -> Option<AllowedRaces> {
    let side = |faction, by_flag| Some(AllowedRaces::Side { faction, by_flag });
    match column {
        "" => None,
        "A" => side("Alliance", false),
        "H" => side("Horde", false),
        "!A" => side("Alliance", true),
        "!H" => side("Horde", true),
        mask => {
            let mask = u64::from_str_radix(mask, 16).expect("the generator writes a mask");
            Some(AllowedRaces::Mask(mask))
        }
    }
}

fn skill(line: u32, rank: u32) -> Option<SkillRequirement> {
    let (flag, name) = row(SKILLS, line)?;
    Some(SkillRequirement {
        line,
        rank,
        name,
        is_riding: flag == "r",
    })
}

fn numbers<const COUNT: usize>(column: &str) -> [u32; COUNT] {
    let mut parts = column.split(' ');
    std::array::from_fn(|_| {
        let part = parts.next().expect("the generator writes each number");
        part.parse().expect("the values are numbers")
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    const HEARTHSTONE: u32 = 6948;
    const MANNA_BISCUIT: u32 = 13724;
    const WINTERHOOF_TOTEM: u32 = 5411;
    const BLOODVINE_GARB: u32 = 421;

    #[test]
    fn an_item_has_only_the_requirements_of_its_row() {
        assert_eq!(of_item(HEARTHSTONE), ItemRequirements::default());
        let standing = StandingRequirement {
            faction: 529,
            name: "Argent Dawn",
            standing: 5,
        };
        let biscuit = ItemRequirements {
            standing: Some(standing),
            ..Default::default()
        };
        assert_eq!(of_item(MANNA_BISCUIT), biscuit);
        let tauren = Some(AllowedRaces::Mask(1 << 5));
        assert_eq!(of_item(WINTERHOOF_TOTEM).races, tauren);
    }

    #[test]
    fn a_set_has_its_skill() {
        let tailoring = SkillRequirement {
            line: 197,
            rank: 300,
            name: "Tailoring",
            is_riding: false,
        };
        assert_eq!(of_set(BLOODVINE_GARB), Some(tailoring));
        assert_eq!(of_set(0), None);
        assert_eq!(of_enchantment(0), (None, 0));
    }

    #[test]
    fn a_race_has_its_side() {
        let tauren = races().find(|race| race.bit == 5).unwrap();
        assert_eq!((tauren.name, tauren.faction), ("Tauren", Some("Horde")));
    }
}
