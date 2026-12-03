//! Retail saved combat loadouts. R88h154 bounds the local reply model.
use super::MAX_COMBAT_TRAIT_CONFIGS;
use crate::lua_api::globals::hero_talents::class_tree_for_spec;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_get, table_set_static,
};
use crate::lua_api::talent_state::{TalentLoadoutState, TalentState, seeded_class_talent_configs};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[derive(Default)]
pub(crate) struct SavedLoadouts {
    rows: BTreeMap<i32, SavedLoadout>,
    pending_reply: Option<i32>,
}

struct SavedLoadout {
    name: String,
    spec_id: u32,
}

impl SavedLoadouts {
    pub(crate) fn ids_for_spec(&self, spec_id: u32) -> impl Iterator<Item = i32> + '_ {
        self.rows.iter().filter_map(move |(&id, row)| {
            (row.spec_id == spec_id && Some(id) != self.pending_reply).then_some(id)
        })
    }

    pub(crate) fn spec_for_id(&self, id: i32) -> Option<u32> {
        self.rows.get(&id).map(|row| row.spec_id)
    }
}

pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // ClassTalentsDocumentation.lua:238–249,287–300.
    table_set_rust_fn_static(state, ns, "RequestNewConfig", request_new_config)?;
    // Retail ClassTalentsDocumentation.lua:207–224.
    table_set_rust_fn_static(state, ns, "ImportLoadout", import_loadout)?;
    table_set_rust_fn_static(state, ns, "IsConfigPopulated", is_config_populated)
}

fn request_new_config(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let accepted = stage_new_loadout(&mut borrow_state_mut(state)?.talents, name).is_some();
    state.push(Val::Bool(accepted));
    Ok(1)
}

fn stage_new_loadout(talents: &mut TalentState, name: String) -> Option<i32> {
    let working = talents
        .working_loadout_state(talents.active_config_id)?
        .clone();
    stage_loadout(talents, name, working)
}

fn stage_loadout(
    talents: &mut TalentState,
    name: String,
    working: TalentLoadoutState,
) -> Option<i32> {
    if name.trim().is_empty() || talents.saved_loadouts.pending_reply.is_some() {
        return None;
    }
    if talents.config_states.len() >= MAX_COMBAT_TRAIT_CONFIGS {
        return None;
    }
    let id = allocate_loadout_id(talents)?;
    let spec_id = talents.active_spec_id;
    talents.config_states.insert(id, working.clone());
    talents.committed_config_states.insert(id, working);
    talents
        .saved_loadouts
        .rows
        .insert(id, SavedLoadout { name, spec_id });
    talents.saved_loadouts.pending_reply = Some(id);
    Some(id)
}

fn allocate_loadout_id(talents: &TalentState) -> Option<i32> {
    let reserved = [65, 66, 70]
        .into_iter()
        .flat_map(seeded_class_talent_configs)
        .map(|config| config.id);
    talents
        .config_states
        .keys()
        .copied()
        .chain(reserved)
        .max()?
        .checked_add(1)
}

fn is_config_populated(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let populated = borrow_state(state)?
        .talents
        .committed_loadout_state(id)
        .is_some();
    state.push(Val::Bool(populated));
    Ok(1)
}

pub(crate) fn publish_created_loadout(state: &mut LuaState) -> LuaResult<()> {
    let pending = borrow_state_mut(state)?
        .talents
        .saved_loadouts
        .pending_reply
        .take();
    if let Some(id) = pending
        && let Some(info) = saved_config_info(state, id)?
    {
        dispatch_event_now(state, "TRAIT_CONFIG_CREATED", &[info])?;
    }
    Ok(())
}

pub(crate) fn saved_config_info(state: &mut LuaState, id: i32) -> LuaResult<Option<Val>> {
    let fields = {
        let sim = borrow_state(state)?;
        let saved = &sim.talents.saved_loadouts;
        saved
            .rows
            .get(&id)
            .filter(|_| saved.pending_reply != Some(id))
            .map(|row| (row.name.clone(), row.spec_id))
    };
    let Some((label, spec_id)) = fields else {
        return Ok(None);
    };
    let info = create_table(state);
    let tree_ids = create_table(state);
    if let Some(tree_id) = class_tree_for_spec(spec_id) {
        crate::c_api::helpers::set_table_array(state, tree_ids, 1, Val::Num(tree_id.into()));
    }
    let name = create_string(state, &label);
    // TraitConstantsDocumentation.lua:118; SharedTraitsDocumentation.lua:940–951.
    const COMBAT_CONFIG: f64 = 1.0;
    table_set_static(state, info, "ID", Val::Num(id.into()));
    table_set_static(state, info, "id", Val::Num(id.into()));
    table_set_static(state, info, "type", Val::Num(COMBAT_CONFIG));
    table_set_static(state, info, "name", name);
    table_set_static(state, info, "treeIDs", tree_ids);
    table_set_static(state, info, "usesSharedActionBars", Val::Bool(true));
    Ok(Some(info))
}

// INFERRED: the original Lua decoder supplies the selected node entries; use
// the existing config-created response and saved-loadout lifecycle.
fn import_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let source = i32::from_stack(state, 1)?;
    let entries = decode_entries(state)?;
    let name = String::from_stack(state, 3)?;
    let accepted = {
        let mut sim = borrow_state_mut(state)?;
        source == sim.talents.active_config_id
            && stage_loadout(&mut sim.talents, name, entries).is_some()
    };
    let message = if accepted {
        ""
    } else {
        "Unable to import loadout"
    };
    let error = create_string(state, message);
    state.push(Val::Bool(accepted));
    state.push(error);
    Ok(2)
}

fn decode_entries(state: &mut LuaState) -> LuaResult<TalentLoadoutState> {
    let Val::Table(list) = stack_val(state, 2) else {
        return Err(rilua::runtime_error("import entries require a table"));
    };
    let table = state
        .gc
        .tables
        .get(list)
        .ok_or_else(|| rilua::runtime_error("invalid import entries"))?;
    let rows: Vec<_> = (1..=table.len(&state.gc.string_arena))
        .map(|index| table.get_int(index as i64))
        .collect();
    let mut loadout = TalentLoadoutState::default();
    for row in rows {
        add_import_entry(state, row, &mut loadout)?;
    }
    Ok(loadout)
}

fn entry_number(state: &mut LuaState, row: Val, key: &str) -> LuaResult<u32> {
    match table_get(state, row, key) {
        Val::Num(n) if n >= 0.0 && n <= u32::MAX as f64 && n.fract() == 0.0 => Ok(n as u32),
        _ => Err(rilua::runtime_error(format!("invalid import entry {key}"))),
    }
}

fn add_import_entry(
    state: &mut LuaState,
    row: Val,
    loadout: &mut TalentLoadoutState,
) -> LuaResult<()> {
    let id = entry_number(state, row, "nodeID")?;
    let ranks = entry_number(state, row, "ranksPurchased")?;
    let granted = entry_number(state, row, "ranksGranted")?;
    let entry = entry_number(state, row, "selectionEntryID")?;
    // Granted ranks are part of the trait catalog, not spent currency.
    if ranks > 0 {
        let total = loadout.node_ranks.entry(id).or_default();
        *total = total
            .checked_add(ranks)
            .ok_or_else(|| rilua::runtime_error("import rank overflow"))?;
    }
    if ranks > 0 || granted > 0 {
        loadout.node_selections.insert(id, entry);
    }
    Ok(())
}
