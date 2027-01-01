#[cfg(feature = "client-wowforever")]
pub use sim_base::c_api::forever_talents::ForeverTalentState;
pub(crate) use sim_base::c_api::forever_talents::LEGACY_CURRENCY;
pub(crate) use sim_base::c_api::forever_talents::LEGACY_TREES;
#[cfg(feature = "client-wowforever")]
pub use sim_base::c_api::forever_talents::TalentGroup;
#[cfg(feature = "client-wowforever")]
pub use sim_base::c_api::forever_talents::TalentRow;
pub(crate) use sim_base::c_api::forever_talents::legacy_tree;
use sim_base::c_api::forever_talents::selected_sources;
#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub mod catalog;
#[rustfmt::skip]
pub mod currency_sources;
#[cfg(feature = "client-wowforever")]
pub mod specializations;
#[cfg(feature = "client-wowforever")]
#[rustfmt::skip]
pub(crate) mod spell_catalog;
#[cfg(feature = "client-wowforever")]
pub mod legacy_reset;
#[cfg(feature = "client-wowforever")]
mod query;
#[cfg(feature = "client-wowforever")]
#[cfg(all(any(modern_retail_api, vanilla_client_api), modern_retail_api))]
pub(crate) use query::get_talent_info;
const LEGACY_POINT_MAX: u32 = 16; // TraitCurrency.SourcedMax
pub(crate) const CLASS_CURRENCY: u32 = 3820;
const CLASS_POINT_MAX: u32 = 51; // TraitCurrency.SourcedMax

fn currency_cap(currency: u32) -> Option<u32> {
    match currency {
        LEGACY_CURRENCY => Some(LEGACY_POINT_MAX),
        CLASS_CURRENCY => Some(CLASS_POINT_MAX),
        _ => None,
    }
}

#[cfg(modern_retail_api)]
pub(crate) fn max_available_currency(currency: u32, limit_by_sourced_max: bool) -> u32 {
    let max = selected_sources(currency)
        .map(|source| source.amount)
        .sum::<u32>();
    if limit_by_sourced_max {
        max.min(currency_cap(currency).unwrap_or(0))
    } else {
        max
    }
}

fn acquired_entry(sim: &crate::lua_api::SimState, entry: u32) -> bool {
    entry == 0
        || sim.talents.node_ranks.iter().any(|(&id, &rank)| {
            rank > 0
                && crate::traits::TRAIT_NODE_DB
                    .get(&id)
                    .is_some_and(|node| node.entry_ids.contains(&entry))
        })
}

fn source_earned(
    sim: &crate::lua_api::SimState,
    source: &currency_sources::CurrencySource,
) -> bool {
    let achievement_met =
        source.achievement == 0 || sim.world.earned_achievements.contains(&source.achievement);
    let level_met = source.player_level <= sim.player.level;
    achievement_met && level_met && acquired_entry(sim, source.entry)
}

pub(crate) fn currency_budget(sim: &crate::lua_api::SimState, currency: u32) -> Option<u32> {
    if !cfg!(feature = "client-wowforever") {
        return None;
    }
    let cap = currency_cap(currency)?;
    let earned = selected_sources(currency)
        .filter(|source| source_earned(sim, source))
        .map(|source| source.amount)
        .sum::<u32>();
    Some(earned.min(cap))
}

// Forever 70707 SharedTraitsDocumentation.lua:338–350.
#[cfg(modern_retail_api)]
pub(crate) fn get_max_available_trait_currency(
    state: &mut rilua::vm::state::LuaState,
) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let currency = u32::from_stack(state, 1)?;
    let limit = bool::from_stack(state, 2)?;
    state.push(rilua::Val::Num(
        max_available_currency(currency, limit) as f64
    ));
    Ok(1)
}

// Forever 70707 SharedTraitsDocumentation.lua:454–466.
#[cfg(modern_retail_api)]
pub(crate) fn get_trait_currency_for_achievement(
    state: &mut rilua::vm::state::LuaState,
) -> rilua::LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let currency = u32::from_stack(state, 1)?;
    let achievement = i32::from_stack(state, 2)?;
    let amount = selected_sources(currency)
        .filter(|source| source.achievement == achievement && achievement != 0)
        .map(|source| source.amount)
        .sum::<u32>();
    state.push(rilua::Val::Num(amount as f64));
    Ok(1)
}
