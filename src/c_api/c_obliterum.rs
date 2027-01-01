use crate::lua_api::globals::combat_verbs::execute_spell_on_held_item;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_items::c_api::c_obliterum::FORGE_INTERACTION;
pub(crate) use sim_items::c_api::c_obliterum::OBLITERATE_SPELL;
use sim_items::c_api::c_obliterum::can_obliterate_cursor_item;
use sim_items::c_api::c_obliterum::clear_pending;
use sim_items::c_api::c_obliterum::close_forge;
use sim_items::c_api::c_obliterum::drop_from_cursor;
pub(crate) use sim_items::c_api::c_obliterum::finish_cast;
use sim_items::c_api::c_obliterum::obliterate_spell;
use sim_items::c_api::c_obliterum::pending_id;
use sim_items::c_api::c_obliterum::pending_link;
pub(crate) use sim_items::c_api::c_obliterum::register_admin;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    super::helpers::register_methods(
        state,
        "C_TradeSkillUI",
        &[
            ("GetPendingObliterateItemID", pending_id),
            ("GetPendingObliterateItemLink", pending_link),
            ("CanObliterateCursorItem", can_obliterate_cursor_item),
            ("ClearPendingObliterateItem", clear_pending),
            ("CloseObliterumForge", close_forge),
            ("GetObliterateSpellID", obliterate_spell),
            ("DropPendingObliterateItemFromCursor", drop_from_cursor),
            ("ObliterateItem", obliterate_item),
        ],
    )
}

/// Only at the forge and with a pending item.
fn obliterate_item(state: &mut LuaState) -> LuaResult<u32> {
    let pending = {
        let sim = borrow_state(state)?;
        let at_forge = sim.active_player_interactions.contains(&FORGE_INTERACTION);
        sim.obliterum.pending.clone().filter(|_| at_forge)
    };
    let Some(pending) = pending else {
        return Ok(0);
    };
    borrow_state_mut(state)?.obliterum.casting = pending.identity;
    execute_spell_on_held_item(state, OBLITERATE_SPELL)?;
    Ok(0)
}
