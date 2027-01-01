use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
pub(crate) use sim_base::lua_api::globals::state_backed_queries::dispatch_event_now;
pub(crate) use sim_base::lua_api::globals::state_backed_queries::dispatch_named_game_error;
use sim_combat::lua_api::globals::state_backed_queries::LOOT_ROLL_DISENCHANT;
use sim_combat::lua_api::globals::state_backed_queries::LOOT_ROLL_PASS;
use sim_combat::lua_api::globals::state_backed_queries::c_weekly_rewards_can_claim_rewards;
use sim_combat::lua_api::globals::state_backed_queries::c_weekly_rewards_get_conquest_weekly_progress;
use sim_combat::lua_api::globals::state_backed_queries::c_weekly_rewards_has_available_rewards;
use sim_combat::lua_api::globals::state_backed_queries::ensure_namespace;
use sim_combat::lua_api::globals::state_backed_queries::fire_event;
use sim_combat::lua_api::globals::state_backed_queries::get_active_loot_roll_ids;
use sim_combat::lua_api::globals::state_backed_queries::get_average_item_level;
use sim_combat::lua_api::globals::state_backed_queries::get_gm_status;
use sim_combat::lua_api::globals::state_backed_queries::get_guild_info_for_unit;
use sim_combat::lua_api::globals::state_backed_queries::get_loot_roll_item_info;
use sim_combat::lua_api::globals::state_backed_queries::get_loot_roll_item_link;
use sim_combat::lua_api::globals::state_backed_queries::get_loot_roll_time_left;
use sim_combat::lua_api::globals::state_backed_queries::get_loot_slot_info;
use sim_combat::lua_api::globals::state_backed_queries::get_loot_slot_link;
use sim_combat::lua_api::globals::state_backed_queries::get_loot_slot_type;
use sim_combat::lua_api::globals::state_backed_queries::get_money;
use sim_combat::lua_api::globals::state_backed_queries::get_specialization;
use sim_combat::lua_api::globals::state_backed_queries::is_fishing_loot;
use sim_combat::lua_api::globals::state_backed_queries::is_open_loot_roll;
use sim_combat::lua_api::globals::state_backed_queries::loot_slot_has_item;
use sim_combat::lua_api::globals::state_backed_queries::loot_slot_index;
use sim_combat::lua_api::globals::state_backed_queries::register_c_guild;
#[cfg(not(classic_client_api))]
use sim_combat::lua_api::globals::state_backed_queries::unit_honor_level;
use sim_combat::lua_api::globals::state_backed_queries::unit_race;
use sim_combat::lua_api::globals::state_backed_queries::unit_sex;

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetMoney", get_money)?;
    LuaApiMut::register_function(lua, "GetAverageItemLevel", get_average_item_level)?;
    LuaApiMut::register_function(lua, "FireEvent", fire_event)?;
    crate::c_api::c_ui::register_globals(lua)?;
    LuaApiMut::register_function(lua, "GetLootRollItemInfo", get_loot_roll_item_info)?;
    LuaApiMut::register_function(lua, "GetLootRollItemLink", get_loot_roll_item_link)?;
    LuaApiMut::register_function(lua, "GetLootRollTimeLeft", get_loot_roll_time_left)?;
    LuaApiMut::register_function(lua, "GetActiveLootRollIDs", get_active_loot_roll_ids)?;
    register_loot_slot_functions(lua)?;
    LuaApiMut::register_function(lua, "UnitRace", unit_race)?;
    LuaApiMut::register_function(lua, "UnitSex", unit_sex)?;
    LuaApiMut::register_function(lua, "UnitSexBase", unit_sex)?;
    // The shipped files of Mists, Era and Anniversary call it in no code that runs.
    #[cfg(not(classic_client_api))]
    LuaApiMut::register_function(lua, "UnitHonorLevel", unit_honor_level)?;
    LuaApiMut::register_function(
        lua,
        "UnitPowerBarTimerInfo",
        super::real::power_bar_timers::unit_power_bar_timer_info,
    )?;
    super::real::cursor_presentation::register_all(lua)?;
    register_legacy_guild_globals(lua)?;
    Ok(())
}

fn register_legacy_guild_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    // Camelot uses C_SpecializationInfo; its deprecated alias addon is excluded.
    if crate::client_profile::ACTIVE != crate::client_profile::ClientProfile::WowForever {
        LuaApiMut::register_function(lua, "GetSpecialization", get_specialization)?;
    }
    LuaApiMut::register_function(lua, "GetGuildInfo", get_guild_info_for_unit)?;
    LuaApiMut::register_function(lua, "GetGMStatus", get_gm_status)?;

    let state = lua.state_mut();
    register_c_guild(state)?;
    register_c_weekly_rewards(state)?;
    Ok(())
}

fn register_loot_slot_functions(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetLootSlotInfo", get_loot_slot_info)?;
    LuaApiMut::register_function(lua, "GetLootSlotLink", get_loot_slot_link)?;
    LuaApiMut::register_function(lua, "GetLootSlotType", get_loot_slot_type)?;
    LuaApiMut::register_function(lua, "LootSlotHasItem", loot_slot_has_item)?;
    LuaApiMut::register_function(lua, "LootSlot", loot_slot)?;
    LuaApiMut::register_function(lua, "IsFishingLoot", is_fishing_loot)?;
    LuaApiMut::register_function(lua, "RollOnLoot", roll_on_loot)?;
    LuaApiMut::register_function(lua, "ConfirmLootRoll", confirm_loot_roll)?;
    Ok(())
}

fn loot_slot(state: &mut LuaState) -> LuaResult<u32> {
    let Some(index) = loot_slot_index(state)? else {
        return Ok(0);
    };
    super::real::group_loot::request_slot(state, index)?;
    Ok(0)
}

/// An item that binds when picked up needs the consent of the player: the stock question calls
/// `ConfirmLootRoll`. INFERRED from `GameEvent.HandleConfirmLootRoll` and its dialogs.
fn roll_on_loot(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let roll_type = i32::from_stack(state, 2)?;
    let binds = is_open_loot_roll(&*borrow_state(state)?, roll_id)
        && borrow_state(state)?.world.loot_rolls[&roll_id].bind_on_pickup;
    let question = match roll_type {
        _ if !binds => None,
        LOOT_ROLL_PASS => None,
        LOOT_ROLL_DISENCHANT => Some("CONFIRM_DISENCHANT_ROLL"),
        _ => Some("CONFIRM_LOOT_ROLL"),
    };
    let Some(question) = question else {
        return choose_loot_roll(state, roll_id, roll_type);
    };
    let arguments = [Val::Num(f64::from(roll_id)), Val::Num(f64::from(roll_type))];
    dispatch_event_now(state, question, &arguments)?;
    Ok(0)
}

fn confirm_loot_roll(state: &mut LuaState) -> LuaResult<u32> {
    let roll_id = i32::from_stack(state, 1)?;
    let roll_type = i32::from_stack(state, 2)?;
    if !is_open_loot_roll(&*borrow_state(state)?, roll_id) {
        return Ok(0);
    }
    choose_loot_roll(state, roll_id, roll_type)
}

fn choose_loot_roll(state: &mut LuaState, roll_id: i32, roll_type: i32) -> LuaResult<u32> {
    {
        let mut sim = borrow_state_mut(state)?;
        // INFERRED R88h209/R88h236: accept only a live Forever roll, even
        // before the tick that publishes its cancellation.
        if cfg!(feature = "client-wowforever") && !is_open_loot_roll(&sim, roll_id) {
            return Ok(0);
        }
        sim.world.loot_rolls.remove(&roll_id);
        sim.last_loot_roll_choice = Some(roll_type);
    }
    dispatch_event_now(state, "CANCEL_LOOT_ROLL", &[Val::Num(roll_id as f64)])?;
    #[cfg(classic_client_api)]
    crate::c_api::classic_loot_history::publish_choice(state, roll_id, roll_type)?;
    Ok(0)
}

fn register_c_weekly_rewards(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_WeeklyRewards");
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActivities",
        crate::c_api::c_weekly_rewards::activities::get_activities,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "HasAvailableRewards",
        c_weekly_rewards_has_available_rewards,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "CanClaimRewards",
        c_weekly_rewards_can_claim_rewards,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetConquestWeeklyProgress",
        c_weekly_rewards_get_conquest_weekly_progress,
    )?;
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::dispatch_event_now;
    use crate::lua_api::WowLuaEnv;
    use rilua::{LuaApiMut, Val};

    /// The first receiver is a per-frame callback without parameters, so no Lua frame
    /// holds the arguments while it collects. An `OnEvent` script would hold them.
    #[test]
    fn event_arguments_survive_a_collection_by_the_first_callback() {
        let env = WowLuaEnv::new().unwrap();
        env.exec(
            r#"
            local first = CreateFrame("Frame")
            first:RegisterEventCallback("ENCOUNTER_STATE_CHANGED", function()
                collectgarbage("collect")
                Collected = true
            end)
            local second = CreateFrame("Frame")
            second:RegisterEventCallback("ENCOUNTER_STATE_CHANGED", function(_, argument)
                Received = argument
            end)
            "#,
        )
        .unwrap();
        {
            let mut lua = env.rilua_mut();
            let state = lua.state_mut();
            let argument = Val::Str(state.gc.intern_string(b"held only by the slice"));
            dispatch_event_now(state, "ENCOUNTER_STATE_CHANGED", &[argument]).unwrap();
        }
        env.exec("assert(Collected and Received == 'held only by the slice')")
            .unwrap();
    }
}
