//! What a player must have to use an item, a set or an enchantment. See `docs/specs/tooltip-item-requirement-rows.md`;
//! `tools/gen_use_requirements.py` writes the files and has their layout.

use crate::item_effect_texts::row;
#[cfg(feature = "client-retail")]
pub(crate) use sim_base::use_requirements::ABILITIES;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::use_requirements::ABILITIES;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::use_requirements::ABILITIES;
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::use_requirements::ABILITIES;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::use_requirements::ABILITIES;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_base::use_requirements::ABILITIES;
pub(crate) use sim_base::use_requirements::AbilityRequirement;
pub(crate) use sim_base::use_requirements::AllowedRaces;
#[cfg(feature = "client-retail")]
pub(crate) use sim_base::use_requirements::FACTIONS;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::use_requirements::FACTIONS;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::use_requirements::FACTIONS;
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::use_requirements::FACTIONS;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::use_requirements::FACTIONS;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_base::use_requirements::FACTIONS;
#[cfg(feature = "client-retail")]
pub(crate) use sim_base::use_requirements::ITEMS;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::use_requirements::ITEMS;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::use_requirements::ITEMS;
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::use_requirements::ITEMS;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::use_requirements::ITEMS;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_base::use_requirements::ITEMS;
#[cfg(feature = "client-retail")]
pub(crate) use sim_base::use_requirements::SETS;
#[cfg(feature = "client-ptr")]
pub(crate) use sim_base::use_requirements::SETS;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_base::use_requirements::SETS;
#[cfg(feature = "client-mists")]
pub(crate) use sim_base::use_requirements::SETS;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::use_requirements::SETS;
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
pub(crate) use sim_base::use_requirements::SETS;
pub(crate) use sim_base::use_requirements::SkillRequirement;
pub(crate) use sim_base::use_requirements::StandingRequirement;
use sim_base::use_requirements::numbers;
pub(crate) use sim_base::use_requirements::of_enchantment;
pub(crate) use sim_base::use_requirements::player_is_of_races;
pub(crate) use sim_base::use_requirements::races;
use sim_base::use_requirements::skill;

/// The default has no requirement.
#[derive(Debug, Default, PartialEq, Eq)]
pub struct ItemRequirements {
    pub races: Option<AllowedRaces>,
    pub skill: Option<SkillRequirement>,
    pub ability: Option<AbilityRequirement>,
    pub standing: Option<StandingRequirement>,
}

pub fn of_item(item_id: u32) -> ItemRequirements {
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
pub fn of_set(set_id: u32) -> Option<SkillRequirement> {
    let [line, rank] = numbers(row(SETS, set_id)?.1);
    skill(line, rank)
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
}
