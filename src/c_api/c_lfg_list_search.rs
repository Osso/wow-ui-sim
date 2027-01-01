use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::timer_layout;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub use sim_base::c_api::c_lfg_list_search::DungeonScore;
pub use sim_base::c_api::c_lfg_list_search::PvpRating;
pub use sim_base::c_api::c_lfg_list_search::SearchMetadata;
pub use sim_base::c_api::c_lfg_list_search::SearchTextFilter;
use sim_social::c_api::c_lfg_list_search::find_search_editbox;
pub(crate) use sim_social::c_api::c_lfg_list_search::notify_listing_changed;
pub(crate) use sim_social::c_api::c_lfg_list_search::search;
pub(crate) use sim_social::c_api::c_lfg_list_search::set_search_to_activity;
pub(crate) use sim_social::c_api::c_lfg_list_search::set_search_to_quest;

pub(crate) fn clear_search_results(state: &mut LuaState) -> LuaResult<u32> {
    let ids = {
        let mut sim = borrow_state_mut(state)?;
        sim.lfg_search_result_ids.clear();
        let ids = std::mem::take(&mut sim.lfg_search_timer_ids);
        sim.rilua_timers.retain(|timer| !ids.contains(&timer.id));
        ids
    };
    for id in ids {
        timer_layout::remove_timer_callback(state, id);
    }
    Ok(0)
}

pub(crate) fn clear_search_text_fields(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.lfg_search_text_filter = None;
    if let Some(id) = find_search_editbox(state)? {
        crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value(
            state,
            id,
            Some(String::new()),
            false,
        )?;
        // INFERRED (R88h105): a native clear refreshes the registered box's
        // text notification even when empty, allowing its original handler to
        // hide autocomplete. Delivery uses the existing editbox update pass.
        if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
            frame.mark_editbox_text_changed(Some(false));
        }
    }
    Ok(0)
}

// VERIFIED (R88h188): resolve a scenario row and publish its name to the registered box.
// INFERRED: scenario association filters the locally supplied listing catalog.
pub(crate) fn set_search_to_scenario(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .world
        .premade_scenario_names
        .get(&id)
        .cloned();
    let Some(name) = name else { return Ok(0) };
    let Some(box_id) = find_search_editbox(state)? else {
        return Ok(0);
    };
    borrow_state_mut(state)?.lfg_search_text_filter = Some(SearchTextFilter::Scenario(id));
    crate::lua_api::frame::methods::text_attribute_event::set_frame_text_value(
        state,
        box_id,
        Some(name),
        false,
    )?;
    Ok(0)
}
