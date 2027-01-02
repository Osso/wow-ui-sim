//! `C_EncounterJournal` namespace and `EJ_*` legacy globals — the data
//! surface behind the Adventure Guide. Backed by static tables in
//! `crates/sim-data/data/blizzard/encounter_journal.rs` (regenerated via `wow-cli generate
//! encounter-journal`) and per-session state in `SimState.encounter_journal`.
//!
//! Schema parity:
//!
//! - `C_EncounterJournal.GetEncounterInfo` — 8-tuple matching the official
//!   retail return: `(name, description, encounterID, rootSectionID,
//!   linkSection, journalInstanceID, dungeonEncounterID, instanceID)`.
//! - `C_EncounterJournal.GetInstanceInfo` — 9-tuple: `(name, description,
//!   bgImage, buttonImage1, loreImage, buttonImage2, dungeonAreaMapID,
//!   linkRaidID, linkDungeonID)`. Image fields are returned as fileDataIDs
//!   (numbers) per the real DBC schema.
//! - `C_EncounterJournal.GetSectionInfo` — table per
//!   `vendor/wow-ui-source/.../EncounterJournalDocumentation` with at least
//!   `spellID`, `headerType`, `description`, `title`, `siblingSectionID`,
//!   `firstChildSectionID`.
//! - `C_EncounterJournal.GetLootInfo` / `GetLootInfoByIndex` — table with
//!   `name`, `icon`, `itemQuality`, `itemID`, `link`, `slot`, `armorType`,
//!   `encounterID`, `displayAsPerPlayerLoot` (always false here).
//!
//! `EJ_*` legacy globals route through the same data, with state held
//! in `SimState.encounter_journal` rather than Lua globals.

use super::ensure_namespace;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaApiMut;
use rilua::LuaResult;
use rilua::vm::closure::RustFn;
use rilua::vm::state::LuaState;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_content_tuning_id;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_creature_info;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_current_tier;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_difficulty;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_encounter_info;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_encounter_info_by_index;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_instance_by_index;
#[cfg(modern_retail_api)]
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_instance_for_map;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_instance_info;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_map_encounter;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_num_tiers;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_section_path;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_selected_encounter;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_selected_instance;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_get_tier_info;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_handle_link_path;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_instance_is_raid;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_is_valid_instance_difficulty;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_select_encounter;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_select_instance;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_select_tier;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::ej_set_difficulty;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::get_encounter_info;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::get_instance_for_game_map;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::get_instance_info;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::get_section_icon_flags;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::get_section_info;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::get_slot_filter;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::initialize_selected_tier;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::noop;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::noop_global;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::reset_slot_filter;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::set_slot_filter;
use sim_quests::lua_api::globals::missing_surface::encounter_journal::set_tab;

mod loot;
mod search;

const ENCOUNTER_JOURNAL_FUNCTIONS: &[(&str, RustFn)] = &[
    ("GetEncounterInfo", get_encounter_info),
    ("GetInstanceInfo", get_instance_info),
    ("GetInstanceForGameMap", get_instance_for_game_map),
    ("GetSectionInfo", get_section_info),
    ("GetLootInfo", loot::get_loot_info),
    ("GetLootInfoByIndex", loot::get_loot_info_by_index),
    ("GetSectionIconFlags", get_section_icon_flags),
    ("InstanceHasLoot", loot::instance_has_loot),
    ("GetSlotFilter", get_slot_filter),
    ("SetSlotFilter", set_slot_filter),
    ("ResetSlotFilter", reset_slot_filter),
    ("SetTab", set_tab),
    ("OnOpen", noop),
    ("OnClose", noop),
    ("InitalizeSelectedTier", initialize_selected_tier),
    ("StartArathiRPE", noop),
];

const EJ_GLOBAL_FUNCTIONS: &[(&str, RustFn)] = &[
    ("EJ_GetNumTiers", ej_get_num_tiers),
    ("EJ_GetTierInfo", ej_get_tier_info),
    ("EJ_GetCurrentTier", ej_get_current_tier),
    ("EJ_SelectTier", ej_select_tier),
    #[cfg(modern_retail_api)]
    ("EJ_GetInstanceForMap", ej_get_instance_for_map),
    ("EJ_GetInstanceInfo", ej_get_instance_info),
    ("EJ_GetInstanceByIndex", ej_get_instance_by_index),
    ("EJ_GetEncounterInfo", ej_get_encounter_info),
    ("EJ_GetEncounterInfoByIndex", ej_get_encounter_info_by_index),
    ("EJ_GetMapEncounter", ej_get_map_encounter),
    ("EJ_GetCreatureInfo", ej_get_creature_info),
    ("EJ_SelectInstance", ej_select_instance),
    ("EJ_SelectEncounter", ej_select_encounter),
    ("EJ_GetSelectedInstance", ej_get_selected_instance),
    ("EJ_GetSelectedEncounter", ej_get_selected_encounter),
    ("EJ_GetDifficulty", ej_get_difficulty),
    ("EJ_SetDifficulty", ej_set_difficulty),
    ("EJ_InstanceIsRaid", ej_instance_is_raid),
    (
        "EJ_IsValidInstanceDifficulty",
        ej_is_valid_instance_difficulty,
    ),
    ("EJ_GetNumLoot", loot::ej_get_num_loot),
    (
        "EJ_GetLootInfoByIndex",
        loot::ej_get_loot_info_by_index_global,
    ),
    ("EJ_GetLootFilter", loot::ej_get_loot_filter),
    ("EJ_SetLootFilter", loot::ej_set_loot_filter),
    ("EJ_ResetLootFilter", loot::ej_reset_loot_filter),
    ("EJ_GetInvTypeSortOrder", loot::ej_get_inv_type_sort_order),
    (
        "EJ_GetNumEncountersForLootByIndex",
        loot::ej_get_num_encounters_for_loot_by_index,
    ),
    ("EJ_IsLootListOutOfDate", loot::ej_is_loot_list_out_of_date),
    ("EJ_GetSectionPath", ej_get_section_path),
    ("EJ_GetContentTuningID", ej_get_content_tuning_id),
    ("EJ_SetSearch", search::ej_set_search),
    ("EJ_ClearSearch", search::ej_clear_search),
    ("EJ_EndSearch", search::ej_end_search),
    ("EJ_GetSearchSize", search::ej_get_search_size),
    ("EJ_GetSearchProgress", search::ej_get_search_progress),
    ("EJ_GetNumSearchResults", search::ej_get_num_search_results),
    ("EJ_GetSearchResult", search::ej_get_search_result),
    ("EJ_IsSearchFinished", search::ej_is_search_finished),
    ("EJ_HandleLinkPath", ej_handle_link_path),
    ("EJ_HideLootJournalPanel", noop_global),
    ("EJ_HideNonInstancePanels", noop_global),
    ("EJ_HideSuggestPanel", noop_global),
    ("EJ_HideTutorialsPanel", noop_global),
];

// ---------------------------------------------------------------------------
// Registration
// ---------------------------------------------------------------------------

pub(super) fn register_encounter_journal_surface(state: &mut LuaState) -> LuaResult<()> {
    register_encounter_journal_functions(state)?;
    #[cfg(any(feature = "retail-12-1-0", feature = "client-wowforever"))]
    crate::c_api::c_encounter_journal_difficulty::register(state)?;
    crate::c_api::c_raid_locks::register(state)?;
    crate::c_api::c_adventure_journal::register(state)?;
    Ok(())
}

fn register_encounter_journal_functions(state: &mut LuaState) -> LuaResult<()> {
    let table_ref = ensure_namespace(state, "C_EncounterJournal")?;
    for &(name, handler) in ENCOUNTER_JOURNAL_FUNCTIONS {
        table_set_rust_fn_static(state, table_ref, name, handler)?;
    }
    Ok(())
}

pub(crate) fn register_ej_globals(lua: &mut rilua::Lua) -> LuaResult<()> {
    for &(name, handler) in EJ_GLOBAL_FUNCTIONS {
        LuaApiMut::register_function(lua, name, handler)?;
    }
    Ok(())
}
