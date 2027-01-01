use crate::c_api::item_spell::item_link_for_id;
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_string;
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_inventory::BagItem;

pub fn container_item_link(sim: &SimState, bag_item: &BagItem) -> Option<String> {
    bag_item
        .hyperlink
        .clone()
        .or_else(|| item_link_for_id(sim, bag_item.item_id))
}

pub fn c_container_get_bag_name(state: &mut LuaState) -> LuaResult<u32> {
    let bag = i32::from_stack(state, 1)?;
    let name = borrow_state(state)?
        .bag_info
        .get(&bag)
        .and_then(|info| info.name.clone());
    match name {
        Some(name) => {
            let name = create_string(state, &name);
            state.push(name);
        }
        None => state.push(Val::Nil),
    }
    Ok(1)
}
