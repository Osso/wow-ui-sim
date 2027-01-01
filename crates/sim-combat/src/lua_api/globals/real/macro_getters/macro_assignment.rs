//! `SetMacroSpell`, `SetMacroItem` and `GetMacroItem`. Evidence: clean-room answer 651j; INFERRED on
//! the Classic clients. See `docs/specs/macro-getters.md`.

use crate::c_api::action_macros::{MacroTarget, resolve_macro};
use crate::c_api::c_spell::resolve_spell_identifier;
use crate::c_api::helpers::usage_text;
use crate::c_api::item_spell::{item_link_for_id, parse_item_id_key};
use crate::lua_api::globals::real::macro_mutations::{publish_macro_slots, resolve_macro_slot};
use crate::lua_api::globals::real::stdlib_arguments::text_argument;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::state_types::{MacroAssignedAction, MacroAssignment};
use crate::lua_bridge::stack_val;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// The name and the link of the item that the macro uses now, or no value.
pub(super) fn get_macro_item(state: &mut LuaState) -> LuaResult<u32> {
    let Some(row) = super::macro_argument(state)? else {
        return Ok(0);
    };
    let Some(MacroTarget::Item(item)) = resolve_macro(state, &row)?.target() else {
        return Ok(0);
    };
    let (name, link) = {
        let sim = borrow_state(state)?;
        let name = sim.item_info(item).map(|info| info.name.to_string());
        (name, item_link_for_id(&sim, item))
    };
    for text in [name, link] {
        let value = text.map_or(Val::Nil, |text| create_string(state, &text));
        state.push(value);
    }
    Ok(2)
}

pub(super) fn set_macro_spell(state: &mut LuaState) -> LuaResult<u32> {
    usage_text(
        state,
        2,
        "Usage: SetMacroSpell(index or \"name\", spell [, target])",
    )?;
    let spell = resolve_spell_identifier(state, stack_val(state, 2)).unwrap_or(0);
    assign(state, spell, MacroAssignedAction::Spell)
}

pub(super) fn set_macro_item(state: &mut LuaState) -> LuaResult<u32> {
    usage_text(
        state,
        2,
        "Usage: SetMacroItem(index or \"name\", item [, target])",
    )?;
    let item = parse_item_id_key(state, stack_val(state, 2)).unwrap_or(0);
    assign(state, item, MacroAssignedAction::Item)
}

/// VERIFIED: no value for an unknown macro; else whether the ID is positive. The slots of a changed
/// macro signal, and there is no `UPDATE_MACROS`.
fn assign(state: &mut LuaState, id: u32, action: fn(u32) -> MacroAssignedAction) -> LuaResult<u32> {
    let macros = borrow_state(state)?.macros.clone();
    let slot = resolve_macro_slot(state, 1, &macros);
    let Some((slot, row)) = slot.and_then(|slot| Some((slot, macros.get(slot)?))) else {
        return Ok(0);
    };
    if !super::is_occupied(row) {
        return Ok(0);
    }
    let assigned = (id > 0).then(|| MacroAssignment {
        action: action(id),
        unit: text_argument(state, 3).filter(|unit| !unit.is_empty()),
    });
    if row.assigned != assigned {
        borrow_state_mut(state)?.macros[slot].assigned = assigned;
        publish_macro_slots(state, slot as u32 + 1)?;
    }
    state.push(Val::Bool(id > 0));
    Ok(1)
}
