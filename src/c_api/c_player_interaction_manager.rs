use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_combat::c_api::c_player_interaction_manager::clear_interaction;
use sim_combat::c_api::c_player_interaction_manager::register_confirmation;
use sim_combat::c_api::c_player_interaction_manager::register_query_surface;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::c_api::c_player_interaction_manager::reopen_interaction;
use sim_combat::c_api::c_player_interaction_manager::resolve_interaction;
#[cfg(ptr_forever_api)]
pub(crate) mod shard_transfer;

pub(crate) fn register_c_player_interaction_manager_surface(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_PlayerInteractionManager")?;
    table_set_rust_fn_static(state, ns, "ClearInteraction", clear_interaction)?;
    register_query_surface(state, ns)?;
    // VERIFIED (wowless lists): every client but Wrath has both functions.
    if ACTIVE != ClientProfile::Wrath {
        register_confirmation(state, ns)?;
    }
    #[cfg(ptr_forever_api)]
    shard_transfer::register(state, ns)?;
    #[cfg(not(feature = "client-wrath"))]
    {
        table_set_rust_fn_static(state, ns, "InteractUnit", interact_unit)?;
        table_set_rust_fn_static(state, ns, "ReopenInteraction", reopen_interaction)?;
    }
    // The INTERACTMOUSEOVER and INTERACTTARGET bodies of Wrath call the global.
    #[cfg(feature = "client-wrath")]
    table_set_rust_fn_static(state, state.global, "InteractUnit", interact_unit)?;
    Ok(())
}

// PlayerInteractionManagerDocumentation.lua:31; INFERRED local request for an eligible unit.
fn interact_unit(state: &mut LuaState) -> LuaResult<u32> {
    let token = String::from_stack(state, 1)?;
    let exact = Option::<bool>::from_stack(state, 2)?.unwrap_or(false);
    let loose = Option::<bool>::from_stack(state, 3)?.unwrap_or(true);
    let interaction = resolve_interaction(&*borrow_state(state)?, &token, exact, loose);
    let Some(unit) = interaction else {
        state.push(rilua::Val::Bool(false));
        return Ok(1);
    };
    borrow_state_mut(state)?.last_interacted_guid = Some(unit.guid);
    #[cfg(ptr_forever_api)]
    if unit.interaction.has_loot {
        super::c_loot::auto_loot_interaction(state)?;
    }
    state.push(rilua::Val::Bool(true));
    Ok(1)
}
