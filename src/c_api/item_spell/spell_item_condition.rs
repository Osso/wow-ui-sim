//! Supplied item-condition decisions for an owned item and a pending spell.

#[cfg(feature = "client-retail")]
use super::item_equip::ensure_identity;
use super::item_equip::identity_at;
use crate::c_api::item_location::read_numeric_item_slot;
use crate::lua_api::methods::borrow_state;
#[cfg(feature = "client-retail")]
use crate::lua_api::methods::borrow_state_mut;
#[cfg(feature = "client-retail")]
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};

#[cfg(feature = "client-retail")]
pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSpellItemConditionMatch", set_match)
}

// ItemDocumentation.lua:154 (Retail), :176 (PTR).
pub(super) fn matches_condition(state: &mut LuaState) -> LuaResult<u32> {
    let location = crate::c_api::tooltip_getter_args::allowed_when_untainted(
        state,
        1,
        "C_Item.DoesItemMatchSpellItemCondition",
    )?;
    // INFERRED simulator validation; native malformed-location behavior is unknown.
    let slot = read_numeric_item_slot(state, location)
        .ok_or_else(|| runtime_error("DoesItemMatchSpellItemCondition: expected ItemLocation"))?;
    let sim = borrow_state(state)?;
    let key = sim
        .pending_target_spell
        .item_condition_spell()
        .zip(identity_at(&sim, slot));
    let matches = key.is_some_and(|key| sim.spell_item_conditions.contains(&key));
    drop(sim);
    state.push(Val::Bool(matches));
    Ok(1)
}

#[cfg(feature = "client-retail")]
fn set_match(state: &mut LuaState) -> LuaResult<u32> {
    let spell = i32::from_stack(state, 1)?;
    let accepted = bool::from_stack(state, 3)?;
    let slot = read_numeric_item_slot(state, stack_val(state, 2))
        .ok_or_else(|| runtime_error("SetSpellItemConditionMatch: expected ItemLocation"))?;
    let mut sim = borrow_state_mut(state)?;
    let id = ensure_identity(&mut sim, slot)
        .ok_or_else(|| runtime_error("SetSpellItemConditionMatch: location has no owned item"))?;
    if accepted {
        sim.spell_item_conditions.insert((spell, id));
    } else {
        sim.spell_item_conditions.remove(&(spell, id));
    }
    Ok(0)
}
