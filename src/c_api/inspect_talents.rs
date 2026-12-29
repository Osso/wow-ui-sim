//! Read-only loadouts: the host-supplied one of an inspected unit and the one of `ViewLoadout`.
use crate::client_profile::ACTIVE;
use crate::lua_api::globals::hero_talents::class_tree_for_spec;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::globals::unit_misc::existing_guid_for_unit;
#[cfg(feature = "retail-12-1-5")]
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_api::methods::{create_string_static, create_table, table_set};
use crate::lua_api::talent_state::TalentLoadoutState;
#[cfg(feature = "retail-12-1-5")]
use crate::{
    lua_bridge::FromStack,
    traits::{TRAIT_ENTRY_DB, TRAIT_NODE_DB},
};
#[cfg(feature = "retail-12-1-5")]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// Retail TraitConstantsDocumentation.lua:321.
const INSPECT_CONFIG: i32 = -1;
// Retail ClassTalentImportExport.lua:256 reads and fills it.
#[cfg(feature = "retail-12-1-5")]
const VIEW_CONFIG: i32 = -3;

#[cfg(feature = "retail-12-1-5")]
#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
struct Purchase {
    #[serde(rename = "entryID")]
    entry_id: u32,
    rank: u32,
}

/// The configs whose info comes from [`config_info`].
pub(crate) fn is_read_only_config(config: i32) -> bool {
    #[cfg(feature = "retail-12-1-5")]
    if config == VIEW_CONFIG {
        return true;
    }
    is_inspect_config(config)
}

pub(crate) fn is_inspect_config(config: i32) -> bool {
    ACTIVE.uses_retail_model() && config == INSPECT_CONFIG
}

#[cfg(feature = "retail-12-1-5")]
pub(crate) fn loadout_for_config(
    sim: &crate::lua_api::SimState,
    config: i32,
) -> Option<&TalentLoadoutState> {
    if config == VIEW_CONFIG {
        return Some(&sim.talents.view_loadout);
    }
    is_inspect_config(config).then_some(&sim.scenario_observations.inspect_talent_loadout)
}

#[cfg(not(feature = "retail-12-1-5"))]
pub(crate) fn loadout_for_config(
    _sim: &crate::lua_api::SimState,
    _config: i32,
) -> Option<&TalentLoadoutState> {
    None
}

pub(crate) fn config_info(state: &mut LuaState, config: i32, spec: Option<u32>) -> LuaResult<u32> {
    // Retail SharedTraitsDocumentation.lua:201 and 940–951; the original
    // SharedTalentFrame.lua:1310–1324 reads the first tree ID.
    let tree = spec.and_then(class_tree_for_spec);
    let Some(tree_id) = tree else { return Ok(0) };
    let info = create_table(state);
    let tree_ids = create_table(state);
    super::helpers::set_table_array(state, tree_ids, 1, Val::Num(tree_id.into()));
    const COMBAT_CONFIG: f64 = 1.0; // TraitConstantsDocumentation.lua:118.
    let name = create_string_static(state, "");
    table_set(state, info, "ID", Val::Num(config.into()));
    table_set(state, info, "id", Val::Num(config.into()));
    table_set(state, info, "type", Val::Num(COMBAT_CONFIG));
    table_set(state, info, "name", name);
    table_set(state, info, "treeIDs", tree_ids);
    state.push(info);
    Ok(1)
}

pub(crate) fn inspected_spec(sim: &crate::lua_api::SimState) -> Option<u32> {
    sim.inspect_specialization_cache
        .as_ref()
        .map(|(_, spec)| *spec)
}

#[cfg(feature = "retail-12-1-5")]
pub(super) fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let unit = Option::<String>::from_stack(state, 1)?;
    let spec = Option::<u32>::from_stack(state, 2)?;
    let json = Option::<String>::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let (identity, loadout) = match (unit, spec, json) {
        (None, None, None) => (None, TalentLoadoutState::default()),
        (Some(unit), Some(spec_id), json) => {
            let guid = existing_guid_for_unit(&sim, &unit)
                .ok_or_else(|| runtime_error("No inspect unit identity"))?;
            let tree = class_tree_for_spec(spec_id)
                .ok_or_else(|| runtime_error("No class talent tree for inspect specialization"))?;
            (Some((guid, spec_id)), parse_loadout(tree, json.as_deref())?)
        }
        _ => {
            return Err(runtime_error(
                "Expected inspect unit and specialization, or nil",
            ));
        }
    };
    sim.inspect_specialization_cache = identity;
    sim.scenario_observations.inspect_talent_loadout = loadout;
    Ok(0)
}

#[cfg(feature = "retail-12-1-5")]
fn parse_loadout(tree: u32, json: Option<&str>) -> LuaResult<TalentLoadoutState> {
    let mut state = TalentLoadoutState::default();
    let Some(json) = json else { return Ok(state) };
    let nodes = serde_json::from_str::<std::collections::BTreeMap<u32, Purchase>>(json)
        .map_err(|error| runtime_error(format!("Invalid inspect loadout: {error}")))?;
    for (id, purchase) in nodes {
        if !valid_purchase(tree, id, &purchase) {
            return Err(runtime_error(format!(
                "Invalid inspect purchase at node {id}"
            )));
        }
        state.node_ranks.insert(id, purchase.rank);
        state.node_selections.insert(id, purchase.entry_id);
    }
    Ok(state)
}

#[cfg(feature = "retail-12-1-5")]
fn valid_purchase(tree: u32, id: u32, purchase: &Purchase) -> bool {
    let Some(tree) = crate::traits::TRAIT_TREE_DB.get(&tree) else {
        return false;
    };
    let Some(node) = TRAIT_NODE_DB.get(&id) else {
        return false;
    };
    let Some(entry) = TRAIT_ENTRY_DB.get(&purchase.entry_id) else {
        return false;
    };
    tree.node_ids.contains(&id)
        && node.entry_ids.contains(&purchase.entry_id)
        && (1..=entry.max_ranks).contains(&purchase.rank)
}
