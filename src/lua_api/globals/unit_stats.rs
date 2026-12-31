//! Unit-stat probe globals.
//!
//! Implements modeled combat-stat probes:
//!
//! - `UnitArmor`, `UnitAttackBothHands` (Classic clients), `UnitAttackPower`,
//!   `UnitCriticalStrike`, `UnitDamage`,
//!   `UnitDefense` (Classic clients), `UnitDefenseSkill` (PTR, Forever), `UnitDodge`, `UnitParry`, `UnitSpellHaste`, `UnitStat`,
//!   `UnitResistance`, `UnitRangedAttackPower`, `UnitRangedCriticalStrike`,
//!   `UnitRangedDamage`, `UnitReaction`, `UnitXP`, `UnitXPMax`.
//! - `ResistancePercent` (all clients except Wrath).
//!
//! Health/power maxima are registered with the shared unit-vitals queries.
//!
//! Stats come from one of three sources depending on the unit token:
//!
//! - `"player"` / `"pet"`: `SimState.player.stats` + level + equipped
//!   item-level, wrapped into a `UnitStats` snapshot.
//! - `"target"` / `"focus"` / `"mouseover"`: the corresponding
//!   `SimState.current_target` / `focus_target` / `mouseover_target`
//!   entry, with stats derived from level (no stat model on
//!   `TargetInfo`).
//! - `"party1"`..`"party4"`: `PartyMember` entries, stats derived from
//!   level.
//!
//! Units the sim doesn't model return zero-valued stats (the retail
//! convention when `UnitExists(unit)` is false).

use crate::c_api::c_secrets::push_stat_number;
use crate::lua_api::game_data::PartyMember;
use crate::lua_api::globals::group_queries::visible_party_member;
use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::methods::{borrow_state, val_to_string};
use crate::lua_api::state::{PlayerState, SimState};
use crate::lua_bridge::stack_val;
use crate::weapon_damage::{
    MAIN_HAND_SLOT, NO_DAMAGE, OFF_HAND_SLOT, RANGED_SLOT, WeaponDamage, player_damage,
};
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};
use sim_input::TargetInfo;

#[cfg(ptr_forever_api)]
mod defense_skill;
#[cfg(any(modern_retail_api, classic_client_api))]
mod resistance_percent;
#[cfg(not(modern_retail_api))]
pub(crate) mod weapon_skill;

/// Snapshot of the stats we expose for a unit. Every field is derivable
/// from `PlayerState` / `TargetInfo` / `PartyMember`; callers pick out
/// whichever subset each global needs.
#[derive(Clone, Copy)]
struct UnitStats {
    level: i32,
    health_max: i32,
    armor: i32,
    attack_power: i32,
    crit_rating: i32,
    haste_rating: i32,
    strength: f64,
    agility: f64,
    stamina: f64,
    intellect: f64,
    attack_speed: f64,
    offhand_attack_speed: Option<f64>,
    reaction: i32,
    xp: i64,
    xp_max: i64,
}

/// The Default impl is the "unit doesn't exist" fallback: zero for
/// numerics, friendly (5) for reaction. Retail returns 0 from stat
/// probes when the unit token is unknown.
impl Default for UnitStats {
    fn default() -> Self {
        Self {
            level: 0,
            health_max: 0,
            armor: 0,
            attack_power: 0,
            crit_rating: 0,
            haste_rating: 0,
            strength: 0.0,
            agility: 0.0,
            stamina: 0.0,
            intellect: 0.0,
            attack_speed: 0.0,
            offhand_attack_speed: None,
            reaction: 4, // neutral
            xp: 0,
            xp_max: 0,
        }
    }
}

/// Main-hand swing time for units with no stat model of their own.
const SYNTHETIC_ATTACK_SPEED: f64 = 2.0;

fn player_stats(player: &PlayerState) -> UnitStats {
    let ap = crate::player_power::attack_power(player);
    UnitStats {
        level: player.level,
        health_max: player.health_max,
        armor: player.stats.armor,
        attack_power: ap as i32,
        crit_rating: player.stats.crit_rating,
        haste_rating: player.stats.haste_rating,
        strength: player.stats.strength,
        agility: player.stats.agility,
        stamina: player.stats.stamina,
        intellect: player.stats.intellect,
        attack_speed: player.stats.attack_speed,
        offhand_attack_speed: player.stats.offhand_attack_speed,
        reaction: 5, // friendly to self
        xp: player.xp,
        xp_max: player.xp_max,
    }
}

/// The stats of the player at the level that `UnitLevel("pet")` returns.
fn pet_stats(sim: &SimState) -> UnitStats {
    let stats = player_stats(&sim.player);
    let level = sim.pet.vitals.as_ref().map_or(stats.level, |pet| pet.level);
    UnitStats { level, ..stats }
}

fn target_stats(target: &TargetInfo) -> UnitStats {
    let level_f = target.level.max(1) as f64;
    let ap = level_f * 80.0;
    UnitStats {
        level: target.level,
        health_max: target.health_max,
        armor: (level_f * 150.0) as i32,
        attack_power: ap as i32,
        crit_rating: (level_f * 4.0) as i32,
        haste_rating: (level_f * 3.0) as i32,
        strength: level_f * 8.0,
        agility: level_f * 8.0,
        stamina: level_f * 15.0,
        intellect: level_f * 8.0,
        attack_speed: SYNTHETIC_ATTACK_SPEED,
        offhand_attack_speed: None,
        reaction: target.reaction,
        xp: 0,
        xp_max: 0,
    }
}

fn party_stats(member: &PartyMember) -> UnitStats {
    let level_f = member.level.max(1) as f64;
    let ap = level_f * 120.0;
    UnitStats {
        level: member.level,
        health_max: member.health_max,
        armor: (level_f * 180.0) as i32,
        attack_power: ap as i32,
        crit_rating: (level_f * 5.0) as i32,
        haste_rating: (level_f * 4.0) as i32,
        strength: level_f * 10.0,
        agility: level_f * 10.0,
        stamina: level_f * 20.0,
        intellect: level_f * 10.0,
        attack_speed: SYNTHETIC_ATTACK_SPEED,
        offhand_attack_speed: None,
        reaction: 5, // friendly
        xp: 0,
        xp_max: 0,
    }
}

fn lookup_unit_stats(sim: &SimState, unit: &str) -> UnitStats {
    match canonical_unit(sim, unit) {
        "player" => player_stats(&sim.player),
        "pet" => pet_stats(sim),
        "target" => sim
            .current_target
            .as_ref()
            .map(target_stats)
            .unwrap_or_default(),
        "focus" => sim
            .current_focus
            .as_ref()
            .map(target_stats)
            .unwrap_or_default(),
        other => visible_party_member(sim, other)
            .map(party_stats)
            .unwrap_or_default(),
    }
}

#[cfg(feature = "explicit-stat-inputs")]
fn unit_weapon_attack_power(state: &mut LuaState) -> LuaResult<u32> {
    // Decode only this documented AllowedWhenUntainted selector; preserve caller taint.
    let value = rilua::table_security::unwrap_secret(state, stack_val(state, 1))?;
    let unit = val_to_string(state, value).ok_or_else(|| {
        rilua::runtime_error("UnitWeaponAttackPower requires a UTF-8 UnitToken string")
    })?;
    let power = {
        let sim = borrow_state(state)?;
        super::unit_misc::existing_guid_for_unit(&sim, &unit)
            .and_then(|guid| sim.weapon_attack_power.get(&guid).copied())
            .unwrap_or_default()
    };
    for value in [power.main_hand, power.off_hand, power.ranged] {
        push_stat_number(state, value)?;
    }
    Ok(3)
}

fn unit_token_at(state: &LuaState, index: i32) -> String {
    val_to_string(state, stack_val(state, index)).unwrap_or_else(|| "player".to_string())
}

fn unit_token(state: &LuaState) -> String {
    unit_token_at(state, 1)
}

/// The simulator's `UnitReaction` value for `unit`.
pub(crate) fn unit_reaction_in_state(sim: &SimState, unit: &str) -> i32 {
    lookup_unit_stats(sim, unit).reaction
}

fn stats_for_unit(state: &LuaState, unit: &str) -> UnitStats {
    let sim = borrow_state(state).expect("sim state should exist");
    lookup_unit_stats(&sim, unit)
}

fn stats_for(state: &LuaState) -> UnitStats {
    let unit = unit_token(state);
    stats_for_unit(state, &unit)
}

fn stack_i32(state: &LuaState, index: i32) -> i32 {
    match stack_val(state, index) {
        Val::Num(n) => n as i32,
        _ => 0,
    }
}

fn stack_f64(state: &LuaState, index: i32) -> f64 {
    match stack_val(state, index) {
        Val::Num(n) => n,
        _ => 0.0,
    }
}

fn active_spec_primary_stat(state: &LuaState) -> Option<i32> {
    let (class_id, active_spec_index) = {
        let sim = borrow_state(state).ok()?;
        (
            sim.player.class_index.max(1) as u32,
            sim.player.active_spec_index.max(1),
        )
    };
    crate::specializations::specs_for_class(class_id)
        .nth((active_spec_index - 1) as usize)
        .map(|spec| spec.primary_stat as i32)
}

fn attack_power_for_stat_value(
    state: &LuaState,
    stat_index: i32,
    stat_value: f64,
) -> LuaResult<f64> {
    let value = stat_value.max(0.0);
    if cfg!(feature = "client-wowforever") {
        // Camelot's class records deliberately have no specialization primary stat.
        // Model Classic class-based melee AP rather than treating all classes as statless.
        let class = borrow_state(state)?.player.class_index;
        return Ok(match (class, stat_index) {
            (1 | 2 | 7 | 11, 1) => 2.0 * value,
            (3 | 4 | 5 | 8 | 9, 1) | (3 | 4, 2) => value,
            _ => 0.0,
        });
    }
    Ok(match active_spec_primary_stat(state) {
        Some(1) if stat_index == 1 => value, // strength specs
        Some(2) if stat_index == 2 => value, // agility specs
        // No current sim spec maps spell power back into attack power.
        Some(4) if stat_index == 4 => 0.0,
        // Fallback when spec metadata is unavailable.
        None if matches!(stat_index, 1 | 2) => value,
        _ => 0.0,
    })
}

fn has_ap_effects_spell_power_model(state: &LuaState) -> bool {
    matches!(active_spec_primary_stat(state), Some(1 | 2))
}

fn has_sp_effects_attack_power_model(_state: &LuaState) -> bool {
    false
}

fn baseline_hp_per_stamina(level: i32) -> f64 {
    let level = level.max(1) as f64;
    2.5 + level * 0.05
}

fn unit_hp_per_stamina_value(stats: UnitStats) -> f64 {
    if stats.stamina <= 0.0 {
        return 0.0;
    }
    let nominal = baseline_hp_per_stamina(stats.level);
    #[cfg(feature = "client-wowforever")]
    return fit_camelot_stamina_to_health(stats, nominal);
    #[cfg(not(feature = "client-wowforever"))]
    nominal
}

#[cfg(feature = "client-wowforever")]
fn fit_camelot_stamina_to_health(stats: UnitStats, nominal: f64) -> f64 {
    // Camelot PaperDollFrameConstants.lua:24 and PaperDollFrameStats.lua:287–291.
    const STAMINA_AT_ONE_HP: f64 = 20.0;
    let excess = stats.stamina - STAMINA_AT_ONE_HP;
    if excess <= 0.0 {
        return nominal;
    }
    // INFERRED (R88h145): supplied max health is authoritative. Keep the
    // nominal estimate only as far as the modeled health pool supports it.
    let available = (f64::from(stats.health_max) - STAMINA_AT_ONE_HP).max(0.0);
    nominal.min(available / excess)
}

fn unit_max_health_modifier_value(stats: UnitStats) -> f64 {
    if stats.stamina <= 0.0 {
        return 1.0;
    }
    let base_health = stats.stamina * unit_hp_per_stamina_value(stats);
    if base_health <= 0.0 {
        return 1.0;
    }
    (stats.health_max as f64 / base_health).max(0.0)
}

pub(crate) fn secondary_power_max(power_type: i32) -> i32 {
    use crate::client_profile::{ACTIVE, ClientProfile};
    match power_type {
        // `MAX_COMBO_POINTS = 5` (Classic/TargetFrame.lua:1, Wrath TargetFrame.lua:1);
        // `ComboFrame.xml` has five points.
        4 if matches!(
            ACTIVE,
            ClientProfile::Wrath
                | ClientProfile::Mists
                | ClientProfile::Era
                | ClientProfile::Anniversary
        ) =>
        {
            5
        }
        4 => 7,
        5 => 6,
        9 => 5,
        // `PowerType` of Mists 5.5.4. The embers are parts: ten make one ember.
        14 => 40,
        15 => 1000,
        26 => 100,
        28 => 3,
        16 => 4,
        _ => 5,
    }
}

/// Powers that a unit has next to its main power.
pub(crate) fn is_secondary_power_type(power_type: i32) -> bool {
    match power_type {
        // Burning Embers, Demonic Fury, Balance, Shadow Orbs.
        14 | 15 | 26 | 28 => cfg!(feature = "client-mists"),
        // 19 = Essence (Evoker; Enum.PowerType.Essence, base maximum 5).
        4..=9 | 11..=13 | 16..=19 => true,
        _ => false,
    }
}

// ── Stat probes ──────────────────────────────────────────────────────────────

/// `UnitArmor(unit)` — retail: `(base, effectiveArmor, armor, posBuff, negBuff)`.
/// We model armor as a single value and report it as base/effective/total,
/// with zero buffs.
fn unit_armor(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    push_stat_number(state, stats.armor as f64)?;
    push_stat_number(state, stats.armor as f64)?;
    push_stat_number(state, stats.armor as f64)?;
    push_stat_number(state, 0.0)?;
    push_stat_number(state, 0.0)?;
    Ok(5)
}

/// `UnitAttackPower(unit)` — retail: `(base, posBuff, negBuff)`.
fn unit_attack_power(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    push_stat_number(state, stats.attack_power as f64)?;
    push_stat_number(state, 0.0)?;
    push_stat_number(state, 0.0)?;
    Ok(3)
}

/// `UnitRangedAttackPower(unit)` — same retail shape as `UnitAttackPower`.
fn unit_ranged_attack_power(state: &mut LuaState) -> LuaResult<u32> {
    unit_attack_power(state)
}

/// `UnitCriticalStrike(unit)` — retail returns a single percent-chance
/// number. Approximates crit % from the rating.
fn unit_critical_strike(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    state.push(Val::Num(rating_to_percent(stats.crit_rating)));
    Ok(1)
}

/// `UnitRangedCriticalStrike(unit)` — alias for melee crit in this sim.
fn unit_ranged_critical_strike(state: &mut LuaState) -> LuaResult<u32> {
    unit_critical_strike(state)
}

/// `UnitSpellHaste(unit)` — retail returns a percent-chance number from
/// the player's haste rating.
fn unit_spell_haste(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    push_stat_number(state, rating_to_percent(stats.haste_rating))?;
    Ok(1)
}

/// The damage of the unit with the weapon in the slot. The pet has the damage of the player, but no off
/// hand. The values of the other units are invented from their level.
fn weapon_damage_of_unit(state: &LuaState, slot: i32) -> LuaResult<WeaponDamage> {
    let unit = unit_token(state);
    let sim = borrow_state(state)?;
    let (level, low, high) = match canonical_unit(&sim, &unit) {
        "player" => return Ok(player_damage(&sim, slot)),
        "pet" if slot != OFF_HAND_SLOT => return Ok(player_damage(&sim, slot)),
        "target" => (
            sim.current_target.as_ref().map(|unit| unit.level),
            20.0,
            35.0,
        ),
        "focus" => (
            sim.current_focus.as_ref().map(|unit| unit.level),
            20.0,
            35.0,
        ),
        other => (
            visible_party_member(&sim, other).map(|unit| unit.level),
            25.0,
            45.0,
        ),
    };
    let level = level.filter(|_| slot != OFF_HAND_SLOT);
    Ok(level.map_or(NO_DAMAGE, |level| {
        let level = f64::from(level.max(1));
        WeaponDamage {
            minimum: level * low,
            maximum: level * high,
            delay: SYNTHETIC_ATTACK_SPEED,
        }
    }))
}

/// `UnitDamage(unit)`: `(minDamage, maxDamage, minOffHandDamage, maxOffHandDamage, physicalBonusPos,
/// physicalBonusNeg, percent)`. The bonuses are zero in this sim.
fn unit_damage(state: &mut LuaState) -> LuaResult<u32> {
    let main = weapon_damage_of_unit(state, MAIN_HAND_SLOT)?;
    let off = weapon_damage_of_unit(state, OFF_HAND_SLOT)?;
    for value in [
        main.minimum,
        main.maximum,
        off.minimum,
        off.maximum,
        0.0,
        0.0,
        1.0,
    ] {
        push_stat_number(state, value)?;
    }
    Ok(7)
}

/// `UnitRangedDamage(unit)`: `(speed, minDamage, maxDamage, bonusPos, bonusNeg, percent)`.
fn unit_ranged_damage(state: &mut LuaState) -> LuaResult<u32> {
    let ranged = weapon_damage_of_unit(state, RANGED_SLOT)?;
    for value in [ranged.delay, ranged.minimum, ranged.maximum, 0.0, 0.0, 1.0] {
        push_stat_number(state, value)?;
    }
    Ok(6)
}

/// `UnitAttackSpeed(unit)` — `(mainHandSpeed, offHandSpeed)`.
fn unit_attack_speed(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    push_stat_number(state, stats.attack_speed)?;
    match stats.offhand_attack_speed {
        Some(speed) => push_stat_number(state, speed)?,
        None => state.push(Val::Nil),
    }
    Ok(2)
}

/// `UnitRangedAttack(unit)` — `(baseSkill, modifier)`.
fn unit_ranged_attack(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    state.push(Val::Num((stats.level * 5).max(0) as f64));
    state.push(Val::Num(0.0));
    Ok(2)
}

/// `UnitDodge(unit)` — retail returns a percent-chance number.
fn unit_dodge(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    state.push(Val::Num(base_avoidance_percent(stats.agility)));
    Ok(1)
}

/// `UnitParry(unit)` — retail returns a percent-chance number.
fn unit_parry(state: &mut LuaState) -> LuaResult<u32> {
    let unit = unit_token_at(state, 1);
    let chance = if canonical_unit(&*borrow_state(state)?, &unit) == "player" {
        borrow_state(state)?.player.stats.parry_chance
    } else {
        base_avoidance_percent(stats_for_unit(state, &unit).strength)
    };
    state.push(Val::Num(chance));
    Ok(1)
}

/// `UnitReaction(unit, otherUnit)` — retail returns 1-8 reaction. We
/// always compare relative to the player, so `otherUnit` is informational
/// only (sim has no per-pair reaction table).
fn unit_reaction(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    state.push(Val::Num(stats.reaction as f64));
    Ok(1)
}

/// `UnitXP(unit)` — player-only in retail; returns 0 for other units.
fn unit_xp(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    state.push(Val::Num(stats.xp as f64));
    Ok(1)
}

/// `UnitXPMax(unit)` — player-only in retail; returns 0 for other units.
fn unit_xp_max(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    state.push(Val::Num(stats.xp_max as f64));
    Ok(1)
}

/// `UnitStat(unit, statIndex)` — retail: `(stat, base, positive, negative)`.
/// `statIndex` 1 = Strength, 2 = Agility, 3 = Stamina, 4 = Intellect,
/// 5 = Spirit (player state of Forever and Wrath only; zero in other profiles).
fn unit_stat(state: &mut LuaState) -> LuaResult<u32> {
    let stat_index = match stack_val(state, 2) {
        Val::Num(n) => n as i32,
        _ => 0,
    };
    let stats = stats_for(state);
    let value = match stat_index {
        1 => stats.strength,
        2 => stats.agility,
        3 => stats.stamina,
        4 => stats.intellect,
        #[cfg(any(feature = "client-wowforever", feature = "client-wrath"))]
        5 if canonical_unit(&*borrow_state(state)?, &unit_token(state)) == "player" => {
            borrow_state(state)?.player.stats.spirit
        }
        _ => 0.0,
    };
    push_stat_number(state, value)?;
    push_stat_number(state, value)?;
    push_stat_number(state, 0.0)?;
    push_stat_number(state, 0.0)?;
    Ok(4)
}

/// `UnitResistance(unit, resistanceIndex)` — retail: `(base, resistance,
/// positive, negative)`. The sim doesn't model resistances; always 0.
fn unit_resistance(state: &mut LuaState) -> LuaResult<u32> {
    let _ = state;
    for _ in 0..4 {
        state.push(Val::Num(0.0));
    }
    Ok(4)
}

// ── PaperDoll stat helpers ───────────────────────────────────────────────────

/// `GetAttackPowerForStat(statIndex, value)` — helper used by Blizzard's
/// PaperDoll tooltip generation.
fn get_attack_power_for_stat(state: &mut LuaState) -> LuaResult<u32> {
    let stat_index = stack_i32(state, 1);
    let stat_value = stack_f64(state, 2);
    let attack_power = attack_power_for_stat_value(state, stat_index, stat_value)?;
    push_stat_number(state, attack_power)?;
    Ok(1)
}

/// `GetDodgeChanceFromAttribute()` — attribute-only dodge contribution.
fn get_dodge_chance_from_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    push_stat_number(state, (stats.agility / 100.0).max(0.0))?;
    Ok(1)
}

/// `GetParryChanceFromAttribute()` — attribute-only parry contribution.
fn get_parry_chance_from_attribute(state: &mut LuaState) -> LuaResult<u32> {
    let chance = borrow_state(state)?
        .player
        .stats
        .parry_chance_from_attribute;
    push_stat_number(state, chance)?;
    Ok(1)
}

/// Forever: a supplied dodge chance (ui63) replaces the agility-derived
/// value; absent input keeps the derived producer on every profile.
#[cfg(feature = "client-wowforever")]
fn get_dodge_chance(state: &mut LuaState) -> LuaResult<u32> {
    let supplied = borrow_state(state)?.player.stats.dodge_chance;
    let chance = match supplied {
        Some(value) => value,
        None => base_avoidance_percent(stats_for(state).agility),
    };
    push_stat_number(state, chance)?;
    Ok(1)
}

#[cfg(not(feature = "client-wowforever"))]
fn get_dodge_chance(state: &mut LuaState) -> LuaResult<u32> {
    let stats = stats_for(state);
    push_stat_number(state, base_avoidance_percent(stats.agility))?;
    Ok(1)
}

fn get_parry_chance(state: &mut LuaState) -> LuaResult<u32> {
    let chance = borrow_state(state)?.player.stats.parry_chance;
    push_stat_number(state, chance)?;
    Ok(1)
}

fn get_block_chance(state: &mut LuaState) -> LuaResult<u32> {
    let block_chance = borrow_state(state)?.player.stats.block_chance;
    push_stat_number(state, block_chance)?;
    Ok(1)
}

fn get_shield_block(state: &mut LuaState) -> LuaResult<u32> {
    let shield_block = borrow_state(state)?.player.stats.shield_block;
    push_stat_number(state, shield_block)?;
    Ok(1)
}

/// `UnitHPPerStamina(unit)` — fixed multiplier used by PaperDoll stamina text.
fn unit_hp_per_stamina(state: &mut LuaState) -> LuaResult<u32> {
    let unit = unit_token_at(state, 1);
    let stats = stats_for_unit(state, &unit);
    state.push(Val::Num(unit_hp_per_stamina_value(stats)));
    Ok(1)
}

/// `GetUnitMaxHealthModifier(unit)` — percentage multiplier over the level-
/// scaled stamina baseline used by `UnitHPPerStamina`.
fn get_unit_max_health_modifier(state: &mut LuaState) -> LuaResult<u32> {
    let unit = unit_token_at(state, 1);
    let stats = stats_for_unit(state, &unit);
    state.push(Val::Num(unit_max_health_modifier_value(stats)));
    Ok(1)
}

/// `GetUnitTotalModifiedMaxHealthPercent(unit)` — percent change from the
/// unmodified max-health baseline. The current stat model has no bonus max
/// health modifiers, so the seeded default is 0.
fn get_unit_total_modified_max_health_percent(state: &mut LuaState) -> LuaResult<u32> {
    let _ = unit_token_at(state, 1);
    state.push(Val::Num(0.0));
    Ok(1)
}

/// `HasAPEffectsSpellPower()` and `HasSPEffectsAttackPower()` return class/spec
/// crossover flags in retail. The simulator currently models no crossover.
fn has_ap_effects_spell_power(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(has_ap_effects_spell_power_model(state)));
    Ok(1)
}

fn has_sp_effects_attack_power(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(has_sp_effects_attack_power_model(state)));
    Ok(1)
}

// ── Helpers ──────────────────────────────────────────────────────────────────

/// Approximate rating-to-percent conversion used by the sim's stat
/// model. Retail uses per-expansion divisors; 180 is an acceptable
/// middle-ground for The War Within crit/haste without hard-coding a
/// DR curve.
fn rating_to_percent(rating: i32) -> f64 {
    (rating as f64) / 180.0
}

fn base_avoidance_percent(primary_stat: f64) -> f64 {
    5.0 + primary_stat / 100.0
}

fn register_paperdoll_helpers(lua: &mut rilua::Lua) -> crate::Result<()> {
    LuaApiMut::register_function(lua, "GetAttackPowerForStat", get_attack_power_for_stat)?;
    LuaApiMut::register_function(
        lua,
        "GetDodgeChanceFromAttribute",
        get_dodge_chance_from_attribute,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetParryChanceFromAttribute",
        get_parry_chance_from_attribute,
    )?;
    LuaApiMut::register_function(lua, "GetDodgeChance", get_dodge_chance)?;
    LuaApiMut::register_function(lua, "GetParryChance", get_parry_chance)?;
    LuaApiMut::register_function(lua, "GetBlockChance", get_block_chance)?;
    LuaApiMut::register_function(lua, "GetShieldBlock", get_shield_block)?;
    LuaApiMut::register_function(lua, "UnitHPPerStamina", unit_hp_per_stamina)?;
    LuaApiMut::register_function(
        lua,
        "GetUnitMaxHealthModifier",
        get_unit_max_health_modifier,
    )?;
    LuaApiMut::register_function(
        lua,
        "GetUnitTotalModifiedMaxHealthPercent",
        get_unit_total_modified_max_health_percent,
    )?;
    LuaApiMut::register_function(lua, "HasAPEffectsSpellPower", has_ap_effects_spell_power)?;
    LuaApiMut::register_function(lua, "HasSPEffectsAttackPower", has_sp_effects_attack_power)?;
    Ok(())
}

const UNIT_STAT_GLOBALS: &[(&str, RustFn)] = &[
    ("UnitArmor", unit_armor),
    ("UnitAttackPower", unit_attack_power),
    ("UnitRangedAttackPower", unit_ranged_attack_power),
    ("UnitCriticalStrike", unit_critical_strike),
    ("UnitRangedCriticalStrike", unit_ranged_critical_strike),
    ("UnitSpellHaste", unit_spell_haste),
    ("UnitDamage", unit_damage),
    ("UnitRangedDamage", unit_ranged_damage),
    #[cfg(not(modern_retail_api))]
    ("UnitAttackBothHands", weapon_skill::unit_attack_both_hands),
    ("UnitAttackSpeed", unit_attack_speed),
    ("UnitRangedAttack", unit_ranged_attack),
    #[cfg(not(modern_retail_api))]
    ("UnitDefense", weapon_skill::unit_defense),
    #[cfg(ptr_forever_api)]
    ("UnitDefenseSkill", defense_skill::unit_defense_skill),
    ("UnitDodge", unit_dodge),
    ("UnitParry", unit_parry),
    ("UnitReaction", unit_reaction),
    ("UnitXP", unit_xp),
    ("UnitXPMax", unit_xp_max),
    ("UnitStat", unit_stat),
    ("UnitResistance", unit_resistance),
    #[cfg(any(modern_retail_api, classic_client_api))]
    ("ResistancePercent", resistance_percent::resistance_percent),
];

pub fn register_all(lua: &mut rilua::Lua) -> crate::Result<()> {
    #[cfg(feature = "explicit-stat-inputs")]
    LuaApiMut::register_function(lua, "UnitWeaponAttackPower", unit_weapon_attack_power)?;
    for &(name, function) in UNIT_STAT_GLOBALS {
        LuaApiMut::register_function(lua, name, function)?;
    }
    register_paperdoll_helpers(lua)?;
    Ok(())
}
