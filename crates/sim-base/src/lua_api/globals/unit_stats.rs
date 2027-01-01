use crate::lua_api::game_data::PartyMember;
use crate::lua_api::globals::group_queries::visible_party_member;
use crate::lua_api::globals::unit_api::canonical_unit;
use crate::lua_api::state::{PlayerState, SimState};
use sim_input::TargetInfo;
#[cfg(not(modern_retail_api))]
pub mod weapon_skill;

/// Snapshot of the stats we expose for a unit. Every field is derivable
/// from `PlayerState` / `TargetInfo` / `PartyMember`; callers pick out
/// whichever subset each global needs.
#[derive(Clone, Copy)]
pub struct UnitStats {
    pub level: i32,
    pub health_max: i32,
    pub armor: i32,
    pub attack_power: i32,
    pub crit_rating: i32,
    pub haste_rating: i32,
    pub strength: f64,
    pub agility: f64,
    pub stamina: f64,
    pub intellect: f64,
    pub attack_speed: f64,
    pub offhand_attack_speed: Option<f64>,
    pub reaction: i32,
    pub xp: i64,
    pub xp_max: i64,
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
pub const SYNTHETIC_ATTACK_SPEED: f64 = 2.0;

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
pub fn pet_stats(sim: &SimState) -> UnitStats {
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

pub fn lookup_unit_stats(sim: &SimState, unit: &str) -> UnitStats {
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

/// The simulator's `UnitReaction` value for `unit`.
pub fn unit_reaction_in_state(sim: &SimState, unit: &str) -> i32 {
    lookup_unit_stats(sim, unit).reaction
}

/// Powers that a unit has next to its main power.
pub fn is_secondary_power_type(power_type: i32) -> bool {
    match power_type {
        // Burning Embers, Demonic Fury, Balance, Shadow Orbs.
        14 | 15 | 26 | 28 => cfg!(feature = "client-mists"),
        // 19 = Essence (Evoker; Enum.PowerType.Essence, base maximum 5).
        4..=9 | 11..=13 | 16..=19 => true,
        _ => false,
    }
}
