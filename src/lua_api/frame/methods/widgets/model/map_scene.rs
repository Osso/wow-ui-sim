//! The own methods of `MapScene` (`SimpleMapSceneAPIDocumentation.lua` of Retail, PTR and Forever).
//!
//! The scene itself is not drawn. The view insets and the draw layer are kept because Lua reads them.

use super::super::shared::opt_string;
use super::model_scene_actors::{scene_get_view_insets, scene_set_view_insets};
use super::stub_zero;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, frame_id_from_stack};
use crate::widget::DrawLayer;
use rilua::vm::state::LuaState;
use rilua::{LuaResult, Val};

pub(crate) const MAP_SCENE_METHODS: &[(&str, rilua::RustFn)] = &[
    // UNKNOWN: the native number. No documented method sets it, and stock Lua does not read it.
    ("GetMaxCharacterSlotCount", stub_zero),
    ("GetModelDrawLayer", get_model_draw_layer),
    // UNKNOWN: the native insets before the first call; here they are 0.
    ("GetViewInsets", scene_get_view_insets),
    ("SetModelDrawLayer", set_model_draw_layer),
    ("SetViewInsets", scene_set_view_insets),
];

/// UNKNOWN: the native result for a layer name that does not exist; here the layer stays.
fn set_model_draw_layer(state: &mut LuaState) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    let Some(layer) = opt_string(state, 2).and_then(|name| DrawLayer::from_str(&name)) else {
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

/// UNKNOWN: the native layer before the first call (here ARTWORK) and the native sublayer.
/// The setter takes no sublayer, so it is always 0 here.
fn get_model_draw_layer(state: &mut LuaState) -> LuaResult<u32> {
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
