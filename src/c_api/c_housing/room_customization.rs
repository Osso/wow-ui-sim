//! INFERRED host observations for room customization catalogs.
use crate::lua_api::methods::borrow_state_mut;
use crate::lua_bridge::{FromStack, TableBuilder};
use rilua::LuaResult;
use rilua::vm::state::LuaState;
use std::collections::{BTreeMap, BTreeSet};

#[derive(Clone, Debug, Default)]
pub(crate) struct RoomCustomizationState {
    pub themes: BTreeMap<i32, String>,
    pub wallpapers: BTreeMap<i32, Vec<Wallpaper>>,
    pub variants: BTreeSet<(i32, i32)>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(deny_unknown_fields, rename_all = "camelCase")]
pub(crate) struct Wallpaper {
    pub name: String,
    #[serde(rename = "roomComponentTextureRecID")]
    pub record_id: i32,
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetHousingThemeNames", supply_themes)?
        .set_function("SetHousingRoomWallpapers", supply_wallpapers)?
        .set_function("SetHousingRoomVariantSupport", supply_variant)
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
