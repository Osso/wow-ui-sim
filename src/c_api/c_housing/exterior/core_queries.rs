//! Core fixture presentation from the same selection used by the mutation path.

use crate::c_api::c_housing::exterior::{ExteriorCoreFixture, ExteriorCoreFixtureOption};
use crate::c_api::helpers::allocate_lua_value_from_json;
use crate::lua_api::methods::borrow_state;
use crate::lua_bridge::{stack_val, table_set_rust_fn_static, val_to_i32};
use rilua::table_security::unwrap_secret;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, Val};
use serde_json::{Value, json};

pub(super) fn register(state: &mut LuaState, namespace: GcRef<Table>) -> LuaResult<()> {
    // Retail HouseExteriorUIDocumentation.lua:16–28.
    table_set_rust_fn_static(state, namespace, "GetCoreFixtureOptionsInfo", options_info)
}

fn read_fixture_type(state: &LuaState) -> LuaResult<i32> {
    let value = unwrap_secret(state, stack_val(state, 1))?;
    val_to_i32(value, 1)
}

fn options_info(state: &mut LuaState) -> LuaResult<u32> {
    let fixture_type = read_fixture_type(state)?;
    let info = {
        let sim = borrow_state(state)?;
        sim.housing
            .exterior
            .core_fixtures
            .get(&fixture_type)
            .and_then(project_options)
    };
    let value = info.map_or(Val::Nil, |info| allocate_lua_value_from_json(state, &info));
    state.push(value);
    Ok(1)
}

fn project_options(core: &ExteriorCoreFixture) -> Option<Value> {
    let selected = core
        .options
        .iter()
        .find(|row| row.fixture_id == core.selected_fixture_id)?;
    let style_id = selected.style_fixture_id.unwrap_or(selected.fixture_id);
    let styles: Vec<_> = core
        .options
        .iter()
        .filter(|row| row.style_fixture_id.is_none())
        .map(project_option)
        .collect();
    let variants: Vec<_> = core
        .options
        .iter()
        .filter(|row| row.style_fixture_id.unwrap_or(row.fixture_id) == style_id)
        .map(project_option)
        .collect();
    Some(json!({
        "selectedStyleFixtureID": style_id,
        "selectedVariantFixtureID": selected.fixture_id,
        "styleOptions": styles,
        "currentStyleVariantOptions": variants,
    }))
}

fn project_option(option: &ExteriorCoreFixtureOption) -> Value {
    json!({
        "fixtureID": option.fixture_id,
        "name": option.name,
        "typeID": option.type_id,
        "typeName": option.type_name,
        "isLocked": option.is_locked,
        "isInvalid": option.is_invalid,
        "reasonString": option.reason,
        "colorID": option.color_id,
    })
}
