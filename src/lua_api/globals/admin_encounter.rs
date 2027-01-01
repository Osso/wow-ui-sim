use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(super) use sim_social::lua_api::globals::admin_encounter::add_loot_item;
#[cfg(feature = "client-wrath")]
pub(super) use sim_social::lua_api::globals::admin_encounter::add_loot_money;
use sim_social::lua_api::globals::admin_encounter::build_loot_roll_info;
pub(super) use sim_social::lua_api::globals::admin_encounter::clear_loot;
use sim_social::lua_api::globals::admin_encounter::dispatch_roll_cancel;
#[cfg(not(classic_client_api))]
use sim_social::lua_api::globals::admin_encounter::dispatch_roll_start;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::lua_api::globals::admin_encounter::expire_loot_rolls;
pub(super) use sim_social::lua_api::globals::admin_encounter::get_last_loot_roll_choice;
pub(super) use sim_social::lua_api::globals::admin_encounter::simulate_boss_kill;

pub(super) fn start_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let roll_time = f64::from_stack(state, 2)?;
    let started_at = crate::lua_api::methods::borrow_state(state)?.clock_now();
    let info = build_loot_roll_info(state, roll_id, roll_time, started_at)?;
    borrow_state_mut(state)?
        .world
        .loot_rolls
        .insert(roll_id, info);
    #[cfg(classic_client_api)]
    crate::c_api::classic_loot_history::publish_start(state, roll_id)?;
    #[cfg(not(classic_client_api))]
    dispatch_roll_start(state, roll_id, roll_time)?;
    Ok(0)
}

pub(super) fn end_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let removed = borrow_state_mut(state)?.world.loot_rolls.remove(&roll_id);
    // INFERRED (R88h209): explicit host completion cancels this card before completion dispatch.
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() && removed.is_some() {
        dispatch_roll_cancel(state, roll_id)?;
    }
    #[cfg(classic_client_api)]
    {
        let results = crate::lua_bridge::stack_val(state, 2);
        crate::c_api::classic_loot_history::publish_completion(state, roll_id, results)?;
    }
    dispatch_event_now(state, "LOOT_ROLLS_COMPLETE", &[Val::Num(roll_id as f64)])?;
    #[cfg(classic_client_api)]
    crate::c_api::classic_loot_history::release_waiting(state)?;
    crate::c_api::c_loot_history::publish_supplied_reply(state)?;
    Ok(0)
}

/// Opens the loot window on the added slots. Auto loot takes all of them.
#[cfg(not(modern_retail_api))]
pub(super) fn open_loot(state: &mut LuaState) -> LuaResult<u32> {
    let requested = Option::<bool>::from_stack(state, 1)?;
    let auto = match requested {
        Some(auto) => auto,
        None => {
            borrow_state_mut(state)?
                .cvars
                .get("autoLootDefault")
                .as_deref()
                == Some("1")
        }
    };
    let flag = Val::Num(f64::from(u8::from(auto)));
    dispatch_event_now(state, "LOOT_OPENED", &[flag])?;
    if auto {
        crate::c_api::c_loot::try_auto_loot(state)?;
    }
    Ok(0)
}
