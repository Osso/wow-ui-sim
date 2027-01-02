//! State-backed character combat-rating globals backed by `PlayerState.stats`.

#[cfg(feature = "explicit-stat-inputs")]
pub mod retail_inputs;

use crate::c_api::c_secrets::push_stat_number;
use crate::client_profile::{ACTIVE, ClientProfile};
#[cfg(not(feature = "client-wrath"))]
use crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::state_types::CharacterStats;
use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
use sim_base::combat_ratings::Rating;
#[cfg(not(feature = "client-wrath"))]
use sim_base::lua_api::globals::real::usage_errors::usage_error;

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
    (31, Rating::VersatilityReduction),
];

const RATINGS: RatingTable = match ACTIVE {
    ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::Wrath => TBC_WRATH_RATINGS,
    ClientProfile::Mists => MISTS_RATINGS,
    ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => MAINLINE_RATINGS,
};

// GUESS: the conversion of an index without a rating in the model.
const UNKNOWN_RATING_PER_PERCENT: f64 = 180.0;

/// The rating that a `CR_*` index names.
fn rating_at(index: i32) -> Option<Rating> {
    RATINGS
        .iter()
        .find(|&&(rating_index, _)| rating_index == index)
        .map(|&(_, rating)| rating)
}

pub fn get_combat_rating(state: &mut LuaState) -> LuaResult<u32> {
    let rating = rating_at(i32::from_stack(state, 1)?);
    let value = {
        let sim = borrow_state(state)?;
        rating.map_or(0, |rating| rating.amount(&sim.player.stats))
    };
    push_stat_number(state, f64::from(value))?;
    Ok(1)
}

fn push_rating_percent(state: &mut LuaState, rating: Option<Rating>) -> LuaResult<u32> {
    let percent = {
        let sim = borrow_state(state)?;
        rating.map_or(0.0, |rating| sim.player.rating_percent(rating))
    };
    push_stat_number(state, percent)?;
    Ok(1)
}

pub fn get_combat_rating_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let rating = rating_at(i32::from_stack(state, 1)?);
    push_rating_percent(state, rating)
}

pub fn get_combat_rating_bonus_for_value(state: &mut LuaState) -> LuaResult<u32> {
    let rating = rating_at(i32::from_stack(state, 1)?);
    let value = f64::from_stack(state, 2)?;
    let level = borrow_state(state)?.player.level;
    let percent = match rating {
        Some(rating) => rating.percent(value, level),
        None => (value / UNKNOWN_RATING_PER_PERCENT).max(0.0),
    };
    state.push(Val::Num(percent));
    Ok(1)
}

pub fn get_crit_chance(state: &mut LuaState) -> LuaResult<u32> {
    push_crit_percent(state, |stats| stats.agility)
}

pub fn get_spell_crit_chance(state: &mut LuaState) -> LuaResult<u32> {
    let _school = Option::<i32>::from_stack(state, 1)?;
    push_crit_percent(state, |stats| stats.intellect)
}

pub fn get_ranged_crit_chance(state: &mut LuaState) -> LuaResult<u32> {
    get_crit_chance(state)
}

fn push_crit_percent(
    state: &mut LuaState,
    attribute: fn(&CharacterStats) -> f64,
) -> LuaResult<u32> {
    let crit = {
        let sim = borrow_state(state)?;
        sim.player.crit_percent(attribute(&sim.player.stats))
    };
    push_stat_number(state, crit)?;
    Ok(1)
}

pub fn get_crit_chance_from_agility(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1).unwrap_or_default();
    let crit = borrow_state(state)?.player.rating_percent(Rating::Crit);
    state.push(Val::Num(crit));
    Ok(1)
}

pub fn get_spell_crit_chance_from_intellect(state: &mut LuaState) -> LuaResult<u32> {
    let _unit = String::from_stack(state, 1).unwrap_or_default();
    let crit = borrow_state(state)?.player.rating_percent(Rating::Crit);
    state.push(Val::Num(crit));
    Ok(1)
}

pub fn get_crit_chance_provides_parry_effect(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

pub fn get_haste(state: &mut LuaState) -> LuaResult<u32> {
    let haste = borrow_state(state)?.player.rating_percent(Rating::Haste);
    push_stat_number(state, haste)?;
    Ok(1)
}

pub fn get_melee_haste(state: &mut LuaState) -> LuaResult<u32> {
    get_haste(state)
}

pub fn get_ranged_haste(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-wowforever")]
    {
        let sim = borrow_state(state)?;
        let haste = sim.player.rating_percent(Rating::Haste);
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
pub fn get_ranged_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.player.stats.ranged_hit_modifier_pct;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(modern_retail_api)]
pub fn get_armor_penetration(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.player.stats.armor_penetration;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(feature = "client-wrath")]
const CR_ARMOR_PENETRATION: i32 = 25;

/// Wrath derives the percentage from the armor penetration rating.
#[cfg(feature = "client-wrath")]
pub fn get_armor_penetration_from_rating(state: &mut LuaState) -> LuaResult<u32> {
    push_rating_percent(state, rating_at(CR_ARMOR_PENETRATION))
}

#[cfg(any(modern_retail_api, feature = "client-wrath"))]
pub fn get_spell_penetration(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?.player.stats.spell_penetration;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub fn get_override_ap_by_spell_power(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .player
        .stats
        .spell_power_to_attack_power;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub fn get_override_spell_power_by_ap(state: &mut LuaState) -> LuaResult<u32> {
    let value = borrow_state(state)?
        .player
        .stats
        .attack_power_to_spell_power;
    state.push(Val::Num(value));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
fn equipped_item_inv_type(state: &LuaState, slot: i32) -> LuaResult<Option<u8>> {
    let sim = borrow_state(state)?;
    Ok(sim
        .player
        .equipped_items
        .get(&slot)
        .and_then(|equipped| sim.item_info(equipped.item_id))
        .map(|item| item.inventory_type))
}

#[cfg(not(feature = "client-wrath"))]
pub fn is_dual_wielding(state: &mut LuaState) -> LuaResult<u32> {
    let main = equipped_item_inv_type(state, 16)?;
    let off = equipped_item_inv_type(state, 17)?;
    let weapon = |inv_type: Option<u8>| matches!(inv_type, Some(13 | 21 | 22));
    state.push(Val::Bool(weapon(main) && weapon(off)));
    Ok(1)
}

/// Forever, Era and Anniversary have the ranged slot (18). Retail and Mists have none: bows, guns,
/// crossbows and wands are main-hand weapons (slot 16). INFERRED (R-ag10-15).
#[cfg(not(feature = "client-wrath"))]
const RANGED_WEAPON_SLOT: i32 = if cfg!(any(feature = "client-wowforever", vanilla_client_api)) {
    18
} else {
    16
};

#[cfg(not(feature = "client-wrath"))]
pub fn is_ranged_weapon(state: &mut LuaState) -> LuaResult<u32> {
    let inv_type = equipped_item_inv_type(state, RANGED_WEAPON_SLOT)?;
    let ranged = matches!(inv_type, Some(15 | 25 | 26));
    state.push(Val::Bool(ranged));
    Ok(1)
}

#[cfg(not(feature = "client-wrath"))]
pub fn unit_has_relic_slot(state: &mut LuaState) -> LuaResult<u32> {
    let unit = String::from_stack(state, 1)
        .map_err(|_| usage_error(state, 1, "Usage: local result = UnitHasRelicSlot(unit)"))?;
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

pub fn get_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.hit_modifier)
}

#[cfg(modern_retail_api)]
pub fn unit_uses_ammo(state: &mut LuaState) -> LuaResult<u32> {
    let value =
        rilua::table_security::unwrap_secret(state, crate::lua_bridge::stack_val(state, 1))?;
    let token = match value {
        Val::Num(number) => number.to_string(),
        Val::Str(_) => crate::lua_api::methods::val_to_string(state, value)
            .ok_or_else(|| usage_error(state, 1, "Usage: local result = UnitUsesAmmo(unit)"))?,
        _ => {
            return Err(usage_error(
                state,
                1,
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
pub fn get_offhand_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.offhand_hit_modifier)
}

pub fn get_spell_hit_modifier(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.spell_hit_modifier)
}

pub fn get_expertise(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat_triple(state, |stats| stats.expertise)
}

pub fn get_expertise_percent(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat_triple(state, |stats| stats.expertise_percent)
}

pub fn get_mod_resilience_damage_reduction(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.mod_resilience_damage_reduction)
}

pub fn get_pvp_power_damage(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.pvp_power_damage)
}

pub fn get_pvp_power_healing(state: &mut LuaState) -> LuaResult<u32> {
    push_player_stat(state, |stats| stats.pvp_power_healing)
}

pub fn get_mastery_effect(state: &mut LuaState) -> LuaResult<u32> {
    let mastery = borrow_state(state)?.player.rating_percent(Rating::Mastery);
    // INFERRED from the existing linear 8 + rating-percentage model.
    // Native specialization-specific coefficients are not known.
    let bonus_coefficient = 1.0;
    push_stat_number(state, 8.0 + mastery * bonus_coefficient)?;
    push_stat_number(state, bonus_coefficient)?;
    Ok(2)
}

/// The stock character window adds this to `GetCombatRatingBonus` of the same index.
pub fn get_versatility_bonus(state: &mut LuaState) -> LuaResult<u32> {
    let rating = rating_at(i32::from_stack(state, 1)?);
    let bonus = {
        let sim = borrow_state(state)?;
        rating.map_or(0.0, |rating| sim.player.versatility_bonus(rating))
    };
    push_stat_number(state, bonus)?;
    Ok(1)
}

pub fn get_speed(state: &mut LuaState) -> LuaResult<u32> {
    push_rating_percent(state, Some(Rating::Speed))
}

pub fn get_lifesteal(state: &mut LuaState) -> LuaResult<u32> {
    push_rating_percent(state, Some(Rating::Lifesteal))
}

pub fn get_avoidance(state: &mut LuaState) -> LuaResult<u32> {
    push_rating_percent(state, Some(Rating::Avoidance))
}

/// INFERRED: resilience reduces critical damage by 33% at most.
/// `PaperDollFrame_SetResilience` is the only caller.
#[cfg(feature = "client-wrath")]
pub fn get_max_combat_rating_bonus(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(33.0));
    Ok(1)
}
