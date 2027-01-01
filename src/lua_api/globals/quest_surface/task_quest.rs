#[cfg(any(feature = "client-wowforever", classic_client_api))]
use crate::lua_api::methods::borrow_state;
#[cfg(any(
    any(feature = "client-wowforever", classic_client_api),
    feature = "retail-12-1-5"
))]
use crate::lua_bridge::FromStack;
#[cfg(any(
    any(feature = "client-wowforever", classic_client_api),
    feature = "retail-12-1-5"
))]
use rilua::LuaResult;
#[cfg(any(
    any(feature = "client-wowforever", classic_client_api),
    feature = "retail-12-1-5"
))]
use rilua::vm::state::LuaState;
#[cfg(any(modern_retail_api, classic_client_api))]
pub use sim_quests::lua_api::globals::quest_surface::task_quest::get_quest_log_special_item_cooldown;
pub use sim_quests::lua_api::globals::quest_surface::task_quest::get_quest_log_special_item_info;
#[cfg(not(feature = "client-wrath"))]
pub use sim_quests::lua_api::globals::quest_surface::task_quest::is_quest_log_special_item_in_range;
pub use sim_quests::lua_api::globals::quest_surface::task_quest::quest_map_frame_get_focused_quest_id;
#[cfg(not(feature = "client-wrath"))]
pub use sim_quests::lua_api::globals::quest_surface::task_quest::quest_map_update_all_quests;

/// Uses the carried item, as a click in the bag does. INFERRED on Forever.
#[cfg(any(feature = "client-wowforever", classic_client_api))]
pub fn use_quest_log_special_item(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?;
    let item = borrow_state(state)?
        .quest_log_entries
        .quest_special_item_inputs
        .special_item_ids_by_log_index
        .get(&index)
        .copied();
    if let Some(item_id) = item {
        crate::c_api::item_spell::use_item_by_id(state, item_id, None)?;
    }
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
pub fn use_quest_log_special_item(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::c_quest_log::{QuestLogIndexKind, classify_quest_log_index};
    use crate::c_api::quest_special_item::QuestItemUseRequest;
    let index = i32::from_stack(state, 1)?;
    let mut sim = crate::lua_api::methods::borrow_state_mut(state)?;
    let log = &mut sim.quest_log_entries;
    let Some(QuestLogIndexKind::Quest(entry)) = classify_quest_log_index(log, index) else {
        return Ok(0);
    };
    let inputs = &mut log.quest_special_item_inputs;
    if let Some(&item_id) = inputs.special_item_ids_by_log_index.get(&index) {
        let quest_id = log.entries[entry].quest_id;
        inputs
            .use_requests
            .push(QuestItemUseRequest { quest_id, item_id });
    }
    Ok(0)
}
