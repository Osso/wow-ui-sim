//! The own methods of `MapScene`, a type of Retail, PTR and Forever.
//!
//! The scene itself is not drawn. The view insets and the draw layer are kept because Lua reads them.

use super::super::shared::opt_string;
use super::model_scene_actors::{scene_get_view_insets, scene_set_view_insets};
use crate::lua_api::globals::real::usage_errors::usage_error;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, frame_id_from_stack};
use crate::lua_bridge::IntoStack;
use crate::widget::DrawLayer;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) const MAP_SCENE_METHODS: &[(&str, rilua::RustFn)] = &[
    ("GetMaxCharacterSlotCount", get_max_character_slot_count),
    ("GetModelDrawLayer", get_model_draw_layer),
    ("GetViewInsets", scene_get_view_insets),
    ("SetModelDrawLayer", set_model_draw_layer),
    ("SetViewInsets", scene_set_view_insets),
];

/// Clean room answer 273: the client returns this constant, without a loaded scene too.
fn get_max_character_slot_count(state: &mut LuaState) -> LuaResult<u32> {
    4.0_f64.into_stack(state)
}

/// Clean room answer 273: nil is an error. UNKNOWN: its native text, and the native result for a
/// layer name that does not exist; here that layer stays unchanged.
pub fn set_model_draw_layer(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let name = opt_string(state, 2)
        .ok_or_else(|| usage_error(state, 2, "Usage: self:SetModelDrawLayer(layer)"))?;
    let Some(layer) = DrawLayer::from_str(&name) else {
        return Ok(0);
    };
    let mut sim = borrow_state_mut(state)?;
    if let Some(frame) = sim.widgets.get_mut_visual(id) {
        frame.update_model_state(layer != DrawLayer::default(), |model| {
            model.model_scene_state.model_draw_layer = layer;
        });
    }
    Ok(0)
}

/// Clean room answer 273: a new object has the layer ARTWORK, and the sublayer is always 0.
pub fn get_model_draw_layer(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let layer = borrow_state(state)?
        .widgets
        .get(id)
        .map(|frame| frame.model_state().model_scene_state.model_draw_layer)
        .unwrap_or_default();
    let name = create_string(state, layer.as_str());
    state.push(name);
    state.push(Val::Num(0.0));
    Ok(2)
}
