use super::item_equip::is_locked_at;
use super::item_use_confirm::{refuse_item_use, use_item_at};
use crate::c_api::item_location::ItemSlot;
use crate::lua_api::globals::combat_verbs::read_unit_argument;
use crate::lua_api::methods::borrow_state;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use sim_items::c_api::item_spell::item_use_by_name::ends_carried_use;
pub(super) use sim_items::c_api::item_spell::item_use_by_name::find_usable_copy;

pub(crate) fn use_item_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let value = crate::lua_bridge::stack_val(state, 1);
    let item = rilua::table_security::unwrap_secret(state, value)?;
    let item_id = super::parse_item_id_key(state, item)
        .ok_or_else(|| rilua::runtime_error("C_Item.UseItemByName: expected itemInfo"))?;
    let unit = read_unit_argument(state, 2);
    use_item_by_id(state, item_id, unit.as_deref())?;
    Ok(0)
}

/// Use the first copy that the player wears or carries.
pub(crate) fn use_item_by_id(
    state: &mut LuaState,
    item_id: u32,
    unit: Option<&str>,
) -> LuaResult<()> {
    // VERIFIED (answer 260, Retail and Mists): the search does not read the lock. A locked first
    // match ends the call before the must-equip check, and no other copy is tried.
    let slot = {
        let sim = borrow_state(state)?;
        find_usable_copy(&sim, item_id).filter(|&slot| !is_locked_at(&sim, slot))
    };
    let Some(slot) = slot else {
        return Ok(());
    };
    if matches!(slot, ItemSlot::Bag(..)) && ends_carried_use(state, item_id)? {
        return Ok(());
    }
    if refuse_item_use(state, slot, "C_Item.UseItemByName")? {
        return Ok(());
    }
    use_item_at(state, slot, unit)
}
