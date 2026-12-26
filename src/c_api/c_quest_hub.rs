//! `C_QuestHub` host-backed relations.

use crate::c_api::helpers::ensure_namespace;
use rilua::LuaResult;
#[cfg(feature = "quest-hub-relations")]
use rilua::Val;
use rilua::vm::state::LuaState;

pub(crate) fn register_c_quest_hub_surface(state: &mut LuaState) -> LuaResult<()> {
    ensure_namespace(state, "C_QuestHub")?;
    #[cfg(feature = "quest-hub-relations")]
    register_relations(state)?;
    Ok(())
}

#[cfg(feature = "quest-hub-relations")]
fn register_relations(state: &mut LuaState) -> LuaResult<()> {
    let quest_hub = ensure_namespace(state, "C_QuestHub")?;
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        quest_hub,
        "IsQuestCurrentlyRelatedToHub",
        is_quest_currently_related_to_hub,
    )?;
    // Both modern pins: QuestHubInfoDocumentation.lua:11–24.
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::lua_bridge::table_set_rust_fn_static(
        state,
        quest_hub,
        "IsAreaPOICurrentlyRelatedToHub",
        is_area_poi_currently_related_to_hub,
    )?;
    Ok(())
}

#[cfg(feature = "quest-hub-relations")]
fn is_quest_currently_related_to_hub(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let quest_id = i32::from_stack(state, 1)?;
    let hub_area_poi_id = i32::from_stack(state, 2)?;
    let related = crate::lua_api::methods::borrow_state(state)?
        .quest_hub_related_quests
        .get(&hub_area_poi_id)
        .is_some_and(|quests| quests.contains(&quest_id));
    state.push(Val::Bool(related));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn is_area_poi_currently_related_to_hub(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let area_poi_id = i32::from_stack(state, 1)?;
    let hub_area_poi_id = i32::from_stack(state, 2)?;
    // INFERRED R88h114: host supplies current relations, not native quest eligibility.
    let related = crate::lua_api::methods::borrow_state(state)?
        .quest_hub_related_area_pois
        .get(&hub_area_poi_id)
        .is_some_and(|pois| pois.contains(&area_poi_id));
    state.push(Val::Bool(related));
    Ok(1)
}
