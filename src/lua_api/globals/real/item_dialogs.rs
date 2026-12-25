//! Game equip decisions exposed as legacy globals.

use crate::c_api::item_spell::item_equip::dialogs;
use rilua::{Lua, LuaApiMut, LuaResult};

pub(crate) fn register(lua: &mut Lua) -> LuaResult<()> {
    LuaApiMut::register_function(lua, "EquipPendingItem", dialogs::equip_pending)?;
    LuaApiMut::register_function(lua, "CancelPendingEquip", dialogs::cancel_equip)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(lua, "ConvertItemToBindToAccount", dialogs::convert_pending)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    LuaApiMut::register_function(
        lua,
        "ClearPendingBindConversionItem",
        dialogs::clear_conversion,
    )?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    armor::register(lua)?;
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod armor {
    use super::{Lua, LuaApiMut, LuaResult};
    use {
        crate::c_api::item_spell::location_item,
        crate::lua_api::game_data::class_info_by_index,
        crate::lua_api::methods::borrow_state,
        crate::lua_bridge::stack_val,
        rilua::{Val, vm::state::LuaState},
    };

    // Forever PlayerScriptDocumentation.lua:1360–1371; preferred subclass is INFERRED.
    pub(super) fn register(lua: &mut Lua) -> LuaResult<()> {
        LuaApiMut::register_function(lua, "IsItemPreferredArmorType", is_preferred_armor)
    }
    const ARMOR: u8 = 4; // Enum.ItemClass.Armor
    const GENERIC: u8 = 0; // Enum.ItemArmorSubclass.Generic
    const CLOTH: u8 = 1;
    const LEATHER: u8 = 2;
    const MAIL: u8 = 3;
    const PLATE: u8 = 4;
    const CLOAK: u8 = 16; // Enum.InventoryType.IndexCloakType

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
    fn preferred_subclass(class: &str) -> u8 {
        match class {
            "WARRIOR" | "PALADIN" | "DEATHKNIGHT" => PLATE,
            "HUNTER" | "SHAMAN" | "EVOKER" => MAIL,
            "ROGUE" | "MONK" | "DRUID" | "DEMONHUNTER" => LEATHER,
            _ => CLOTH,
        }
    }
}
