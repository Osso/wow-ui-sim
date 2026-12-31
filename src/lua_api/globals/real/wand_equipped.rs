//! `HasWandEquipped` of every client: the classic character panel shows the damage of a wand without the
//! attack power bonus.

use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::SimState;
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// Mists and Retail have no ranged slot: a wand is in the main hand.
const WAND_SLOT: i32 = if matches!(
    ACTIVE,
    ClientProfile::Mists | ClientProfile::Retail | ClientProfile::Ptr
) {
    16
} else {
    18
};
const WEAPON_CLASS: u8 = 2;
const WAND_SUBCLASS: u8 = 19;

pub(crate) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "HasWandEquipped", has_wand_equipped)?;
    Ok(())
}

/// Wrath gives 1 or nil.
fn has_wand_equipped(state: &mut LuaState) -> LuaResult<u32> {
    let equipped = is_wand_equipped(&*borrow_state(state)?);
    state.push(match (ACTIVE, equipped) {
        (ClientProfile::Wrath, true) => Val::Num(1.0),
        (ClientProfile::Wrath, false) => Val::Nil,
        _ => Val::Bool(equipped),
    });
    Ok(1)
}

fn is_wand_equipped(sim: &SimState) -> bool {
    let weapon = sim.player.equipped_items.get(&WAND_SLOT);
    let item = weapon.and_then(|equipped| sim.item_info(equipped.item_id));
    item.is_some_and(|item| {
        item.item_class == Some(WEAPON_CLASS) && item.item_subclass == Some(WAND_SUBCLASS)
    })
}
