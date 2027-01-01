//! The spirit healer NPC behind the stock `XP_LOSS` windows. The healer is an open player
//! interaction; its confirmation revives a ghost. INFERRED: the effect and the event order.
//! Not modeled: resurrection sickness as an aura and the loss of durability.

use crate::c_api::c_player_interaction_manager::clear_interaction_type;
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(feature = "client-wrath")]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::real::death_release::spirit_healer::SPIRIT_HEALER_INTERACTION;
#[cfg(feature = "client-wrath")]
pub(crate) use sim_base::lua_api::globals::real::death_release::spirit_healer::accept_spirit_healer;

/// `A_Admin.SetSpiritHealer(open)`: the player asks a spirit healer to come back
/// (`CONFIRM_XP_LOSS`), or walks away from it.
pub(super) fn set_spirit_healer(state: &mut LuaState) -> LuaResult<u32> {
    if fields::boolean_arg(state, 1, "A_Admin.SetSpiritHealer")? {
        borrow_state_mut(state)?.open_interaction(SPIRIT_HEALER_INTERACTION);
        dispatch_event_now(state, "CONFIRM_XP_LOSS", &[])?;
    } else {
        clear_interaction_type(state, SPIRIT_HEALER_INTERACTION)?;
    }
    Ok(0)
}

/// Wrath `StaticPopup.lua:2187-2292` accepts with its own global and closes the window when
/// the player is too far away. The later clients use `C_PlayerInteractionManager`.
#[cfg(feature = "client-wrath")]
pub(super) fn register_wrath(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::{LuaApiMut, Val};
    LuaApiMut::register_function(lua, "AcceptXPLoss", |state| {
        accept_spirit_healer(state)?;
        Ok(0)
    })?;
    LuaApiMut::register_function(lua, "CheckSpiritHealerDist", |state| {
        let is_near = borrow_state(state)?
            .active_player_interactions
            .contains(&SPIRIT_HEALER_INTERACTION);
        state.push(Val::Bool(is_near));
        Ok(1)
    })
}
