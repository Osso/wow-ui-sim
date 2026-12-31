//! Supplied PreyHuntProgress records projected as fresh Lua snapshots.

use super::queries::read_numeric_id;
use super::{PreyHuntProgressRecord, WidgetId};
use crate::client_profile::{ACTIVE, ClientProfile};
use crate::lua_api::methods::{borrow_state, create_string, create_table, table_set};
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(super) fn register(state: &mut LuaState) -> LuaResult<()> {
    if ACTIVE == ClientProfile::Wrath {
        return Ok(());
    }
    let namespace = crate::c_api::ensure_namespace(state, "C_UIWidgetManager")?;
    table_set_rust_fn_static(
        state,
        namespace,
        "GetPreyHuntProgressWidgetVisualizationInfo",
        query_prey_hunt_progress,
    )
}

fn query_prey_hunt_progress(state: &mut LuaState) -> LuaResult<u32> {
    let id = read_numeric_id(
        state,
        "C_UIWidgetManager.GetPreyHuntProgressWidgetVisualizationInfo: widgetID must be a number",
    )?;
    let record = {
        let sim = borrow_state(state)?;
        let inputs = &sim.ui_widget_inputs;
        inputs.resolve_visualization(
            WidgetId::from_number(id),
            &inputs.prey_hunt_progress,
            |value| match value {
                super::WidgetVisualization::PreyHuntProgress(record) => Some(record),
                _ => None,
            },
        )
    };
    let Some(record) = record else {
        state.push(Val::Nil);
        return Ok(1);
    };
    serialize_widget(state, &record)
}

fn serialize_widget(state: &mut LuaState, r: &PreyHuntProgressRecord) -> LuaResult<u32> {
    let result = create_table(state);
    state.push(result);
    set_widget_text(state, result, r);
    set_widget_numbers(state, result, r);
    Ok(1)
}

fn set_widget_text(state: &mut LuaState, result: Val, r: &PreyHuntProgressRecord) {
    for (key, text) in [
        ("tooltip", &r.tooltip),
        ("textureKit", &r.texture_kit),
        ("frameTextureKit", &r.frame_texture_kit),
        ("widgetTag", &r.widget_tag),
    ] {
        let value = create_string(state, text);
        table_set(state, result, key, value);
    }
    table_set(state, result, "hasTimer", Val::Bool(r.has_timer));
}

fn set_widget_numbers(state: &mut LuaState, result: Val, r: &PreyHuntProgressRecord) {
    for (key, number) in [
        ("shownState", f64::from(r.shown_state)),
        ("progressState", f64::from(r.progress_state)),
        ("tooltipLoc", f64::from(r.tooltip_loc)),
        ("widgetSizeSetting", r.widget_size_setting),
        ("orderIndex", r.order_index),
        ("inAnimType", f64::from(r.in_anim_type)),
        ("outAnimType", f64::from(r.out_anim_type)),
        ("widgetScale", f64::from(r.widget_scale)),
        ("layoutDirection", f64::from(r.layout_direction)),
        ("modelSceneLayer", f64::from(r.model_scene_layer)),
        ("scriptedAnimationEffectID", r.scripted_animation_effect_id),
    ] {
        table_set(state, result, key, Val::Num(number));
    }
}
