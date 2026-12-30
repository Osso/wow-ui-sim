use super::*;
use crate::lua_bridge::FromStack;

fn current_spec_id(state: &LuaState) -> Option<u32> {
    let sim = borrow_state(state).ok()?;
    current_spec_id_from_sim(&sim)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn current_config_ids(state: &LuaState) -> Vec<i32> {
    current_spec_id(state)
        .map(|spec_id| talent_state::seeded_loadout_ids(spec_id).collect())
        .unwrap_or_default()
}

fn register_c_class_talents_hero_fns(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetHeroTalentSpecsForClassSpec",
        c_class_talents_get_hero_talent_specs_for_class_spec,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "GetActiveHeroTalentSpec",
        c_class_talents_get_active_hero_talent_spec,
    )?;
    Ok(())
}

const CLASS_TALENTS_CONFIG_METHODS: &[(&str, rilua::RustFn)] = &[
    (
        "GetConfigIDsBySpecID",
        c_class_talents_get_config_ids_by_spec_id,
    ),
    ("GetActiveConfigID", c_class_talents_get_active_config_id),
    (
        "GetLastSelectedSavedConfigID",
        c_class_talents_get_last_selected_saved_config_id,
    ),
    (
        "GetTraitTreeForSpec",
        c_class_talents_get_trait_tree_for_spec,
    ),
    (
        "UpdateLastSelectedSavedConfigID",
        c_class_talents_update_last_selected_saved_config_id,
    ),
    ("CanEditTalents", c_class_talents_can_edit_talents),
    ("CanChangeTalents", c_class_talents_can_change_talents),
    ("GetHasStarterBuild", c_class_talents_get_has_starter_build),
    (
        "IsStarterBuildActive",
        c_class_talents_is_starter_build_active,
    ),
    (
        "GetStarterBuildActive",
        c_class_talents_is_starter_build_active,
    ),
    (
        "SetStarterBuildActive",
        c_class_talents_set_starter_build_active,
    ),
    (
        "GetNextStarterBuildPurchase",
        c_class_talents_get_next_starter_build_purchase,
    ),
    (
        "HasUnspentTalentPoints",
        c_class_talents_has_unspent_talent_points,
    ),
    (
        "HasUnspentHeroTalentPoints",
        c_class_talents_has_unspent_hero_talent_points,
    ),
    (
        "InitializeViewLoadout",
        c_class_talents_initialize_view_loadout,
    ),
    ("LoadConfig", crate::c_api::class_talent_load::load_config),
];

fn register_c_class_talents_config_fns(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for &(name, func) in CLASS_TALENTS_CONFIG_METHODS {
        table_set_rust_fn_static(state, table_ref, name, func)?;
    }
    // Retail/Forever ClassTalentsDocumentation.lua:23–30.
    use crate::client_profile::ACTIVE;
    if ACTIVE.shares_retail_12_api() {
        table_set_rust_fn_static(
            state,
            table_ref,
            "CanCreateNewConfig",
            crate::c_api::class_talent_configs::can_create_new_config,
        )?;
    }
    Ok(())
}

fn register_c_class_talents_query_fns(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    register_c_class_talents_hero_fns(state, table_ref)?;
    register_c_class_talents_config_fns(state, table_ref)?;
    Ok(())
}

#[cfg(feature = "retail-12-0-5")]
fn register_c_class_talents_action_fns(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    crate::c_api::class_talent_commands::register(state, table_ref)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn register_c_class_talents_action_fns(
    state: &mut LuaState,
    table_ref: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(
        state,
        table_ref,
        "SwitchToLoadoutByName",
        c_class_talents_switch_to_loadout_by_name,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SwitchToLoadoutByIndex",
        c_class_talents_switch_to_loadout_by_index,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SwitchToSpecializationByName",
        c_class_talents_switch_to_specialization_by_name,
    )?;
    table_set_rust_fn_static(
        state,
        table_ref,
        "SwitchToSpecializationByIndex",
        c_class_talents_switch_to_specialization_by_index,
    )?;
    Ok(())
}

pub(super) fn register_c_class_talents(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_ClassTalents")?;
    register_c_class_talents_query_fns(state, table_ref)?;
    register_c_class_talents_action_fns(state, table_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::class_talent_commit::register(state, table_ref)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    crate::c_api::class_talent_save::register(state, table_ref)?;
    #[cfg(feature = "retail-12-1-5")]
    crate::c_api::class_talent_configs::register(state, table_ref)?;
    #[cfg(feature = "client-wowforever")]
    crate::c_api::class_talent_configs::register_forever(state, table_ref)?;
    Ok(())
}

fn c_class_talents_get_hero_talent_specs_for_class_spec(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = match (stack_val(state, 1), stack_val(state, 2)) {
        (_, Val::Num(value)) => value as u32,
        (Val::Num(value), Val::Nil) => talent_state::seeded_config_spec_id(value as i32)
            .or_else(|| current_spec_id(state))
            .unwrap_or(0),
        _ => current_spec_id(state).unwrap_or(0),
    };
    let Some((hero_trees, level)) = hero_talents::hero_trees_for_spec(spec_id) else {
        return Ok(0);
    };
    let hero_specs = push_u32_array(state, hero_trees);
    state.push(hero_specs);
    state.push(Val::Num(level.into()));
    Ok(2)
}

fn c_class_talents_get_active_hero_talent_spec(state: &mut LuaState) -> LuaResult<u32> {
    match borrow_state(state)
        .ok()
        .and_then(|sim| hero_talents::get_active_hero_subtree(&sim))
    {
        Some(subtree_id) => state.push(Val::Num(subtree_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_class_talents_initialize_view_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = u32::from_stack(state, 1)?;
    let _level = u32::from_stack(state, 2)?;
    borrow_state_mut(state)?
        .talents
        .initialize_view_loadout(spec_id);
    state.push(Val::Bool(true));
    Ok(1)
}

/// The seeded and the saved loadouts of a specialization, without the active config.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn loadout_ids(sim: &crate::lua_api::SimState, spec_id: u32) -> Vec<i32> {
    talent_state::seeded_loadout_ids(spec_id)
        .chain(sim.talents.saved_loadouts.ids_for_spec(spec_id))
        .collect()
}

fn c_class_talents_get_config_ids_by_spec_id(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = match Option::<u32>::from_stack(state, 1)? {
        Some(spec_id) => spec_id,
        None => player_spec_id(&*borrow_state(state)?).unwrap_or(0),
    };
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    let ids = loadout_ids(&*borrow_state(state)?, spec_id);
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    let ids: Vec<i32> = talent_state::seeded_loadout_ids(spec_id).collect();
    let config_ids = push_i32_array(state, ids);
    state.push(config_ids);
    Ok(1)
}

fn c_class_talents_get_active_config_id(state: &mut LuaState) -> LuaResult<u32> {
    let active_config_id = borrow_state(state)?.talents.active_config_id as f64;
    state.push(Val::Num(active_config_id));
    Ok(1)
}

fn c_class_talents_get_last_selected_saved_config_id(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = u32::from_stack(state, 1)?;
    let config_id = borrow_state(state)?
        .talents
        .last_selected_config_id_by_spec_id
        .get(&spec_id)
        .copied();
    state.push(config_id.map_or(Val::Nil, |id| Val::Num(id.into())));
    Ok(1)
}

fn c_class_talents_update_last_selected_saved_config_id(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = u32::from_stack(state, 1)?;
    let config_id = match stack_val(state, 2) {
        Val::Nil => None,
        Val::Num(value) => Some(value as i32),
        _ => None,
    };
    let mut sim = borrow_state_mut(state)?;
    match config_id {
        Some(config_id) => {
            sim.talents
                .last_selected_config_id_by_spec_id
                .insert(spec_id, config_id);
        }
        None => {
            sim.talents
                .last_selected_config_id_by_spec_id
                .remove(&spec_id);
        }
    }
    Ok(0)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn c_class_talents_switch_to_loadout_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let name = String::from_stack(state, 1)?;
    let config_id = current_config_ids(state)
        .into_iter()
        .find(|config_id| config_name(*config_id) == name);
    if let Some(config_id) = config_id
        && let Some(spec_id) = current_spec_id(state)
    {
        borrow_state_mut(state)?
            .talents
            .apply_loadout(spec_id, config_id);
    }
    Ok(0)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn c_class_talents_switch_to_loadout_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = i32::from_stack(state, 1)?.max(1) as usize - 1;
    let configs = current_config_ids(state);
    if let Some(config_id) = configs.get(index).copied()
        && let Some(spec_id) = current_spec_id(state)
    {
        borrow_state_mut(state)?
            .talents
            .apply_loadout(spec_id, config_id);
    }
    Ok(0)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn c_class_talents_switch_to_specialization_by_name(state: &mut LuaState) -> LuaResult<u32> {
    let spec_name = String::from_stack(state, 1)?;
    let class_id = borrow_state(state)?.player.class_index as u32;
    let Some(index) =
        specializations::specs_for_class(class_id).position(|spec| spec.name == spec_name)
    else {
        return Ok(0);
    };
    crate::lua_api::globals::admin::change_specialization(state, index as i32 + 1)?;
    Ok(0)
}

#[cfg(not(feature = "retail-12-0-5"))]
fn c_class_talents_switch_to_specialization_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let spec_index = i32::from_stack(state, 1)?.max(1) as usize - 1;
    let class_id = borrow_state(state)?.player.class_index as u32;
    if spec_index >= specializations::specs_for_class(class_id).count() {
        return Ok(0);
    }
    crate::lua_api::globals::admin::change_specialization(state, spec_index as i32 + 1)?;
    Ok(0)
}

fn c_class_talents_get_trait_tree_for_spec(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = u32::from_stack(state, 1)?;
    match c_class_talents_trait_tree_for_spec(spec_id) {
        Some(tree_id) => state.push(Val::Num(tree_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_class_talents_can_change_talents(state: &mut LuaState) -> LuaResult<u32> {
    let can_change = borrow_state(state)?.talents.can_change_talents;
    state.push(Val::Bool(can_change));
    state.push(Val::Bool(can_change));
    if can_change {
        state.push(Val::Nil);
    } else {
        let reason = create_string(state, "You can't do that right now.");
        state.push(reason);
    }
    Ok(3)
}

fn c_class_talents_can_edit_talents(state: &mut LuaState) -> LuaResult<u32> {
    let can_edit = borrow_state(state)?.talents.can_change_talents;
    state.push(Val::Bool(can_edit));
    if can_edit {
        state.push(Val::Nil);
    } else {
        let reason = create_string(state, "You can't do that right now.");
        state.push(reason);
    }
    Ok(2)
}

fn c_class_talents_get_has_starter_build(state: &mut LuaState) -> LuaResult<u32> {
    let has_starter = borrow_state(state)?.talents.has_starter_build;
    state.push(Val::Bool(has_starter));
    Ok(1)
}

fn c_class_talents_is_starter_build_active(state: &mut LuaState) -> LuaResult<u32> {
    let is_active = borrow_state(state)?.talents.is_starter_build_active;
    state.push(Val::Bool(is_active));
    Ok(1)
}

fn c_class_talents_set_starter_build_active(state: &mut LuaState) -> LuaResult<u32> {
    let is_active = bool::from_stack(state, 1)?;
    borrow_state_mut(state)?.talents.is_starter_build_active = is_active;
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_class_talents_get_next_starter_build_purchase(state: &mut LuaState) -> LuaResult<u32> {
    let next_purchase = borrow_state(state)
        .ok()
        .filter(|sim| sim.talents.has_starter_build && sim.talents.is_starter_build_active)
        .and_then(|sim| starter_build_purchase_for_state(&sim));

    match next_purchase {
        Some((node_id, entry_id)) => {
            state.push(Val::Num(node_id as f64));
            state.push(Val::Num(entry_id as f64));
        }
        None => {
            state.push(Val::Nil);
            state.push(Val::Nil);
        }
    }
    Ok(2)
}

fn c_class_talents_has_unspent_talent_points(state: &mut LuaState) -> LuaResult<u32> {
    let has_unspent = {
        let sim = borrow_state(state)?;
        has_unspent_talent_points(&sim)
    };
    state.push(Val::Bool(has_unspent));
    Ok(1)
}

fn c_class_talents_has_unspent_hero_talent_points(state: &mut LuaState) -> LuaResult<u32> {
    let (has_unspent, num_points) = borrow_state(state)
        .ok()
        .and_then(|sim| {
            let currency_id = sim
                .talents
                .active_hero_subtree()
                .and_then(hero_talents::hero_tree_currency)?;
            let max_points = HERO_TALENT_POINT_BUDGET;
            let spent = sim.talents.spent_for_currency(currency_id);
            Some((spent < max_points, max_points.saturating_sub(spent)))
        })
        .unwrap_or((false, 0));

    state.push(Val::Bool(has_unspent));
    state.push(Val::Num(num_points as f64));
    Ok(2)
}

fn c_class_talents_trait_tree_for_spec(spec_id: u32) -> Option<u32> {
    class_talent_tree_for_spec(spec_id)
}

fn has_unspent_talent_points(state: &crate::lua_api::SimState) -> bool {
    if cfg!(feature = "client-wowforever") {
        let currency = crate::c_api::forever_talents::CLASS_CURRENCY;
        return currency_budget(state, currency)
            .is_some_and(|budget| state.talents.spent_for_currency(currency) < budget);
    }
    let tree = hero_talents::class_tree_for_class(state.player.class_index as u32);
    let Some(tree) = tree.and_then(|id| TRAIT_TREE_DB.get(&id)) else {
        return false;
    };
    tree.currency_ids.iter().any(|&currency_id| {
        let max_points = max_points_for_currency(currency_id);
        max_points > 0 && state.talents.spent_for_currency(currency_id) < max_points
    })
}

fn starter_build_candidate(
    state: &crate::lua_api::SimState,
    node: &crate::traits::TraitNodeInfo,
    active_hero_subtree: Option<u32>,
) -> Option<(u8, i32, i32, u32, u32)> {
    let next_entry = ConfigRanks::active(state).next_entry(node);
    let entry_id = next_entry.or_else(|| node.entry_ids.first().copied())?;
    if !purchase::can_purchase(state, node, entry_id) {
        return None;
    }

    let subtree_priority = match (node.sub_tree_id, active_hero_subtree) {
        (0, _) => 0,
        (subtree_id, Some(active)) if subtree_id == active => 1,
        _ => 2,
    };

    Some((subtree_priority, node.pos_y, node.pos_x, node.id, entry_id))
}

fn starter_build_purchase_for_state(state: &crate::lua_api::SimState) -> Option<(u32, u32)> {
    sorted_starter_build_candidates(state)
        .into_iter()
        .next()
        .map(|(_, _, _, node_id, entry_id)| (node_id, entry_id))
}

/// The nodes of the class tree that can be bought now, from top to bottom.
fn sorted_starter_build_candidates(
    state: &crate::lua_api::SimState,
) -> Vec<(u8, i32, i32, u32, u32)> {
    let active_hero_subtree = state.talents.active_hero_subtree();
    let spec = current_spec_id_from_sim(state);
    let tree = spec.and_then(class_talent_tree_for_spec);
    let tree = tree.and_then(|id| TRAIT_TREE_DB.get(&id));
    let mut candidate_nodes = tree
        .into_iter()
        .flat_map(|tree| tree.node_ids)
        .filter_map(|id| TRAIT_NODE_DB.get(id))
        .filter(|node| check_spec_conditions_met_for_spec(node, spec))
        .filter_map(|node| starter_build_candidate(state, node, active_hero_subtree))
        .collect::<Vec<_>>();

    candidate_nodes.sort_unstable();
    candidate_nodes
}
