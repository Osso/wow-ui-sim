//! State-backed character combat-rating globals backed by `PlayerState.stats`.

#[cfg(feature = "explicit-stat-inputs")]
mod retail_inputs;

use crate::c_api::c_secrets::push_stat_number;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::CharacterStats;
use crate::lua_bridge::FromStack;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const CRIT_RATING_INDEX: i32 = 9;
// Wrath PaperDollFrame.lua: CR_HIT_MELEE is 6 and CR_HASTE_MELEE is 18.
const HASTE_RATING_INDEX: i32 = if cfg!(feature = "client-wrath") {
    18
} else {
    6
};
const MASTERY_RATING_INDEX: i32 = 26;
const VERSATILITY_DAMAGE_RATING_INDEX: i32 = 14;
const VERSATILITY_DAMAGE_TAKEN_RATING_INDEX: i32 = 29;
const SPEED_RATING_INDEX: i32 = 13;
const LIFESTEAL_RATING_INDEX: i32 = 17;
const AVOIDANCE_RATING_INDEX: i32 = 21;
#[cfg(feature = "client-wrath")]
const WRATH_ARMOR_PENETRATION_RATING_INDEX: i32 = 25;

const CRIT_RATING_PER_PERCENT: f64 = 180.0;
const HASTE_RATING_PER_PERCENT: f64 = 170.0;
const MASTERY_RATING_PER_PERCENT: f64 = 130.0;
const VERSATILITY_RATING_PER_PERCENT: f64 = 205.0;
// GUESS: existing common conversion, not native-verified or user-selected.
const TERTIARY_RATING_PER_PERCENT: f64 = 180.0;
const TERTIARY_RATING_INPUTS_ENABLED: bool = cfg!(feature = "retail-12-0-5");

fn combat_rating_for(state: &mut LuaState, rating_index: i32) -> i32 {
    let Ok(sim) = borrow_state(state) else {
        return 0;
    };
    match rating_index {
        SPEED_RATING_INDEX if TERTIARY_RATING_INPUTS_ENABLED => sim.player.stats.speed_rating,
        LIFESTEAL_RATING_INDEX if TERTIARY_RATING_INPUTS_ENABLED => sim.player.stats.leech_rating,
        AVOIDANCE_RATING_INDEX if TERTIARY_RATING_INPUTS_ENABLED => {
            sim.player.stats.avoidance_rating
        }
        CRIT_RATING_INDEX => sim.player.stats.crit_rating,
        HASTE_RATING_INDEX => sim.player.stats.haste_rating,
        MASTERY_RATING_INDEX => sim.player.stats.mastery_rating,
        VERSATILITY_DAMAGE_RATING_INDEX | VERSATILITY_DAMAGE_TAKEN_RATING_INDEX => {
            sim.player.stats.versatility_rating
        }
        _ => 0,
    }
}

fn rating_bonus_for_value(rating_index: i32, rating_value: f64) -> f64 {
    let divisor = match rating_index {
        SPEED_RATING_INDEX | LIFESTEAL_RATING_INDEX | AVOIDANCE_RATING_INDEX => {
            TERTIARY_RATING_PER_PERCENT
        }
        CRIT_RATING_INDEX => CRIT_RATING_PER_PERCENT,
        HASTE_RATING_INDEX => HASTE_RATING_PER_PERCENT,
        MASTERY_RATING_INDEX => MASTERY_RATING_PER_PERCENT,
        VERSATILITY_DAMAGE_RATING_INDEX | VERSATILITY_DAMAGE_TAKEN_RATING_INDEX => {
            VERSATILITY_RATING_PER_PERCENT
        }
        _ => 180.0,
    };
    (rating_value / divisor).max(0.0)
}

/// The simulator has one crit rating and one haste rating. Wrath has one of each for
/// melee, ranged and spells.
fn read_rating_index(state: &mut LuaState) -> LuaResult<i32> {
    let index = i32::from_stack(state, 1)?;
    Ok(match index {
        10 | 11 if cfg!(feature = "client-wrath") => CRIT_RATING_INDEX,
        19 | 20 if cfg!(feature = "client-wrath") => HASTE_RATING_INDEX,
        _ => index,
    })
}

fn get_combat_rating(state: &mut LuaState) -> LuaResult<u32> {
    let rating_index = read_rating_index(state)?;
    let rating = combat_rating_for(state, rating_index);
    push_stat_number(state, rating as f64)?;
    Ok(1)
}

fn get_combat_rating_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let rating_index = read_rating_index(state)?;
    let bonus = if TERTIARY_RATING_INPUTS_ENABLED
        && matches!(
            rating_index,
            SPEED_RATING_INDEX | LIFESTEAL_RATING_INDEX | AVOIDANCE_RATING_INDEX
        ) {
        let rating = combat_rating_for(state, rating_index);
        rating_bonus_for_value(rating_index, rating as f64)
    } else {
        let Ok(sim) = borrow_state(state) else {
            return Ok(0);
        };
        match rating_index {
            CRIT_RATING_INDEX => sim.player.stats.crit_pct(),
            HASTE_RATING_INDEX => sim.player.stats.haste_pct(),
            MASTERY_RATING_INDEX => sim.player.stats.mastery_pct(),
            VERSATILITY_DAMAGE_RATING_INDEX | VERSATILITY_DAMAGE_TAKEN_RATING_INDEX => {
                sim.player.stats.versatility_pct()
            }
            _ => 0.0,
        }
    };
    push_stat_number(state, bonus)?;
    Ok(1)
}

fn get_combat_rating_bonus_for_value(state: &mut LuaState) -> LuaResult<u32> {
    let rating_index = i32::from_stack(state, 1)?;
    let rating_value = f64::from_stack(state, 2)?;
    state.push(Val::Num(rating_bonus_for_value(rating_index, rating_value)));
    Ok(1)
}

fn get_crit_chance(state: &mut LuaState) -> LuaResult<u32> {
    let crit = borrow_state(state)?.player.stats.crit_pct() + 5.0;
    push_stat_number(state, crit)?;
    Ok(1)
}

fn get_spell_crit_chance(state: &mut LuaState) -> LuaResult<u32> {
    let _school = Option::<i32>::from_stack(state, 1)?;
    get_crit_chance(state)
}

fn get_ranged_crit_chance(state: &mut LuaState) -> LuaResult<u32> {
    get_crit_chance(state)
}

fn get_crit_chance_from_agility(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1).unwrap_or_default();
    let crit = borrow_state(state)?.player.stats.crit_pct();
    state.push(Val::Num(crit));
    Ok(1)
}

fn get_spell_crit_chance_from_intellect(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1).unwrap_or_default();
    let crit = borrow_state(state)?.player.stats.crit_pct();
    state.push(Val::Num(crit));
    Ok(1)
}

fn get_crit_chance_provides_parry_effect(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn get_haste(state: &mut LuaState) -> LuaResult<u32> {
    let haste = borrow_state(state)?.player.stats.haste_pct();
    push_stat_number(state, haste)?;
    Ok(1)
}

fn get_melee_haste(state: &mut LuaState) -> LuaResult<u32> {
    get_haste(state)
}

fn get_ranged_haste(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-wowforever")]
    {
        let sim = borrow_state(state)?;
        let haste = sim.player.stats.haste_pct();
        let quiver = sim.player.stats.quiver_haste_pct;
        drop(sim);
        state.push(Val::Num(haste));
        state.push(Val::Num(quiver));
        Ok(2)
    }
    #[cfg(not(feature = "client-wowforever"))]
    get_haste(state)
}

#[cfg(modern_retail_api)]
fn get_ranged_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.player.stats.ranged_hit_modifier_pct;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_armor_penetration(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.player.stats.armor_penetration;
    state.push(Val::Num(value));
    Ok(1)
}

/// Wrath derives the percentage from the armor penetration rating.
#[cfg(feature = "client-wrath")]
fn get_armor_penetration_from_rating(state: &mut LuaState) -> LuaResult<u32> {
    let rating = combat_rating_for(state, WRATH_ARMOR_PENETRATION_RATING_INDEX);
    let percent = rating_bonus_for_value(WRATH_ARMOR_PENETRATION_RATING_INDEX, rating as f64);
    state.push(Val::Num(percent));
    Ok(1)
}

#[cfg(any(modern_retail_api, feature = "client-wrath"))]
fn get_spell_penetration(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.player.stats.spell_penetration;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_override_ap_by_spell_power(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .player
        .stats
        .spell_power_to_attack_power;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_override_spell_power_by_ap(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .player
        .stats
        .attack_power_to_spell_power;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn equipped_item_inv_type(state: &LuaState, slot: i32) -> LuaResult<Option<u8>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .player
        .equipped_items
        .get(&slot)
        .and_then(|equipped| crate::items::get_item(equipped.item_id))
        .map(|item| item.inventory_type))
}

#[cfg(modern_retail_api)]
fn is_dual_wielding(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::item_spell::helpers::inv_type_to_class_id;

    let main = equipped_item_inv_type(state, 16)?;
    let off = equipped_item_inv_type(state, 17)?;
    let weapon = |inv_type: Option<u8>| {
        inv_type.is_some_and(|kind| matches!(kind, 13 | 21 | 22) && inv_type_to_class_id(kind) == 2)
    };
    state.push(Val::Bool(weapon(main) && weapon(off)));
    Ok(1)
}

/// Forever reads the ranged slot (18). Retail has no ranged slot: bows, guns,
/// crossbows and wands are main-hand weapons (slot 16). INFERRED (R-ag10-15).
#[cfg(modern_retail_api)]
const RANGED_WEAPON_SLOT: i32 = if cfg!(feature = "client-wowforever") {
    18
} else {
    16
};

#[cfg(modern_retail_api)]
fn is_ranged_weapon(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::item_spell::helpers::inv_type_to_class_id;

    let inv_type = equipped_item_inv_type(state, RANGED_WEAPON_SLOT)?;
    let ranged = inv_type.is_some_and(|inv_type| {
        matches!(inv_type, 15 | 25 | 26) && inv_type_to_class_id(inv_type) == 2
    });
    state.push(Val::Bool(ranged));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn unit_has_relic_slot(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    // Classic Vanilla class capability inference; not native-verified on Forever.
    let has_relic_slot = resolve_unit_snapshot(&sim, &unit)
        .is_some_and(|unit| matches!(unit.class_index, 2 | 7 | 11));
    drop(sim);
    state.push(Val::Bool(has_relic_slot));
    Ok(1)
}

/// Wraps one explicit `CharacterStats` input; see docs/specs/explicit-stat-inputs.md.
fn push_player_stat(state: &mut LuaState, read: fn(&CharacterStats) -> f64) -> LuaResult<u32> {
    let value = read(&borrow_state(state)?.player.stats);
    push_stat_number(state, value)?;
    Ok(1)
}

fn push_player_stat_triple(
    state: &mut LuaState,
    read: fn(&CharacterStats) -> [f64; 3],
) -> LuaResult<u32> {
    let values = read(&borrow_state(state)?.player.stats);
    for value in values {
        push_stat_number(state, value)?;
    }
    Ok(3)
}

fn get_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.hit_modifier)
}

#[cfg(modern_retail_api)]
fn unit_uses_ammo(state: &mut LuaState) -> LuaResult<u32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let token = match value {
        Val::Num(number) => number.to_string(),
        Val::Str(_) => crate::lua_api::methods::val_to_string(state, value)
            .ok_or_else(|| rilua::runtime_error("Usage: local result = UnitUsesAmmo(unit)"))?,
        _ => {
            return Err(rilua::runtime_error(
                "Usage: local result = UnitUsesAmmo(unit)",
            ));
        }
    };
    let sim = borrow_state(state)?;
    let uses_ammo = resolve_unit_snapshot(&sim, &token)
        .is_some_and(|unit| unit.is_player && matches!(unit.class_index, 1 | 3 | 4));
    drop(sim);
    state.push(Val::Bool(uses_ammo));
    Ok(1)
}

#[cfg(modern_retail_api)]
fn get_offhand_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.offhand_hit_modifier)
}

fn get_spell_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.spell_hit_modifier)
}

fn get_expertise(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat_triple(state, |stats| stats.expertise)
}

fn get_expertise_percent(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat_triple(state, |stats| stats.expertise_percent)
}

fn get_mod_resilience_damage_reduction(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.mod_resilience_damage_reduction)
}

fn get_pvp_power_damage(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.pvp_power_damage)
}

fn get_pvp_power_healing(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.pvp_power_healing)
}

fn get_mastery_effect(state: &mut LuaState) -> LuaResult<u32> {
    let mastery = borrow_state(state)?.player.stats.mastery_pct();
    // INFERRED from the existing linear 8 + rating-percentage model.
    // Native specialization-specific coefficients are not known.
    let bonus_coefficient = 1.0;
    push_stat_number(state, 8.0 + mastery * bonus_coefficient)?;
    push_stat_number(state, bonus_coefficient)?;
    Ok(2)
}

fn get_versatility_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let vers = borrow_state(state)?.player.stats.versatility_pct();
    push_stat_number(state, vers)?;
    Ok(1)
}

fn get_zero_percent(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn get_speed(state: &mut LuaState) -> LuaResult<u32> {
    let rating = combat_rating_for(state, SPEED_RATING_INDEX) as f64;
    push_stat_number(state, rating_bonus_for_value(SPEED_RATING_INDEX, rating))?;
    Ok(1)
}

fn get_lifesteal(state: &mut LuaState) -> LuaResult<u32> {
    let rating = combat_rating_for(state, LIFESTEAL_RATING_INDEX) as f64;
    push_stat_number(
        state,
        rating_bonus_for_value(LIFESTEAL_RATING_INDEX, rating),
    )?;
    Ok(1)
}

fn get_avoidance(state: &mut LuaState) -> LuaResult<u32> {
    let rating = combat_rating_for(state, AVOIDANCE_RATING_INDEX) as f64;
    push_stat_number(
        state,
        rating_bonus_for_value(AVOIDANCE_RATING_INDEX, rating),
    )?;
    Ok(1)
}

fn get_mana_regen(state: &mut LuaState) -> LuaResult<u32> {
    let sim = borrow_state(state)?;
    let intellect = sim.player.stats.intellect.max(0.0);
    let base = 1.0 + intellect / 500.0;
    #[cfg(feature = "client-wowforever")]
    let total = base
        + super::forever_stat_contributions::mana_regen_from_spirit(
            sim.player.stats.spirit.max(0.0),
        );
    #[cfg(not(feature = "client-wowforever"))]
    let total = base;
    drop(sim);
    push_stat_number(state, total)?;
    push_stat_number(state, base * 0.5)?;
    Ok(2)
}

fn get_unit_mana_regen_rate_from_spirit(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1).unwrap_or_default();
    state.push(Val::Num(0.0));
    Ok(1)
}

/// INFERRED 3.3.5 formula: the first 50 Spirit and the Spirit above 50 each have
/// a coefficient per class and level (OCTRegenHP, RegenHPPerSpt). Wrath models
/// no Spirit (`UnitStat(unit, 5)` is 0), so the rate is 0 for every coefficient.
#[cfg(feature = "client-wrath")]
fn get_unit_health_regen_rate_from_spirit(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

/// INFERRED: resilience reduces critical damage by 33% at most.
/// `PaperDollFrame_SetResilience` is the only caller.
#[cfg(feature = "client-wrath")]
fn get_max_combat_rating_bonus(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(33.0));
    Ok(1)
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
        get_unit_health_regen_rate_from_spirit,
    ),
    #[cfg(modern_retail_api)]
    ("GetOverrideAPBySpellPower", get_override_ap_by_spell_power),
    #[cfg(modern_retail_api)]
    ("GetOverrideSpellPowerByAP", get_override_spell_power_by_ap),
    #[cfg(modern_retail_api)]
    ("IsDualWielding", is_dual_wielding),
    #[cfg(modern_retail_api)]
    ("IsRangedWeapon", is_ranged_weapon),
    #[cfg(modern_retail_api)]
    ("UnitHasRelicSlot", unit_has_relic_slot),
    ("GetHitModifier", get_hit_modifier),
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
    ("GetMeleeMissChance", get_zero_percent),
    ("GetRangedMissChance", get_zero_percent),
    ("GetSpellMissChance", get_zero_percent),
    ("GetEnemyDodgeChance", get_zero_percent),
    ("GetEnemyParryChance", get_zero_percent),
    ("GetSpeed", get_speed),
    ("GetLifesteal", get_lifesteal),
    ("GetAvoidance", get_avoidance),
    ("GetManaRegen", get_mana_regen),
    (
        "GetUnitManaRegenRateFromSpirit",
        get_unit_mana_regen_rate_from_spirit,
    ),
];

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Forever 70707 PlayerScriptDocumentation.lua:660-668 and WM99.
    #[cfg(modern_retail_api)]
    if matches!(
        crate::client_profile::ACTIVE,
        crate::client_profile::ClientProfile::Ptr
            | crate::client_profile::ClientProfile::WowForever
    ) {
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
