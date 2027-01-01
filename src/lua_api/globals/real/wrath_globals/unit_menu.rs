//! Actions of the Wrath unit right-click menus whose arguments or returns differ from the
//! shared surface.

use super::flag_argument;
use crate::c_api::c_pvp::pvp_flag;
use crate::lua_api::globals::real::loot_method::select_loot_method;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::demote_assistant;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::get_dungeon_difficulty;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::get_pvp_desired;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::get_raid_difficulty;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::invite_unit;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::is_raid_officer;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::promote_to_assistant;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::reset_instances;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::set_dungeon_difficulty;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::set_raid_difficulty;
pub(super) use sim_combat::lua_api::globals::real::wrath_globals::unit_menu::start_duel;

/// `SetLootMethod(method [, masterName])`; only the group leader changes it.
pub(super) fn set_loot_method(state: &mut LuaState) -> LuaResult<u32> {
    let method = Option::<String>::from_stack(state, 1)?.unwrap_or_default();
    let master = match stack_val(state, 2) {
        Val::Str(_) => Option::<String>::from_stack(state, 2)?,
        _ => None,
    };
    let mut sim = borrow_state_mut(state)?;
    if sim.party_group_active && sim.party_leader_index.is_none() {
        select_loot_method(&mut sim, &method, master.as_deref());
    }
    Ok(0)
}

/// `SetPVP(1)` flags the player. `SetPVP(nil)` keeps the flag and starts the countdown.
pub(super) fn set_pvp(state: &mut LuaState) -> LuaResult<u32> {
    let enable = flag_argument(state, stack_val(state, 1));
    pvp_flag::choose(state, enable)
}
