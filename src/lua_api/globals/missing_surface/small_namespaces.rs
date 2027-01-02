use crate::lua_api::methods::create_string;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set;
use crate::lua_bridge::stack_val;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use sim_base::c_api::c_soulbind_tree::SOULBINDS;
use sim_system::lua_api::globals::missing_surface::small_namespaces::C_BANK_METHODS;
use sim_system::lua_api::globals::missing_surface::small_namespaces::C_CONSOLE_METHODS;
use sim_system::lua_api::globals::missing_surface::small_namespaces::C_EVENT_UTILS_METHODS;
use sim_system::lua_api::globals::missing_surface::small_namespaces::C_MAP_METHODS;
use sim_system::lua_api::globals::missing_surface::small_namespaces::C_TROPHY_HALL_METHODS;
use sim_system::lua_api::globals::missing_surface::small_namespaces::C_VIGNETTE_INFO_METHODS;
use sim_system::lua_api::globals::missing_surface::small_namespaces::c_pvp_get_custom_victory_stat_id;
use sim_system::lua_api::globals::missing_surface::small_namespaces::c_pvp_get_pvp_talents_unlocked_level;
use sim_system::lua_api::globals::missing_surface::small_namespaces::c_pvp_get_war_mode_reward_bonus_default;
use sim_system::lua_api::globals::missing_surface::small_namespaces::c_pvp_is_active_battlefield;
use sim_system::lua_api::globals::missing_surface::small_namespaces::c_soulbinds_get_active_soulbind_id;
use sim_system::lua_api::globals::missing_surface::small_namespaces::empty_soulbind_model_scene;
use sim_system::lua_api::globals::missing_surface::small_namespaces::register_flat_namespace;

pub(super) fn register_small_namespaces(state: &mut LuaState) -> LuaResult<()> {
    register_flat_namespace(state, "C_TrophyHall", C_TROPHY_HALL_METHODS)?;
    #[cfg(not(feature = "client-wrath"))]
    register_flat_namespace(
        state,
        "C_AssistedCombat",
        crate::c_api::c_assisted_combat_action::METHODS,
    )?;
    register_flat_namespace(state, "C_Map", C_MAP_METHODS)?;
    register_flat_namespace(state, "C_PvP", C_PVP_METHODS)?;
    if crate::client_profile::ACTIVE.is_classic() {
        register_flat_namespace(state, "C_PvP", CLASSIC_C_PVP_METHODS)?;
    }
    match crate::client_profile::ACTIVE {
        crate::client_profile::ClientProfile::Wrath => {}
        _ => {
            register_flat_namespace(state, "C_LossOfControl", C_LOSS_OF_CONTROL_METHODS)?;
            // Forever PlayerScriptDocumentation.lua:1195; both Classic captures have it.
            table_set_rust_fn_static(
                state,
                state.global,
                "HasFullControl",
                crate::c_api::c_loss_of_control::has_full_control,
            )?;
        }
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
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    register_flat_namespace(
        state,
        "C_Covenants",
        crate::c_api::covenant_display::METHODS,
    )?;
    register_flat_namespace(state, "C_Soulbinds", C_SOULBINDS_METHODS)?;
    crate::c_api::c_soulbind_tree::register(state)?;
    crate::c_api::level_link::register(state)?;
    register_flat_namespace(state, "C_EventUtils", C_EVENT_UTILS_METHODS)?;
    Ok(())
}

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
    (
        "GetPvpTalentsUnlockedLevel",
        c_pvp_get_pvp_talents_unlocked_level,
    ),
    (
        "GetWarModeRewardBonusDefault",
        c_pvp_get_war_mode_reward_bonus_default,
    ),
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
    (
        "GetWorldPvPWaitTime",
        super::super::pvp_probes::get_world_pvp_wait_time,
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

const C_SOULBINDS_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetActiveSoulbindID", c_soulbinds_get_active_soulbind_id),
    ("GetSoulbindData", c_soulbinds_get_soulbind_data),
];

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

fn c_soulbinds_get_soulbind_data(state: &mut LuaState) -> LuaResult<u32> {
    let soulbind_id = match stack_val(state, 1) {
        Val::Num(value) if value.is_finite() => value as i32,
        _ => 0,
    };
    let (id, name, covenant_id, texture_kit) = SOULBINDS
        .iter()
        .find(|soulbind| soulbind.id == soulbind_id)
        .map_or((0, "", 0, ""), |soulbind| {
            (
                soulbind.id,
                soulbind.name,
                soulbind.covenant_id,
                soulbind.texture_kit,
            )
        });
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
