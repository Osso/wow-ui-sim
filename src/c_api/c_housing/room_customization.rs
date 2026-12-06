//! INFERRED host observations for room customization catalogs.
use crate::c_api::helpers::{ensure_namespace, set_table_array};
use crate::c_api::patch_12_0_7_inputs::{authenticate_arguments, integer_selector};
use crate::lua_api::methods::{
    borrow_state, borrow_state_mut, create_string, create_table, table_set_static,
};
use crate::lua_bridge::{FromStack, TableBuilder, table_set_rust_fn_static};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub struct RoomCustomizationState {
    pub themes: BTreeMap<i32, String>,
    pub wallpapers: BTreeMap<i32, Vec<Wallpaper>>,
    pub variants: BTreeSet<(i32, i32)>,
    pub hovered: Option<RoomComponent>,
    pub selected: Option<RoomComponent>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Wallpaper {
    pub name: String,
    #[serde(rename = "roomComponentTextureRecID")]
    pub record_id: i32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RoomComponent {
    #[serde(rename = "roomGUID")]
    pub room_guid: String,
    #[serde(rename = "type")]
    pub component_type: i32,
    #[serde(rename = "componentID")]
    pub component_id: i32,
    pub can_be_customized: bool,
    pub current_theme_set: Option<i32>,
    pub available_theme_sets: Vec<i32>,
    pub current_wallpaper: Option<i32>,
    #[serde(rename = "currentRoomComponentTextureRecID")]
    pub current_texture: Option<i32>,
    pub ceiling_type: i32,
    pub door_type: i32,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingThemeNames", supply_themes)?
        .set_function("SetHousingRoomWallpapers", supply_wallpapers)?
        .set_function("SetHousingRoomVariantSupport", supply_variant)?
        .set_function("SetHousingHoveredRoomComponent", supply_hovered)?
        .set_function("SetHousingSelectedRoomComponent", supply_selected)
}

fn supply_themes(state: &mut LuaState) -> LuaResult<u32> {
    let json = String::from_stack(state, 1)?;
    let themes = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("SetHousingThemeNames: {err}")))?;
    borrow_state_mut(state)?.housing.room_customization.themes = themes;
    Ok(0)
}

fn supply_wallpapers(state: &mut LuaState) -> LuaResult<u32> {
    let component_type = i32::from_stack(state, 1)?;
    let json = String::from_stack(state, 2)?;
    let wallpapers = serde_json::from_str(&json)
        .map_err(|err| rilua::runtime_error(format!("SetHousingRoomWallpapers: {err}")))?;
    borrow_state_mut(state)?
        .housing
        .room_customization
        .wallpapers
        .insert(component_type, wallpapers);
    Ok(0)
}

fn supply_variant(state: &mut LuaState) -> LuaResult<u32> {
    let key = (i32::from_stack(state, 1)?, i32::from_stack(state, 2)?);
    let supported = bool::from_stack(state, 3)?;
    let mut sim = borrow_state_mut(state)?;
    let variants = &mut sim.housing.room_customization.variants;
    if supported {
        variants.insert(key);
    } else {
        variants.remove(&key);
    }
    Ok(0)
}

// VERIFIED: Retail HousingCustomizeModeUIDocumentation.lua:215–245,297–312,472–479.
pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    let ns = ensure_namespace(state, "C_HousingCustomizeMode")?;
    for (name, function) in [
        ("GetThemeSetInfo", theme_name as rilua::RustFn),
        ("GetWallpapersForRoomComponentType", room_wallpapers),
        ("RoomComponentSupportsVariant", supports_variant),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    register_component_queries(state, ns)
}

fn selector(args: &[Val], index: usize) -> LuaResult<i32> {
    args.get(index)
        .copied()
        .and_then(integer_selector)
        .ok_or_else(|| runtime_error("room customization selector must be an integer"))
}

fn theme_name(state: &mut LuaState) -> LuaResult<u32> {
    let id = selector(&authenticate_arguments(state)?, 0)?;
    let name = borrow_state(state)?
        .housing
        .room_customization
        .themes
        .get(&id)
        .cloned();
    let value = name.map_or(Val::Nil, |name| create_string(state, &name));
    state.push(value);
    Ok(1)
}

fn room_wallpapers(state: &mut LuaState) -> LuaResult<u32> {
    let component_type = selector(&authenticate_arguments(state)?, 0)?;
    let wallpapers = borrow_state(state)?
        .housing
        .room_customization
        .wallpapers
        .get(&component_type)
        .cloned()
        .unwrap_or_default();
    let table = create_table(state);
    state.push(table);
    for (index, wallpaper) in wallpapers.iter().enumerate() {
        let row = push_wallpaper(state, wallpaper);
        set_table_array(state, table, (index + 1) as i64, row);
        state.top -= 1;
    }
    Ok(1)
}

fn push_wallpaper(state: &mut LuaState, wallpaper: &Wallpaper) -> Val {
    let row = create_table(state);
    state.push(row);
    let name = create_string(state, &wallpaper.name);
    table_set_static(state, row, "name", name);
    table_set_static(
        state,
        row,
        "roomComponentTextureRecID",
        Val::Num(f64::from(wallpaper.record_id)),
    );
    row
}

fn supports_variant(state: &mut LuaState) -> LuaResult<u32> {
    let args = authenticate_arguments(state)?;
    let key = (selector(&args, 0)?, selector(&args, 1)?);
    let supported = borrow_state(state)?
        .housing
        .room_customization
        .variants
        .contains(&key);
    state.push(Val::Bool(supported));
    Ok(1)
}

fn read_component(state: &mut LuaState) -> LuaResult<Option<RoomComponent>> {
    let json = String::from_stack(state, 1)?;
    serde_json::from_str(&json)
        .map_err(|err| runtime_error(format!("housing room component: {err}")))
}

fn supply_hovered(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_component(state)?;
    borrow_state_mut(state)?.housing.room_customization.hovered = value;
    Ok(0)
}

fn supply_selected(state: &mut LuaState) -> LuaResult<u32> {
    let value = read_component(state)?;
    borrow_state_mut(state)?.housing.room_customization.selected = value;
    Ok(0)
}

// VERIFIED: Retail HousingCustomizeModeUIDocumentation.lua:89–92,114–122,205–213,277–295.
fn register_component_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    for (name, function) in [
        (
            "GetHoveredRoomComponentInfo",
            hovered_component as rilua::RustFn,
        ),
        ("IsHoveringRoomComponent", is_hovered),
        ("GetSelectedRoomComponentInfo", selected_component),
        ("IsRoomComponentSelected", is_selected),
        ("ClearTargetRoomComponent", clear_selected),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
}

fn hovered_component(state: &mut LuaState) -> LuaResult<u32> {
    let observed = borrow_state(state)?
        .housing
        .room_customization
        .hovered
        .clone();
    push_component(state, observed)
}

fn selected_component(state: &mut LuaState) -> LuaResult<u32> {
    let observed = borrow_state(state)?
        .housing
        .room_customization
        .selected
        .clone();
    push_component(state, observed)
}

fn is_hovered(state: &mut LuaState) -> LuaResult<u32> {
    let hovered = borrow_state(state)?
        .housing
        .room_customization
        .hovered
        .is_some();
    state.push(Val::Bool(hovered));
    Ok(1)
}

fn is_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?
        .housing
        .room_customization
        .selected
        .is_some();
    state.push(Val::Bool(selected));
    Ok(1)
}

fn clear_selected(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.housing.room_customization.selected = None;
    Ok(0)
}

fn push_component(state: &mut LuaState, observed: Option<RoomComponent>) -> LuaResult<u32> {
    let Some(component) = observed else {
        state.push(Val::Nil);
        return Ok(1);
    };
    let row = create_table(state);
    state.push(row);
    let room_guid = create_string(state, &component.room_guid);
    table_set_static(state, row, "roomGUID", room_guid);
    table_set_static(
        state,
        row,
        "canBeCustomized",
        Val::Bool(component.can_be_customized),
    );
    set_component_numbers(state, row, &component);
    let themes = create_table(state);
    state.push(themes);
    for (index, theme) in component.available_theme_sets.iter().enumerate() {
        set_table_array(
            state,
            themes,
            (index + 1) as i64,
            Val::Num(f64::from(*theme)),
        );
    }
    table_set_static(state, row, "availableThemeSets", themes);
    state.top -= 1;
    Ok(1)
}

fn set_component_numbers(state: &mut LuaState, table: Val, component: &RoomComponent) {
    for (name, value) in [
        ("type", Some(component.component_type)),
        ("componentID", Some(component.component_id)),
        ("currentThemeSet", component.current_theme_set),
        ("currentWallpaper", component.current_wallpaper),
        (
            "currentRoomComponentTextureRecID",
            component.current_texture,
        ),
        ("ceilingType", Some(component.ceiling_type)),
        ("doorType", Some(component.door_type)),
    ] {
        table_set_static(
            state,
            table,
            name,
            value.map_or(Val::Nil, |n| Val::Num(f64::from(n))),
        );
    }
}
