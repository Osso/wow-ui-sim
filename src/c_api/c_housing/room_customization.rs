//! INFERRED host observations for room customization catalogs.
use super::recently_used::remember;
use crate::c_api::helpers::{allocate_lua_value_from_json, ensure_namespace, set_table_array};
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
    pub recent_themes: Vec<i32>,
    pub recent_wallpapers: Vec<i32>,
}

#[derive(Clone, Debug, serde::Deserialize, serde::Serialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct RoomComponent {
    #[serde(rename = "roomGUID")]
    pub(super) room_guid: String,
    #[serde(rename = "type")]
    pub(super) component_type: i32,
    #[serde(rename = "componentID")]
    pub(super) component_id: i32,
    pub(super) can_be_customized: bool,
    pub(super) current_theme_set: Option<i32>,
    pub(super) available_theme_sets: Vec<i32>,
    current_wallpaper: Option<i32>,
    #[serde(rename = "currentRoomComponentTextureRecID")]
    pub(super) current_texture: Option<i32>,
    ceiling_type: i32,
    pub(super) door_type: i32,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub struct Wallpaper {
    pub name: String,
    #[serde(rename = "roomComponentTextureRecID")]
    pub record_id: i32,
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
        ("GetHoveredRoomComponentInfo", hovered_component),
        ("IsHoveringRoomComponent", is_hovering_component),
        ("GetSelectedRoomComponentInfo", selected_component),
        ("IsRoomComponentSelected", is_component_selected),
        ("ClearTargetRoomComponent", clear_component_selection),
        ("ApplyThemeToSelectedRoomComponent", apply_theme),
        ("ApplyWallpaperToSelectedRoomComponent", apply_wallpaper),
        ("SetRoomComponentCeilingType", set_ceiling_type),
    ] {
        table_set_rust_fn_static(state, ns, name, function)?;
    }
    Ok(())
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
    serde_json::from_str(&json).map_err(|err| runtime_error(format!("room component: {err}")))
}

fn supply_hovered(state: &mut LuaState) -> LuaResult<u32> {
    let component = read_component(state)?;
    borrow_state_mut(state)?.housing.room_customization.hovered = component;
    Ok(0)
}

fn supply_selected(state: &mut LuaState) -> LuaResult<u32> {
    let component = read_component(state)?;
    borrow_state_mut(state)?.housing.room_customization.selected = component;
    Ok(0)
}

fn push_component(state: &mut LuaState, component: Option<RoomComponent>) -> LuaResult<u32> {
    let json = serde_json::to_value(component)
        .map_err(|err| runtime_error(format!("room component: {err}")))?;
    let result = allocate_lua_value_from_json(state, &json);
    state.push(result);
    Ok(1)
}

fn hovered_component(state: &mut LuaState) -> LuaResult<u32> {
    let component = borrow_state(state)?
        .housing
        .room_customization
        .hovered
        .clone();
    push_component(state, component)
}

fn selected_component(state: &mut LuaState) -> LuaResult<u32> {
    let component = borrow_state(state)?
        .housing
        .room_customization
        .selected
        .clone();
    push_component(state, component)
}

fn is_hovering_component(state: &mut LuaState) -> LuaResult<u32> {
    let hovering = borrow_state(state)?
        .housing
        .room_customization
        .hovered
        .is_some();
    state.push(Val::Bool(hovering));
    Ok(1)
}

fn is_component_selected(state: &mut LuaState) -> LuaResult<u32> {
    let selected = borrow_state(state)?
        .housing
        .room_customization
        .selected
        .is_some();
    state.push(Val::Bool(selected));
    Ok(1)
}

fn clear_component_selection(state: &mut LuaState) -> LuaResult<u32> {
    borrow_state_mut(state)?.housing.room_customization.selected = None;
    Ok(0)
}

// VERIFIED: HousingCustomizeModeUIDocumentation.lua:46–55,68–77,332–342,419–426.
// INFERRED: accept changes only to supplied, customizable component observations.
fn apply_theme(state: &mut LuaState) -> LuaResult<u32> {
    let theme = selector(&authenticate_arguments(state)?, 0)?;
    change_selected_component(state, |catalog, component| {
        if !component.available_theme_sets.contains(&theme)
            || component.current_theme_set == Some(theme)
        {
            return false;
        }
        component.current_theme_set = Some(theme);
        remember(&mut catalog.recent_themes, theme);
        true
    })
}

fn apply_wallpaper(state: &mut LuaState) -> LuaResult<u32> {
    let texture = selector(&authenticate_arguments(state)?, 0)?;
    change_selected_component(state, |catalog, component| {
        let available = catalog
            .wallpapers
            .get(&component.component_type)
            .is_some_and(|records| records.iter().any(|record| record.record_id == texture));
        if !available || component.current_texture == Some(texture) {
            return false;
        }
        // The selector names the texture record, not the separate wallpaper ID.
        component.current_texture = Some(texture);
        remember(&mut catalog.recent_wallpapers, texture);
        true
    })
}

fn set_ceiling_type(state: &mut LuaState) -> LuaResult<u32> {
    let args = authenticate_arguments(state)?;
    let room = String::from_stack(state, 1)?;
    let id = selector(&args, 1)?;
    let ceiling_type = selector(&args, 2)?;
    // VERIFIED: PlayerHousingConstantsDocumentation.lua:383–391,483–496.
    const CEILING: i32 = 3;
    const FLAT: i32 = 0;
    const VAULTED: i32 = 1;
    change_selected_component(state, |catalog, component| {
        let supported = ceiling_type == FLAT
            || (ceiling_type == VAULTED && catalog.variants.contains(&(id, ceiling_type)));
        if component.room_guid != room
            || component.component_id != id
            || component.component_type != CEILING
            || !supported
            || component.ceiling_type == ceiling_type
        {
            return false;
        }
        component.ceiling_type = ceiling_type;
        true
    })
}

fn change_selected_component(
    state: &mut LuaState,
    change: impl Fn(&mut RoomCustomizationState, &mut RoomComponent) -> bool,
) -> LuaResult<u32> {
    let identity = {
        let mut sim = borrow_state_mut(state)?;
        let catalog = &mut sim.housing.room_customization;
        let Some(mut selected) = catalog.selected.clone() else {
            return Ok(0);
        };
        if !selected.can_be_customized || !change(catalog, &mut selected) {
            return Ok(0);
        }
        let identity = (selected.room_guid.clone(), selected.component_id);
        catalog.selected = Some(selected);
        identity
    };
    super::room_requests::publish_change(state, &identity.0, identity.1)?;
    Ok(0)
}
