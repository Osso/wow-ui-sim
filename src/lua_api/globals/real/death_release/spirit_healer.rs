//! The spirit healer NPC behind the stock `XP_LOSS` windows. The healer is an open player
//! interaction; its confirmation revives a ghost. INFERRED: the effect and the event order.
//! Not modeled: resurrection sickness as an aura and the loss of durability.

use crate::c_api::c_player_interaction_manager::clear_interaction_type;
use crate::lua_api::globals::offer_verbs::revive_away_from_corpse;
use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `Enum.PlayerInteractionType.SpiritHealer`.
pub(crate) const SPIRIT_HEALER_INTERACTION: i32 = 18;

/// `A_Admin.SetSpiritHealer(open)`: the player asks a spirit healer to come back
/// (`CONFIRM_XP_LOSS`), or walks away from it.
pub(super) fn set_spirit_healer(state: &mut LuaState) -> LuaResult<u32> {
    if fields::boolean_arg(state, 1, "A_Admin.SetSpiritHealer")? {
        borrow_state_mut(state)?
            .active_player_interactions
            .insert(SPIRIT_HEALER_INTERACTION);
        dispatch_event_now(state, "CONFIRM_XP_LOSS", &[])?;
    } else {
        clear_interaction_type(state, SPIRIT_HEALER_INTERACTION)?;
    }
    Ok(0)
}

/// Revives a ghost at the open spirit healer and ends the interaction.
pub(crate) fn accept_spirit_healer(state: &mut LuaState) -> LuaResult<()> {
    let is_ghost_at_healer = {
        let sim = borrow_state(state)?;
        sim.death_release.is_ghost
            && sim
                .active_player_interactions
                .contains(&SPIRIT_HEALER_INTERACTION)
    };
    if !is_ghost_at_healer {
        return Ok(());
    }
    revive_away_from_corpse(state)?;
    clear_interaction_type(state, SPIRIT_HEALER_INTERACTION)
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
