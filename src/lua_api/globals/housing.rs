use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use sim_housing::lua_api::globals::housing::VISIT_SPELL;
pub use sim_housing::lua_api::globals::housing::admin_set_housing_service_enabled;
use sim_housing::lua_api::globals::housing::ensure_c_housing_table;
pub use sim_housing::lua_api::globals::housing::get_current_house_level_favor;
pub use sim_housing::lua_api::globals::housing::get_house_level_favor_for_level;
pub use sim_housing::lua_api::globals::housing::get_max_house_level;
pub use sim_housing::lua_api::globals::housing::get_tracked_house_guid;
#[cfg(modern_retail_api)]
pub use sim_housing::lua_api::globals::housing::has_housing_expansion_access;
#[cfg(not(modern_retail_api))]
pub use sim_housing::lua_api::globals::housing::has_housing_expansion_access;
pub use sim_housing::lua_api::globals::housing::is_housing_service_enabled;

const HOUSING_METHODS: &[(&str, RustFn)] = &[
    ("IsHousingServiceEnabled", is_housing_service_enabled),
    ("GetMaxHouseLevel", get_max_house_level),
    ("GetVisitCooldownInfo", get_visit_cooldown_info),
    ("HasHousingExpansionAccess", has_housing_expansion_access),
    ("GetTrackedHouseGuid", get_tracked_house_guid),
    ("GetCurrentHouseLevelFavor", get_current_house_level_favor),
    (
        "GetHouseLevelFavorForLevel",
        get_house_level_favor_for_level,
    ),
];

/// `C_Housing.GetVisitCooldownInfo`: the cooldown of the visit spell, without a check of the
/// house. A client without the spell gives no value.
pub fn get_visit_cooldown_info(state: &mut LuaState) -> LuaResult<u32> {
    crate::c_api::c_spell::push_present_spell_cooldown(state, VISIT_SPELL)
}

pub fn register_all(lua: &mut rilua::Lua) -> LuaResult<()> {
    use rilua::LuaApiMut;
    let state = lua.state_mut();
    let table_ref = ensure_c_housing_table(state);
    for &(name, func) in HOUSING_METHODS {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    Ok(())
}
