//! The trait configs of the player and `C_Traits.GetConfigInfo` (clean room answer 514).
use super::*;
use crate::c_api::c_trait_system::system_id;
use crate::lua_api::state::SimState;
use crate::lua_bridge::FromStack;
pub(super) use sim_base::lua_api::globals::missing_surface::traits::configs::GENERIC_CONFIG_ID;
pub(super) use sim_base::lua_api::globals::missing_surface::traits::configs::VIEW_CONFIG_ID;

/// `Enum.TraitConfigType`.
pub(crate) const COMBAT: i32 = 1;
const PROFESSION: i32 = 2;
const GENERIC: i32 = 3;
pub(super) const GENERIC_TRAIT_TREE_ID: u32 = 672;

/// The five fields of a config record; native has no other key.
pub(crate) struct ConfigInfo<'a> {
    pub(crate) id: i32,
    pub(crate) kind: i32,
    pub(crate) name: &'a str,
    pub(crate) tree_ids: Vec<u32>,
    pub(crate) uses_shared_action_bars: bool,
}

pub(crate) fn config_info_table(state: &mut LuaState, config: ConfigInfo<'_>) -> Val {
    const HASH_FIELDS: usize = 5;
    let info = create_table_with_capacity(state, HASH_FIELDS);
    table_set(state, info, "ID", Val::Num(config.id.into()));
    table_set(state, info, "type", Val::Num(config.kind.into()));
    let name = create_string(state, config.name);
    table_set(state, info, "name", name);
    let tree_ids = push_u32_array(state, config.tree_ids);
    table_set(state, info, "treeIDs", tree_ids);
    let shared = Val::Bool(config.uses_shared_action_bars);
    table_set(state, info, "usesSharedActionBars", shared);
    info
}

/// An unknown config gives no value.
pub(super) fn get_config_info(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    if inspect_talents::is_inspect_config(id) {
        return inspect_talents::config_info(state, id);
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if let Some(info) = crate::c_api::class_talent_configs::saved_config_info(state, id)? {
        state.push(info);
        return Ok(1);
    }
    let Some(kind) = config_kind(&*borrow_state(state)?, id) else {
        return Ok(0);
    };
    let config = ConfigInfo {
        id,
        kind,
        name: config_name(id, kind),
        tree_ids: config_tree_ids(state, id, kind)?,
        uses_shared_action_bars: false,
    };
    let info = config_info_table(state, config);
    state.push(info);
    Ok(1)
}

/// UNKNOWN: the stored name of a config that is no combat config. It is empty here.
fn config_name(id: i32, kind: i32) -> &'static str {
    match id {
        101 => "Holy Mythic+",
        102 => "Holy Raid",
        201 => "Protection Raid",
        202 => "Protection Mythic+",
        301 => "Retribution Raid",
        302 => "Retribution Mythic+",
        _ if kind == COMBAT && id != VIEW_CONFIG_ID => "Default Loadout",
        _ => "",
    }
}

fn config_tree_ids(state: &LuaState, id: i32, kind: i32) -> LuaResult<Vec<u32>> {
    if kind != PROFESSION {
        return Ok(trait_tree_id_for_config(state, id).into_iter().collect());
    }
    let sim = borrow_state(state)?;
    let mut lines = sim.profession_spec_inputs.skill_lines.iter();
    let line = lines.find(|line| line.config_id == id);
    Ok(line.map_or_else(Vec::new, |line| line.spec_tab_ids.clone()))
}

fn config_kind(sim: &SimState, id: i32) -> Option<i32> {
    if generic_config_ids(sim).any(|config| config == id) {
        Some(GENERIC)
    } else if profession_config_ids(sim).contains(&id) {
        Some(PROFESSION)
    } else {
        is_combat_config(sim, id).then_some(COMBAT)
    }
}

/// The view config is a record only after `InitializeViewLoadout`.
fn is_combat_config(sim: &SimState, id: i32) -> bool {
    if id == VIEW_CONFIG_ID {
        return sim.talents.view_spec_id.is_some();
    }
    talent_state::seeded_config_spec_id(id).is_some() || is_loaded_combat_config(sim, id)
}

/// The active config, or the config of a talent group on Forever.
pub(super) fn is_loaded_combat_config(sim: &SimState, id: i32) -> bool {
    let mut groups = sim.talents.forever.loaded_configs.iter();
    sim.talents.is_active_config(id) || groups.any(|row| row.is_combat && row.id == id)
}

/// The skyriding tree has no system on Forever, so its config does not exist there.
/// The companion config exists only with a Delves companion, whose tree it has.
/// INFERRED (R88h96): the config of a Forever legacy tree has the number of its tree.
fn generic_config_ids(sim: &SimState) -> impl Iterator<Item = i32> {
    let legacy_trees = crate::c_api::forever_talents::LEGACY_TREES;
    let legacy = legacy_trees.into_iter().filter(|&tree| legacy_tree(tree));
    let skyriding = system_id(GENERIC_TRAIT_TREE_ID).map(|_| GENERIC_CONFIG_ID);
    let delves = current_companion_id(sim).and_then(companion);
    skyriding
        .into_iter()
        .chain(delves.map(|_| DELVES_COMPANION_CONFIG_ID))
        .chain(legacy.map(|tree| tree as i32))
}

/// Native maps the tree to its system and takes the first Generic config of that system. The three
/// Forever legacy trees share system 45; each has its own config here, so this looks for the config
/// of the tree itself. UNKNOWN: how many legacy configs a Forever player has. A class tree has no
/// Generic config.
fn config_id_for_tree_id(state: &LuaState, tree_id: u32) -> Option<i32> {
    let sim = borrow_state(state).ok()?;
    generic_config_ids(&sim).find(|&id| trait_tree_id_for_config(state, id) == Some(tree_id))
}

fn config_id_for_system_id(state: &LuaState, system: u32) -> Option<i32> {
    let sim = borrow_state(state).ok()?;
    generic_config_ids(&sim)
        .find(|&id| trait_tree_id_for_config(state, id).and_then(system_id) == Some(system))
}

/// INFERRED: no config gives no value.
fn push_config_id(state: &mut LuaState, config: Option<i32>) -> u32 {
    let Some(id) = config else { return 0 };
    state.push(Val::Num(id.into()));
    1
}

pub(super) fn get_config_id_by_system_id(state: &mut LuaState) -> LuaResult<u32> {
    let system = i32::from_stack(state, 1)?;
    let config = u32::try_from(system)
        .ok()
        .and_then(|system| config_id_for_system_id(state, system));
    Ok(push_config_id(state, config))
}

pub(super) fn get_config_id_by_tree_id(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = u32::from_stack(state, 1)?;
    let config = config_id_for_tree_id(state, tree_id);
    Ok(push_config_id(state, config))
}

/// INFERRED: the combat configs are those of the current specialization.
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
pub(super) fn get_configs_by_type(state: &mut LuaState) -> LuaResult<u32> {
    let configs = match i32::from_stack(state, 1)? {
        COMBAT => combat_config_ids(&*borrow_state(state)?),
        PROFESSION => profession_config_ids(&*borrow_state(state)?),
        GENERIC => generic_config_ids(&*borrow_state(state)?).collect(),
        _ => Vec::new(),
    };
    let configs = push_i32_array(state, configs);
    state.push(configs);
    Ok(1)
}

#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    feature = "client-mists"
))]
fn combat_config_ids(sim: &SimState) -> Vec<i32> {
    let talents = &sim.talents;
    std::iter::once(talents.active_config_id)
        .chain(loadout_ids(sim, talents.active_spec_id))
        .collect()
}

/// The seeded and the saved loadouts of a specialization, without the active config.
#[cfg(any(modern_retail_api, feature = "client-mists"))]
pub(super) fn loadout_ids(sim: &crate::lua_api::SimState, spec_id: u32) -> Vec<i32> {
    talent_state::seeded_loadout_ids(spec_id)
        .chain(saved_loadout_ids(sim, spec_id))
        .collect()
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn saved_loadout_ids(sim: &crate::lua_api::SimState, spec_id: u32) -> impl Iterator<Item = i32> {
    sim.talents.saved_loadouts.ids_for_spec(spec_id)
}

/// The other clients have no saved loadouts here.
#[cfg(all(
    any(modern_retail_api, feature = "client-mists"),
    not(any(feature = "retail-12-1-5", feature = "client-wowforever"))
))]
fn saved_loadout_ids(_sim: &crate::lua_api::SimState, _spec_id: u32) -> impl Iterator<Item = i32> {
    std::iter::empty()
}

fn profession_config_ids(sim: &SimState) -> Vec<i32> {
    let skill_lines = sim.profession_spec_inputs.skill_lines.iter();
    skill_lines
        .map(|line| line.config_id)
        .filter(|&config| config != 0)
        .collect()
}
