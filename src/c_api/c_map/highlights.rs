//! Host-selected map highlight geometry and artwork (R88h140).

use crate::lua_api::methods::{borrow_state, create_string};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_api::methods::{borrow_state_mut, table_get, val_to_string};
use crate::lua_bridge::{FromStack, table_set_rust_fn_static};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use crate::lua_bridge::{TableBuilder, stack_val};
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};
use std::ops::RangeInclusive;

#[derive(Clone, Debug)]
pub(crate) struct Region {
    x: RangeInclusive<f64>,
    y: RangeInclusive<f64>,
    file_id: u32,
    atlas: Option<String>,
    placement: [f64; 6],
}

// MapDocumentation.lua:264–286 (Retail/Forever); :213 (classic prior surface).
pub(super) fn register(state: &mut LuaState, table: super::LuaTableRef) -> LuaResult<()> {
    use crate::client_profile::{ACTIVE, ClientProfile};
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::Wrath) {
        return Ok(());
    }
    table_set_rust_fn_static(state, table, "GetMapHighlightInfoAtPosition", query)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetMapHighlights", replace_regions)
}

fn query(state: &mut LuaState) -> LuaResult<u32> {
    let Some(region) = query_region(state)? else {
        return Ok(0);
    };
    let atlas = region
        .atlas
        .as_ref()
        .map_or(Val::Nil, |name| create_string(state, name));
    state.push(Val::Num(f64::from(region.file_id)));
    state.push(atlas);
    for component in region.placement {
        state.push(Val::Num(component));
    }
    Ok(8)
}

fn query_region(state: &LuaState) -> LuaResult<Option<Region>> {
    let sim = borrow_state(state)?;
    if sim.map_highlights.is_empty() {
        return Ok(None);
    }
    let id = i32::from_stack(state, 1)?;
    let x = f64::from_stack(state, 2)?;
    let y = f64::from_stack(state, 3)?;
    let Some(regions) = sim.map_highlights.get(&id) else {
        return Ok(None);
    };
    Ok(nearest_region(regions, x, y).cloned())
}

fn nearest_region(regions: &[Region], x: f64, y: f64) -> Option<&Region> {
    // R88h140: inclusive rectangles with a squared center-distance comparison.
    // INFERRED: a tie keeps the first supplied candidate; native order is unknown.
    regions
        .iter()
        .filter(|region| region.x.contains(&x) && region.y.contains(&y))
        .map(|region| (distance_to_center(region, x, y), region))
        .min_by(|a, b| a.0.total_cmp(&b.0))
        .map(|(_, region)| region)
}

fn distance_to_center(region: &Region, x: f64, y: f64) -> f64 {
    let dx = x - f64::midpoint(*region.x.start(), *region.x.end());
    let dy = y - f64::midpoint(*region.y.start(), *region.y.end());
    dx * dx + dy * dy
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn replace_regions(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let rows = read_rows(state, stack_val(state, 2))?;
    let mut sim = borrow_state_mut(state)?;
    if super::map_type_for_ui_map_id(&sim.maps, id).is_none() {
        return Err(runtime_error("SetMapHighlights: unknown UI map ID"));
    }
    if rows.is_empty() {
        sim.map_highlights.remove(&id);
    } else {
        sim.map_highlights.insert(id, rows);
    }
    Ok(0)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_rows(state: &LuaState, value: Val) -> LuaResult<Vec<Region>> {
    let Val::Table(reference) = value else {
        return Err(runtime_error(
            "SetMapHighlights: expected an array of regions",
        ));
    };
    let table = state
        .gc
        .tables
        .get(reference)
        .ok_or_else(|| runtime_error("SetMapHighlights: missing region array"))?;
    let length = table.len(&state.gc.string_arena);
    (1..=length)
        .map(|index| read_region(state, table.get_int(index as i64)))
        .collect()
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_region(state: &LuaState, row: Val) -> LuaResult<Region> {
    if !matches!(row, Val::Table(_)) {
        return Err(runtime_error("SetMapHighlights: expected a region table"));
    }
    let x = read_bounds(state, row, "left", "right")?;
    let y = read_bounds(state, row, "top", "bottom")?;
    let (file_id, atlas) = read_artwork(state, row)?;
    let placement = read_placement(state, row)?;
    Ok(Region {
        x,
        y,
        file_id,
        atlas,
        placement,
    })
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_bounds(
    state: &LuaState,
    row: Val,
    start: &str,
    end: &str,
) -> LuaResult<RangeInclusive<f64>> {
    let low = read_number(state, row, start)?;
    let high = read_number(state, row, end)?;
    if low < 0.0 || high > 1.0 || low >= high {
        return Err(runtime_error(format!(
            "SetMapHighlights: invalid normalized bounds {start}/{end}"
        )));
    }
    Ok(low..=high)
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_artwork(state: &LuaState, row: Val) -> LuaResult<(u32, Option<String>)> {
    let file_id = match table_get(state, row, "fileDataID") {
        Val::Nil => 0,
        Val::Num(id) if (1.0..=f64::from(u32::MAX)).contains(&id) && id.fract() == 0.0 => id as u32,
        _ => {
            return Err(runtime_error(
                "SetMapHighlights: expected a positive fileDataID",
            ));
        }
    };
    let atlas = match table_get(state, row, "atlasID") {
        Val::Nil => None,
        name @ Val::Str(_) => val_to_string(state, name).filter(|name| !name.is_empty()),
        _ => return Err(runtime_error("SetMapHighlights: expected an atlas name")),
    };
    if file_id == 0 && atlas.is_none() {
        return Err(runtime_error(
            "SetMapHighlights: requires fileDataID or atlasID",
        ));
    }
    Ok((file_id, atlas))
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_placement(state: &LuaState, row: Val) -> LuaResult<[f64; 6]> {
    let crop_x = read_number(state, row, "texturePercentageX")?;
    let crop_y = read_number(state, row, "texturePercentageY")?;
    let width = read_number(state, row, "textureX")?;
    let height = read_number(state, row, "textureY")?;
    let origin_x = read_number(state, row, "scrollChildX")?;
    let origin_y = read_number(state, row, "scrollChildY")?;
    let valid_crop = [crop_x, crop_y]
        .into_iter()
        .all(|crop| crop > 0.0 && crop <= 1.0);
    if !valid_crop || width <= 0.0 || height <= 0.0 {
        return Err(runtime_error(
            "SetMapHighlights: invalid texture crop or extent",
        ));
    }
    Ok([crop_x, crop_y, width, height, origin_x, origin_y])
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn read_number(state: &LuaState, row: Val, key: &str) -> LuaResult<f64> {
    match table_get(state, row, key) {
        Val::Num(value) if value.is_finite() => Ok(value),
        _ => Err(runtime_error(format!(
            "SetMapHighlights: {key} must be a finite number"
        ))),
    }
}
