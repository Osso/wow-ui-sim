use super::conditions::{ALWAYS_MET, IS_GATE, SUFFICIENT};
use super::gates::{Gate, gates_of_tree};
use super::*;
use crate::c_api::talent_spell::definition_of_entry;
use crate::lua_api::state::SimState;
use crate::spell_description_resolver::{TalentRank, resolve_trait_description};
mod registration;

const CONFIG_INFO_HASH_FIELDS: usize = 4;
const ENTRY_INFO_HASH_FIELDS: usize = 8;
const DEFINITION_INFO_HASH_FIELDS: usize = 6;
const CONDITION_INFO_HASH_FIELDS: usize = 15;

pub(super) fn register_c_traits(state: &mut LuaState) -> LuaResult<()> {
    registration::register_c_traits(state)
}

fn c_traits_generate_import_string(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let import = create_string(state, &format!("RILUA:{config_id}"));
    state.push(import);
    Ok(1)
}

fn c_traits_get_config_id_by_system_id(state: &mut LuaState) -> LuaResult<u32> {
    let system_id = i32::from_stack(state, 1)?;
    let Some(config_id) = config_id_for_system_id(state, system_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(config_id as f64));
    Ok(1)
}

fn c_traits_get_config_id_by_tree_id(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = u32::from_stack(state, 1)?;
    let Some(config_id) = config_id_for_tree_id(state, tree_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(config_id as f64));
    Ok(1)
}

fn c_traits_get_config_info(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    if inspect_talents::is_inspect_config(config_id) {
        return inspect_talents::config_info(state, config_id);
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if let Some(info) = crate::c_api::class_talent_configs::saved_config_info(state, config_id)? {
        state.push(info);
        return Ok(1);
    }
    push_legacy_config_info(state, config_id);
    Ok(1)
}

fn push_legacy_config_info(state: &mut LuaState, config_id: i32) {
    let info = create_table_with_capacity(state, CONFIG_INFO_HASH_FIELDS);
    table_set(state, info, "ID", Val::Num(config_id as f64));
    table_set(state, info, "id", Val::Num(config_id as f64));
    let name = create_string(state, config_name(config_id));
    table_set(state, info, "name", name);
    let tree_ids = if cfg!(feature = "client-wowforever") {
        push_u32_array(state, trait_tree_id_for_config(state, config_id))
    } else if config_id == DELVES_COMPANION_CONFIG_ID {
        push_u32_array(state, [DELVES_COMPANION_TRAIT_TREE_ID])
    } else {
        push_u32_array(
            state,
            talent_state::seeded_config_spec_id(config_id).and_then(class_talent_tree_for_spec),
        )
    };
    table_set(state, info, "treeIDs", tree_ids);
    state.push(info);
}

fn c_traits_get_node_info(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let node_id = i32::from_stack(state, 2)?;
    let info = push_node_info(state, config_id, node_id);
    state.push(info);
    Ok(1)
}

fn c_traits_get_entry_info(state: &mut LuaState) -> LuaResult<u32> {
    let _config_id = i32::from_stack(state, 1)?;
    let entry_id = u32::from_stack(state, 2)?;
    let Some(entry) = TRAIT_ENTRY_DB.get(&entry_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table_with_capacity(state, ENTRY_INFO_HASH_FIELDS);
    table_set(state, info, "entryID", Val::Num(entry.id as f64));
    table_set(
        state,
        info,
        "definitionID",
        Val::Num(entry.definition_id as f64),
    );
    table_set(state, info, "type", Val::Num(entry.entry_type as f64));
    table_set(state, info, "maxRanks", Val::Num(entry.max_ranks as f64));
    table_set(state, info, "isAvailable", Val::Bool(true));
    table_set(state, info, "isDisplayError", Val::Bool(false));
    let condition_ids = create_table(state);
    table_set(state, info, "conditionIDs", condition_ids);
    let entry_cost = create_table(state);
    table_set(state, info, "entryCost", entry_cost);
    if entry.sub_tree_id == 0 {
        table_set(state, info, "subTreeID", Val::Nil);
    } else {
        table_set(state, info, "subTreeID", Val::Num(entry.sub_tree_id as f64));
    }
    state.push(info);
    Ok(1)
}

fn optional_u32_number(value: u32) -> Val {
    if value == 0 {
        Val::Nil
    } else {
        Val::Num(value as f64)
    }
}

fn push_definition_numeric_fields(
    state: &mut LuaState,
    info: Val,
    definition: &crate::traits::TraitDefInfo,
) {
    table_set(
        state,
        info,
        "spellID",
        optional_u32_number(definition.spell_id),
    );
    table_set(
        state,
        info,
        "overriddenSpellID",
        optional_u32_number(definition.overrides_spell_id),
    );
    table_set(
        state,
        info,
        "overrideIcon",
        optional_u32_number(definition.override_icon),
    );
}

fn push_definition_text_fields(
    state: &mut LuaState,
    info: Val,
    definition: &crate::traits::TraitDefInfo,
) {
    let override_name = create_string(state, definition.override_name);
    table_set(state, info, "overrideName", override_name);
    let override_subtext = create_string(state, definition.override_subtext);
    table_set(state, info, "overrideSubtext", override_subtext);
    let override_description = create_string(state, definition.override_description);
    table_set(state, info, "overrideDescription", override_description);
}

fn push_definition_info_table(state: &mut LuaState, definition: &crate::traits::TraitDefInfo) {
    let info = create_table_with_capacity(state, DEFINITION_INFO_HASH_FIELDS);
    push_definition_numeric_fields(state, info, definition);
    push_definition_text_fields(state, info, definition);
    state.push(info);
}

fn c_traits_get_definition_info(state: &mut LuaState) -> LuaResult<u32> {
    let definition_id = u32::from_stack(state, 1)?;
    let Some(definition) = TRAIT_DEFINITION_DB.get(&definition_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };

    push_definition_info_table(state, definition);
    Ok(1)
}

/// VERIFIED (answer 440, c): the text of the spell of the definition, not of its visible spell. INFERRED: without a
/// spell, the tokens of the own text stay, as in the tooltip.
fn trait_description(
    sim: &SimState,
    definition: &crate::traits::TraitDefInfo,
    rank: u32,
) -> String {
    let own_text = definition.override_description;
    if definition.spell_id == 0 {
        return own_text.to_owned();
    }
    let talent = TalentRank {
        definition: definition.id,
        rank,
    };
    resolve_trait_description(sim, definition.spell_id, talent, own_text).text
}

/// VERIFIED (answer 440, b): the rank 0 is the rank 1, and a negative rank fails. CHOSEN: so does a missing rank.
fn c_traits_get_trait_description(state: &mut LuaState) -> LuaResult<u32> {
    let entry_id = u32::from_stack(state, 1)?;
    let rank = i32::from_stack(state, 2)?;
    if rank < 0 {
        return Err(rilua::runtime_error(
            "C_Traits.GetTraitDescription: the rank is negative",
        ));
    }
    let description = match definition_of_entry(entry_id) {
        None => String::new(),
        Some(definition) => {
            trait_description(&*borrow_state(state)?, definition, rank.max(1) as u32)
        }
    };
    let description = create_string(state, &description);
    state.push(description);
    Ok(1)
}

fn c_traits_get_condition_info(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let cond_id = u32::from_stack(state, 2)?;
    let Some(cond) = TRAIT_COND_DB.get(&cond_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };

    let info = create_table_with_capacity(state, CONDITION_INFO_HASH_FIELDS);
    push_condition_base_fields(state, info, cond_id, cond);
    let (is_met, missing_spent) = {
        let sim = borrow_state(state)?;
        let character = ConfigRanks::of_config(&sim, config_id).character;
        let is_met = cond.flags & ALWAYS_MET != 0 || character.meets(cond);
        (is_met, character.missing_spent(cond))
    };
    push_condition_state_fields(state, info, cond, is_met);
    push_condition_optional_fields(state, info, cond);
    let missing_spent = missing_spent.map_or(Val::Nil, |amount| Val::Num(amount as f64));
    table_set(state, info, "spentAmountRequired", missing_spent);
    state.push(info);
    Ok(1)
}

fn push_condition_base_fields(
    state: &mut LuaState,
    info: Val,
    cond_id: u32,
    cond: &crate::traits::TraitCondInfo,
) {
    table_set(state, info, "condID", Val::Num(cond_id as f64));
    set_optional_trait_u32(state, info, "ranksGranted", cond.granted_ranks);
}

fn push_condition_state_fields(
    state: &mut LuaState,
    info: Val,
    cond: &crate::traits::TraitCondInfo,
    is_met: bool,
) {
    table_set(state, info, "isMet", Val::Bool(is_met));
    for (key, flag) in [
        ("isGate", IS_GATE),
        ("isAlwaysMet", ALWAYS_MET),
        ("isSufficient", SUFFICIENT),
    ] {
        table_set(state, info, key, Val::Bool(cond.flags & flag != 0));
    }
    table_set(state, info, "type", Val::Num(cond.cond_type as f64));
}

fn push_condition_optional_fields(
    state: &mut LuaState,
    info: Val,
    cond: &crate::traits::TraitCondInfo,
) {
    set_optional_trait_u32(state, info, "questID", cond.quest_id);
    set_optional_trait_u32(state, info, "achievementID", cond.achievement_id);
    set_optional_trait_u32(state, info, "specSetID", cond.spec_set_id);
    set_optional_trait_u32(state, info, "playerLevel", cond.required_level);
    set_optional_trait_u32(state, info, "traitCurrencyID", cond.currency_id);
    push_condition_empty_metadata_fields(state, info);
}

fn set_optional_trait_u32(state: &mut LuaState, info: Val, field_name: &str, value: u32) {
    table_set(state, info, field_name, optional_trait_u32(value));
}

fn push_condition_empty_metadata_fields(state: &mut LuaState, info: Val) {
    table_set(state, info, "tooltipFormat", Val::Nil);
    table_set(state, info, "traitCondAccountElementID", Val::Nil);
}

fn optional_trait_u32(value: u32) -> Val {
    if value == 0 {
        Val::Nil
    } else {
        Val::Num(value as f64)
    }
}

fn c_traits_initialize_view_loadout(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let _tree_id = i32::from_stack(state, 2)?;
    if let Some(spec_id) = talent_state::seeded_config_spec_id(config_id) {
        borrow_state_mut(state)?
            .talents
            .initialize_view_loadout(spec_id);
    }
    state.push(Val::Bool(true));
    Ok(1)
}

fn active_hero_currency_id(state: &LuaState, config: i32) -> Option<u32> {
    borrow_state(state)
        .ok()
        .and_then(|sim| config_hero_subtree(&sim, config))
        .and_then(hero_talents::hero_tree_currency)
}

fn tree_currency_budget(
    state: &LuaState,
    config: i32,
    index: usize,
    currency_id: u32,
) -> Option<u32> {
    if let Some(budget) = borrow_state(state)
        .ok()
        .and_then(|sim| currency_budget(&sim, currency_id))
    {
        return Some(budget);
    }
    match index {
        0 => Some(31),
        1 => Some(30),
        _ if active_hero_currency_id(state, config) == Some(currency_id) => {
            Some(HERO_TALENT_POINT_BUDGET)
        }
        _ => None,
    }
}

fn push_tree_currency_info(
    state: &mut LuaState,
    trait_currency_id: u32,
    quantity: u32,
    max_quantity: Option<u32>,
    spent: u32,
) -> Val {
    let info = create_table(state);
    table_set(
        state,
        info,
        "traitCurrencyID",
        Val::Num(trait_currency_id as f64),
    );
    table_set(state, info, "quantity", Val::Num(quantity as f64));
    match max_quantity {
        Some(max_quantity) => table_set(state, info, "maxQuantity", Val::Num(max_quantity as f64)),
        None => table_set(state, info, "maxQuantity", Val::Nil),
    }
    table_set(state, info, "spent", Val::Num(spent as f64));
    info
}

fn c_traits_get_tree_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let tree_id = u32::from_stack(state, 2)?;
    let _exclude_staged_changes = bool::from_stack(state, 3)?;
    let currencies = create_table(state);
    let Some(tree) = TRAIT_TREE_DB.get(&tree_id) else {
        state.push(currencies);
        return Ok(1);
    };

    let spent_by_currency = spent_by_currency(state, config_id)?;

    for (index, &currency_id) in tree.currency_ids.iter().enumerate() {
        let spent = spent_by_currency.get(&currency_id).copied().unwrap_or(0);
        let budget = tree_currency_budget(state, config_id, index, currency_id);
        let quantity = budget.unwrap_or(0).saturating_sub(spent);
        let info = push_tree_currency_info(state, currency_id, quantity, budget, spent);
        if cfg!(feature = "client-wowforever") {
            set_spent_in_tree(state, info, tree, currency_id)?;
        }
        set_table_array(state, currencies, index as i64 + 1, info);
    }

    state.push(currencies);
    Ok(1)
}

fn spent_by_currency(state: &LuaState, config: i32) -> LuaResult<HashMap<u32, u32>> {
    let sim = borrow_state(state)?;
    if let Some(loadout) = inspect_talents::loadout_for_config(&sim, config) {
        return Ok(talent_state::tally_currency_spent(
            &loadout.node_ranks,
            &sim.talents.node_currency_map,
        ));
    }
    Ok(sim.talents.currency_spent.clone())
}

fn set_spent_in_tree(
    state: &mut LuaState,
    info: Val,
    tree: &crate::traits::TraitTreeInfo,
    currency_id: u32,
) -> LuaResult<()> {
    let spent = {
        let sim = borrow_state(state)?;
        tree.node_ids
            .iter()
            .filter(|id| sim.talents.node_currency_map.get(id) == Some(&currency_id))
            .filter_map(|id| sim.talents.node_ranks.get(id))
            .sum::<u32>()
    };
    table_set(state, info, "spentInTree", Val::Num(spent as f64));
    Ok(())
}

fn c_traits_get_trait_currency_info(state: &mut LuaState) -> LuaResult<u32> {
    let trait_currency_id = u32::from_stack(state, 1)?;
    let Some(currency) = TRAIT_CURRENCY_DB.get(&trait_currency_id) else {
        state.push(Val::Num(0.0));
        state.push(Val::Num(0.0));
        state.push(Val::Nil);
        state.push(Val::Nil);
        return Ok(4);
    };

    state.push(Val::Num(currency.flags as f64));
    state.push(Val::Num(0.0));
    if currency.currency_type == 0 {
        state.push(Val::Nil);
    } else {
        state.push(Val::Num(currency.currency_type as f64));
    }
    state.push(Val::Nil);
    Ok(4)
}

fn c_traits_get_tree_hash(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = u32::from_stack(state, 1)?;
    let hash = TRAIT_TREE_DB
        .get(&tree_id)
        .map(trait_tree_hash_bytes)
        .unwrap_or([0; 16]);
    let hash_table = push_u32_array(state, hash.into_iter().map(u32::from));
    state.push(hash_table);
    Ok(1)
}

fn tree_info_tree_id(state: &mut LuaState) -> LuaResult<u32> {
    match stack_val(state, 2) {
        Val::Num(value) => Ok(value as u32),
        _ => u32::from_stack(state, 1),
    }
}

/// The keys that the client sets. The zoom limits and the button size are defaults of the stock
/// wrapper in `Blizzard_SharedTalentUtil.lua`. `uiTextureKit` and `titleText` are not in our data.
fn push_tree_info_table(state: &mut LuaState, tree: &crate::traits::TraitTreeInfo, gates: &[Gate]) {
    use crate::client_profile::{ACTIVE, ClientProfile};
    const CANNOT_REFUND: u32 = 1;
    const HIDE_SINGLE_RANK_NUMBERS: u32 = 2;
    let info = create_table(state);
    table_set(state, info, "ID", Val::Num(tree.id as f64));
    let gates = push_gates(state, gates);
    table_set(state, info, "gates", gates);
    let hides_numbers = tree.flags & HIDE_SINGLE_RANK_NUMBERS != 0;
    table_set(
        state,
        info,
        "hideSingleRankNumbers",
        Val::Bool(hides_numbers),
    );
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        let cannot_refund = tree.flags & CANNOT_REFUND != 0;
        table_set(state, info, "cannotRefund", Val::Bool(cannot_refund));
    }
    let root_node = optional_u32_number(tree.first_node_id);
    table_set(state, info, "rootNodeID", root_node);
    state.push(info);
}

fn push_gates(state: &mut LuaState, gates: &[Gate]) -> Val {
    let list = create_table(state);
    for (index, gate) in gates.iter().enumerate() {
        let info = create_table(state);
        let top_left = Val::Num(gate.top_left.id as f64);
        table_set(state, info, "topLeftNodeID", top_left);
        table_set(state, info, "conditionID", Val::Num(gate.condition as f64));
        set_table_array(state, list, index as i64 + 1, info);
    }
    list
}

fn c_traits_get_tree_info(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = tree_info_tree_id(state)?;
    let Some(tree) = TRAIT_TREE_DB.get(&tree_id) else {
        return Ok(0);
    };
    let config_id = i32::from_stack(state, 1)?;
    let gates = gates_of_tree(&*borrow_state(state)?, config_id, tree);
    push_tree_info_table(state, tree, &gates);
    Ok(1)
}

fn c_traits_get_tree_nodes(state: &mut LuaState) -> LuaResult<u32> {
    let tree_id = match stack_val(state, 2) {
        Val::Num(value) => value as u32,
        _ => match stack_val(state, 1) {
            Val::Num(value) => value as u32,
            _ => 0,
        },
    };
    let nodes = if tree_id == DELVES_COMPANION_TRAIT_TREE_ID {
        push_u32_array(state, DELVES_COMPANION_NODE_IDS)
    } else {
        TRAIT_TREE_DB
            .get(&tree_id)
            .map(|tree| push_u32_array(state, tree.node_ids.iter().copied()))
            .unwrap_or_else(|| create_table(state))
    };
    state.push(nodes);
    Ok(1)
}

fn c_traits_get_all_tree_ids(state: &mut LuaState) -> LuaResult<u32> {
    let mut ids = TRAIT_TREE_DB.keys().copied().collect::<Vec<_>>();
    ids.sort_unstable();
    let tree_ids = push_u32_array(state, ids);
    state.push(tree_ids);
    Ok(1)
}

fn c_traits_get_trait_system_flags(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    state.push(Val::Num(
        trait_system_flags_for_config(state, config_id) as f64
    ));
    Ok(1)
}

fn c_traits_can_purchase_rank(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let node_id = u32::from_stack(state, 2)?;
    let entry_id = u32::from_stack(state, 3)?;
    let can_purchase = borrow_state(state)
        .ok()
        .and_then(|sim| {
            if !sim.talents.is_active_config(config_id) {
                return None;
            }
            let node = TRAIT_NODE_DB.get(&node_id)?;
            Some(purchase::can_purchase(&sim, node, entry_id))
        })
        .unwrap_or(false);
    state.push(Val::Bool(can_purchase));
    Ok(1)
}

/// The value of `canRefundRank` in the node info; false for a config that is not active.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn c_traits_can_refund_rank(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let node_id = u32::from_stack(state, 2)?;
    let can_refund = {
        let sim = borrow_state(state)?;
        sim.talents.is_active_config(config_id)
            && TRAIT_NODE_DB
                .get(&node_id)
                .is_some_and(|node| ConfigRanks::active(&sim).can_refund(node))
    };
    state.push(Val::Bool(can_refund));
    Ok(1)
}

/// `Enum.TraitConfigType`. INFERRED: the combat configs are those of the current specialization.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn c_traits_get_configs_by_type(state: &mut LuaState) -> LuaResult<u32> {
    const COMBAT: i32 = 1;
    const PROFESSION: i32 = 2;
    const GENERIC: i32 = 3;
    let configs = match i32::from_stack(state, 1)? {
        COMBAT => combat_config_ids(&*borrow_state(state)?),
        PROFESSION => profession_config_ids(&*borrow_state(state)?),
        GENERIC => [GENERIC_CONFIG_ID, DELVES_COMPANION_CONFIG_ID]
            .into_iter()
            .filter(|&config| {
                trait_tree_id_for_config(state, config)
                    .is_some_and(|tree| TRAIT_TREE_DB.contains_key(&tree))
            })
            .collect(),
        _ => Vec::new(),
    };
    let configs = push_i32_array(state, configs);
    state.push(configs);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn combat_config_ids(sim: &crate::lua_api::SimState) -> Vec<i32> {
    let talents = &sim.talents;
    let spec = talents.active_spec_id;
    std::iter::once(talents.active_config_id)
        .chain(talent_state::seeded_loadout_ids(spec))
        .chain(talents.saved_loadouts.ids_for_spec(spec))
        .collect()
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn profession_config_ids(sim: &crate::lua_api::SimState) -> Vec<i32> {
    let skill_lines = sim.profession_spec_inputs.skill_lines.iter();
    skill_lines
        .map(|line| line.config_id)
        .filter(|&config| config != 0)
        .collect()
}

fn c_traits_get_loadout_serialization_version(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(2.0));
    Ok(1)
}

fn c_traits_config_has_staged_changes(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let has_changes = borrow_state(state)
        .ok()
        .map(|sim| {
            sim.profession_spec_inputs
                .has_staged_path_changes(config_id)
                .unwrap_or_else(|| sim.talents.has_staged_changes(config_id))
        })
        .unwrap_or(false);
    state.push(Val::Bool(has_changes));
    Ok(1)
}

fn c_traits_get_staged_changes(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let Some((purchases, refunds, selection_swaps)) = borrow_state(state).ok().map(|sim| {
        (
            sim.talents.staged_purchases(config_id),
            sim.talents.staged_refunds(config_id),
            sim.talents.staged_selection_swaps(config_id),
        )
    }) else {
        return Ok(0);
    };
    if purchases.is_empty() && refunds.is_empty() && selection_swaps.is_empty() {
        return Ok(0);
    }

    let purchases_table = push_u32_array(state, purchases);
    let refunds_table = push_u32_array(state, refunds);
    let swaps_table = push_u32_array(state, selection_swaps);
    state.push(purchases_table);
    state.push(refunds_table);
    state.push(swaps_table);
    Ok(3)
}

fn c_traits_get_staged_changes_cost(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    let Some(costs_data) = borrow_state(state)
        .ok()
        .map(|sim| sim.talents.staged_cost_deltas(config_id))
    else {
        let empty = create_table(state);
        state.push(empty);
        return Ok(1);
    };

    let costs = create_table(state);
    for (index, (currency_id, amount)) in costs_data.into_iter().enumerate() {
        let cost = create_table(state);
        table_set(state, cost, "ID", Val::Num(currency_id as f64));
        table_set(state, cost, "amount", Val::Num(amount as f64));
        set_table_array(state, costs, index as i64 + 1, cost);
    }
    state.push(costs);
    Ok(1)
}

fn push_subtree_base_fields(
    state: &mut LuaState,
    info: Val,
    subtree: &crate::traits::TraitSubTreeInfo,
) {
    table_set(state, info, "ID", Val::Num(subtree.id as f64));
    table_set(state, info, "id", Val::Num(subtree.id as f64));
    let name = create_string(state, subtree.name);
    table_set(state, info, "name", name);
    let description = create_string(state, subtree.description);
    table_set(state, info, "description", description);
    table_set(
        state,
        info,
        "iconElementID",
        Val::Num(subtree.atlas_element_id as f64),
    );
}

fn push_subtree_hero_fields(state: &mut LuaState, info: Val, config: i32, subtree_id: u32) {
    let selection_node_ids = push_u32_array(
        state,
        hero_talents::selection_node_ids_for_subtree(subtree_id),
    );
    table_set(state, info, "subTreeSelectionNodeIDs", selection_node_ids);
    let (pos_x, pos_y) = hero_talents::subtree_position(subtree_id);
    table_set(state, info, "posX", Val::Num(pos_x as f64));
    table_set(state, info, "posY", Val::Num(pos_y as f64));
    let is_active = borrow_state(state)
        .ok()
        .and_then(|sim| config_hero_subtree(&sim, config))
        == Some(subtree_id);
    table_set(state, info, "isActive", Val::Bool(is_active));
    if let Some(currency_id) = hero_talents::hero_tree_currency(subtree_id) {
        table_set(state, info, "traitCurrencyID", Val::Num(currency_id as f64));
    }
}

fn c_traits_get_subtree_info(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let subtree_id = u32::from_stack(state, 2)?;
    let Some(subtree) = TRAIT_SUBTREE_DB.get(&subtree_id) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let info = create_table(state);
    push_subtree_base_fields(state, info, subtree);
    push_subtree_hero_fields(state, info, config, subtree_id);
    state.push(info);
    Ok(1)
}

fn c_traits_get_node_cost(state: &mut LuaState) -> LuaResult<u32> {
    let _config_id = i32::from_stack(state, 1)?;
    let node_id = u32::from_stack(state, 2)?;
    let costs = create_table(state);
    let currency_id = borrow_state(state)
        .ok()
        .and_then(|sim| sim.talents.node_currency_map.get(&node_id).copied());
    if let Some(currency_id) = currency_id {
        let cost = create_table(state);
        table_set(state, cost, "ID", Val::Num(currency_id as f64));
        table_set(state, cost, "amount", Val::Num(1.0));
        set_table_array(state, costs, 1, cost);
    }
    state.push(costs);
    Ok(1)
}

fn c_traits_set_selection(state: &mut LuaState) -> LuaResult<u32> {
    let entry_id = match stack_val(state, 3) {
        Val::Num(value) => Some(value as u32),
        _ => None,
    };
    change_trait_node(state, |sim, node_id| {
        purchase::select(sim, node_id, entry_id)
    })
}

fn c_traits_purchase_rank(state: &mut LuaState) -> LuaResult<u32> {
    change_trait_node(state, purchase::purchase_next)
}

fn c_traits_refund_rank(state: &mut LuaState) -> LuaResult<u32> {
    change_trait_nodes(state, refund::refund_rank)
}

fn c_traits_try_purchase_all_ranks(state: &mut LuaState) -> LuaResult<u32> {
    let config_id = i32::from_stack(state, 1)?;
    if !borrow_state(state)?.talents.is_active_config(config_id) {
        state.push(Val::Bool(false));
        return Ok(1);
    }
    change_trait_node(state, purchase::purchase_all)
}

/// Apply one rank change to the node of argument 2 and return its success.
fn change_trait_node(
    state: &mut LuaState,
    change: impl FnOnce(&mut crate::lua_api::SimState, u32) -> bool,
) -> LuaResult<u32> {
    change_trait_nodes(state, |sim, node| {
        let success = change(sim, node);
        let nodes = success.then_some(node).into_iter().collect();
        refund::RankChange { success, nodes }
    })
}

/// Apply one change to the node of argument 2, report each changed node and return the success.
pub(super) fn change_trait_nodes(
    state: &mut LuaState,
    change: impl FnOnce(&mut crate::lua_api::SimState, u32) -> refund::RankChange,
) -> LuaResult<u32> {
    let _config_id = i32::from_stack(state, 1)?;
    let node_id = u32::from_stack(state, 2)?;
    let change = {
        let mut sim = borrow_state_mut(state)?;
        let change = change(&mut sim, node_id);
        #[cfg(feature = "client-wowforever")]
        crate::c_api::forever_talents::legacy_reset::sync_working(&mut sim.talents, _config_id);
        change
    };
    for node in change.nodes {
        fire_trait_node_changed_with_dependents(state, node);
        fire_trait_tree_currency_info_updated_for_node(state, node);
    }
    state.push(Val::Bool(change.success));
    Ok(1)
}

#[cfg(feature = "retail-12-1-5")]
fn c_traits_reset_tree_by_currency(state: &mut LuaState) -> LuaResult<u32> {
    let config = i32::from_stack(state, 1)?;
    let tree = u32::from_stack(state, 2)?;
    let currency = u32::from_stack(state, 3)?;
    let nodes = if trait_tree_id_for_config(state, config) == Some(tree) {
        crate::c_api::trait_currency_reset::reset(
            &mut borrow_state_mut(state)?.talents,
            config,
            tree,
            currency,
        )
    } else {
        None
    };
    let success = nodes.is_some();
    for node in nodes.into_iter().flatten() {
        fire_trait_node_changed_with_dependents(state, node);
        fire_trait_tree_currency_info_updated_for_node(state, node);
    }
    state.push(Val::Bool(success));
    Ok(1)
}
