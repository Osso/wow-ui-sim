//! What the talent progress decides outside the talent trees: the Cypher equipment level and the
//! adventures of a covenant (clean-room answer 510).
use super::{TalentView, catalog, lookup_tree};
use crate::c_api::c_garrison_landing_page::COVENANT_GARRISON_TYPE;
use crate::c_api::helpers::register_methods;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state::SimState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// `Enum.GarrTalentFeatureType.Adventures`
const ADVENTURES_FEATURE: i64 = 3;

const CYPHER_TREE: i64 = 474;
const CYPHER_CURRENCY: i64 = 1979;
/// The Cyphers spent in the tree for the levels 2 to 6: `GlobalPlayerConditionSet` 26 (`What` 27),
/// its `PlayerCondition` rows and their `ModifierTree` rows of type 318, build 12.1.5.70783.
/// Forever 1.60.1.70707 has no such set.
#[cfg(feature = "retail-12-1-5")]
const CYPHER_THRESHOLDS: Option<[i64; 5]> = Some([740, 1_480, 2_220, 2_960, 3_700]);
#[cfg(not(feature = "retail-12-1-5"))]
const CYPHER_THRESHOLDS: Option<[i64; 5]> = None;

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_methods(
        state,
        "C_Garrison",
        &[
            ("GetCurrentCypherEquipmentLevel", current_cypher_level),
            ("GetMaxCypherEquipmentLevel", max_cypher_level),
            ("GetCyphersToNextEquipmentLevel", cyphers_to_next_level),
            ("HasAdventures", has_adventures),
        ],
    )
}

fn current_cypher_level(state: &mut LuaState) -> LuaResult<u32> {
    let spent = spent_cyphers(&*borrow_state(state)?);
    let level = CYPHER_THRESHOLDS.map_or(0, |thresholds| {
        1 + thresholds
            .iter()
            .take_while(|&&needed| spent >= needed)
            .count()
    });
    state.push(Val::Num(level as f64));
    Ok(1)
}

fn max_cypher_level(state: &mut LuaState) -> LuaResult<u32> {
    let level = CYPHER_THRESHOLDS.map_or(0, |thresholds| 1 + thresholds.len());
    state.push(Val::Num(level as f64));
    Ok(1)
}

fn cyphers_to_next_level(state: &mut LuaState) -> LuaResult<u32> {
    let spent = spent_cyphers(&*borrow_state(state)?);
    let missing = CYPHER_THRESHOLDS
        .and_then(|thresholds| thresholds.into_iter().find(|&needed| spent < needed))
        .map(|needed| needed - spent);
    state.push(missing.map_or(Val::Nil, |count| Val::Num(count as f64)));
    Ok(1)
}

/// INFERRED: the cost of each researched rank counts as spent.
fn spent_cyphers(sim: &SimState) -> i64 {
    let Some((_, _, talents)) = lookup_tree(sim, CYPHER_TREE) else {
        return 0;
    };
    talents.iter().map(spent_on_talent).sum()
}

fn spent_on_talent(talent: &TalentView) -> i64 {
    talent
        .row
        .ranks
        .iter()
        .filter(|rank| rank.index < talent.progress.rank)
        .flat_map(|rank| &rank.costs)
        .filter(|cost| cost.currency_type == CYPHER_CURRENCY)
        .map(|cost| cost.currency_quantity)
        .sum()
}

/// The covenant garrison, a covenant, and a researched talent of an Adventures tree. The catalog
/// does not name the covenant of a tree, so the tree of each covenant counts.
fn has_adventures(state: &mut LuaState) -> LuaResult<u32> {
    let has_adventures = {
        let sim = borrow_state(state)?;
        let page = &sim.garrison_landing_page;
        page.minimap_button_records
            .contains_key(&COVENANT_GARRISON_TYPE)
            && page.player_state_value != 0
            && has_adventure_talent(&sim)
    };
    state.push(Val::Bool(has_adventures));
    Ok(1)
}

fn has_adventure_talent(sim: &SimState) -> bool {
    let catalog = catalog(sim);
    sim.garrison_talents
        .progress
        .talents
        .iter()
        .filter(|(_, progress)| progress.rank > 0)
        .filter_map(|(&id, _)| catalog.talent(id))
        .filter_map(|talent| catalog.tree(talent.tree_id))
        .any(|(tree, _)| tree.feature_type == ADVENTURES_FEATURE)
}
