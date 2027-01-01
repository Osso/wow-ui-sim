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
        crate::c_api::c_encounter_journal_loot::is_preferred_armor_type,
        crate::c_api::item_spell::location_item,
        crate::lua_api::methods::borrow_state,
        crate::lua_bridge::stack_val,
        rilua::{Val, vm::state::LuaState},
    };

    // Forever PlayerScriptDocumentation.lua:1360–1371.
    pub(super) fn register(lua: &mut Lua) -> LuaResult<()> {
        LuaApiMut::register_function(lua, "IsItemPreferredArmorType", is_preferred_armor)
    }

    fn is_preferred_armor(state: &mut LuaState) -> LuaResult<u32> {
        let location = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
        let id = location_item(state, location).map(|(id, _)| id);
        let sim = borrow_state(state)?;
        let matches = id
            .and_then(|id| sim.item_info(id))
            .is_some_and(|item| is_preferred_armor_type(&sim, item));
        drop(sim);
        state.push(Val::Bool(matches));
        Ok(1)
    }
}
