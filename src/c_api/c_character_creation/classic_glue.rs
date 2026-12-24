//! Glue-only character-creation members of the Classic screens (Mists, Era,
//! Anniversary) that `CharacterCreate_Shared.lua` calls.

use super::{set_in_character_create, set_selected_preview_gear_type};
use crate::c_api::ensure_namespace;
use crate::lua_api::methods::table_set_static;
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

pub(super) fn update_registration(state: &mut LuaState, is_glue: bool) -> LuaResult<()> {
    if !is_glue {
        unregister(state);
        return Ok(());
    }
    let namespace = ensure_namespace(state, "C_CharacterCreation")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "SetSelectedPreviewGearType",
        set_selected_preview_gear_type,
    )?;
    table_set_rust_fn_static(
        state,
        namespace,
        "UpdateCustomizationScene",
        update_customization_scene,
    )?;
    table_set_rust_fn_static(
        state,
        state.global,
        "SetInCharacterCreate",
        set_in_character_create,
    )
}

fn unregister(state: &mut LuaState) {
    let global = Val::Table(state.global);
    table_set_static(state, global, "SetInCharacterCreate", Val::Nil);
    if let Val::Table(namespace) = LuaApiMut::get_global_val(state, "C_CharacterCreation") {
        for member in ["SetSelectedPreviewGearType", "UpdateCustomizationScene"] {
            table_set_static(state, Val::Table(namespace), member, Val::Nil);
        }
    }
}

/// Permanent gap: the simulator renders no 3D customization scene.
fn update_customization_scene(_state: &mut LuaState) -> LuaResult<u32> {
    Ok(0)
}
