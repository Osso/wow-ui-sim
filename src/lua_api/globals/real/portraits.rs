//! Resolves portrait art from simulator observations and the current unit.

use crate::lua_api::globals::{targeting_verbs::resolve_unit_snapshot, unit_misc};
use crate::lua_api::methods::{borrow_state, call_function_state, table_get};
use crate::lua_bridge::{FromStack, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaApiMut, LuaResult, Val};

const UNKNOWN_PORTRAIT: &[u8] = b"Interface\\ICONS\\INV_Misc_QuestionMark";
const CLASS_PORTRAITS: &[u8] = b"Interface\\TargetingFrame\\UI-Classes-Circles";

pub(crate) fn register(lua: &mut rilua::Lua) -> crate::Result<()> {
    // Retail UnitDocumentation.lua:563–572; Forever:572–581.
    LuaApiMut::register_function(lua, "SetPortraitTexture", set_unit_portrait)?;
    // Retail UnitDocumentation.lua:575–583; Forever:584–592.
    LuaApiMut::register_function(
        lua,
        "SetPortraitTextureFromCreatureDisplayID",
        set_creature_portrait,
    )?;
    Ok(())
}

fn set_unit_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let texture = stack_val(state, 1);
    if matches!(texture, Val::Nil) {
        return Ok(0);
    }
    let unit = Option::<String>::from_stack(state, 2)?.unwrap_or_default();
    apply_unit_portrait(state, texture, &unit)
}

pub(crate) fn apply_unit_portrait(
    state: &mut LuaState,
    texture: Val,
    unit: &str,
) -> LuaResult<u32> {
    if unit_misc::unit_identity_is_secret(state, unit)? {
        return apply_portrait_file(state, texture, None);
    }
    let (file, class) = resolve_unit_art(state, unit)?;
    if let Some(class) = class
        && file.is_none()
        && let Some(coords) = class_portrait_coords(state, class)?
    {
        let art = Val::Str(state.gc.intern_string_static(CLASS_PORTRAITS));
        call_texture_method(state, texture, b"SetTexture", &[art])?;
        call_texture_method(state, texture, b"SetTexCoord", &coords)?;
        return Ok(0);
    }
    apply_portrait_file(state, texture, file)?;
    let full_texture = [Val::Num(0.0), Val::Num(1.0), Val::Num(0.0), Val::Num(1.0)];
    call_texture_method(state, texture, b"SetTexCoord", &full_texture)?;
    Ok(0)
}

fn resolve_unit_art(
    state: &LuaState,
    unit: &str,
) -> LuaResult<(Option<u32>, Option<&'static str>)> {
    let sim = borrow_state(state)?;
    let file = unit_misc::existing_guid_for_unit(&sim, unit)
        .and_then(|guid| sim.unit_portraits.get(&guid).copied());
    let class = resolve_unit_snapshot(&sim, unit)
        .filter(|snapshot| snapshot.is_player)
        .map(|snapshot| crate::lua_api::game_data::class_info_by_index(snapshot.class_index).1);
    Ok((file, class))
}

fn class_portrait_coords(state: &mut LuaState, class: &str) -> LuaResult<Option<[Val; 4]>> {
    let coords = table_get(state, Val::Table(state.global), "CLASS_ICON_TCOORDS");
    let coords = table_get(state, coords, class);
    if !matches!(coords, Val::Table(_)) {
        return Ok(None);
    }
    let mut bounds = [Val::Nil; 4];
    for (index, bound) in bounds.iter_mut().enumerate() {
        *bound = state.gettable(coords, Val::Num((index + 1) as f64))?;
    }
    Ok(Some(bounds))
}

fn set_creature_portrait(state: &mut LuaState) -> LuaResult<u32> {
    let texture = stack_val(state, 1);
    if matches!(texture, Val::Nil) {
        return Ok(0);
    }
    let display = Option::<u32>::from_stack(state, 2)?;
    let file = {
        let sim = borrow_state(state)?;
        display.and_then(|display| sim.creature_portraits.get(&display).copied())
    };
    apply_portrait_file(state, texture, file)
}

pub(crate) fn apply_portrait_file(
    state: &mut LuaState,
    texture: Val,
    file: Option<u32>,
) -> LuaResult<u32> {
    let art = match file {
        Some(file) => Val::Num(file.into()),
        None => Val::Str(state.gc.intern_string_static(UNKNOWN_PORTRAIT)),
    };
    call_texture_method(state, texture, b"SetTexture", &[art])?;
    Ok(0)
}

fn call_texture_method(
    state: &mut LuaState,
    texture: Val,
    method: &'static [u8],
    values: &[Val],
) -> LuaResult<()> {
    let key = state.gc.intern_string_static(method);
    let setter = state.gettable(texture, Val::Str(key))?;
    let mut args = Vec::with_capacity(1 + values.len());
    args.push(texture);
    args.extend_from_slice(values);
    call_function_state(state, setter, &args)?;
    Ok(())
}
