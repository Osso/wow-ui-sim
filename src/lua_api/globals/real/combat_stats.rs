//! State-backed character combat-rating globals backed by `PlayerState.stats`.

#[cfg(modern_retail_api)]
use sim_combat::lua_api::globals::real::combat_stats::get_armor_penetration;
#[cfg(feature = "client-wrath")]
use sim_combat::lua_api::globals::real::combat_stats::get_armor_penetration_from_rating;
use sim_combat::lua_api::globals::real::combat_stats::get_avoidance;
use sim_combat::lua_api::globals::real::combat_stats::get_combat_rating;
use sim_combat::lua_api::globals::real::combat_stats::get_combat_rating_bonus;
use sim_combat::lua_api::globals::real::combat_stats::get_combat_rating_bonus_for_value;
use sim_combat::lua_api::globals::real::combat_stats::get_crit_chance;
use sim_combat::lua_api::globals::real::combat_stats::get_crit_chance_from_agility;
use sim_combat::lua_api::globals::real::combat_stats::get_crit_chance_provides_parry_effect;
use sim_combat::lua_api::globals::real::combat_stats::get_expertise;
use sim_combat::lua_api::globals::real::combat_stats::get_expertise_percent;
use sim_combat::lua_api::globals::real::combat_stats::get_haste;
use sim_combat::lua_api::globals::real::combat_stats::get_hit_modifier;
use sim_combat::lua_api::globals::real::combat_stats::get_lifesteal;
use sim_combat::lua_api::globals::real::combat_stats::get_mastery_effect;
#[cfg(feature = "client-wrath")]
use sim_combat::lua_api::globals::real::combat_stats::get_max_combat_rating_bonus;
use sim_combat::lua_api::globals::real::combat_stats::get_melee_haste;
use sim_combat::lua_api::globals::real::combat_stats::get_mod_resilience_damage_reduction;
#[cfg(modern_retail_api)]
use sim_combat::lua_api::globals::real::combat_stats::get_offhand_hit_modifier;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::combat_stats::get_override_ap_by_spell_power;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::combat_stats::get_override_spell_power_by_ap;
use sim_combat::lua_api::globals::real::combat_stats::get_pvp_power_damage;
use sim_combat::lua_api::globals::real::combat_stats::get_pvp_power_healing;
use sim_combat::lua_api::globals::real::combat_stats::get_ranged_crit_chance;
use sim_combat::lua_api::globals::real::combat_stats::get_ranged_haste;
#[cfg(modern_retail_api)]
use sim_combat::lua_api::globals::real::combat_stats::get_ranged_hit_modifier;
use sim_combat::lua_api::globals::real::combat_stats::get_speed;
use sim_combat::lua_api::globals::real::combat_stats::get_spell_crit_chance;
use sim_combat::lua_api::globals::real::combat_stats::get_spell_crit_chance_from_intellect;
use sim_combat::lua_api::globals::real::combat_stats::get_spell_hit_modifier;
#[cfg(any(modern_retail_api, feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::combat_stats::get_spell_penetration;
use sim_combat::lua_api::globals::real::combat_stats::get_versatility_bonus;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::combat_stats::is_dual_wielding;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::combat_stats::is_ranged_weapon;
#[cfg(not(feature = "client-wrath"))]
use sim_combat::lua_api::globals::real::combat_stats::unit_has_relic_slot;
#[cfg(modern_retail_api)]
use sim_combat::lua_api::globals::real::combat_stats::unit_uses_ammo;
#[cfg(feature = "explicit-stat-inputs")]
mod retail_inputs;

use crate::c_api::c_secrets::push_stat_number;
#[cfg(modern_retail_api)]
use crate::client_profile::ACTIVE;
#[cfg(modern_retail_api)]
use crate::client_profile::ClientProfile;
use crate::lua_api::methods::borrow_state;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;

fn get_mana_regen(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let intellect = sim.player.stats.intellect.max(0.0);
    let base = 1.0 + intellect / 500.0;
    #[cfg(feature = "client-wowforever")]
    let total = base
        + super::forever_stat_contributions::mana_regen_from_spirit(
            sim.player.stats.spirit.max(0.0),
        );
    #[cfg(not(modern_retail_api))]
    let total = base + super::spirit_regen::mana_per_second(&sim);
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    let total = base;
    drop(sim);
    push_stat_number(state, total)?;
    push_stat_number(state, base * 0.5)?;
    Ok(2)
}

const COMBAT_STAT_GLOBALS: &[(&str, RustFn)] = &[
    ("GetCombatRating", get_combat_rating),
    ("GetCombatRatingBonus", get_combat_rating_bonus),
    (
        "GetCombatRatingBonusForCombatRatingValue",
        get_combat_rating_bonus_for_value,
    ),
    ("GetCritChance", get_crit_chance),
    ("GetSpellCritChance", get_spell_crit_chance),
    ("GetRangedCritChance", get_ranged_crit_chance),
    ("GetCritChanceFromAgility", get_crit_chance_from_agility),
    (
        "GetSpellCritChanceFromIntellect",
        get_spell_crit_chance_from_intellect,
    ),
    (
        "GetCritChanceProvidesParryEffect",
        get_crit_chance_provides_parry_effect,
    ),
    ("GetHaste", get_haste),
    ("GetMeleeHaste", get_melee_haste),
    ("GetRangedHaste", get_ranged_haste),
    #[cfg(any(modern_retail_api, feature = "client-wrath"))]
    ("GetSpellPenetration", get_spell_penetration),
    #[cfg(feature = "client-wrath")]
    ("GetMaxCombatRatingBonus", get_max_combat_rating_bonus),
    #[cfg(feature = "client-wrath")]
    ("GetArmorPenetration", get_armor_penetration_from_rating),
    #[cfg(feature = "client-wrath")]
    (
        "GetUnitHealthRegenRateFromSpirit",
        super::spirit_regen::get_unit_health_rate,
    ),
    #[cfg(not(feature = "client-wrath"))]
    ("GetOverrideAPBySpellPower", get_override_ap_by_spell_power),
    #[cfg(not(feature = "client-wrath"))]
    ("GetOverrideSpellPowerByAP", get_override_spell_power_by_ap),
    #[cfg(not(feature = "client-wrath"))]
    ("IsDualWielding", is_dual_wielding),
    #[cfg(not(feature = "client-wrath"))]
    ("IsRangedWeapon", is_ranged_weapon),
    #[cfg(not(feature = "client-wrath"))]
    ("UnitHasRelicSlot", unit_has_relic_slot),
    ("GetHitModifier", get_hit_modifier),
    #[cfg(feature = "client-ptr")]
    (
        "GetMeleeHitChanceTakenModifier",
        crate::c_api::talebound::hit_chance_taken,
    ),
    ("GetSpellHitModifier", get_spell_hit_modifier),
    ("GetExpertise", get_expertise),
    ("GetExpertisePercent", get_expertise_percent),
    ("GetMasteryEffect", get_mastery_effect),
    ("GetVersatilityBonus", get_versatility_bonus),
    (
        "GetModResilienceDamageReduction",
        get_mod_resilience_damage_reduction,
    ),
    ("GetPvpPowerDamage", get_pvp_power_damage),
    ("GetPvpPowerHealing", get_pvp_power_healing),
    ("GetSpeed", get_speed),
    ("GetLifesteal", get_lifesteal),
    ("GetAvoidance", get_avoidance),
    ("GetManaRegen", get_mana_regen),
    #[cfg(not(modern_retail_api))]
    (
        "GetUnitManaRegenRateFromSpirit",
        super::spirit_regen::get_unit_mana_rate,
    ),
];

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Forever 70707 PlayerScriptDocumentation.lua:660-668 and WM99.
    #[cfg(modern_retail_api)]
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        LuaApiMut::register_function(lua, "GetRangedHitModifier", get_ranged_hit_modifier)?;
        LuaApiMut::register_function(lua, "GetArmorPenetration", get_armor_penetration)?;
        LuaApiMut::register_function(lua, "GetOffhandHitModifier", get_offhand_hit_modifier)?;
        LuaApiMut::register_function(lua, "UnitUsesAmmo", unit_uses_ammo)?;
    }
    for &(name, function) in COMBAT_STAT_GLOBALS {
        LuaApiMut::register_function(lua, name, function)?;
    }
    // Registered last: Retail's restriction-aware handlers own the names they share
    // with the table above.
    #[cfg(feature = "explicit-stat-inputs")]
    retail_inputs::register_all(lua)?;
    Ok(())
}
