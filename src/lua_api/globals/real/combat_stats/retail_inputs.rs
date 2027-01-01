use rilua::LuaApiMut;
use sim_combat::lua_api::globals::real::combat_stats::retail_inputs::get_mastery;
use sim_combat::lua_api::globals::real::combat_stats::retail_inputs::get_power_regen;
use sim_combat::lua_api::globals::real::combat_stats::retail_inputs::get_power_regen_for_power_type;
use sim_combat::lua_api::globals::real::combat_stats::retail_inputs::get_sturdiness;
use sim_combat::lua_api::globals::real::combat_stats::retail_inputs::player_effective_attack_power;
#[cfg(feature = "retail-12-1-5")]
use sim_combat::lua_api::globals::real::combat_stats::retail_inputs::register_retail_conversions;

pub(super) fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetMastery", get_mastery)?;
    // Forever registers its own conversion/penetration handlers (combat_stats.rs).
    #[cfg(feature = "retail-12-1-5")]
    register_retail_conversions(lua)?;
    #[cfg(modern_retail_api)]
    LuaApiMut::register_function(
        lua,
        "UnitPartialPower",
        super::super::essence::partial_power,
    )?;
    LuaApiMut::register_function(lua, "GetSturdiness", get_sturdiness)?;
    LuaApiMut::register_function(lua, "GetPowerRegen", get_power_regen)?;
    LuaApiMut::register_function(
        lua,
        "GetPowerRegenForPowerType",
        get_power_regen_for_power_type,
    )?;
    LuaApiMut::register_function(
        lua,
        "PlayerEffectiveAttackPower",
        player_effective_attack_power,
    )?;
    Ok(())
}
