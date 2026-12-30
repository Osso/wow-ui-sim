//! The enemies of a mission.

use crate::c_api::c_garrison_followers::abilities::{ability_table, mechanic};
use crate::c_api::c_garrison_followers::model::ability;
use crate::c_api::garrison_catalogue;
use crate::c_api::helpers::{allocate_lua_value_from_json, set_table_array};
use crate::lua_api::methods::{create_table, table_set_static};
use rilua::Val;
use rilua::vm::state::LuaState;
use serde_json::json;
use sim_data::garrison_missions::{Encounter, IdList, Mechanic};
use std::collections::BTreeMap;

/// The mission flag of an elite mission (answer 523-B, INFERRED from the rows).
const ELITE_MISSION: u32 = 0x2;

/// An enemy group of a mission.
#[derive(Clone, Copy)]
pub(in crate::c_api) struct EncounterOf {
    pub board_index: i32,
    pub row: &'static Encounter,
}

/// INFERRED: a set stands for its first member. The server picks one, and the rows give no rule.
pub(in crate::c_api) fn encounters(mission_id: u32) -> Vec<EncounterOf> {
    let Some(rows) = garrison_catalogue::missions() else {
        return Vec::new();
    };
    let links = rows.mission_encounters.iter();
    let mut links: Vec<_> = links.filter(|link| link.mission_id == mission_id).collect();
    links.sort_by_key(|link| link.order);
    let found = links.into_iter().filter_map(|link| {
        let id = match link.encounter_id {
            0 => first_of(&rows.encounter_sets, link.encounter_set_id)?,
            id => id,
        };
        let row = rows.encounters.get(&id)?;
        Some(EncounterOf {
            board_index: link.board_index,
            row,
        })
    });
    found.collect()
}

fn first_of(sets: &BTreeMap<u32, IdList>, id: u32) -> Option<u32> {
    sets.get(&id)?.ids.first().copied()
}

impl EncounterOf {
    pub fn mechanics(self) -> impl Iterator<Item = &'static Mechanic> {
        let rows = garrison_catalogue::missions();
        rows.into_iter().flat_map(move |rows| {
            let sets = self.row.mechanic_sets.iter();
            let from_sets = sets.filter_map(|id| first_of(&rows.mechanic_sets, *id));
            let given = self.row.mechanics.iter().copied();
            given
                .chain(from_sets)
                .filter_map(|id| rows.mechanics.get(&id))
        })
    }
}

/// The `GarrisonEnemyEncounterInfo` tables of a mission. The rows name no display, and the
/// combat numbers of covenant enemies are not modeled: these fields are zero.
pub(in crate::c_api) fn encounter_list(state: &mut LuaState, mission_id: u32) -> Val {
    let rows = garrison_catalogue::missions();
    let mission = rows.and_then(|rows| rows.missions.get(&mission_id));
    let is_elite = mission.is_some_and(|row| row.flags & ELITE_MISSION != 0);
    let list = create_table(state);
    for (index, encounter) in encounters(mission_id).into_iter().enumerate() {
        let table = encounter_table(state, encounter, is_elite);
        set_table_array(state, list, index as i64 + 1, table);
    }
    list
}

fn encounter_table(state: &mut LuaState, encounter: EncounterOf, is_elite: bool) -> Val {
    let row = encounter.row;
    let info = json!({
        "name": row.name, "displayID": 0, "portraitFileDataID": row.portrait,
        "textureKit": row.texture_kit, "scale": row.scale, "height": row.height,
        "autoCombatSpells": [], "role": 0, "health": 0, "maxHealth": 0, "attack": 0,
        "boardIndex": encounter.board_index, "isElite": is_elite,
    });
    let table = allocate_lua_value_from_json(state, &info);
    let mechanics = create_table(state);
    for (index, mechanic) in encounter.mechanics().enumerate() {
        let mechanic = mechanic_table(state, mechanic);
        set_table_array(state, mechanics, index as i64 + 1, mechanic);
    }
    table_set_static(state, table, "mechanics", mechanics);
    table
}

fn mechanic_table(state: &mut LuaState, of: &Mechanic) -> Val {
    let kind = mechanic(of.mechanic_type);
    let info = json!({
        "mechanicTypeID": of.mechanic_type,
        "icon": kind.map_or(0, |kind| kind.icon),
        "name": kind.map_or("", |kind| &kind.name),
        "description": kind.map_or("", |kind| &kind.description),
        "factor": of.factor,
    });
    let table = allocate_lua_value_from_json(state, &info);
    if let Some(ability) = ability(of.ability_id) {
        let ability = ability_table(state, of.ability_id, ability);
        table_set_static(state, table, "ability", ability);
    }
    table
}
