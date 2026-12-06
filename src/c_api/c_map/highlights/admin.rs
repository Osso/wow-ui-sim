use super::Region;
use crate::lua_api::methods::{borrow_state_mut, table_get, val_to_string};
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val, runtime_error};
use std::ops::RangeInclusive;

pub(in crate::c_api::c_map) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder
        .set_function("SetMapHighlights", replace_regions)?
        .set_function("SetMapHighlightPulse", replace_pulse)
}

fn replace_pulse(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let row = stack_val(state, 2);
    let record = if matches!(row, Val::Nil) {
        None
    } else {
        let (file_id, atlas) = read_artwork(state, row)?;
        let placement = read_placement(state, row)?;
        Some(super::Pulse {
            file_id,
            atlas,
            placement,
        })
    };
    let mut sim = borrow_state_mut(state)?;
    if super::super::map_type_for_ui_map_id(&sim.maps, id).is_none() {
        return Err(runtime_error("SetMapHighlightPulse: unknown UI map ID"));
    }
    if let Some(record) = record {
        sim.map_highlight_pulses.insert(id, record);
    } else {
        sim.map_highlight_pulses.remove(&id);
    }
    Ok(0)
}

fn replace_regions(state: &mut LuaState) -> LuaResult<u32> {
    let id = i32::from_stack(state, 1)?;
    let input = stack_val(state, 2);
    let rows = read_rows(state, input)?;
    let mut sim = borrow_state_mut(state)?;
    if super::super::map_type_for_ui_map_id(&sim.maps, id).is_none() {
        return Err(runtime_error("SetMapHighlights: unknown UI map ID"));
    }
    if rows.is_empty() {
        sim.map_highlights.remove(&id);
    } else {
        sim.map_highlights.insert(id, rows);
    }
    Ok(0)
}

fn read_rows(state: &mut LuaState, value: Val) -> LuaResult<Vec<Region>> {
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
    let rows: Vec<_> = (1..=length)
        .map(|index| table.get_int(index as i64))
        .collect();
    rows.into_iter()
        .map(|row| read_region(state, row))
        .collect()
}

fn read_region(state: &mut LuaState, row: Val) -> LuaResult<Region> {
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

fn read_bounds(
    state: &mut LuaState,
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

fn read_artwork(state: &mut LuaState, row: Val) -> LuaResult<(u32, Option<String>)> {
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

fn read_placement(state: &mut LuaState, row: Val) -> LuaResult<[f64; 6]> {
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

fn read_number(state: &mut LuaState, row: Val, key: &str) -> LuaResult<f64> {
    match table_get(state, row, key) {
        Val::Num(value) if value.is_finite() => Ok(value),
        _ => Err(runtime_error(format!(
            "SetMapHighlights: {key} must be a finite number"
        ))),
    }
}
