//! Spell-related globals: UnitHealth, UnitPower, UnitCastingInfo, CastSpellBy*.

use crate::lua_api::globals::group_queries::{unit_exists_in_state, visible_party_member};
use crate::lua_api::methods::borrow_state;
use rilua::vm::state::LuaState;

// ── Unit vitals ──────────────────────────────────────────────────────────────

#[derive(Clone)]
pub struct UnitVitals {
    pub health: i32,
    pub health_max: i32,
    pub power: i32,
    pub power_max: i32,
    pub power_type: i32,
    pub power_type_name: String,
    pub present: bool,
}

pub fn lookup_unit_vitals(state: &LuaState, unit: &str) -> UnitVitals {
    let sim = borrow_state(state).expect("sim state should exist");
    let unit = crate::lua_api::globals::unit_api::canonical_unit(&sim, unit);
    if unit == "pet"
        && let Some(vitals) = &sim.pet.vitals
    {
        return pet_vitals(vitals);
    }
    if matches!(unit, "player" | "self" | "pet" | "vehicle") {
        return player_vitals(&sim.player);
    }
    if let Some(member) = visible_party_member(&sim, unit) {
        return member_vitals(member);
    }
    if !unit_exists_in_state(&sim, unit) {
        return absent_vitals();
    }
    crate::lua_api::globals::targeting_verbs::resolve_unit_snapshot(&sim, unit)
        .as_ref()
        .map(target_vitals)
        .unwrap_or_else(absent_vitals)
}

/// Health and maximum health, as `UnitHealth` and `UnitHealthMax` give them, of a unit that exists.
pub fn unit_health_values(state: &LuaState, unit: &str) -> Option<(f64, f64)> {
    let vitals = lookup_unit_vitals(state, unit);
    vitals
        .present
        .then(|| (f64::from(vitals.health), f64::from(vitals.health_max)))
}

fn player_vitals(player: &crate::lua_api::state::PlayerState) -> UnitVitals {
    UnitVitals {
        health: player.health,
        health_max: player.health_max,
        power: player.power,
        power_max: player.power_max,
        power_type: player.power_type,
        power_type_name: power_type_name(player.power_type).to_string(),
        present: true,
    }
}

fn pet_vitals(pet: &crate::lua_api::state::PetVitals) -> UnitVitals {
    UnitVitals {
        health: pet.health,
        health_max: pet.health_max,
        power: pet.power,
        power_max: pet.power_max,
        power_type: pet.power_type,
        power_type_name: power_type_name(pet.power_type).to_string(),
        present: true,
    }
}

fn member_vitals(member: &crate::lua_api::game_data::PartyMember) -> UnitVitals {
    UnitVitals {
        health: member.health,
        health_max: member.health_max,
        power: member.power,
        power_max: member.power_max,
        power_type: member.power_type,
        power_type_name: member.power_type_name.clone(),
        present: true,
    }
}

fn target_vitals(target: &sim_input::TargetInfo) -> UnitVitals {
    UnitVitals {
        health: target.health,
        health_max: target.health_max,
        power: target.power,
        power_max: target.power_max,
        power_type: target.power_type,
        power_type_name: target.power_type_name.clone(),
        present: true,
    }
}

fn absent_vitals() -> UnitVitals {
    UnitVitals {
        health: 0,
        health_max: 0,
        power: 0,
        power_max: 0,
        power_type: 0,
        power_type_name: power_type_name(0).to_string(),
        present: false,
    }
}

pub(super) fn power_type_name(power_type: i32) -> &'static str {
    match power_type {
        0 => "MANA",
        1 => "RAGE",
        2 => "FOCUS",
        3 => "ENERGY",
        5 => "RUNES",
        6 => "RUNIC_POWER",
        7 => "SOUL_SHARDS",
        8 => "LUNAR_POWER",
        9 => "HOLY_POWER",
        11 => "MAELSTROM",
        13 => "INSANITY",
        17 => "FURY",
        18 => "PAIN",
        _ => "MANA",
    }
}

/// A cast of the player is public, except of a spell that the client flags always secret.
#[cfg(modern_retail_api)]
pub fn own_cast_is_secret(spell_id: u32) -> bool {
    use crate::c_api::c_secrets::{ALWAYS_SECRET, classify_cast_secrecy};
    classify_cast_secrecy(spell_id) == ALWAYS_SECRET
}

#[cfg(not(modern_retail_api))]
pub fn own_cast_is_secret(_spell_id: u32) -> bool {
    false
}
