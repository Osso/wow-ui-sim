//! Supplied snapshots of modified instances. No active affix schedule is assumed.

#[derive(Debug, Default, Clone)]
pub struct ModifiedInstanceInfo {
    pub lfr_item_level: Option<u32>,
    pub normal_item_level: Option<u32>,
    pub heroic_item_level: Option<u32>,
    pub mythic_item_level: Option<u32>,
    pub ui_texture_kit: String,
    pub description: String,
}

use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::WowForever | ClientProfile::Ptr) {
        // Forever and PTR UIModifiedInstanceDocumentation.lua:11.
        let ns = super::ensure_namespace(state, "C_ModifiedInstance")?;
        return crate::lua_bridge::table_set_rust_fn_static(
            state,
            ns,
            "GetModifiedInstanceInfoFromMapID",
            read_modified_instance,
        );
    }
    if !crate::client_profile::registers_retail_12_1_models() {
        return Ok(());
    }
    // Retail UIModifiedInstanceDocumentation.lua:11–24,35–44.
    super::register_namespace_function_from_r88y(
        state,
        "C_ModifiedInstance",
        "GetModifiedInstanceInfoFromMapID",
        read_modified_instance,
    )
}

fn read_modified_instance(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = u32::from_stack(state, 1)?;
    let data = borrow_state(state)?
        .world
        .modified_instances
        .get(&map_id)
        .cloned();
    let Some(data) = data else { return Ok(0) };
    let result = create_table(state);
    state.push(result);
    fill_modified_instance_fields(state, result, &data);
    Ok(1)
}

fn fill_modified_instance_fields(state: &mut LuaState, result: Val, data: &ModifiedInstanceInfo) {
    let texture_kit = create_string(state, &data.ui_texture_kit);
    let description = create_string(state, &data.description);
    table_set(state, result, "uiTextureKit", texture_kit);
    table_set(state, result, "description", description);
    for (field, value) in [
        ("lfrItemLevel", data.lfr_item_level),
        ("normalItemLevel", data.normal_item_level),
        ("heroicItemLevel", data.heroic_item_level),
        ("mythicItemLevel", data.mythic_item_level),
    ] {
        if let Some(level) = value {
            table_set(state, result, field, Val::Num(f64::from(level)));
        }
    }
}
