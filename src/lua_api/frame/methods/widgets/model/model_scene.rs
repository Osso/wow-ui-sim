use super::super::shared::{bool_arg, val_to_f64};
use crate::lua_api::methods::{borrow_state, borrow_state_mut, frame_id_from_stack};
use crate::lua_api::rect_geometry::resolve_queryable_rect;
use crate::lua_bridge::{IntoStack, stack_val};
use crate::widget::ModelSceneCameraState;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

// ModelScene

type Vector = (f32, f32, f32);

fn vector_from_stack(state: &LuaState, first: i32) -> Vector {
    let value = |index| val_to_f64(stack_val(state, index)) as f32;
    (value(first), value(first + 1), value(first + 2))
}

/// The camera of the scene at stack place 1.
fn scene_camera(state: &LuaState) -> LuaResult<ModelSceneCameraState> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    let camera = sim
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.camera);
    Ok(camera.unwrap_or_default())
}

pub(super) fn scene_set_allow_overlapped_models(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let allow = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame
            .model_state_mut()
            .model_scene_state
            .allow_overlapped_models = allow;
    }
    Ok(0)
}

pub(super) fn scene_set_view_translation(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let x = val_to_f64(stack_val(state, 2)) as f32;
    let y = val_to_f64(stack_val(state, 3)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.view_translation = (x, y);
    }
    Ok(0)
}

pub(super) fn scene_set_camera_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let position = vector_from_stack(state, 2);
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.model_state_mut().model_scene_state.camera.position = position;
    }
    Ok(0)
}

pub(super) fn scene_get_camera_position(state: &mut LuaState) -> LuaResult<u32> {
    let pos = scene_camera(state)?.position;
    (pos.0 as f64, pos.1 as f64, pos.2 as f64).into_stack(state)
}

pub(super) fn scene_set_camera_orientation_by_axis_vectors(state: &mut LuaState) -> LuaResult<u32> {
    let axes = [2, 5, 8].map(|first| vector_from_stack(state, first));
    set_camera_axes(state, axes)
}

pub(super) fn scene_set_camera_orientation_by_yaw_pitch_roll(
    state: &mut LuaState,
) -> LuaResult<u32> {
    let axes = camera_axes(vector_from_stack(state, 2));
    set_camera_axes(state, axes)
}

/// Forward, right and up of a camera (angles in radians).
///
/// Roll, then pitch, then yaw turn the axes X, Y and Z. "Right" is +Y, which is on the left of the
/// screen (clean-room answer 489: VERIFIED on Retail, Mists and Forever).
fn camera_axes((yaw, pitch, roll): Vector) -> [Vector; 3] {
    let (yaw_sin, yaw_cos) = yaw.sin_cos();
    let (pitch_sin, pitch_cos) = pitch.sin_cos();
    let (roll_sin, roll_cos) = roll.sin_cos();
    [
        (yaw_cos * pitch_cos, yaw_sin * pitch_cos, -pitch_sin),
        (
            yaw_cos * pitch_sin * roll_sin - yaw_sin * roll_cos,
            yaw_sin * pitch_sin * roll_sin + yaw_cos * roll_cos,
            pitch_cos * roll_sin,
        ),
        (
            yaw_cos * pitch_sin * roll_cos + yaw_sin * roll_sin,
            yaw_sin * pitch_sin * roll_cos - yaw_cos * roll_sin,
            pitch_cos * roll_cos,
        ),
    ]
}

/// Nothing draws the camera, so its setters do not ask for a new picture: stock code calls them on each update.
fn set_camera_axes(state: &mut LuaState, [forward, right, up]: [Vector; 3]) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        let camera = &mut frame.model_state_mut().model_scene_state.camera;
        (camera.forward, camera.right, camera.up) = (forward, right, up);
    }
    Ok(0)
}

pub(super) fn scene_get_camera_forward(state: &mut LuaState) -> LuaResult<u32> {
    let value = scene_camera(state)?.forward;
    (value.0 as f64, value.1 as f64, value.2 as f64).into_stack(state)
}

pub(super) fn scene_get_camera_right(state: &mut LuaState) -> LuaResult<u32> {
    let value = scene_camera(state)?.right;
    (value.0 as f64, value.1 as f64, value.2 as f64).into_stack(state)
}

pub(super) fn scene_get_camera_up(state: &mut LuaState) -> LuaResult<u32> {
    let value = scene_camera(state)?.up;
    (value.0 as f64, value.1 as f64, value.2 as f64).into_stack(state)
}

pub(super) fn scene_set_camera_field_of_view(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame
            .model_state_mut()
            .model_scene_state
            .camera
            .field_of_view = value;
    }
    Ok(0)
}

pub(super) fn scene_get_camera_field_of_view(state: &mut LuaState) -> LuaResult<u32> {
    let value = f64::from(scene_camera(state)?.field_of_view);
    value.into_stack(state)
}

pub(super) fn scene_set_camera_near_clip(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.camera.near_clip = value;
    }
    Ok(0)
}

pub(super) fn scene_get_camera_near_clip(state: &mut LuaState) -> LuaResult<u32> {
    let value = f64::from(scene_camera(state)?.near_clip);
    value.into_stack(state)
}

pub(super) fn scene_set_camera_far_clip(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.camera.far_clip = value;
    }
    Ok(0)
}

pub(super) fn scene_get_camera_far_clip(state: &mut LuaState) -> LuaResult<u32> {
    let value = f64::from(scene_camera(state)?.far_clip);
    value.into_stack(state)
}

pub(super) fn scene_set_light_type(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_f64(stack_val(state, 2)) as i32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.light.light_type = value;
    }
    Ok(0)
}

pub(super) fn scene_get_light_type(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.light.light_type as f64)
        .unwrap_or(0.0);
    value.into_stack(state)
}

pub(super) fn scene_set_light_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = (
        val_to_f64(stack_val(state, 2)) as f32,
        val_to_f64(stack_val(state, 3)) as f32,
        val_to_f64(stack_val(state, 4)) as f32,
    );
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.light.position = value;
    }
    Ok(0)
}

pub(super) fn scene_get_light_position(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.light.position)
        .unwrap_or((0.0, 0.0, 0.0));
    (value.0 as f64, value.1 as f64, value.2 as f64).into_stack(state)
}

pub(super) fn scene_set_light_direction(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let direction = vector_from_stack(state, 2);
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut(id) {
        frame.model_state_mut().model_scene_state.light.direction = direction;
    }
    Ok(0)
}

pub(super) fn scene_get_light_direction(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.light.direction)
        .unwrap_or((0.0, -1.0, 0.0));
    (value.0 as f64, value.1 as f64, value.2 as f64).into_stack(state)
}

fn color_arg(state: &LuaState, start: i32) -> crate::widget::Color {
    crate::widget::Color::rgb(
        val_to_f64(stack_val(state, start)) as f32,
        val_to_f64(stack_val(state, start + 1)) as f32,
        val_to_f64(stack_val(state, start + 2)) as f32,
    )
}

pub(super) fn scene_set_light_ambient_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = color_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame
            .model_state_mut()
            .model_scene_state
            .light
            .ambient_color = value;
    }
    Ok(0)
}

pub(super) fn scene_get_light_ambient_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.light.ambient_color)
        .unwrap_or(crate::widget::Color::rgb(1.0, 1.0, 1.0));
    (value.r as f64, value.g as f64, value.b as f64).into_stack(state)
}

pub(super) fn scene_set_light_diffuse_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = color_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame
            .model_state_mut()
            .model_scene_state
            .light
            .diffuse_color = value;
    }
    Ok(0)
}

pub(super) fn scene_get_light_diffuse_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.light.diffuse_color)
        .unwrap_or(crate::widget::Color::rgb(1.0, 1.0, 1.0));
    (value.r as f64, value.g as f64, value.b as f64).into_stack(state)
}

pub(super) fn scene_set_light_visible(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.light.visible = value;
    }
    Ok(0)
}

pub(super) fn scene_is_light_visible(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.light.visible)
        .unwrap_or(true);
    state.push(Val::Bool(value));
    Ok(1)
}

pub(super) fn scene_set_fog_near(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.fog.near = value;
    }
    Ok(0)
}

pub(super) fn scene_get_fog_near(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.fog.near as f64)
        .unwrap_or(0.0);
    value.into_stack(state)
}

pub(super) fn scene_set_fog_far(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = val_to_f64(stack_val(state, 2)) as f32;
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.fog.far = value;
    }
    Ok(0)
}

pub(super) fn scene_get_fog_far(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.fog.far as f64)
        .unwrap_or(0.0);
    value.into_stack(state)
}

pub(super) fn scene_set_fog_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = color_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.model_state_mut().model_scene_state.fog.color = value;
    }
    Ok(0)
}

pub(super) fn scene_get_fog_color(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let value = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.fog.color)
        .unwrap_or(crate::widget::Color::rgb(0.0, 0.0, 0.0));
    (value.r as f64, value.g as f64, value.b as f64).into_stack(state)
}

pub(super) fn scene_set_paused(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let paused = bool_arg(state, 2);
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        #[cfg(feature = "retail-12-0-0")]
        if frame.widget_type == crate::widget::WidgetType::Cooldown {
            frame.cooldown_paused = paused;
            return Ok(0);
        }
        frame.model_state_mut().model_scene_state.paused = paused;
    }
    Ok(0)
}

pub(super) fn scene_get_paused(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let paused = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.paused)
        .unwrap_or(false);
    state.push(Val::Bool(paused));
    Ok(1)
}

pub(super) fn scene_project_3d_point_to_2d(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let point = vector_from_stack(state, 2);
    let Some(scene) = read_scene_projection_state(state, id)? else {
        return Ok(0);
    };

    project_scene_point(point, scene).into_stack(state)
}

/// Lengths include the effective scale of the frame.
#[derive(Clone, Copy)]
struct SceneProjectionState {
    /// Width and height of the frame.
    size: (f32, f32),
    camera: ModelSceneCameraState,
}

/// `None` without a valid rectangle. The view insets and the view translation do not change the
/// projection (clean-room answer 491).
fn read_scene_projection_state(
    state: &mut LuaState,
    id: u64,
) -> LuaResult<Option<SceneProjectionState>> {
    let Some((rect, _, _)) = resolve_queryable_rect(state, id)? else {
        return Ok(None);
    };
    let sim = borrow_state(state)?;
    Ok(sim.widgets.get(id).map(|frame| SceneProjectionState {
        size: (rect.width, rect.height),
        camera: frame.model_state().model_scene_state.camera,
    }))
}

/// Place from the bottom left of the frame. Clean-room answers 489 and 491: VERIFIED on Retail,
/// Mists and Forever. A point behind the camera is reflected through the center; a point at
/// depth 0 is divided by 0 and gives infinity or NaN.
fn project_scene_point(point: Vector, scene: SceneProjectionState) -> (f64, f64, f64) {
    let (camera, (width, height)) = (scene.camera, scene.size);
    let depth = distance_along(camera.forward, point, camera.position);
    let vertical_angle = camera.field_of_view / 1.0_f32.hypot(width / height);
    // The horizontal tangent is the vertical one times width / height: one factor for both axes.
    let focal = height * 0.5 / (vertical_angle * 0.5).tan();
    // The "right" axis is on the left of the screen, see `camera_axes`.
    let right = -distance_along(camera.right, point, camera.position);
    let up = distance_along(camera.up, point, camera.position);
    let clip_range = camera.far_clip - camera.near_clip;
    let depth_value = if clip_range == 0.0 {
        0.0
    } else {
        (camera.far_clip - depth) / clip_range
    };
    (
        f64::from(width * 0.5 + right * focal / depth),
        f64::from(height * 0.5 + up * focal / depth),
        f64::from(depth_value),
    )
}

fn distance_along(axis: Vector, point: Vector, origin: Vector) -> f32 {
    (point.0 - origin.0) * axis.0 + (point.1 - origin.1) * axis.1 + (point.2 - origin.2) * axis.2
}
