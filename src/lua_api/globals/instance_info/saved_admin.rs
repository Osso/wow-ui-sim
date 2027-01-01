//! `A_Admin.SetSavedInstances`: the saved dungeon and raid locks that the server would send.
//! Contract: `docs/admin-api/raid-locks.md`.

use crate::lua_api::globals::real::admin_fields as fields;
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::state::{SavedInstanceEncounter, SavedInstanceRow, SavedWorldBoss};
use crate::lua_bridge::{TableBuilder, stack_val};
use rilua::{LuaResult, Val, runtime_error, vm::state::LuaState};

const API: &str = "A_Admin.SetSavedInstances";

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetSavedInstances", set_saved_instances)
}

/// Replaces both lists. `UPDATE_INSTANCE_INFO` follows at the next timer tick, as for a reply.
fn set_saved_instances(state: &mut LuaState) -> LuaResult<u32> {
    let info @ Val::Table(_) = stack_val(state, 1) else {
        return Err(runtime_error(format!("{API} expects a table")));
    };
    let instances = fields::table_array(state, info, API, "instances")?
        .into_iter()
        .map(|row| read_instance(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    let bosses = fields::table_array(state, info, API, "worldBosses")?
        .into_iter()
        .map(|row| read_world_boss(state, row))
        .collect::<LuaResult<Vec<_>>>()?;
    let mut sim = borrow_state_mut(state)?;
    sim.world.saved_instances = instances;
    sim.world.saved_world_bosses = bosses;
    sim.pending_raid_info_replies.push_back(());
    Ok(0)
}

fn read_instance(state: &mut LuaState, row: Val) -> LuaResult<SavedInstanceRow> {
    let is_raid = fields::boolean(state, row, API, "isRaid")?;
    let encounters = fields::table_array(state, row, API, "encounters")?
        .into_iter()
        .map(|encounter| read_encounter(state, encounter))
        .collect::<LuaResult<Vec<_>>>()?;
    Ok(SavedInstanceRow {
        name: fields::string(state, row, API, "name")?,
        instance_id: fields::unsigned(state, row, API, "instanceID")? as i32,
        reset_offset: fields::unsigned(state, row, API, "reset")? as i32,
        difficulty: fields::unsigned(state, row, API, "difficultyID")? as i32,
        locked: fields::boolean(state, row, API, "locked")?,
        extended: fields::boolean(state, row, API, "extended")?,
        extension_policy: !fields::boolean(state, row, API, "extendDisabled")?,
        map_id: fields::unsigned(state, row, API, "mapID")? as i32,
        map_type: if is_raid { 2 } else { 1 },
        difficulty_size: fields::unsigned(state, row, API, "maxPlayers")?,
        link: fields::optional_string(state, row, API, "link")?.unwrap_or_default(),
        encounters,
        ..SavedInstanceRow::default()
    })
}

fn read_encounter(state: &mut LuaState, row: Val) -> LuaResult<SavedInstanceEncounter> {
    Ok(SavedInstanceEncounter {
        boss_name: fields::string(state, row, API, "name")?,
        texture: fields::unsigned(state, row, API, "texture")? as i32,
        defeated: fields::boolean(state, row, API, "isKilled")?,
    })
}

fn read_world_boss(state: &mut LuaState, row: Val) -> LuaResult<SavedWorldBoss> {
    Ok(SavedWorldBoss {
        name: fields::string(state, row, API, "name")?,
        boss_id: fields::unsigned(state, row, API, "id")?,
        reset_offset: fields::unsigned(state, row, API, "reset")? as i32,
    })
}
