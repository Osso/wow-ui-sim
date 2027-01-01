//! The spirit healer NPC behind the stock `XP_LOSS` windows. The healer is an open player
//! interaction; its confirmation revives a ghost. INFERRED: the effect and the event order.
//! Not modeled: resurrection sickness as an aura and the loss of durability.

use crate::c_api::c_player_interaction_manager::clear_interaction_type;
use crate::lua_api::globals::offer_verbs::revive_away_from_corpse;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// `Enum.PlayerInteractionType.SpiritHealer`.
pub const SPIRIT_HEALER_INTERACTION: i32 = 18;

/// Revives a ghost at the open spirit healer and ends the interaction.
pub fn accept_spirit_healer(state: &mut LuaState) -> LuaResult<()> {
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
