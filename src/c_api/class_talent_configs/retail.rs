//! Saved combat loadouts (Retail and Forever). R88h154 bounds the local reply model.
use super::MAX_COMBAT_TRAIT_CONFIGS;
#[cfg(feature = "retail-12-1-5")]
use crate::c_api::helpers::bad_argument;
#[cfg(feature = "retail-12-1-5")]
use crate::c_api::number_argument::{
    NumberKind, checked_number, passed_arguments, read_usage_number,
};
use crate::lua_api::globals::hero_talents::class_tree_for_spec;
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::methods::table_get;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_api::talent_state::{TalentLoadoutState, TalentState, highest_seeded_config_id};
#[cfg(feature = "retail-12-1-5")]
use crate::lua_bridge::stack_val;
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use std::collections::BTreeMap;

#[cfg(feature = "retail-12-1-5")]
const IMPORT_USAGE: &str = "Usage: local success, importError = C_ClassTalents.ImportLoadout(configID, entries, name [, importString])";

/// Where a function has its `ImportLoadoutEntryInfo` list, for the texts of its errors.
#[cfg(feature = "retail-12-1-5")]
struct EntryList {
    argument: i32,
    method: &'static str,
    usage: &'static str,
}

#[cfg(feature = "retail-12-1-5")]
const IMPORT_ENTRIES: EntryList = EntryList {
    argument: 2,
    method: "ImportLoadout",
    usage: IMPORT_USAGE,
};

#[cfg(feature = "retail-12-1-5")]
const VIEW_ENTRIES: EntryList = EntryList {
    argument: 1,
    method: "ViewLoadout",
    usage: "Usage: local success = C_ClassTalents.ViewLoadout(entries [, importString])",
};

/// One `ImportLoadoutEntryInfo`; the client reads signed numbers.
#[cfg(feature = "retail-12-1-5")]
struct ImportEntry {
    node_id: i32,
    ranks_granted: i32,
    ranks_purchased: i32,
    selection_entry_id: i32,
}

#[derive(Default)]
pub(crate) struct SavedLoadouts {
    rows: BTreeMap<i32, SavedLoadout>,
    pending_reply: Option<i32>,
}

struct SavedLoadout {
    name: String,
    spec_id: u32,
    uses_shared_action_bars: bool,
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

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn register(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // ClassTalentsDocumentation.lua:238–249,287–300.
    table_set_rust_fn_static(state, ns, "RequestNewConfig", request_new_config)?;
    // Retail ClassTalentsDocumentation.lua:207–224.
    table_set_rust_fn_static(state, ns, "ImportLoadout", import_loadout)?;
    table_set_rust_fn_static(state, ns, "ViewLoadout", view_loadout)?;
    table_set_rust_fn_static(state, ns, "IsConfigPopulated", is_config_populated)?;
    table_set_rust_fn_static(state, ns, "DeleteConfig", delete_config)?;
    table_set_rust_fn_static(state, ns, "RenameConfig", rename_config)?;
    table_set_rust_fn_static(state, ns, "SetUsesSharedActionBars", set_shared_action_bars)
}

#[cfg(feature = "client-wowforever")]
pub(crate) fn register_forever(state: &mut LuaState, ns: GcRef<Table>) -> LuaResult<()> {
    // Forever ClassTalentsDocumentation.lua:237–250,287–300.
    table_set_rust_fn_static(state, ns, "RequestNewConfig", request_new_config)?;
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
    talents.saved_loadouts.rows.insert(
        id,
        SavedLoadout {
            name,
            spec_id,
            uses_shared_action_bars: true,
        },
    );
    talents.saved_loadouts.pending_reply = Some(id);
    Some(id)
}

fn allocate_loadout_id(talents: &TalentState) -> Option<i32> {
    let saved_ids = talents.saved_loadouts.rows.keys().copied();
    talents
        .config_states
        .keys()
        .copied()
        .chain([highest_seeded_config_id()])
        .chain(saved_ids)
        .max()?
        .checked_add(1)
}

// INFERRED: a staged request is not populated until its created reply is
// published; a known config with committed state is populated.
fn is_config_populated(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let populated = {
        let sim = borrow_state(state)?;
        let talents = &sim.talents;
        let pending = talents.saved_loadouts.pending_reply == Some(id);
        !pending && talents.committed_loadout_state(id).is_some()
    };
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

fn saved_tree_id(state: &LuaState, spec_id: u32, config_id: i32) -> Option<u32> {
    if cfg!(feature = "client-wowforever") {
        // Forever legacy trees are keyed by config ID; a saved row copies
        // the active config's tree (traits.rs trait_tree_id_for_config).
        let active_config_id = borrow_state(state).ok()?.talents.active_config_id;
        let _ = (spec_id, config_id);
        return crate::lua_api::globals::missing_surface::traits::trait_tree_id_for_saved(
            state,
            active_config_id,
        );
    }
    class_tree_for_spec(spec_id)
}

// INFERRED: edit the published saved record and refresh the original menu.
#[cfg(feature = "retail-12-1-5")]
fn rename_config(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let name = String::from_stack(state, 2)?;
    let changed = !name.trim().is_empty() && edit_saved_loadout(state, id, |row| row.name = name)?;
    state.push(Val::Bool(changed));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn set_shared_action_bars(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let shared = bool::from_stack(state, 2)?;
    edit_saved_loadout(state, id, |row| row.uses_shared_action_bars = shared)?;
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn edit_saved_loadout(
    state: &mut LuaState,
    id: i32,
    edit: impl FnOnce(&mut SavedLoadout),
) -> LuaResult<bool> {
    {
        let mut sim = borrow_state_mut(state)?;
        let saved = &mut sim.talents.saved_loadouts;
        if saved.pending_reply == Some(id) {
            return Ok(false);
        }
        let Some(row) = saved.rows.get_mut(&id) else {
            return Ok(false);
        };
        edit(row);
    }
    dispatch_event_now(state, "TRAIT_CONFIG_LIST_UPDATED", &[])?;
    Ok(true)
}

#[cfg(feature = "retail-12-1-5")]
fn delete_config(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let removed = {
        let mut sim = borrow_state_mut(state)?;
        // The fallback to the base loadout can take a talent spell.
        sim.usability_watch.mark_dirty();
        remove_saved_loadout(&mut sim.talents, id)
    };
    if removed {
        dispatch_event_now(state, "TRAIT_CONFIG_DELETED", &[Val::Num(id.into())])?;
    }
    state.push(Val::Bool(removed));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn remove_saved_loadout(talents: &mut TalentState, id: i32) -> bool {
    let saved = &mut talents.saved_loadouts;
    if saved.pending_reply == Some(id) {
        return false;
    }
    let Some(row) = saved.rows.remove(&id) else {
        return false;
    };
    if talents.active_config_id == id {
        // ClassTalentsFrame:OnTraitConfigDeleted falls back to the base spec.
        if let Some(base) =
            crate::lua_api::talent_state::default_class_talent_config_id(row.spec_id)
        {
            talents.switch_to_loadout(row.spec_id, base);
        }
    }
    talents
        .last_selected_config_id_by_spec_id
        .retain(|_, selected| *selected != id);
    talents.config_states.remove(&id);
    talents.committed_config_states.remove(&id);
    true
}

pub(crate) fn saved_config_info(state: &mut LuaState, id: i32) -> LuaResult<Option<Val>> {
    let fields = {
        let sim = borrow_state(state)?;
        let saved = &sim.talents.saved_loadouts;
        saved
            .rows
            .get(&id)
            .filter(|_| saved.pending_reply != Some(id))
            .map(|row| (row.name.clone(), row.spec_id, row.uses_shared_action_bars))
    };
    let Some((label, spec_id, shared)) = fields else {
        return Ok(None);
    };
    let info = create_table(state);
    let tree_ids = create_table(state);
    if let Some(tree_id) = saved_tree_id(state, spec_id, id) {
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
    table_set_static(state, info, "usesSharedActionBars", Val::Bool(shared));
    Ok(Some(info))
}

// INFERRED: the original Lua decoder supplies the selected node entries; use
// the existing config-created response and saved-loadout lifecycle.
#[cfg(feature = "retail-12-1-5")]
fn import_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let source = read_usage_number(state, 1, NumberKind::Int32, IMPORT_USAGE)?.trunc() as i32;
    let entries = decode_entries(state, &IMPORT_ENTRIES)?;
    let name = String::from_stack(state, 3)?;
    let accepted = {
        let mut sim = borrow_state_mut(state)?;
        source == sim.talents.active_config_id
            && loadout_of(&entries)
                .and_then(|loadout| stage_loadout(&mut sim.talents, name, loadout))
                .is_some()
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

/// VERIFIED (clean-room 508-B): a local operation on the view config with a boolean result.
/// INFERRED: false without `InitializeViewLoadout`. UNKNOWN: an event, so none is sent.
#[cfg(feature = "retail-12-1-5")]
fn view_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let entries = decode_entries(state, &VIEW_ENTRIES)?;
    let loadout = loadout_of(&entries);
    let shown = {
        let talents = &mut borrow_state_mut(state)?.talents;
        match loadout.filter(|_| talents.view_spec_id.is_some()) {
            Some(loadout) => {
                talents.view_loadout = loadout;
                true
            }
            None => false,
        }
    };
    state.push(Val::Bool(shown));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn decode_entries(state: &mut LuaState, source: &EntryList) -> LuaResult<Vec<ImportEntry>> {
    let passed = passed_arguments(state);
    let Val::Table(list) = stack_val(state, source.argument) else {
        return Err(bad_argument(source.argument, source.method, source.usage));
    };
    let table = state
        .gc
        .tables
        .get(list)
        .ok_or_else(|| rilua::runtime_error("invalid import entries"))?;
    let rows: Vec<_> = (1..=table.len(&state.gc.string_arena))
        .map(|index| table.get_int(index as i64))
        .collect();
    rows.into_iter()
        .map(|row| read_import_entry(state, row, passed, source))
        .collect()
}

/// The argument number of an error is the stack position in the client: an entry is after the
/// `passed` arguments and its field after the entry (answer 350).
#[cfg(feature = "retail-12-1-5")]
fn read_import_entry(
    state: &mut LuaState,
    row: Val,
    passed: i32,
    source: &EntryList,
) -> LuaResult<ImportEntry> {
    if !matches!(row, Val::Table(_)) {
        return Err(bad_argument(passed + 1, source.method, source.usage));
    }
    let mut field = |name: &str| {
        let value = table_get(state, row, name);
        checked_number(state, value, NumberKind::Int32, source.usage)
            .map(|number| number.trunc() as i32)
            .map_err(|reason| {
                let reason = format!("Current Field: [{name}], {reason}");
                bad_argument(passed + 2, source.method, &reason)
            })
    };
    Ok(ImportEntry {
        node_id: field("nodeID")?,
        ranks_granted: field("ranksGranted")?,
        ranks_purchased: field("ranksPurchased")?,
        selection_entry_id: field("selectionEntryID")?,
    })
}

/// INFERRED: an entry with a negative number belongs to no loadout.
#[cfg(feature = "retail-12-1-5")]
fn loadout_of(entries: &[ImportEntry]) -> Option<TalentLoadoutState> {
    let mut loadout = TalentLoadoutState::default();
    for entry in entries {
        let id = u32::try_from(entry.node_id).ok()?;
        let granted = u32::try_from(entry.ranks_granted).ok()?;
        let ranks = u32::try_from(entry.ranks_purchased).ok()?;
        let selection = u32::try_from(entry.selection_entry_id).ok()?;
        // Granted ranks are part of the trait catalog, not spent currency.
        if ranks > 0 {
            let total = loadout.node_ranks.entry(id).or_default();
            *total = total.checked_add(ranks)?;
        }
        if ranks > 0 || granted > 0 {
            loadout.node_selections.insert(id, selection);
        }
    }
    Some(loadout)
}
