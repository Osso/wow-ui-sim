//! State-backed character combat-rating globals backed by `PlayerState.stats`.

#[cfg(feature = "explicit-stat-inputs")]
mod retail_inputs;

use crate::c_api::c_secrets::push_stat_number;
use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(modern_retail_api)]
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::CharacterStats;
use crate::lua_bridge::FromStack;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

/// The rating that a `CR_*` index names. The simulator has one crit and one haste rating
/// for melee, ranged and spells.
#[derive(Clone, Copy)]
enum Rating {
    Crit,
    Haste,
    Mastery,
    Versatility,
    Speed,
    Lifesteal,
    Avoidance,
}

type RatingTable = &'static [(i32, Rating)];

/// `CR_*` of `TBC/PaperDollFrame.lua` and of the Wrath `PaperDollFrame.lua`. The model has
/// no value for their other constants (hit, defense, weapon skill). INFERRED for Era: its
/// `Vanilla/PaperDollFrame.lua` has no constants.
const TBC_WRATH_RATINGS: RatingTable = &[
    (9, Rating::Crit),
    (10, Rating::Crit),
    (11, Rating::Crit),
    (18, Rating::Haste),
    (19, Rating::Haste),
    (20, Rating::Haste),
];

/// `CR_*` of `Cata/PaperDollFrame.lua`, which Mists loads.
const MISTS_RATINGS: RatingTable = &[
    (9, Rating::Crit),
    (10, Rating::Crit),
    (11, Rating::Crit),
    (14, Rating::Speed),
    (17, Rating::Lifesteal),
    (18, Rating::Haste),
    (19, Rating::Haste),
    (20, Rating::Haste),
    (21, Rating::Avoidance),
    (26, Rating::Mastery),
];

/// `CR_*` of `Mainline/PaperDollFrame.lua` (Retail, PTR) and `Camelot/PaperDollFrame.lua`
/// (Forever).
const MAINLINE_RATINGS: RatingTable = &[
    (9, Rating::Crit),
    (10, Rating::Crit),
    (11, Rating::Crit),
    (14, Rating::Speed),
    (17, Rating::Lifesteal),
    (18, Rating::Haste),
    (19, Rating::Haste),
    (20, Rating::Haste),
    (21, Rating::Avoidance),
    (26, Rating::Mastery),
    (29, Rating::Versatility),
    (31, Rating::Versatility),
];

const RATINGS: RatingTable = match ACTIVE {
    ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::Wrath => TBC_WRATH_RATINGS,
    ClientProfile::Mists => MISTS_RATINGS,
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => MAINLINE_RATINGS,
};

const CRIT_RATING_PER_PERCENT: f64 = 180.0;
const HASTE_RATING_PER_PERCENT: f64 = 170.0;
const MASTERY_RATING_PER_PERCENT: f64 = 130.0;
const VERSATILITY_RATING_PER_PERCENT: f64 = 205.0;
// GUESS: existing common conversion, not native-verified or user-selected.
const OTHER_RATING_PER_PERCENT: f64 = 180.0;

impl Rating {
    fn at(index: i32) -> Option<Self> {
        RATINGS
            .iter()
            .find(|&&(rating_index, _)| rating_index == index)
            .map(|&(_, rating)| rating)
    }

    fn value(self, stats: &CharacterStats) -> i32 {
        match self {
            Self::Crit => stats.crit_rating,
            Self::Haste => stats.haste_rating,
            Self::Mastery => stats.mastery_rating,
            Self::Versatility => stats.versatility_rating,
            Self::Speed => stats.speed_rating,
            Self::Lifesteal => stats.leech_rating,
            Self::Avoidance => stats.avoidance_rating,
        }
    }

    fn percent(self, stats: &CharacterStats) -> f64 {
        match self {
            Self::Crit => stats.crit_pct(),
            Self::Haste => stats.haste_pct(),
            Self::Mastery => stats.mastery_pct(),
            Self::Versatility => stats.versatility_pct(),
            Self::Speed | Self::Lifesteal | Self::Avoidance => {
                percent_for_value(Some(self), f64::from(self.value(stats)))
            }
        }
    }
}

fn percent_for_value(rating: Option<Rating>, value: f64) -> f64 {
    let divisor = match rating {
        Some(Rating::Crit) => CRIT_RATING_PER_PERCENT,
        Some(Rating::Haste) => HASTE_RATING_PER_PERCENT,
        Some(Rating::Mastery) => MASTERY_RATING_PER_PERCENT,
        Some(Rating::Versatility) => VERSATILITY_RATING_PER_PERCENT,
        Some(Rating::Speed | Rating::Lifesteal | Rating::Avoidance) | None => {
            OTHER_RATING_PER_PERCENT
        }
    };
    (value / divisor).max(0.0)
}

fn get_combat_rating(state: &mut LuaState) -> LuaResult<u32> {
    let rating = Rating::at(i32::from_stack(state, 1)?);
    let value = {
        let sim = borrow_state(state)?;
        rating.map_or(0, |rating| rating.value(&sim.player.stats))
    };
    push_stat_number(state, f64::from(value))?;
    Ok(1)
}

fn push_rating_percent(state: &mut LuaState, rating: Option<Rating>) -> LuaResult<u32> {
    let percent = {
        let sim = borrow_state(state)?;
        rating.map_or(0.0, |rating| rating.percent(&sim.player.stats))
    };
    push_stat_number(state, percent)?;
    Ok(1)
}

fn get_combat_rating_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let rating = Rating::at(i32::from_stack(state, 1)?);
    push_rating_percent(state, rating)
}

fn get_combat_rating_bonus_for_value(state: &mut LuaState) -> LuaResult<u32> {
    let rating = Rating::at(i32::from_stack(state, 1)?);
    let value = f64::from_stack(state, 2)?;
    state.push(Val::Num(percent_for_value(rating, value)));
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

#[cfg(feature = "client-wrath")]
const CR_ARMOR_PENETRATION: i32 = 25;

/// Wrath derives the percentage from the armor penetration rating.
#[cfg(feature = "client-wrath")]
fn get_armor_penetration_from_rating(state: &mut LuaState) -> LuaResult<u32> {
    push_rating_percent(state, Rating::at(CR_ARMOR_PENETRATION))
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
    push_rating_percent(state, Some(Rating::Speed))
}

fn get_lifesteal(state: &mut LuaState) -> LuaResult<u32> {
    push_rating_percent(state, Some(Rating::Lifesteal))
}

fn get_avoidance(state: &mut LuaState) -> LuaResult<u32> {
    push_rating_percent(state, Some(Rating::Avoidance))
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
