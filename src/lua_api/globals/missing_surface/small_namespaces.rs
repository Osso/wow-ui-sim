//! Small C_* namespace registrations that were previously flat stubs.
//!
//! Migrates 9 entries off the namespace stub tables:
//!
//! - `C_TrophyHall.GetTrophyInfo()` — nil (no trophy data in simulator)
//! - `C_GarrisonInfo.HasGarrison()` — false (garrison not simulated)
//! - `C_GarrisonInfo.GetGarrisonType()` — 0 (no garrison type)
//! - `C_AssistedCombat.*` — empty rotation/action spell state by default
//! - `C_Map.IsMapValidForNavigation(uiMapID)` — false (no nav mesh)
//! - `C_PvP.IsMatchConsideredArena()` — false (not in arena by default)
//! - `C_LossOfControl.*` — supplied per-unit active effect queries
//! - `C_Bank.HasFullBankAccess()` — true (permissive default)
//! - `C_VignetteInfo.*` — empty vignette set for world-map refreshes
//! - `C_EventUtils.*` — backed by the generated WoW event registry

use super::{ensure_namespace, set_table_array};
use crate::c_api::helpers::lua_text_bytes;
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register_small_namespaces(state: &mut LuaState) -> LuaResult<()> {
    register_flat_namespace(state, "C_TrophyHall", C_TROPHY_HALL_METHODS)?;
    register_flat_namespace(state, "C_GarrisonInfo", C_GARRISON_INFO_METHODS)?;
    register_flat_namespace(state, "C_AssistedCombat", C_ASSISTED_COMBAT_METHODS)?;
    register_flat_namespace(state, "C_Map", C_MAP_METHODS)?;
    register_flat_namespace(state, "C_PvP", C_PVP_METHODS)?;
    if crate::client_profile::ACTIVE.is_classic() {
        register_flat_namespace(state, "C_PvP", CLASSIC_C_PVP_METHODS)?;
    }
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Wrath => {}
        _ => register_flat_namespace(state, "C_LossOfControl", C_LOSS_OF_CONTROL_METHODS)?,
    }
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        // Forever PlayerScriptDocumentation.lua:1195.
        table_set_rust_fn_static(
            state,
            state.global,
            "HasFullControl",
            crate::c_api::c_loss_of_control::has_full_control,
        )?;
    }
    register_other_small_namespaces(state)
}

fn register_other_small_namespaces(state: &mut LuaState) -> LuaResult<()> {
    register_flat_namespace(state, "C_Bank", C_BANK_METHODS)?;
    crate::c_api::new_items::register(state)?;
    if !crate::client_profile::ACTIVE.uses_vignette_info_model() {
        register_flat_namespace(state, "C_VignetteInfo", C_VIGNETTE_INFO_METHODS)?;
    }

    register_flat_namespace(state, "C_Console", C_CONSOLE_METHODS)?;
    register_flat_namespace(state, "C_Covenants", C_COVENANTS_METHODS)?;
    register_flat_namespace(state, "C_Soulbinds", C_SOULBINDS_METHODS)?;
    crate::c_api::c_soulbind_tree::register(state)?;
    crate::c_api::level_link::register(state)?;
    register_flat_namespace(state, "C_EventUtils", C_EVENT_UTILS_METHODS)?;
    Ok(())
}

/// Look up (or create) the namespace table and register each
/// `(Lua name, RustFn)` pair on it. Keeps the main registrar a
/// per-namespace pipeline.
fn register_flat_namespace(
    state: &mut LuaState,
    namespace: &'static str,
    methods: &[(&'static str, rilua::vm::closure::RustFn)],
) -> LuaResult<()> {
    let ns = ensure_namespace(state, namespace)?;
    for (name, func) in methods {
        table_set_rust_fn_static(state, ns, name, *func)?;
    }
    Ok(())
}

const C_TROPHY_HALL_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] =
    &[("GetTrophyInfo", c_trophy_hall_get_trophy_info)];

const C_GARRISON_INFO_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("HasGarrison", c_garrison_info_has_garrison),
    ("GetGarrisonType", c_garrison_info_get_garrison_type),
];

const C_ASSISTED_COMBAT_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    (
        "GetActionSpell",
        crate::c_api::c_assisted_combat_action::query_action_spell,
    ),
    ("GetNextCastSpell", c_assisted_combat_get_next_cast_spell),
    ("GetRotationSpells", c_assisted_combat_get_rotation_spells),
    ("IsAvailable", c_assisted_combat_is_available),
];

const C_MAP_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] =
    &[("IsMapValidForNavigation", c_map_is_map_valid_for_navigation)];

const C_PVP_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetActiveMatchState", c_pvp_get_active_match_state),
    ("GetCustomVictoryStatID", c_pvp_get_custom_victory_stat_id),
    (
        "JoinBattlefield",
        super::super::battlefield_verbs::join_battlefield,
    ),
    (
        "GetRandomBGInfo",
        super::super::pvp_probes::get_random_bg_info,
    ),
    (
        "GetRandomEpicBGInfo",
        super::super::pvp_probes::get_random_epic_bg_info,
    ),
    ("IsActiveBattlefield", c_pvp_is_active_battlefield),
    ("IsMatchConsideredArena", c_pvp_is_match_considered_arena),
    ("IsRatedArena", c_pvp_is_rated_arena),
    ("IsRatedBattleground", c_pvp_is_rated_battleground),
    ("IsRatedMap", c_pvp_is_rated_map),
    ("IsRatedSoloRBG", c_pvp_is_rated_solo_rbg),
    ("IsRatedSoloShuffle", c_pvp_is_rated_solo_shuffle),
    ("IsSoloRBG", c_pvp_is_solo_rbg),
    (
        "GetPvpTalentsUnlockedLevel",
        c_pvp_get_pvp_talents_unlocked_level,
    ),
    (
        "GetWarModeRewardBonusDefault",
        c_pvp_get_war_mode_reward_bonus_default,
    ),
    #[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
    ("GetWarModeRewardBonus", c_pvp_get_war_mode_reward_bonus),
];

/// Retail, PTR and Forever do not have these members, and no file that they load calls one.
const CLASSIC_C_PVP_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    (
        "GetHolidayBGInfo",
        super::super::pvp_probes::get_holiday_bg_info,
    ),
    (
        "GetWorldPVPAreaInfo",
        super::super::pvp_probes::get_world_pvp_area_info,
    ),
    ("GetLocklistMap", super::super::pvp_probes::get_locklist_map),
    (
        "GetLocklistMapName",
        super::super::pvp_probes::get_locklist_map_name,
    ),
    ("SetLocklistMap", super::super::pvp_probes::set_locklist_map),
    (
        "ClearLocklistMap",
        super::super::pvp_probes::clear_locklist_map,
    ),
];

const C_LOSS_OF_CONTROL_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    (
        "GetActiveLossOfControlData",
        crate::c_api::c_loss_of_control::query_player_data,
    ),
    (
        "GetActiveLossOfControlDataCount",
        crate::c_api::c_loss_of_control::query_player_count,
    ),
    (
        "GetActiveLossOfControlDataCountByUnit",
        crate::c_api::c_loss_of_control::query_unit_count,
    ),
    (
        "GetActiveLossOfControlDataByUnit",
        crate::c_api::c_loss_of_control::query_unit_data,
    ),
    (
        "GetActiveLossOfControlDuration",
        crate::c_api::c_loss_of_control::query_duration,
    ),
];

const C_BANK_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] =
    &[("HasFullBankAccess", c_bank_has_full_bank_access)];

const C_VIGNETTE_INFO_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetVignettes", c_vignette_info_get_vignettes),
    ("GetVignetteInfo", c_vignette_info_get_vignette_info),
];

const C_EVENT_UTILS_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("IsEventValid", c_event_utils_is_event_valid),
    ("IsCallbackEvent", c_event_utils_is_callback_event),
];

const C_CONSOLE_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetAllCommands", crate::c_api::c_console::get_all_commands),
    ("GetColorFromType", c_console_get_color_from_type),
];

const C_COVENANTS_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetCovenantData", c_covenants_get_covenant_data),
    #[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
    ("GetActiveCovenantID", c_covenants_get_active_covenant_id),
    ("GetCovenantIDs", c_covenants_get_covenant_ids),
];

const C_SOULBINDS_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetActiveSoulbindID", c_soulbinds_get_active_soulbind_id),
    ("GetSoulbindData", c_soulbinds_get_soulbind_data),
    ("GetConduitCollection", c_soulbinds_get_conduit_collection),
    (
        "GetConduitCollectionData",
        c_soulbinds_get_conduit_collection_data,
    ),
    ("IsConduitInstalled", c_soulbinds_is_conduit_installed),
];

fn c_trophy_hall_get_trophy_info(_state: &mut LuaState) -> LuaResult<u32> {
    // No trophy-hall data in the simulator.
    Ok(0)
}

fn c_garrison_info_has_garrison(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_garrison_info_get_garrison_type(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn c_assisted_combat_get_next_cast_spell(state: &mut LuaState) -> LuaResult<u32> {
    let spell_id = borrow_state(state)?.assisted_combat.next_cast_spell_id;
    match spell_id {
        Some(spell_id) => state.push(Val::Num(spell_id as f64)),
        None => state.push(Val::Nil),
    }
    Ok(1)
}

fn c_assisted_combat_get_rotation_spells(state: &mut LuaState) -> LuaResult<u32> {
    let spells = create_table(state);
    state.push(spells);
    Ok(1)
}

fn c_assisted_combat_is_available(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    let reason = create_string(state, "Not available");
    state.push(reason);
    Ok(2)
}

fn c_map_is_map_valid_for_navigation(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_is_match_considered_arena(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_is_active_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.is_active_battlefield;
    state.push(Val::Bool(active));
    Ok(1)
}

fn c_pvp_get_active_match_state(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ))]
    {
        crate::c_api::pvp_match_type::active_match_state(state)
    }
    #[cfg(not(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )))]
    {
        state.push(Val::Num(0.0));
        Ok(1)
    }
}

fn c_pvp_get_custom_victory_stat_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn c_pvp_is_rated_arena(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_is_rated_battleground(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_is_rated_map(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_is_rated_solo_rbg(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_is_rated_solo_shuffle(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_is_solo_rbg(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

fn c_pvp_get_pvp_talents_unlocked_level(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(
        crate::c_api::c_pvp::war_mode::TALENT_UNLOCK_LEVEL.into(),
    ));
    Ok(1)
}

fn c_pvp_get_war_mode_reward_bonus_default(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(10.0));
    Ok(1)
}

#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
fn c_pvp_get_war_mode_reward_bonus(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(10.0));
    Ok(1)
}

fn c_bank_has_full_bank_access(state: &mut LuaState) -> LuaResult<u32> {
    // Permissive default — simulator grants full bank access.
    state.push(Val::Bool(true));
    Ok(1)
}

fn c_vignette_info_get_vignettes(state: &mut LuaState) -> LuaResult<u32> {
    let vignettes = create_table(state);
    state.push(vignettes);
    Ok(1)
}

fn c_vignette_info_get_vignette_info(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

const IS_EVENT_VALID_USAGE: &str = "Usage: local valid = C_EventUtils.IsEventValid(eventName)";

fn c_event_utils_is_event_valid(state: &mut LuaState) -> LuaResult<u32> {
    let name = lua_text_bytes(state, stack_val(state, 1));
    if name.is_none() && crate::client_profile::ACTIVE.is_examined_client() {
        return Err(usage_error(state, 1, IS_EVENT_VALID_USAGE));
    }
    let name = String::from_utf8(name.unwrap_or_default()).unwrap_or_default();
    let is_valid = crate::event::valid_events::is_frame_event_for_lua(&name);
    state.push(Val::Bool(is_valid));
    Ok(1)
}

fn c_event_utils_is_callback_event(state: &mut LuaState) -> LuaResult<u32> {
    let event_name = String::from_stack(state, 1).unwrap_or_default();
    state.push(Val::Bool(crate::event::is_callback_event(&event_name)));
    Ok(1)
}

fn c_console_get_color_from_type(state: &mut LuaState) -> LuaResult<u32> {
    let color = create_table(state);
    table_set(state, color, "r", Val::Num(1.0));
    table_set(state, color, "g", Val::Num(1.0));
    table_set(state, color, "b", Val::Num(1.0));
    table_set(state, color, "a", Val::Num(1.0));
    state.push(color);
    Ok(1)
}

fn c_covenants_get_covenant_data(state: &mut LuaState) -> LuaResult<u32> {
    let covenant_id = match crate::lua_bridge::stack_val(state, 1) {
        Val::Num(value) if value.is_finite() => value as i32,
        _ => 0,
    };
    let (id, name, texture_kit, soulbind_ids) = covenant_info(covenant_id);
    let covenant = create_table(state);
    let name = create_string(state, name);
    let texture_kit = create_string(state, texture_kit);
    let soulbinds = soulbind_ids_table(state, soulbind_ids);
    table_set(state, covenant, "ID", Val::Num(id as f64));
    table_set(state, covenant, "name", name);
    table_set(state, covenant, "textureKit", texture_kit);
    table_set(state, covenant, "soulbindIDs", soulbinds);
    #[cfg(feature = "retail-12-1-5")]
    crate::c_api::covenant_display::publish(state, covenant, id);
    state.push(covenant);
    Ok(1)
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn c_covenants_get_active_covenant_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

fn c_covenants_get_covenant_ids(state: &mut LuaState) -> LuaResult<u32> {
    let ids = create_table(state);
    if let Val::Table(table_ref) = &ids {
        for (index, value) in [1_i32, 2, 3, 4].into_iter().enumerate() {
            if let Some(table) = state.gc.tables.get_mut(*table_ref) {
                let _ = table.raw_set(
                    Val::Num((index + 1) as f64),
                    Val::Num(value as f64),
                    &state.gc.string_arena,
                );
            }
        }
    }
    state.push(ids);
    Ok(1)
}

fn c_soulbinds_get_active_soulbind_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::c_api::c_soulbind_tree::active_id(state)?;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

fn c_soulbinds_get_soulbind_data(state: &mut LuaState) -> LuaResult<u32> {
    let soulbind_id = match crate::lua_bridge::stack_val(state, 1) {
        Val::Num(value) if value.is_finite() => value as i32,
        _ => 0,
    };
    let (id, name, covenant_id, texture_kit) = soulbind_info(soulbind_id);
    let soulbind = create_table(state);
    let name = create_string(state, name);
    let description = create_string(state, "");
    let texture_kit = create_string(state, texture_kit);
    let tree = crate::c_api::c_soulbind_tree::project_tree(state, id)?;
    let model_scene_data = empty_soulbind_model_scene(state);
    table_set(state, soulbind, "ID", Val::Num(id as f64));
    table_set(state, soulbind, "name", name);
    table_set(state, soulbind, "description", description);
    table_set(state, soulbind, "textureKit", texture_kit);
    table_set(state, soulbind, "covenantID", Val::Num(covenant_id as f64));
    table_set(state, soulbind, "unlocked", Val::Bool(true));
    table_set(state, soulbind, "cvarIndex", Val::Num(0.0));
    table_set(state, soulbind, "tree", tree);
    table_set(state, soulbind, "modelSceneData", model_scene_data);
    table_set(state, soulbind, "activationSoundKitID", Val::Num(0.0));
    state.push(soulbind);
    Ok(1)
}

// 3D presentation is outside the simulator. These IDs describe no actor.
fn empty_soulbind_model_scene(state: &mut LuaState) -> Val {
    let model_scene_data = create_table(state);
    table_set(state, model_scene_data, "modelSceneActorID", Val::Num(0.0));
    table_set(
        state,
        model_scene_data,
        "creatureDisplayInfoID",
        Val::Num(0.0),
    );
    model_scene_data
}

fn covenant_info(covenant_id: i32) -> (i32, &'static str, &'static str, &'static [i32]) {
    match covenant_id {
        1 => (1, "Kyrian", "Kyrian", &[1, 2, 3]),
        2 => (2, "Venthyr", "Venthyr", &[4, 5, 6]),
        3 => (3, "Night Fae", "NightFae", &[7, 8, 9]),
        4 => (4, "Necrolord", "Necrolord", &[10, 11, 12]),
        _ => (0, "None", "", &[]),
    }
}

fn soulbind_ids_table(state: &mut LuaState, soulbind_ids: &[i32]) -> Val {
    let table = create_table(state);
    for (index, soulbind_id) in soulbind_ids.iter().copied().enumerate() {
        set_table_array(state, table, index as i64 + 1, Val::Num(soulbind_id as f64));
    }
    table
}

fn soulbind_info(soulbind_id: i32) -> (i32, &'static str, i32, &'static str) {
    match soulbind_id {
        1 => (1, "Pelagos", 1, "Pelagos"),
        2 => (2, "Kleia", 1, "Kleia"),
        3 => (3, "Forgelite Prime Mikanikos", 1, "Mikanikos"),
        4 => (4, "Nadjia the Mistblade", 2, "Nadjia"),
        5 => (5, "Theotar the Mad Duke", 2, "Theotar"),
        6 => (6, "General Draven", 2, "Draven"),
        7 => (7, "Niya", 3, "Niya"),
        8 => (8, "Dreamweaver", 3, "Dreamweaver"),
        9 => (9, "Korayn", 3, "Korayn"),
        10 => (10, "Plague Deviser Marileth", 4, "Marileth"),
        11 => (11, "Emeni", 4, "Emeni"),
        12 => (12, "Bonesmith Heirmir", 4, "Heirmir"),
        _ => (0, "", 0, ""),
    }
}

fn c_soulbinds_get_conduit_collection(state: &mut LuaState) -> LuaResult<u32> {
    let conduits = create_table(state);
    state.push(conduits);
    Ok(1)
}

fn c_soulbinds_get_conduit_collection_data(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

fn c_soulbinds_is_conduit_installed(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}
