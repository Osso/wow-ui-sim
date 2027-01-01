//! Forever SpellBookDocumentation.lua:11 and 784. See `docs/specs/spell-auto-place.md`.
use crate::lua_api::globals::admin::publish_slot_changes;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use crate::spell_auto_place::{drop_from_queue, take_spell_from_queue};
use rilua::LuaResult;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "AbortSpellIntro", abort)?;
    table_set_rust_fn_static(state, ns, "SetBarSlotFromIntro", complete)
}

fn abort(state: &mut LuaState) -> LuaResult<u32> {
    let spell = u32::from_stack(state, 1)?;
    drop_from_queue(&mut *borrow_state_mut(state)?, spell);
    Ok(0)
}

fn complete(state: &mut LuaState) -> LuaResult<u32> {
    let spell = u32::from_stack(state, 1)?;
    let slot = u32::from_stack(state, 2)?;
    if slot == 0 {
        return Err(rilua::runtime_error(
            "spell intro requires a positive action slot",
        ));
    }
    let written = take_spell_from_queue(&mut *borrow_state_mut(state)?, spell, slot);
    if written {
        publish_slot_changes(state, &[slot])?;
    }
    Ok(0)
}
