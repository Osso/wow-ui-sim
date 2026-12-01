//! R88h139: world size is derived from UiMapAssignment, not map art.
use crate::lua_bridge::FromStack;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

type Point = (f64, f64);

pub(super) fn query(state: &mut LuaState) -> LuaResult<u32> {
    let map_id = i32::from_stack(state, 1)?;
    let (width, height) = pinned_size(map_id);
    state.push(Val::Num(width));
    state.push(Val::Num(height));
    Ok(2)
}

#[cfg(feature = "client-retail")]
fn pinned_size(map_id: i32) -> Point {
    use sim_data_profile::ui_map_assignments::get_ui_map_assignments;
    let Some(rows) = u32::try_from(map_id).ok().and_then(get_ui_map_assignments) else {
        return (0.0, 0.0);
    };
    choose_size(rows.iter().map(|row| {
        let ui = span(row.ui_min, row.ui_max);
        let world = span(row.region_min, row.region_max);
        calculate_size(ui, world)
    }))
}

#[cfg(feature = "client-retail")]
fn span(min: [f32; 2], max: [f32; 2]) -> Point {
    (
        f64::from(max[0]) - f64::from(min[0]),
        f64::from(max[1]) - f64::from(min[1]),
    )
}

#[cfg(feature = "client-wowforever")]
fn pinned_size(map_id: i32) -> Point {
    choose_size(super::forever_position::assignment_sizes(map_id))
}

// INFERRED field mapping from R88h139; the numerator clamp and cross-axis span pairing
// are intentional. The underlying client routine does not guard division by zero.
pub(super) fn calculate_size(ui: Point, world: Point) -> Point {
    (world.1.max(0.0) / ui.1, world.0.max(0.0) / ui.0)
}

fn choose_size(sizes: impl Iterator<Item = Point>) -> Point {
    let mut last = (0.0, 0.0);
    for (width, height) in sizes {
        last = (width, height);
        if width > 0.0 && height > 0.0 {
            break;
        }
    }
    last
}
