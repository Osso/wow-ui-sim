//! Place the fill of a StatusBar in the frame update of the bar.
//!
//! Setters only mark a bar. While the bar is visible, its frame update sets four points and the
//! picture crop of the fill texture (clean-room answer 448). See `docs/specs/statusbar-fill.md`.

use super::statusbar::{statusbar_child_id, timer_duration};
use crate::lua_api::SimState;
use crate::lua_api::globals::lua_duration_object::read_statusbar_elapsed_fraction;
use crate::lua_api::methods::{borrow_state, borrow_state_mut};
use crate::widget::statusbar_fill::{
    FILL_STANDARD, FillGeometry, FillLayout, fill_fraction, fill_geometry,
};
use crate::widget::{Anchor, AnchorPoint, Frame};
use rilua::LuaResult;
use rilua::vm::state::LuaState;

/// Decay speed of `ExponentialEaseOut`, per second.
const EASE_OUT_SPEED: f64 = 18.0;
/// The ease-out ends when less than this part of the range is left.
const EASE_OUT_END: f64 = 0.001;

/// Place the fills of the visible marked bars. A moving fill stays marked.
pub(crate) fn tick_statusbar_fills(state: &mut LuaState, elapsed: f64) -> LuaResult<()> {
    let marked = borrow_state_mut(state)?
        .widgets
        .take_visible_marked_statusbars();
    for id in marked {
        let Some(fraction) = advance_fraction(state, id, elapsed)? else {
            continue;
        };
        place_fill(state, id, fraction)?;
    }
    Ok(())
}

/// The fraction to show now, or None for a bar that never got a value.
fn advance_fraction(state: &mut LuaState, id: u64, elapsed: f64) -> LuaResult<Option<f64>> {
    let direction = borrow_state(state)?
        .widgets
        .get(id)
        .and_then(|bar| bar.statusbar_timer_direction);
    if let Some(direction) = direction {
        let duration = timer_duration(state, id);
        let elapsed_fraction = read_statusbar_elapsed_fraction(state, duration)?;
        borrow_state_mut(state)?.widgets.mark_statusbar_fill(id);
        return Ok(Some(if direction == 0 {
            elapsed_fraction
        } else {
            1.0 - elapsed_fraction
        }));
    }
    let mut sim = borrow_state_mut(state)?;
    let Some(bar) = sim.widgets.get_mut(id) else {
        return Ok(None);
    };
    if !bar.statusbar_has_range || !bar.statusbar_has_value {
        return Ok(None);
    }
    ease_out(bar, elapsed);
    let fraction = fill_fraction(
        bar.statusbar_min,
        bar.statusbar_max,
        bar.statusbar_interpolated_value,
        bar.statusbar_fill_style,
    );
    if bar.statusbar_interpolation_target.is_some() {
        sim.widgets.mark_statusbar_fill(id);
    }
    Ok(Some(fraction))
}

/// Move the shown value to its target.
fn ease_out(bar: &mut Frame, elapsed: f64) {
    let Some(target) = bar.statusbar_interpolation_target else {
        return;
    };
    let left = (bar.statusbar_interpolated_value - target) * (-EASE_OUT_SPEED * elapsed).exp();
    if left.abs() < EASE_OUT_END * (bar.statusbar_max - bar.statusbar_min) {
        bar.statusbar_interpolated_value = target;
        bar.statusbar_interpolation_target = None;
    } else {
        bar.statusbar_interpolated_value = target + left;
    }
}

fn place_fill(state: &mut LuaState, id: u64, fraction: f64) -> LuaResult<()> {
    let (width, height) = bar_size(state, id)?;
    let mut sim = borrow_state_mut(state)?;
    let Some(fill) = statusbar_child_id(&sim, id) else {
        return Ok(());
    };
    let Some(bar) = sim.widgets.get(id) else {
        return Ok(());
    };
    let mut layout = FillLayout {
        width,
        height,
        style: bar.statusbar_fill_style,
        vertical: bar.slider_orientation == "VERTICAL",
        rotated: bar.statusbar_rotates_texture,
    };
    let mut shown = fraction;
    if sim.widgets.is_radial_statusbar(id) {
        // VERIFIED (answer 448): the whole picture covers the bar, and the value
        // goes to the radial progress of the texture.
        (layout.style, layout.rotated, shown) = (FILL_STANDARD, false, 1.0);
        sim.widgets
            .change_radial_progress(fill, |progress| progress.percent = fraction);
    }
    let FillGeometry {
        corners,
        tex_coords,
    } = fill_geometry(layout, shown);
    set_points(
        &mut sim,
        fill,
        &corners.map(|(point, x, y)| point_on_bar(id, point, x, y)),
    );
    crop_picture(&mut sim, fill, tex_coords);
    Ok(())
}

/// The size of the bar in its own units.
fn bar_size(state: &mut LuaState, id: u64) -> LuaResult<(f32, f32)> {
    let rect = crate::lua_api::rect_geometry::resolve_queryable_rect(state, id)?;
    if let Some((rect, scale, _)) = rect {
        return Ok((rect.width / scale, rect.height / scale));
    }
    Ok(borrow_state(state)?.widgets.stored_size(id))
}

/// A new fill without points covers the bar until the next frame update of the bar.
pub(super) fn place_new_fill(sim: &mut SimState, id: u64, fill: u64) {
    let unplaced = sim
        .widgets
        .get(fill)
        .is_some_and(|texture| texture.anchors.is_empty());
    if unplaced {
        let corners = [AnchorPoint::TopLeft, AnchorPoint::BottomRight]
            .map(|point| point_on_bar(id, point, 0.0, 0.0));
        set_points(sim, fill, &corners);
    }
    sim.widgets.mark_statusbar_fill(id);
}

fn point_on_bar(id: u64, point: AnchorPoint, x_offset: f32, y_offset: f32) -> Anchor {
    Anchor {
        point,
        relative_to_id: Some(id as usize),
        relative_point: point,
        x_offset,
        y_offset,
    }
}

/// Set these points and keep the others. Points that stay equal cost no layout.
fn set_points(sim: &mut SimState, fill: u64, points: &[Anchor]) {
    let changes = sim
        .widgets
        .get(fill)
        .is_some_and(|texture| points.iter().any(|point| !texture.anchors.contains(point)));
    if !changes {
        return;
    }
    if let Some(texture) = sim.widgets.get_mut_for_anchor_edit(fill) {
        for point in points {
            texture.set_point(
                point.point,
                point.relative_to_id,
                point.relative_point,
                point.x_offset,
                point.y_offset,
            );
        }
    }
    sim.widgets.reindex_anchor_dependents_for_frame(fill);
    sim.widgets.mark_anchor_rect_dirty(fill);
}

/// Show the cropped picture. A tiled fill keeps its coordinates.
fn crop_picture(sim: &mut SimState, fill: u64, tex_coords: [f32; 8]) {
    let Some(texture) = sim.widgets.get_mut(fill) else {
        return;
    };
    if texture.horiz_tile || texture.vert_tile {
        return;
    }
    if super::texture::store_tex_coords(texture, tex_coords) {
        sim.widgets.mark_visual_dirty(fill);
    }
}
