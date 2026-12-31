//! INFERRED source policy and detail projections from supplied collection data.
use crate::c_api::c_transmog_collection::read_source_info;
use crate::lua_api::methods::{borrow_state, create_table, table_set};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub(super) struct AppearanceDetails {
    source_is_collected_permanent: bool,
    source_is_collected_conditional: bool,
    meets_transmog_player_condition: bool,
    appearance_has_any_non_level_requirements: bool,
    appearance_meets_non_level_requirements: bool,
    appearance_is_usable: bool,
    pub(super) source_is_known: bool,
    can_display_on_player: bool,
    is_any_source_valid_for_player: bool,
}

impl AppearanceDetails {
    /// A source without conditions: usable, and known when it is collected.
    fn unconditional(collected: bool) -> Self {
        Self {
            source_is_collected_permanent: collected,
            source_is_collected_conditional: false,
            meets_transmog_player_condition: true,
            appearance_has_any_non_level_requirements: false,
            appearance_meets_non_level_requirements: true,
            appearance_is_usable: true,
            source_is_known: collected,
            can_display_on_player: true,
            is_any_source_valid_for_player: true,
        }
    }
}

pub(super) fn category(state: &mut LuaState) -> LuaResult<u32> {
    let id = source_id(state)?;
    let source = {
        let sim = borrow_state(state)?;
        read_source_info(&sim, id)
    };
    let Some(source) = source else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(source.category)));
    Ok(1)
}

/// INFERRED: an item fits only the category of its own appearances.
#[cfg(modern_retail_api)]
pub(super) fn is_category_valid(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;

    let category = i32::from_stack(state, 1)?;
    let item = Val::from_stack(state, 2)?;
    let item = crate::c_api::item_spell::parse_item_id_key(state, item);
    let valid = {
        let sim = borrow_state(state)?;
        sim.world
            .transmog_appearances
            .iter()
            .filter(|row| Some(row.item_id as u32) == item)
            .filter_map(|row| read_source_info(&sim, i64::from(row.source_id)))
            .any(|source| source.category == category)
    };
    state.push(Val::Bool(valid));
    Ok(1)
}

fn source_id(state: &LuaState) -> LuaResult<i64> {
    // Match the existing source-ID selector's authenticated-secret policy.
    crate::c_api::c_transmog_collection::appearance_sources::read_source_id(state)
}

pub(super) fn account_can_collect(state: &mut LuaState) -> LuaResult<u32> {
    let id = source_id(state)?;
    let sim = borrow_state(state)?;
    let has_data = read_source_info(&sim, id).is_some();
    let can_collect = has_data
        && sim
            .collection_observation
            .account_collectable_sources
            .contains(&id);
    drop(sim);
    state.push(Val::Bool(has_data));
    state.push(Val::Bool(can_collect));
    Ok(2)
}

struct SourceDetails {
    appearance_id: i64,
    collected: bool,
    appearance_collected: bool,
    source_count: usize,
    details: AppearanceDetails,
}

fn source_details(sim: &crate::lua_api::SimState, id: i64) -> Option<SourceDetails> {
    let source = read_source_info(sim, id)?;
    let details = sim
        .collection_observation
        .appearance_details
        .get(&id)
        .cloned()
        .unwrap_or_else(|| AppearanceDetails::unconditional(source.is_collected));
    let (source_count, appearance_collected) = appearance_summary(sim, source.item_appearance_id);
    Some(SourceDetails {
        appearance_id: source.item_appearance_id,
        collected: source.is_collected,
        appearance_collected,
        source_count,
        details,
    })
}

fn appearance_summary(sim: &crate::lua_api::SimState, visual: i64) -> (usize, bool) {
    let rich = sim
        .transmog_appearance_sources
        .values()
        .filter(|row| row.item_appearance_id == visual)
        .map(|row| row.is_collected);
    let mut seen = std::collections::BTreeSet::new();
    let compact = sim
        .world
        .transmog_appearances
        .iter()
        .filter(|row| {
            i64::from(row.visual_id) == visual
                && !sim
                    .transmog_appearance_sources
                    .contains_key(&i64::from(row.source_id))
                && seen.insert(row.source_id)
        })
        .map(|row| row.is_collected);
    rich.chain(compact)
        .fold((0, false), |(count, collected), row| {
            (count + 1, collected || row)
        })
}

pub(super) fn appearance_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = source_id(state)?;
    let row = {
        let sim = borrow_state(state)?;
        source_details(&sim, id)
    };
    let Some(row) = row else {
        return Ok(0);
    };
    let table = create_table(state);
    state.push(table);
    table_set(
        state,
        table,
        "appearanceID",
        Val::Num(row.appearance_id as f64),
    );
    table_set(
        state,
        table,
        "appearanceNumSources",
        Val::Num(row.source_count as f64),
    );
    write_flags(state, table, &row);
    Ok(1)
}

fn write_flags(state: &mut LuaState, table: Val, row: &SourceDetails) {
    let details = &row.details;
    for (key, flag) in [
        ("appearanceIsCollected", row.appearance_collected),
        ("sourceIsCollected", row.collected),
        (
            "sourceIsCollectedPermanent",
            details.source_is_collected_permanent,
        ),
        (
            "sourceIsCollectedConditional",
            details.source_is_collected_conditional,
        ),
        ("sourceIsKnown", details.source_is_known),
    ] {
        table_set(state, table, key, Val::Bool(flag));
    }
    write_requirements(state, table, details);
}

fn write_requirements(state: &mut LuaState, table: Val, details: &AppearanceDetails) {
    for (key, flag) in [
        (
            "meetsTransmogPlayerCondition",
            details.meets_transmog_player_condition,
        ),
        (
            "appearanceHasAnyNonLevelRequirements",
            details.appearance_has_any_non_level_requirements,
        ),
        (
            "appearanceMeetsNonLevelRequirements",
            details.appearance_meets_non_level_requirements,
        ),
        ("appearanceIsUsable", details.appearance_is_usable),
        ("canDisplayOnPlayer", details.can_display_on_player),
        (
            "isAnySourceValidForPlayer",
            details.is_any_source_valid_for_player,
        ),
    ] {
        table_set(state, table, key, Val::Bool(flag));
    }
}
