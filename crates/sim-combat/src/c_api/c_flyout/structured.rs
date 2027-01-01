use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_api::state::SpellFlyoutSlot;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub fn flyout_texture(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let texture_id = borrow_state(state)?
        .spell_flyouts
        .get(&id)
        .and_then(|info| info.texture_id);
    let Some(texture_id) = texture_id else {
        return Ok(0);
    };
    state.push(Val::Num(f64::from(texture_id)));
    Ok(1)
}

pub fn flyout_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let info = borrow_state(state)?.spell_flyouts.get(&id).cloned();
    let Some(info) = info else { return Ok(0) };
    let row = create_table(state);
    state.push(row);
    let name = create_string(state, &info.name);
    table_set(state, row, "name", name);
    let description = create_string(state, &info.description);
    table_set(state, row, "description", description);
    table_set(state, row, "numSlots", Val::Num(info.slots.len() as f64));
    table_set(state, row, "isKnown", Val::Bool(info.is_known));
    Ok(1)
}

pub fn flyout_slot_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = u32::from_stack(state, 1)?;
    let index = u32::from_stack(state, 2)?;
    let slot = {
        let sim = borrow_state(state)?;
        sim.spell_flyouts
            .get(&id)
            .and_then(|info| {
                index
                    .checked_sub(1)
                    .and_then(|i| info.slots.get(i as usize))
            })
            .cloned()
    };
    let Some(slot) = slot else { return Ok(0) };
    push_slot(state, slot);
    Ok(1)
}

fn push_slot(state: &mut LuaState, slot: SpellFlyoutSlot) {
    let row = create_table(state);
    state.push(row);
    table_set(state, row, "spellID", Val::Num(f64::from(slot.spell_id)));
    table_set(
        state,
        row,
        "overrideSpellID",
        Val::Num(f64::from(slot.override_spell_id)),
    );
    table_set(state, row, "isKnown", Val::Bool(slot.is_known));
    if let Some(name) = slot.spell_name {
        let name = create_string(state, &name);
        table_set(state, row, "name", name);
    }
    if let Some(spec) = slot.spec_id {
        table_set(state, row, "specID", Val::Num(f64::from(spec)));
    }
}
