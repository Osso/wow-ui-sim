use crate::lua_api::globals::combat_verbs::execute_spell_on_optional_unit;
#[cfg(feature = "client-wrath")]
use crate::lua_api::globals::real::wrath_legacy::companions as wrath;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(feature = "client-wrath")]
pub(super) use sim_system::lua_api::globals::real::companions::CompanionKind;
use sim_system::lua_api::globals::real::companions::dismiss_companion;
#[cfg(classic_client_api)]
use sim_system::lua_api::globals::real::companions::get_companion_cooldown;
use sim_system::lua_api::globals::real::companions::get_companion_info;
use sim_system::lua_api::globals::real::companions::get_num_companions;
use sim_system::lua_api::globals::real::companions::pickup_companion;
use sim_system::lua_api::globals::real::companions::read_action_position;
pub(super) use sim_system::lua_api::globals::real::companions::read_companion;
pub(super) use sim_system::lua_api::globals::real::companions::read_kind;

/// The cast of the spell, without the checks of the mount journal and without a dismount.
fn call_companion(state: &mut LuaState) -> LuaResult<u32> {
    const USAGE: &str = "Usage: CallCompanion(type, index)";
    let kind = read_kind(state, USAGE)?;
    let position = read_action_position(state, USAGE)?;
    let Some(spell) = read_companion(state, kind, position)? else {
        return Ok(0);
    };
    #[cfg(feature = "client-wrath")]
    if kind == CompanionKind::Critter {
        return wrath::set_active_critter(state, Some(spell));
    }
    execute_spell_on_optional_unit(state, spell, None)?;
    Ok(0)
}

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(classic_client_api)]
    LuaApiMut::register_function(lua, "GetCompanionCooldown", get_companion_cooldown)?;
    LuaApiMut::register_function(lua, "GetNumCompanions", get_num_companions)?;
    LuaApiMut::register_function(lua, "GetCompanionInfo", get_companion_info)?;
    LuaApiMut::register_function(lua, "CallCompanion", call_companion)?;
    LuaApiMut::register_function(lua, "DismissCompanion", dismiss_companion)?;
    LuaApiMut::register_function(lua, "PickupCompanion", pickup_companion)?;
    Ok(())
}
