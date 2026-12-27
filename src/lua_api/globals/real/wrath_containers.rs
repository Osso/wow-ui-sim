//! Container globals of the 12340 FrameXML, in its argument and return order.
//! They read the same model as `C_Container`.

use crate::c_api::item_spell::{
    c_container_id_to_inventory_id, container_bag_item, container_item_link, container_item_look,
    is_container_slot_locked,
};
use crate::lua_api::globals::real::texture_result::texture_value;
use crate::lua_api::methods::{borrow_state, create_string};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(
        lua,
        "ContainerIDToInventoryID",
        c_container_id_to_inventory_id,
    )?;
    LuaApiMut::register_function(lua, "GetContainerItemInfo", get_container_item_info)?;
    Ok(())
}

/// `texture, count, locked, quality, readable, lootable, link`; nothing for an
/// empty slot.
fn get_container_item_info(state: &mut LuaState) -> LuaResult<u32> {
    let (bag, slot) = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    let Some(item) = container_bag_item(state, bag, slot)? else {
        return Ok(0);
    };
    let ((icon, quality), link) = {
        let sim = borrow_state(state)?;
        let link = container_item_link(&sim, &item);
        (container_item_look(&sim, item.item_id), link)
    };
    let locked = is_container_slot_locked(state, bag, slot)?;
    let link = match link {
        Some(link) => create_string(state, &link),
        None => Val::Nil,
    };
    let texture = texture_value(state, icon);
    for value in [
        texture,
        Val::Num(f64::from(item.stack_count)),
        if locked { Val::Num(1.0) } else { Val::Nil },
        Val::Num(f64::from(quality)),
        Val::Nil,
        Val::Nil,
        link,
    ] {
        state.push(value);
    }
    Ok(7)
}
