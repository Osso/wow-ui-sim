use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
#[cfg(feature = "client-wowforever")]
pub(crate) use sim_quests::c_api::c_delves_entrance::register_admin;

pub(crate) fn register_affix_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetTieredEntranceAffixTree", set_affix_tree)
}

fn set_affix_tree(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = Option::<u32>::from_stack(state, 1)?;
    if tree_id.is_some_and(|tree| super::c_trait_system::system_id(tree).is_none()) {
        return Err(rilua::runtime_error(
            "entrance affix tree has no known trait system",
        ));
    }
    borrow_state_mut(state)?.tiered_entrance_affix_tree_id = tree_id;
    Ok(0)
}
