//! Explicit DamageMeter inputs and independent out-of-combat query snapshots.
//! Combat publication is blocked until field-level secrecy has a modeled contract.

use crate::lua_bridge::FromStack;
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::HashMap;

/// Empty/disabled default and explicit type bindings are simulator inferences.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageMeterInput {
    /// A supplied answer. Without it the player condition of the client decides.
    pub available: Option<bool>,
    pub failure_reason: String,
    pub available_sessions: Vec<DamageMeterAvailableCombatSession>,
    /// DamageMeterSessionType numeric value -> explicitly supplied session ID.
    pub session_ids_by_type: HashMap<i32, i64>,
    /// (session ID, DamageMeterType numeric value) -> aggregate snapshot input.
    pub sessions: HashMap<(i64, i32), DamageMeterCombatSession>,
    pub source_details: HashMap<(i64, i32, DamageMeterSourceKey), DamageMeterCombatSessionSource>,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DamageMeterAvailableCombatSession {
    pub session_id: i64,
    pub name: String,
    pub duration_seconds: Option<f64>,
}

#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageMeterCombatSession {
    pub combat_sources: Vec<DamageMeterCombatSource>,
    pub max_amount: f64,
    pub total_amount: f64,
    pub duration_seconds: Option<f64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Hash)]
pub struct DamageMeterSourceKey {
    pub source_guid: Option<String>,
    pub source_creature_id: Option<i64>,
}

/// DamageMeterCombatSource: aggregate identity/metrics, never spell details.
#[derive(Clone, Debug, PartialEq)]
pub struct DamageMeterCombatSource {
    pub source_guid: Option<String>,
    pub source_creature_id: Option<i64>,
    /// ConditionalSecret in cached documentation; not inherently readable.
    pub name: String,
    pub class_filename: String,
    pub spec_icon_id: i64,
    pub total_amount: f64,
    pub amount_per_second: f64,
    pub is_local_player: bool,
    pub death_recap_id: i64,
    pub death_time_seconds: f64,
    pub classification: String,
    pub source_display_type: i32,
    pub faction_group: Option<String>,
}

/// DamageMeterCombatSessionSource: direct-detail result, not an aggregate row.
#[derive(Clone, Debug, Default, PartialEq)]
pub struct DamageMeterCombatSessionSource {
    pub combat_spells: Vec<DamageMeterCombatSpell>,
    pub max_amount: f64,
    pub total_amount: f64,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DamageMeterCombatSpell {
    pub spell_id: i64,
    pub total_amount: f64,
    pub amount_per_second: f64,
    pub creature_name: String,
    pub overkill_amount: f64,
    pub is_avoidable: bool,
    pub is_deadly: bool,
    // Documentation declares one structure, not a sequence of target rows.
    pub combat_spell_details: DamageMeterCombatSpellUnitDetails,
}

#[derive(Clone, Debug, PartialEq)]
pub struct DamageMeterCombatSpellUnitDetails {
    pub unit_name: String,
    pub unit_class_filename: String,
    pub classification: String,
    pub is_pet: bool,
    pub is_mob: bool,
    pub amount: f64,
    pub spec_icon_id: i64,
}

impl DamageMeterInput {
    pub fn bound_session_id(&self, session_type: i32) -> Option<i64> {
        self.session_ids_by_type.get(&session_type).copied()
    }

    pub fn find_source_details(
        &self,
        session_id: Option<i64>,
        meter: i32,
        selector: &DamageMeterSourceKey,
    ) -> Option<&DamageMeterCombatSessionSource> {
        let session_id = session_id?;
        if selector.source_guid.is_none() && selector.source_creature_id.is_none() {
            return None;
        }
        let mut matches = self.source_details.iter().filter(|((id, kind, key), _)| {
            *id == session_id && *kind == meter && selector.matches(key)
        });
        let (_, details) = matches.next()?;
        // Partial selectors must be unique; HashMap iteration never chooses a winner.
        if matches.next().is_some() {
            return None;
        }
        Some(details)
    }

    pub fn clear_sessions(&mut self) {
        self.available_sessions.clear();
        self.session_ids_by_type.clear();
        self.sessions.clear();
        self.source_details.clear();
    }
}

impl DamageMeterSourceKey {
    fn matches(&self, key: &Self) -> bool {
        let guid_matches = self.source_guid.is_none() || self.source_guid == key.source_guid;
        let creature_matches =
            self.source_creature_id.is_none() || self.source_creature_id == key.source_creature_id;
        guid_matches && creature_matches
    }

    pub fn from_arguments(state: &LuaState) -> LuaResult<Self> {
        Ok(Self {
            source_guid: Option::<String>::from_stack(state, 3)?,
            source_creature_id: Option::<i64>::from_stack(state, 4)?,
        })
    }
}
