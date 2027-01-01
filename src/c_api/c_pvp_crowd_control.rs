//! Arena crowd-control state from GUID-keyed host inputs: the removal spell
//! (`GetArenaCrowdControlInfo`, `RequestCrowdControlSpell`) and its cooldown
//! window (`GetArenaCrowdControlDuration`). PvpInfoDocumentation.lua of every
//! client except Wrath declares the three members. Mists, Era and Anniversary
//! also declare an `itemID` after the spell, in the query and in the event.
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::FromStack;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_social::c_api::c_pvp_crowd_control::active_window;
use sim_social::c_api::c_pvp_crowd_control::query_info;
pub(crate) use sim_social::c_api::c_pvp_crowd_control::register_admin;
use sim_social::c_api::c_pvp_crowd_control::request_spell;
use sim_social::c_api::c_pvp_crowd_control::unit_guid;

pub use crate::lua_api::state_types::data::pvp_fields::{CrowdControlRemover, CrowdControlWindow};

pub use crate::lua_api::state_types::data::pvp_fields::ArenaOpponent;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = super::ensure_namespace(state, "C_PvP")?;
    table_set_rust_fn_static(state, ns, "GetArenaCrowdControlDuration", query_duration)?;
    table_set_rust_fn_static(state, ns, "GetArenaCrowdControlInfo", query_info)?;
    table_set_rust_fn_static(state, ns, "RequestCrowdControlSpell", request_spell)
}

fn query_duration(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let window = {
        let sim = borrow_state(state)?;
        unit_guid(&sim, &unit).and_then(|guid| active_window(&sim, &guid))
    };
    // INFERRED: unknown or inactive units receive an empty duration object.
    // Native arena CC selection, production and secrecy remain unmodeled.
    let (start, duration) =
        window.map_or((0.0, 0.0), |window| (window.start_time, window.duration));
    crate::lua_api::globals::lua_duration_object::push_timed_duration_object(state, start, duration)
}
