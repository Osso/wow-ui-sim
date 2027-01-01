//! Small C_* namespace registrations that were previously flat stubs.
//!
//! Migrates entries off the namespace stub tables:
//!
//! - `C_TrophyHall.GetTrophyInfo()` — nil (no trophy data in simulator)
//! - `C_Map.IsMapValidForNavigation(uiMapID)` — false (no nav mesh)
//! - `C_PvP.IsMatchConsideredArena()` — false (not in arena by default)
//! - `C_LossOfControl.*` — supplied per-unit active effect queries
//! - `C_Bank.HasFullBankAccess()` — true (permissive default)
//! - `C_VignetteInfo.*` — empty vignette set for world-map refreshes
//! - `C_EventUtils.*` — backed by the generated WoW event registry

use super::ensure_namespace;
use crate::c_api::helpers::lua_text_bytes;
use crate::lua_api::globals::real::stdlib_arguments::usage_error;
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::create_table;
use crate::lua_api::methods::table_set;
use crate::lua_bridge::{FromStack, stack_val, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

/// Look up (or create) the namespace table and register each
/// `(Lua name, RustFn)` pair on it. Keeps the main registrar a
/// per-namespace pipeline.
pub fn register_flat_namespace(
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

pub const C_TROPHY_HALL_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] =
    &[("GetTrophyInfo", c_trophy_hall_get_trophy_info)];

pub const C_MAP_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] =
    &[("IsMapValidForNavigation", c_map_is_map_valid_for_navigation)];

pub const C_BANK_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] =
    &[("HasFullBankAccess", c_bank_has_full_bank_access)];

pub const C_VIGNETTE_INFO_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetVignettes", c_vignette_info_get_vignettes),
    ("GetVignetteInfo", c_vignette_info_get_vignette_info),
];

pub const C_EVENT_UTILS_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("IsEventValid", c_event_utils_is_event_valid),
    ("IsCallbackEvent", c_event_utils_is_callback_event),
];

pub const C_CONSOLE_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    ("GetAllCommands", crate::c_api::c_console::get_all_commands),
    ("GetColorFromType", c_console_get_color_from_type),
];

fn c_trophy_hall_get_trophy_info(_state: &mut LuaState) -> LuaResult<u32> {
    // No trophy-hall data in the simulator.
    Ok(0)
}

fn c_map_is_map_valid_for_navigation(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Bool(false));
    Ok(1)
}

pub fn c_pvp_is_active_battlefield(state: &mut LuaState) -> LuaResult<u32> {
    let active = borrow_state(state)?.is_active_battlefield;
    state.push(Val::Bool(active));
    Ok(1)
}

pub fn c_pvp_get_custom_victory_stat_id(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(0.0));
    Ok(1)
}

pub fn c_pvp_get_pvp_talents_unlocked_level(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Num(
        crate::c_api::c_pvp::war_mode::TALENT_UNLOCK_LEVEL.into(),
    ));
    Ok(1)
}

pub fn c_pvp_get_war_mode_reward_bonus_default(state: &mut LuaState) -> LuaResult<u32> {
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

fn c_event_utils_is_event_valid(state: &mut LuaState) -> LuaResult<u32> {
    let Some(name) = lua_text_bytes(state, stack_val(state, 1)) else {
        let usage = "Usage: local valid = C_EventUtils.IsEventValid(eventName)";
        return Err(usage_error(state, 1, usage));
    };
    let name = String::from_utf8_lossy(&name);
    state.push(Val::Bool(crate::event::is_frame_event(&name)));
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

pub fn c_soulbinds_get_active_soulbind_id(state: &mut LuaState) -> LuaResult<u32> {
    let id = crate::c_api::c_soulbind_tree::active_id(state)?;
    state.push(Val::Num(f64::from(id)));
    Ok(1)
}

// 3D presentation is outside the simulator. These IDs describe no actor.
pub fn empty_soulbind_model_scene(state: &mut LuaState) -> Val {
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

pub fn soulbind_info(soulbind_id: i32) -> (i32, &'static str, i32, &'static str) {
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
