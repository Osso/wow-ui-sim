//! Pet action, possession and totem setters for the clients without Retail tooltip data. The rules are
//! those of Mists 5.5.4 (clean room answer 195); INFERRED for the other clients.

use super::content::replace_with_button_spell_then_show;
use super::merchant_loot::row_argument;
use crate::client_profile::ACTIVE;
use crate::lua_api::methods::frame_id_from_stack;
use crate::lua_bridge::table_set_rust_fn;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;
pub(super) use sim_frames::lua_api::frame::methods::widgets::tooltip::pet_totem::colored_line;
use sim_frames::lua_api::frame::methods::widgets::tooltip::pet_totem::possess_spell;
use sim_frames::lua_api::frame::methods::widgets::tooltip::pet_totem::set_pet_action;
use sim_frames::lua_api::frame::methods::widgets::tooltip::pet_totem::set_totem;

pub(super) fn register(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn(state, metatable, "SetPetAction", set_pet_action)?;
    table_set_rust_fn(state, metatable, "SetPossession", set_possession)?;
    // The vanilla clients load no totem frame.
    if !ACTIVE.is_vanilla_client() {
        table_set_rust_fn(state, metatable, "SetTotem", set_totem)?;
    }
    Ok(())
}

/// `SetPossession(slot)` shows the spell of a possess slot. An empty slot keeps the
/// content (INFERRED).
fn set_possession(state: &mut LuaState) -> LuaResult<u32> {
    let tooltip_id = frame_id_from_stack(state, 1)?;
    let slot = row_argument(state, 2)?;
    if let Some(spell_id) = possess_spell(state, slot)? {
        replace_with_button_spell_then_show(state, tooltip_id, spell_id)?;
    }
    Ok(0)
}
