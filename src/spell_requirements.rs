//! The tools, the worn items and the reagents that a spell needs. See `docs/specs/tooltip-spell-requirements.md`;
//! `tools/gen_spell_requirements.py` writes the files and has their layout.

use crate::c_api::item_count::carried_count;
use crate::item_effect_texts::row;
use crate::lua_api::SimState;

macro_rules! tables {
    ($client:literal) => {
        const TOOLS: &str = include_str!(concat!(
            "../data/spell_requirements/",
            $client,
            "-tools.tsv"
        ));
        const CATEGORIES: &str = include_str!(concat!(
            "../data/spell_requirements/",
            $client,
            "-categories.tsv"
        ));
        const WORN: &str =
            include_str!(concat!("../data/spell_requirements/", $client, "-worn.tsv"));
    };
    ($client:literal, with reagents) => {
        tables!($client);
        const REAGENTS: &str = include_str!(concat!(
            "../data/spell_requirements/",
            $client,
            "-reagents.tsv"
        ));
    };
}

#[cfg(feature = "client-retail")]
tables!("retail");
#[cfg(feature = "client-ptr")]
tables!("ptr");
#[cfg(feature = "client-wowforever")]
tables!("wowforever");
#[cfg(feature = "client-mists")]
tables!("mists", with reagents);
#[cfg(feature = "client-wrath")]
tables!("wrath", with reagents);
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
tables!("era", with reagents);

/// Retail, PTR and Forever have no reagent row.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
const REAGENTS: &str = "";

/// One tool or reagent of a spell.
pub(crate) struct Need {
    pub(crate) name: &'static str,
    pub(crate) count: i64,
    pub(crate) is_met: bool,
}

pub(crate) fn tools(sim: &SimState, spell_id: u32) -> Vec<Need> {
    needs(sim, TOOLS, spell_id)
}

pub(crate) fn reagents(sim: &SimState, spell_id: u32) -> Vec<Need> {
    needs(sim, REAGENTS, spell_id)
}

fn needs(sim: &SimState, table: &'static str, spell_id: u32) -> Vec<Need> {
    let Some((items, names)) = row(table, spell_id) else {
        return Vec::new();
    };
    items
        .split(' ')
        .zip(names.split('|'))
        .filter_map(|(item, name)| need(sim, item, name))
        .collect()
}

/// `item`: `ITEM:COUNT`, or `cID` for a tool category.
fn need(sim: &SimState, item: &str, name: &'static str) -> Option<Need> {
    if let Some(category) = item.strip_prefix('c') {
        let (_, tools) = row(CATEGORIES, category.parse().ok()?)?;
        let mut tools = tools.split(' ').filter_map(|tool| tool.parse().ok());
        return Some(Need {
            name,
            count: 1,
            is_met: tools.any(|tool| carried_count(sim, tool) > 0),
        });
    }
    let (item, count) = item.split_once(':')?;
    let count = count.parse().ok()?;
    Some(Need {
        name,
        count,
        is_met: carried_count(sim, item.parse().ok()?) >= count,
    })
}

/// The names of the item types of which the player must wear one, and whether he does.
pub(crate) fn worn_types(sim: &SimState, spell_id: u32) -> Option<(&'static str, bool)> {
    let (types, names) = row(WORN, spell_id)?;
    let (class, mask) = types.split_once(':')?;
    let class: u8 = class.parse().ok()?;
    let mask: u32 = mask.parse().ok()?;
    let fits = |item_id| {
        let item = sim.item_info(item_id)?;
        let bit = 1u32.checked_shl(u32::from(item.item_subclass?))?;
        Some(item.item_class? == class && mask & bit != 0)
    };
    let mut worn = sim.player.equipped_items.values();
    let is_met = worn.any(|item| fits(item.item_id).unwrap_or(false));
    Some((names, is_met))
}
