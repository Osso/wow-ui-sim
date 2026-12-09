//! Game equip decisions exposed as legacy globals.

use crate::c_api::item_spell::item_equip::dialogs;
use rilua::{Lua, LuaApiMut, LuaResult};
#[cfg(feature = "client-retail")]
use {
    crate::c_api::item_spell::location_item,
    crate::lua_api::game_data::class_info_by_index,
    crate::lua_api::methods::borrow_state,
    crate::lua_bridge::stack_val,
    rilua::{Val, vm::state::LuaState},
};

pub(crate) fn register(lua: &mut Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "EquipPendingItem", dialogs::equip_pending)?;
    #[cfg(feature = "client-retail")]
    LuaApiMut::register_function(lua, "CancelPendingEquip", dialogs::cancel_equip)?;
    LuaApiMut::register_function(lua, "ConvertItemToBindToAccount", dialogs::convert_pending)?;
    LuaApiMut::register_function(
        lua,
        "ClearPendingBindConversionItem",
        dialogs::clear_conversion,
    )?;
    #[cfg(feature = "client-retail")]
    LuaApiMut::register_function(lua, "IsItemPreferredArmorType", is_preferred_armor)?;
    Ok(())
}

#[cfg(feature = "client-retail")]
const ARMOR: u8 = 4; // Enum.ItemClass.Armor
#[cfg(feature = "client-retail")]
const GENERIC: u8 = 0; // Enum.ItemArmorSubclass.Generic
#[cfg(feature = "client-retail")]
const CLOTH: u8 = 1;
#[cfg(feature = "client-retail")]
const LEATHER: u8 = 2;
#[cfg(feature = "client-retail")]
const MAIL: u8 = 3;
#[cfg(feature = "client-retail")]
const PLATE: u8 = 4;
#[cfg(feature = "client-retail")]
const CLOAK: u8 = 16; // Enum.InventoryType.IndexCloakType

#[cfg(feature = "client-retail")]
fn is_preferred_armor(state: &mut LuaState) -> LuaResult<u32> {
    let location = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let id = location_item(state, location).map(|(id, _)| id);
    let sim = borrow_state(state)?;
    let preferred = preferred_subclass(class_info_by_index(sim.player.class_index).1);
    let matches = id.and_then(|id| sim.item_info(id)).is_some_and(|item| {
        item.item_class == Some(ARMOR)
            && item.item_subclass.is_some_and(|subclass| {
                subclass == GENERIC
                    || subclass == preferred
                    || (subclass == CLOTH && item.inventory_type == CLOAK)
            })
    });
    drop(sim);
    state.push(Val::Bool(matches));
    Ok(1)
}

// INFERRED: derive the scenario preference from playable class armor training.
// The source of the native cached armor preference mask is UNKNOWN (R88h240).
#[cfg(feature = "client-retail")]
fn preferred_subclass(class: &str) -> u8 {
    match class {
        "WARRIOR" | "PALADIN" | "DEATHKNIGHT" => PLATE,
        "HUNTER" | "SHAMAN" | "EVOKER" => MAIL,
        "ROGUE" | "MONK" | "DRUID" | "DEMONHUNTER" => LEATHER,
        _ => CLOTH,
    }
}
