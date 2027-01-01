//! Model and actor methods whose values Lua reads back, of each client but Wrath.
//!
//! Permanent 3D non-goal: nothing is drawn and no model loads, so a method that reports the
//! success of a load or of an attachment returns false.
use super::SKIP_3D_RENDERING;
use super::map_scene::{get_model_draw_layer, set_model_draw_layer};
use super::model_scene::scene_set_view_translation;
use crate::lua_api::frame::methods::widgets::shared::bool_arg;
use crate::lua_bridge::IntoStack;
use rilua::LuaResult;
use rilua::RustFn;
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use sim_base::lua_api::frame::methods::widgets::model::read_back::read;
use sim_base::lua_api::frame::methods::widgets::model::read_back::register_list;
use sim_base::lua_api::frame::methods::widgets::model::read_back::write;
use sim_widget::widget::{ModelWidgetState, TransmogSwitches};

/// Shared by models and actors. The native method lists select the types of each name.
const METHODS: &[(&str, RustFn)] = &[
    ("GetModelDrawLayer", get_model_draw_layer),
    ("SetModelDrawLayer", set_model_draw_layer),
    ("GetViewTranslation", |state| {
        let (x, y) = read(state, |model| model.model_scene_state.view_translation)?;
        (f64::from(x), f64::from(y)).into_stack(state)
    }),
    ("SetViewTranslation", scene_set_view_translation),
    ("SetBarberShopAlternateForm", SKIP_3D_RENDERING),
    ("ZeroCachedCenterXY", SKIP_3D_RENDERING),
    ("SetAutoDress", |state| {
        set_switch(state, |switches| &mut switches.auto_dress)
    }),
    ("GetAutoDress", |state| {
        push_bool(state, |model| model.transmog_switches.auto_dress)
    }),
    ("SetObeyHideInTransmogFlag", |state| {
        set_switch(state, |switches| &mut switches.obey_hide_flag)
    }),
    ("GetObeyHideInTransmogFlag", |state| {
        push_bool(state, |model| model.transmog_switches.obey_hide_flag)
    }),
    ("SetUseTransmogChoices", |state| {
        set_switch(state, |switches| &mut switches.use_choices)
    }),
    ("GetUseTransmogChoices", |state| {
        push_bool(state, |model| model.transmog_switches.use_choices)
    }),
    ("SetUseTransmogSkin", |state| {
        set_switch(state, |switches| &mut switches.use_skin)
    }),
    ("GetUseTransmogSkin", |state| {
        push_bool(state, |model| model.transmog_switches.use_skin)
    }),
];

pub fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    register_list(state, table, METHODS)
}

fn push_bool(state: &mut LuaState, value: fn(&ModelWidgetState) -> bool) -> LuaResult<u32> {
    read(state, value)?.into_stack(state)
}

fn set_switch(
    state: &mut LuaState,
    switch: fn(&mut TransmogSwitches) -> &mut bool,
) -> LuaResult<u32> {
    let enabled = bool_arg(state, 2);
    write(state, |model| {
        *switch(&mut model.transmog_switches) = enabled;
    })
}
