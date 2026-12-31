//! Legacy specialization globals.
//!
//! These functions predate `C_SpecializationInfo` and are published as plain
//! globals by Blizzard compatibility code. Keep them out of `c_api` so the
//! C API boundary contains only `C_*` namespace surfaces.

use crate::lua_api::game_data::CLASS_LABELS;
use crate::lua_api::globals::admin_spec::complete_specialization_change;
use crate::lua_api::globals::combat_verbs::targeting_cursor;
#[cfg(feature = "client-mists")]
use crate::lua_api::globals::real::mists_pet_specialization;
use crate::lua_api::globals::real::specialization_helpers::push_specialization_identity;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string};
use crate::lua_api::script_helpers::fire_named_event_state;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static};
use crate::specializations;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

type RustLuaFn = rilua::vm::closure::RustFn;

const CLASS_FILES: &[&str] = &[
    "WARRIOR",
    "PALADIN",
    "HUNTER",
    "ROGUE",
    "PRIEST",
    "DEATHKNIGHT",
    "SHAMAN",
    "MAGE",
    "WARLOCK",
    "MONK",
    "DRUID",
    "DEMONHUNTER",
    "EVOKER",
];

const LEGACY_SPECIALIZATION_GLOBALS: &[(&str, RustLuaFn)] = &[
    ("GetNumSpecGroups", get_num_spec_groups),
    ("GetNumSpecializations", get_num_specializations),
    ("GetSpecializationInfoByID", get_specialization_info_by_id),
    (
        "GetSpecializationNameForSpecID",
        get_specialization_name_for_spec_id,
    ),
    (
        "GetSpecializationInfoForClassID",
        get_specialization_info_for_class_id,
    ),
    ("GetInspectSpecialization", get_inspect_specialization),
    ("GetSpecializationRole", get_specialization_role),
    ("GetSpecializationRoleByID", get_specialization_role_by_id),
    ("GetSpecializationRoleEnum", get_specialization_role_enum),
    (
        "GetSpecializationRoleEnumByID",
        get_specialization_role_enum_by_id,
    ),
    ("GetLFGStringFromEnum", get_lfg_string_from_enum),
    ("SetSpecialization", set_specialization),
    ("AreTalentsLocked", are_talents_locked),
    #[cfg(modern_retail_api)]
    ("IsSpecializationActivateSpell", is_activation_spell),
    ("ConfirmTalentWipe", super::talent_wipe::confirm_wipe),
    (
        "CheckTalentMasterDist",
        super::talent_wipe::trainer_in_range,
    ),
];

// VERIFIED (R88h223): compare the converted ID's low 32 bits with one current value.
// UNKNOWN: the native runtime value and its transitions.
#[cfg(modern_retail_api)]
fn is_activation_spell(state: &mut LuaState) -> LuaResult<u32> {
    use crate::lua_bridge::FromStack;
    let spell = i64::from_stack(state, 1)? as u32;
    let activation_spell = borrow_state(state)?
        .player
        .specialization_activation_spell_id;
    state.push(Val::Bool(spell == activation_spell));
    Ok(1)
}

pub(crate) fn register_legacy_specialization_globals(state: &mut LuaState) -> LuaResult<()> {
    for (name, rust_fn) in LEGACY_SPECIALIZATION_GLOBALS {
        table_set_rust_fn_static(state, state.global, name, *rust_fn)?;
    }
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    table_set_rust_fn_static(
        state,
        state.global,
        "GetSpecializationInfoForSpecID",
        get_specialization_info_for_spec_id,
    )?;
    Ok(())
}

// INFERRED "R88g9 (native evidence pending)": IDs and fields come from the loaded specialization catalog.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn get_specialization_info_for_spec_id(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = match stack_val(state, 1) {
        Val::Num(number) => number as u32,
        _ => 0,
    };
    let Some(spec) = specializations::spec_by_id(spec_id) else {
        state.push(Val::Nil);
        let description = create_string(state, "");
        state.push(description);
        return Ok(2);
    };
    push_class_specialization_info(state, spec);
    Ok(9)
}

// INFERRED: preserve the legacy publication; the talent-edit permission is the
// modeled source shared with C_ClassTalents.CanEditTalents.
fn are_talents_locked(state: &mut LuaState) -> LuaResult<u32> {
    let locked = !borrow_state(state)?.talents.can_change_talents;
    state.push(Val::Bool(locked));
    Ok(1)
}

fn get_num_spec_groups(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-wowforever")]
    let count = borrow_state(state)?
        .talents
        .forever
        .spec_group_count()
        .into();
    #[cfg(not(feature = "client-wowforever"))]
    let count = 1.0;
    state.push(Val::Num(count));
    Ok(1)
}

/// Vanilla and TBC have talent trees and no specializations. Their
/// `TalentFrame_UpdateSpecInfoCache` reads a zero count as "handle pre-Mists
/// data" and takes the tabs from `GetNumTalentTabs`.
fn get_num_specializations(state: &mut LuaState) -> LuaResult<u32> {
    if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
        state.push(Val::Num(0.0));
        return Ok(1);
    }
    #[cfg(feature = "client-mists")]
    if mists_pet_specialization::is_pet_argument(state, 2) {
        state.push(Val::Num(mists_pet_specialization::COUNT as f64));
        return Ok(1);
    }
    let class_id = borrow_state(state)?.player.class_index.max(1) as u32;
    let count = specializations::specs_for_class(class_id).count() as f64;
    state.push(Val::Num(count));
    Ok(1)
}

fn get_specialization_info_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = match stack_val(state, 1) {
        Val::Num(n) => n as u32,
        _ => 0,
    };
    let Some(spec) = specializations::spec_by_id(spec_id) else {
        return Ok(0);
    };
    let class_index = spec.class_id.max(1) as usize - 1;
    let class_name = create_string(state, CLASS_LABELS.get(class_index).copied().unwrap_or(""));
    let class_file = create_string(state, CLASS_FILES.get(class_index).copied().unwrap_or(""));
    let spec_name = create_string(state, spec.name);
    let spec_description = create_string(state, spec.description);
    let spec_role = create_string(state, spec.role);
    state.push(Val::Num(spec.id as f64));
    state.push(spec_name);
    state.push(spec_description);
    state.push(Val::Num(spec.icon_file_data_id as f64));
    state.push(spec_role);
    state.push(class_file);
    state.push(class_name);
    Ok(7)
}

fn get_specialization_name_for_spec_id(state: &mut LuaState) -> LuaResult<u32> {
    let spec_id = match stack_val(state, 1) {
        Val::Num(n) => n as u32,
        _ => return Ok(0),
    };
    let Some(spec) = specializations::spec_by_id(spec_id) else {
        return Ok(0);
    };
    // The simulator's English catalog has no gender-specific name variants.
    let name = create_string(state, spec.name);
    state.push(name);
    Ok(1)
}

fn get_specialization_info_for_class_id(state: &mut LuaState) -> LuaResult<u32> {
    let class_id = match stack_val(state, 1) {
        Val::Num(n) => n as u32,
        _ => 0,
    };
    let spec_index = match stack_val(state, 2) {
        Val::Num(n) if n >= 1.0 => n as usize,
        _ => return Ok(0),
    };
    let Some(spec) = specializations::specs_for_class(class_id).nth(spec_index - 1) else {
        return Ok(0);
    };

    push_class_specialization_info(state, spec);
    Ok(9)
}

fn get_specialization_role(state: &mut LuaState) -> LuaResult<u32> {
    push_role_string(state, requested_spec_role)
}

fn push_role_string(
    state: &mut LuaState,
    role_lookup: fn(&LuaState) -> Option<&'static str>,
) -> LuaResult<u32> {
    let Some(role) = role_lookup(state) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let role = create_string(state, role);
    state.push(role);
    Ok(1)
}

fn get_specialization_role_enum(state: &mut LuaState) -> LuaResult<u32> {
    let Some(role) = requested_spec_role(state) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(role_enum_value(role)));
    Ok(1)
}

fn get_specialization_role_enum_by_id(state: &mut LuaState) -> LuaResult<u32> {
    let Some(role) = requested_spec_role_by_id(state) else {
        state.push(Val::Nil);
        return Ok(1);
    };
    state.push(Val::Num(role_enum_value(role)));
    Ok(1)
}

fn requested_spec_role_by_id(state: &LuaState) -> Option<&'static str> {
    let spec_id = match stack_val(state, 1) {
        Val::Num(n) => n as u32,
        _ => 0,
    };
    specializations::spec_by_id(spec_id).map(|spec| spec.role)
}

fn get_lfg_string_from_enum(state: &mut LuaState) -> LuaResult<u32> {
    let role = match stack_val(state, 1) {
        Val::Num(0.0) => "TANK",
        Val::Num(1.0) => "HEALER",
        Val::Num(_) => "DAMAGER",
        _ => "",
    };
    let role = create_string(state, role);
    state.push(role);
    Ok(1)
}

fn get_inspect_specialization(state: &mut LuaState) -> LuaResult<u32> {
    let unit = match stack_val(state, 1) {
        Val::Str(s) => state
            .gc
            .string_arena
            .get(s)
            .and_then(|lua_str| std::str::from_utf8(lua_str.data()).ok())
            .unwrap_or_default()
            .to_owned(),
        _ => String::new(),
    };
    if unit.is_empty() {
        state.push(Val::Num(0.0));
        return Ok(1);
    }

    let spec_id = active_player_spec(state).map_or(0.0, |spec| spec.id as f64);
    state.push(Val::Num(spec_id));
    super::unit_secret_predicates::finish_identity_restricted(state, &[&unit], 1)
}

fn get_specialization_role_by_id(state: &mut LuaState) -> LuaResult<u32> {
    push_role_string(state, requested_spec_role_by_id)
}

/// Legacy `SetSpecialization` switches the active spec instantly, unlike
/// `C_SpecializationInfo.SetSpecialization` which starts an activation cast.
fn set_specialization(state: &mut LuaState) -> LuaResult<u32> {
    #[cfg(feature = "client-mists")]
    if mists_pet_specialization::is_pet_argument(state, 2) {
        return mists_pet_specialization::learn(state);
    }
    let requested_index = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => 0,
    };
    let can_set = player_spec_by_index(state, requested_index).is_some();
    if can_set && let Some(results) = crate::c_api::c_spec::refuse_change_in_combat(state)? {
        return Ok(results);
    }
    if can_set {
        activate_specialization_now(state, requested_index.max(1))?;
    }
    state.push(Val::Bool(can_set));
    Ok(1)
}

fn activate_specialization_now(state: &mut LuaState, target_index: i32) -> LuaResult<()> {
    {
        let mut sim = borrow_state_mut(state)?;
        sim.player.pending_spec_change = None;
        sim.casting = None;
    }
    // INFERRED: a cast that waits for a unit ends as the running one does.
    targeting_cursor::cancel(state)?;
    complete_specialization_change(state, target_index)?;
    fire_named_event_state(state, "PLAYER_TALENT_UPDATE", &[]);
    fire_named_event_state(state, "ACTIVE_TALENT_GROUP_CHANGED", &[]);
    Ok(())
}

fn player_spec_by_index(
    state: &LuaState,
    requested_index: i32,
) -> Option<&'static specializations::SpecInfo> {
    let class_id = borrow_state(state).ok()?.player.class_index.max(1) as u32;
    let requested_spec_index = requested_index.max(1);
    specializations::specs_for_class(class_id).nth((requested_spec_index - 1) as usize)
}

fn active_player_spec(state: &LuaState) -> Option<&'static specializations::SpecInfo> {
    let (class_id, active_spec_index) = {
        let sim = borrow_state(state).ok()?;
        (
            sim.player.class_index.max(1) as u32,
            sim.player.active_spec_index,
        )
    };
    let active_spec_index = active_spec_index.max(1);
    specializations::specs_for_class(class_id).nth((active_spec_index - 1) as usize)
}

fn requested_spec_role(state: &LuaState) -> Option<&'static str> {
    #[cfg(feature = "client-mists")]
    if mists_pet_specialization::is_pet_argument(state, 3) {
        return mists_pet_specialization::requested(state).map(|spec| spec.role);
    }
    let requested_index = match stack_val(state, 1) {
        Val::Num(n) => n as i32,
        _ => 1,
    };
    requested_or_active_spec(state, requested_index).map(|spec| spec.role)
}

fn requested_or_active_spec(
    state: &LuaState,
    requested_index: i32,
) -> Option<&'static specializations::SpecInfo> {
    let (class_id, active_spec_index) = {
        let sim = borrow_state(state).ok()?;
        (
            sim.player.class_index.max(1) as u32,
            sim.player.active_spec_index,
        )
    };
    let requested_spec_index = requested_index.max(1);
    specializations::specs_for_class(class_id)
        .nth((requested_spec_index - 1) as usize)
        .or_else(|| {
            let active_spec_index = active_spec_index.max(1);
            specializations::specs_for_class(class_id).nth((active_spec_index - 1) as usize)
        })
}

fn push_class_specialization_info(state: &mut LuaState, spec: &specializations::SpecInfo) {
    push_specialization_identity(state, spec);
    state.push(Val::Bool(false));
    state.push(Val::Bool(true));
    state.push(Val::Nil);
    state.push(Val::Nil);
}

fn role_enum_value(role: &str) -> f64 {
    match role {
        "TANK" => 0.0,
        "HEALER" => 1.0,
        _ => 2.0,
    }
}
