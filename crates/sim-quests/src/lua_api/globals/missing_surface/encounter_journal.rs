use crate::c_api::c_map::best_map_for_player;
use crate::c_api::number_argument::truncated_integer;
use crate::encounter_journal_data as data;
use crate::lua_api::globals::real::stdlib_arguments::coerce_number;
#[cfg(modern_retail_api)]
use crate::lua_api::globals::real::stdlib_arguments::usage_integer;
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set, table_set_num,
};
use crate::lua_bridge::FromStack;
use crate::lua_bridge::stack_val;
use rilua::LuaResult;
use rilua::Val;
use rilua::vm::state::LuaState;
pub(crate) use sim_base::lua_api::globals::missing_surface::encounter_journal::journal_instance_for_map;
use sim_base::lua_api::globals::real::usage_errors::plain_usage_error;

pub mod loot;
pub(crate) use loot::instance_loot;
pub mod search;

const ENCOUNTER_JOURNAL_ICON_FLAG_COUNT: u32 = 14;

// ---------------------------------------------------------------------------
// C_EncounterJournal handlers
// ---------------------------------------------------------------------------

pub fn get_encounter_info(state: &mut LuaState) -> LuaResult<u32> {
    let encounter_id = u32::from_stack(state, 1)?;
    let Some(row) = data::encounter_by_id(encounter_id) else {
        return Ok(0);
    };
    push_encounter_tuple(state, row);
    Ok(8)
}

pub fn get_instance_info(state: &mut LuaState) -> LuaResult<u32> {
    let instance_id = u32::from_stack(state, 1)?;
    let Some(row) = data::instance_by_id(instance_id) else {
        return Ok(0);
    };
    push_instance_tuple(state, row);
    Ok(9)
}

pub fn get_section_info(state: &mut LuaState) -> LuaResult<u32> {
    let section_id = u32::from_stack(state, 1)?;
    let Some(row) = data::section_by_id(section_id) else {
        return Ok(0);
    };
    let table = build_section_info_table(state, row);
    state.push(table);
    Ok(1)
}

fn build_section_info_table(state: &mut LuaState, row: &data::Section) -> Val {
    let table = create_table(state);
    set_section_text_fields(state, table, row);
    set_section_relationship_fields(state, table, row);
    set_section_visual_fields(state, table, row);
    table_set(state, table, "filteredByDifficulty", Val::Bool(false));
    table_set(state, table, "startsOpen", Val::Bool(false));
    table
}

fn set_section_text_fields(state: &mut LuaState, table: Val, row: &data::Section) {
    let title = create_string(state, row.title);
    let body = create_string(state, row.body);
    let empty_link = create_string(state, "");

    table_set(state, table, "spellID", Val::Num(row.spell_id as f64));
    table_set(state, table, "headerType", Val::Num(row.kind as f64));
    table_set(state, table, "title", title);
    table_set(state, table, "description", body);
    table_set(state, table, "link", empty_link);
}

fn set_section_relationship_fields(state: &mut LuaState, table: Val, row: &data::Section) {
    table_set(
        state,
        table,
        "siblingSectionID",
        Val::Num(row.next_sibling_id as f64),
    );
    table_set(
        state,
        table,
        "firstChildSectionID",
        Val::Num(row.first_child_id as f64),
    );
    table_set(
        state,
        table,
        "parentSectionID",
        Val::Num(row.parent_id as f64),
    );
}

fn set_section_visual_fields(state: &mut LuaState, table: Val, row: &data::Section) {
    table_set(
        state,
        table,
        "creatureDisplayID",
        Val::Num(row.icon_creature_display_id as f64),
    );
    table_set(
        state,
        table,
        "uiModelSceneID",
        Val::Num(row.model_scene_id as f64),
    );
    if let Some(ability_icon) = ability_icon_for_section(row) {
        table_set(state, table, "abilityIcon", Val::Num(ability_icon as f64));
    }
}

fn ability_icon_for_section(row: &data::Section) -> Option<u32> {
    if row.icon_file_id != 0 {
        return Some(row.icon_file_id);
    }

    crate::spell_lookup::get_spell_icon(row.spell_id)
}

pub fn get_section_icon_flags(state: &mut LuaState) -> LuaResult<u32> {
    let section_id = u32::from_stack(state, 1)?;
    let Some(section) = data::section_by_id(section_id) else {
        return Ok(0);
    };
    let Some(icon_indices) = section_icon_indices_table(state, section.icon_flags) else {
        return Ok(0);
    };
    state.push(icon_indices);
    Ok(1)
}

fn section_icon_indices_table(state: &mut LuaState, icon_flags: u32) -> Option<Val> {
    if icon_flags == 0 {
        return None;
    }

    let table = create_table(state);
    let Val::Table(table_ref) = table else {
        return None;
    };

    let mut lua_index = 1.0;
    for icon_index in 0..ENCOUNTER_JOURNAL_ICON_FLAG_COUNT {
        let flag = 1_u32 << icon_index;
        if icon_flags & flag != 0 {
            table_set_num(state, table_ref, lua_index, Val::Num(icon_index as f64));
            lua_index += 1.0;
        }
    }

    Some(table)
}

pub fn get_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    let slot = borrow_state(state)?.encounter_journal.slot_filter;
    state.push(Val::Num(slot as f64));
    Ok(1)
}

pub fn set_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    let slot = i32::from_stack(state, 1).unwrap_or(-1);
    borrow_state_mut(state)?.encounter_journal.slot_filter = slot;
    Ok(0)
}

pub fn reset_slot_filter(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.encounter_journal.slot_filter = -1;
    Ok(0)
}

/// VERIFIED (clean-room answer 651l): 0 for a map without a journal instance.
#[cfg(modern_retail_api)]
pub fn ej_get_instance_for_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = usage_integer(state, "Usage: EJ_GetInstanceForMap(mapID)")?;
    let instance_id = u32::try_from(map_id)
        .ok()
        .and_then(journal_instance_for_map);
    state.push(Val::Num(instance_id.unwrap_or(0).into()));
    Ok(1)
}

pub fn get_instance_for_game_map(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = u32::from_stack(state, 1)?;
    let instance_id = journal_instance_for_map(map_id);
    state.push(instance_id.map_or(Val::Nil, |id| Val::Num(id as f64)));
    Ok(1)
}

pub fn set_tab(state: &mut LuaState) -> LuaResult<u32> {
    let tab = u32::from_stack(state, 1).unwrap_or(0);
    borrow_state_mut(state)?.encounter_journal.current_tab = tab;
    Ok(0)
}

pub fn initialize_selected_tier(state: &mut LuaState) -> LuaResult<u32> {
    let mut sim = borrow_state_mut(state)?;
    // InitalizeSelectedTier resets to the Dragonflight tier -- the first expansion
    // with Journeys content (EJ_JOURNEYS_MIN_TIER in the Lua layer).  Tier 10 is
    // Dragonflight (expansion 1000).  If absent, fall back to the smallest tier.
    let df_order = data::TIERS
        .iter()
        .find(|t| t.expansion == 1000)
        .map(|t| t.order)
        .unwrap_or_else(|| data::TIERS.iter().map(|t| t.order).min().unwrap_or(1));
    sim.encounter_journal.current_tier = df_order;
    Ok(0)
}

pub fn noop(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

pub fn noop_global(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

// ---------------------------------------------------------------------------
// EJ_* handlers
// ---------------------------------------------------------------------------

pub fn ej_get_num_tiers(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(data::TIERS.len() as f64));
    Ok(1)
}

pub fn ej_get_tier_info(state: &mut LuaState) -> LuaResult<u32> {
    let tier_order = u32::from_stack(state, 1).unwrap_or(0);
    let Some(tier) = data::tier_by_order(tier_order) else {
        let empty = create_string(state, "");
        state.push(empty);
        return Ok(1);
    };
    let name = create_string(state, tier.name);
    state.push(name);
    Ok(1)
}

pub fn ej_get_current_tier(state: &mut LuaState) -> LuaResult<u32> {
    let tier = borrow_state(state)?.encounter_journal.current_tier;
    state.push(Val::Num(tier as f64));
    Ok(1)
}

pub fn ej_select_tier(state: &mut LuaState) -> LuaResult<u32> {
    let tier = u32::from_stack(state, 1).unwrap_or(0);
    if data::tier_by_order(tier).is_some() {
        borrow_state_mut(state)?.encounter_journal.current_tier = tier;
    }
    Ok(0)
}

pub fn ej_get_instance_info(state: &mut LuaState) -> LuaResult<u32> {
    let arg_present = !matches!(stack_val(state, 1), Val::Nil);
    let instance_id = if arg_present {
        u32::from_stack(state, 1).unwrap_or(0)
    } else {
        borrow_state(state)?.encounter_journal.current_instance
    };
    let Some(row) = data::instance_by_id(instance_id) else {
        return Ok(0);
    };
    push_instance_legacy_tuple(state, row);
    Ok(12)
}

pub fn ej_get_instance_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1).unwrap_or(0) as usize;
    let is_raid = bool::from_stack(state, 2).unwrap_or(true);
    let tier_order = borrow_state(state)?.encounter_journal.current_tier;
    let instances = data::instances_for_tier(tier_order, is_raid);
    if index == 0 || index > instances.len() {
        return Ok(0);
    }
    let inst = instances[index - 1];
    state.push(Val::Num(inst.id as f64));
    push_instance_legacy_tuple(state, inst);
    Ok(13)
}

pub fn ej_get_encounter_info(state: &mut LuaState) -> LuaResult<u32> {
    let encounter_id = u32::from_stack(state, 1)?;
    let Some(row) = data::encounter_by_id(encounter_id) else {
        return Ok(0);
    };
    push_encounter_tuple(state, row);
    Ok(8)
}

/// VERIFIED (answer 543): the position, the instance and the values of `EJ_GetEncounterInfo`, or no
/// value; the usage text has no closing parenthesis. INFERRED: without `fromJournal` only the map of
/// the player answers.
pub fn ej_get_map_encounter(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = map_encounter_argument(state, 1)?;
    let index = map_encounter_argument(state, 2)?;
    let from_journal = !matches!(stack_val(state, 3), Val::Nil | Val::Bool(false));
    if !from_journal && best_map_for_player(state)? != f64::from(map_id) {
        return Ok(0);
    }
    let place = {
        let sim = borrow_state(state)?;
        let rows = u32::try_from(map_id)
            .ok()
            .and_then(|map_id| sim.encounter_journal.map_encounters.get(&map_id));
        usize::try_from(i64::from(index) - 1)
            .ok()
            .and_then(|index| rows?.get(index).copied())
    };
    let Some((place, row)) =
        place.and_then(|place| Some((place, data::encounter_by_id(place.encounter_id)?)))
    else {
        return Ok(0);
    };
    state.push(Val::Num(place.map_x));
    state.push(Val::Num(place.map_y));
    state.push(Val::Num(f64::from(row.instance_id)));
    push_encounter_tuple(state, row);
    Ok(11)
}

fn map_encounter_argument(state: &mut LuaState, position: i32) -> LuaResult<i32> {
    let value = stack_val(state, position);
    let number = coerce_number(state, value).ok_or_else(|| {
        plain_usage_error(state, "Usage: EJ_GetMapEncounter(mapID, index, fromJournal")
    })?;
    truncated_integer(number)
}

pub fn ej_get_encounter_info_by_index(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1).unwrap_or(0) as usize;
    let arg2_present = !matches!(stack_val(state, 2), Val::Nil);
    let instance_id = if arg2_present {
        u32::from_stack(state, 2).unwrap_or(0)
    } else {
        borrow_state(state)?.encounter_journal.current_instance
    };
    let encounters = data::encounters_for_instance(instance_id);
    if index == 0 || index > encounters.len() {
        return Ok(0);
    }
    push_encounter_tuple(state, encounters[index - 1]);
    Ok(8)
}

pub fn ej_get_creature_info(state: &mut LuaState) -> LuaResult<u32> {
    let index = u32::from_stack(state, 1).unwrap_or(0) as usize;
    let arg2_present = !matches!(stack_val(state, 2), Val::Nil);
    let encounter_id = if arg2_present {
        u32::from_stack(state, 2).unwrap_or(0)
    } else {
        borrow_state(state)?.encounter_journal.current_encounter
    };
    let creatures = data::creatures_for_encounter(encounter_id);
    if index == 0 || index > creatures.len() {
        return Ok(0);
    }
    let c = creatures[index - 1];
    let name = create_string(state, c.name);
    let description = create_string(state, c.description);
    state.push(Val::Num(c.id as f64));
    state.push(name);
    state.push(description);
    state.push(Val::Num(c.display_id as f64));
    state.push(optional_file_data_id(c.icon_file_id));
    state.push(Val::Num(c.model_scene_id as f64));
    Ok(6)
}

fn optional_file_data_id(file_data_id: u32) -> Val {
    if file_data_id == 0 {
        Val::Nil
    } else {
        Val::Num(file_data_id as f64)
    }
}

pub fn ej_select_instance(state: &mut LuaState) -> LuaResult<u32> {
    let instance_id = u32::from_stack(state, 1).unwrap_or(0);
    let mut sim = borrow_state_mut(state)?;
    sim.encounter_journal.current_instance = instance_id;
    sim.encounter_journal.current_encounter = 0;
    if let Some(inst) = data::instance_by_id(instance_id) {
        sim.encounter_journal.is_raid = inst.is_raid;
    }
    Ok(0)
}

pub fn ej_select_encounter(state: &mut LuaState) -> LuaResult<u32> {
    let encounter_id = u32::from_stack(state, 1).unwrap_or(0);
    borrow_state_mut(state)?.encounter_journal.current_encounter = encounter_id;
    Ok(0)
}

pub fn ej_get_selected_instance(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.encounter_journal.current_instance;
    if id == 0 {
        return Ok(0);
    }
    state.push(Val::Num(id as f64));
    Ok(1)
}

pub fn ej_get_selected_encounter(state: &mut LuaState) -> LuaResult<u32> {
    let id = borrow_state(state)?.encounter_journal.current_encounter;
    if id == 0 {
        return Ok(0);
    }
    state.push(Val::Num(id as f64));
    Ok(1)
}

pub fn ej_get_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let difficulty = borrow_state(state)?.encounter_journal.difficulty;
    state.push(Val::Num(difficulty as f64));
    Ok(1)
}

pub fn ej_set_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    let difficulty = u32::from_stack(state, 1).unwrap_or(0);
    borrow_state_mut(state)?.encounter_journal.difficulty = difficulty;
    Ok(0)
}

pub fn ej_instance_is_raid(state: &mut LuaState) -> LuaResult<u32> {
    let is_raid = {
        let sim = borrow_state(state)?;
        let id = sim.encounter_journal.current_instance;
        data::instance_by_id(id)
            .map(|i| i.is_raid)
            .unwrap_or(sim.encounter_journal.is_raid)
    };
    state.push(Val::Bool(is_raid));
    Ok(1)
}

pub fn ej_is_valid_instance_difficulty(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    {
        return crate::c_api::c_encounter_journal_difficulty::ej_is_valid_instance_difficulty(
            state,
        );
    }
    // INFERRED: the table alone decides; Mists has no known mask of the host.
    #[cfg(feature = "client-mists")]
    {
        let difficulty = i32::from_stack(state, 1).unwrap_or(0);
        let valid =
            crate::c_api::map_difficulty::selected_instance_has_difficulty(state, difficulty)?;
        state.push(Val::Bool(valid));
        Ok(1)
    }
    // Wrath, Era and Anniversary load no adventure journal.
    #[cfg(not(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever",
        feature = "client-mists"
    )))]
    {
        let difficulty = u32::from_stack(state, 1).unwrap_or(0);
        state.push(Val::Bool(difficulty > 0));
        Ok(1)
    }
}

pub fn ej_get_section_path(state: &mut LuaState) -> LuaResult<u32> {
    let section_id = u32::from_stack(state, 1).unwrap_or(0);
    let mut path: Vec<&'static str> = Vec::new();
    let mut cursor = section_id;
    while cursor != 0 {
        let Some(row) = data::section_by_id(cursor) else {
            break;
        };
        path.push(row.title);
        cursor = row.parent_id;
        if path.len() >= 16 {
            break;
        }
    }
    path.reverse();
    let joined = path.join(" > ");
    let s = create_string(state, &joined);
    state.push(s);
    Ok(1)
}

/// The level tuning of the selected instance at the selected difficulty, 0 without one. The stock file gives it
/// to the tooltips of the links in the boss text. Era, Anniversary and Wrath load no journal.
pub fn ej_get_content_tuning_id(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever",
        feature = "client-mists"
    ))]
    let tuning = crate::c_api::map_difficulty::selected_content_tuning(state)?;
    #[cfg(not(any(
        feature = "retail-12-1-0",
        feature = "client-wowforever",
        feature = "client-mists"
    )))]
    let tuning = 0;
    state.push(Val::Num(f64::from(tuning)));
    Ok(1)
}

pub fn ej_handle_link_path(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn push_encounter_tuple(state: &mut LuaState, row: &data::Encounter) {
    let name = create_string(state, row.name);
    let description = create_string(state, row.description);
    let link = create_string(state, "");
    state.push(name);
    state.push(description);
    state.push(Val::Num(row.id as f64));
    state.push(Val::Num(row.first_section_id as f64));
    state.push(link);
    state.push(Val::Num(row.instance_id as f64));
    state.push(Val::Num(row.dungeon_encounter_id as f64));
    state.push(Val::Num(row.ui_map_id as f64));
}

fn push_instance_tuple(state: &mut LuaState, row: &data::Instance) {
    push_instance_base_tuple(state, row);
}

fn push_instance_legacy_tuple(state: &mut LuaState, row: &data::Instance) {
    let name = create_string(state, row.name);
    let description = create_string(state, row.description);
    state.push(name);
    state.push(description);
    state.push(Val::Num(row.bg_file_id as f64));
    state.push(Val::Num(row.button_file_id as f64));
    state.push(Val::Num(row.lore_file_id as f64));
    state.push(Val::Num(row.button_small_file_id as f64));
    state.push(Val::Num(row.area_id as f64));
    state.push(Val::Num(if row.is_raid { row.id as f64 } else { 0.0 }));
    state.push(Val::Bool(row.is_raid));
    state.push(Val::Num(row.map_id as f64));
    state.push(Val::Num(0.0));
    state.push(Val::Bool(row.is_raid));
}

fn push_instance_base_tuple(state: &mut LuaState, row: &data::Instance) {
    let name = create_string(state, row.name);
    let description = create_string(state, row.description);
    let link_dungeon_id = linked_lfd_dungeon_id(row);
    state.push(name);
    state.push(description);
    state.push(Val::Num(row.bg_file_id as f64));
    state.push(Val::Num(row.button_file_id as f64));
    state.push(Val::Num(row.lore_file_id as f64));
    state.push(Val::Num(row.button_small_file_id as f64));
    state.push(Val::Num(row.area_id as f64));
    state.push(Val::Num(if row.is_raid { row.id as f64 } else { 0.0 }));
    state.push(Val::Num(link_dungeon_id as f64));
}

fn linked_lfd_dungeon_id(row: &data::Instance) -> u32 {
    if row.is_raid {
        return 0;
    }
    if let Some(id) = crate::c_api::lfg_proposal_catalog::retail_normal_dungeon_id(row.name) {
        return id as u32;
    }
    match row.name {
        "Ara-Kara, City of Echoes" => 1201,
        "City of Threads" => 1202,
        "Mists of Tirna Scithe" => 1203,
        "The Stonevault" => 1204,
        "Grim Batol" => 1205,
        "The Dawnbreaker" => 1206,
        "Darkflame Cleft" => 1207,
        "The Rookery" => 1208,
        _ => row.id,
    }
}
