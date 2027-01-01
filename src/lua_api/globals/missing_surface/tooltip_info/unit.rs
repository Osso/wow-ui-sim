use super::spell::tooltip_for_spell_id;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_api::methods::table_set;
use rilua::vm::state::LuaState;
use rilua::{LuaError, Val};
use sim_items::lua_api::globals::missing_surface::tooltip_info::unit::cursor_world_loot_record;
#[cfg(test)]
pub(super) use sim_items::lua_api::globals::missing_surface::tooltip_info::unit::tooltip_for_unit;

fn tooltip_for_world_record(
    state: &mut LuaState,
    guid: &str,
    object: &crate::c_api::world_loot_object::WorldLootObject,
) -> Option<Val> {
    let tooltip = match (object.spell_id, object.item_id) {
        (Some(spell_id), _) => tooltip_for_spell_id(state, spell_id),
        (None, Some(item_id)) => super::builders::tooltip_for_item_id(state, item_id),
        (None, None) => return None,
    };
    table_set(
        state,
        tooltip,
        "worldLootObjectInventoryType",
        Val::Num(f64::from(object.inventory_type)),
    );
    let guid_text = create_string(state, guid);
    table_set(state, tooltip, "worldLootObjectGUID", guid_text);
    Some(tooltip)
}

pub(super) fn tooltip_for_world_cursor(state: &mut LuaState) -> Result<Option<Val>, LuaError> {
    match cursor_world_loot_record(state)? {
        Some((guid, object)) => Ok(tooltip_for_world_record(state, &guid, &object)),
        None => Ok(None),
    }
}

pub(super) fn tooltip_for_world_loot(
    state: &mut LuaState,
    unit: &str,
) -> Result<Option<Val>, LuaError> {
    let record = {
        let sim = borrow_state(state)?;
        sim.world_loot_objects
            .objects
            .iter()
            .find(|(_, object)| object.unit_token == unit)
            .map(|(guid, object)| (guid.clone(), object.clone()))
    };
    match record {
        Some((guid, object)) => Ok(tooltip_for_world_record(state, &guid, &object)),
        None => Ok(None),
    }
}
