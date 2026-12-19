//! Forever SpellBookDocumentation.lua:11 and 784.
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(feature = "client-wowforever")]
use crate::lua_bridge::TableBuilder;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "AbortSpellIntro", abort)?;
    table_set_rust_fn_static(state, ns, "SetBarSlotFromIntro", complete)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetPendingSpellIntro", supply)
}

#[cfg(feature = "client-wowforever")]
fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let spell = u32::from_stack(state, 1)?;
    if spell == 0 {
        return Err(rilua::runtime_error(
            "spell intro requires a positive spell ID",
        ));
    }
    borrow_state_mut(state)?.pending_spell_intros.insert(spell);
    Ok(0)
}

fn abort(state: &mut LuaState) -> LuaResult<u32> {
    let spell = u32::from_stack(state, 1)?;
    borrow_state_mut(state)?.pending_spell_intros.remove(&spell);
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
    {
        let mut sim = borrow_state_mut(state)?;
        if !sim.pending_spell_intros.remove(&spell) {
            return Ok(0);
        }
        crate::c_api::action_macros::clear_slot(&mut sim, slot);
        sim.action_bars.insert(slot, spell);
    }
    dispatch_event_now(state, "ACTIONBAR_SLOT_CHANGED", &[Val::Num(slot.into())])?;
    Ok(0)
}
