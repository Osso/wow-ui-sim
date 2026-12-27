//! Glue-only character-creation members of the Classic screens (Mists, Era,
//! Anniversary) that `CharacterCreate_Shared.lua` calls.

mod catalog;
mod customization;
mod events;
mod queries;
mod state;
mod submit;

use super::{
    get_character_create_facing, set_character_create_facing, set_in_character_create,
    set_selected_preview_gear_type,
};
use crate::c_api::ensure_namespace;
use crate::lua_api::methods::table_set_static;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(crate) use catalog::{class, race_by_name};
pub(crate) use events::{EventArg, LIST_EVENT, defer};
pub(crate) use state::ClassicCreation;
pub(crate) use submit::server_character_limit;

const SCREEN_MEMBERS: &[(&str, rilua::RustFn)] = &[
    ("GetCharacterCreateFacing", get_character_create_facing),
    ("SetCharacterCreateFacing", set_character_create_facing),
    ("SetSelectedPreviewGearType", set_selected_preview_gear_type),
    ("GetCreateBackgroundModel", get_create_background_model),
];

/// Permanent gap: the simulator renders no 3D customization scene or model.
const UNRENDERED_MEMBERS: &[&str] = &[
    "UpdateCustomizationScene",
    "SetPortraitTexture",
    "SetPreviewFrame",
    "UpdatePreviewFrameModel",
    "SetFaceCustomizeCamera",
    "SetCharCustomizeFrame",
    "SetCharCustomizeBackground",
    "SetPaidService",
    "SetCharacterTemplate",
    "ClearCharacterTemplate",
];

/// Members that also exist outside Glue as Lua defaults, so leaving a Glue
/// screen must not remove them.
const DEFAULT_BACKED_MEMBERS: &[&str] = &[
    "GetAvailableRaces",
    "GetAvailableClasses",
    "GetSelectedRace",
    "SetSelectedRace",
    "GetSelectedClass",
    "SetSelectedClass",
    "GetSelectedSex",
    "SetSelectedSex",
    "GetFactionForRace",
    "GetNameForRace",
    "ResetCharCustomize",
    "IsViewingAlteredForm",
    "SetViewingAlteredForm",
    "GetCharacterCreateFacing",
    "SetCharacterCreateFacing",
    "GetCreateBackgroundModel",
    "CreateCharacter",
];

pub(super) fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    if !is_glue {
        unregister(state);
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_CharacterCreation")?;
    for &(name, function) in members() {
        table_set_rust_fn_static(state, namespace, name, function)?;
    }
    for &name in UNRENDERED_MEMBERS {
        table_set_rust_fn_static(state, namespace, name, unrendered_model_call)?;
    }
    table_set_rust_fn_static(
        state,
        state.global,
        "SetInCharacterCreate",
        set_in_character_create,
    )
}

fn members() -> impl Iterator<Item = &'static (&'static str, rilua::RustFn)> {
    [
        SCREEN_MEMBERS,
        queries::MEMBERS,
        customization::MEMBERS,
        submit::MEMBERS,
    ]
    .into_iter()
    .flatten()
}

fn unregister(state: &mut LuaState) {
    let global = Val::Table(state.global);
    table_set_static(state, global, "SetInCharacterCreate", Val::Nil);
    let Val::Table(namespace) = LuaApiMut::get_global_val(state, "C_CharacterCreation") else {
        return;
    };
    let names = members()
        .map(|&(name, _)| name)
        .chain(UNRENDERED_MEMBERS.iter().copied());
    for name in names.filter(|name| !DEFAULT_BACKED_MEMBERS.contains(name)) {
        table_set_static(state, Val::Table(namespace), name, Val::Nil);
    }
}

fn unrendered_model_call(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}

/// No 3D scene exists, so the screen gets no background model.
fn get_create_background_model(state: &mut LuaState) -> LuaResult<u32> {
    state.push(Val::Nil);
    Ok(1)
}
