//! Model and actor methods whose values Lua reads back, of each client but Wrath.
//!
//! Permanent 3D non-goal: nothing is drawn and no model loads, so a method that reports the
//! success of a load or of an attachment returns false.
use super::map_scene::{get_model_draw_layer, set_model_draw_layer};
use super::model_scene::scene_set_view_translation;
use super::{SKIP_3D_RENDERING, set_model, set_model_by_file_id, stub_false, stub_one};
use crate::lua_api::frame::methods::widgets::shared::bool_arg;
use crate::lua_api::methods::{borrow_state, borrow_state_mut, create_string, frame_id_from_stack};
use crate::lua_bridge::{FromStack, IntoStack, stack_val, table_set_rust_fn};
use rilua::vm::{gc::arena::GcRef, state::LuaState, table::Table};
use rilua::{LuaResult, RustFn, Val};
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

/// `FrameAPIModelSceneFrameActor(Base)Documentation.lua`.
const ACTOR_METHODS: &[(&str, RustFn)] = &[
    ("SetAnimationBlendOperation", set_blend_operation),
    ("GetAnimationBlendOperation", |state| {
        push_number(state, |model| model.actor.blend_operation)
    }),
    ("GetAnimation", |state| {
        push_number(state, |model| {
            model.model_appearance.animation_id.unwrap_or(0)
        })
    }),
    ("GetAnimationVariation", |state| {
        push_number(state, |model| model.actor.animation_variation)
    }),
    ("SetSpellVisualKit", set_spell_visual_kit),
    ("GetSpellVisualKit", |state| {
        push_number(state, |model| model.actor.spell_visual_kit)
    }),
    ("SetUseCenterForOrigin", set_use_center_for_origin),
    ("IsUsingCenterForOrigin", |state| {
        read(state, |model| model.actor.center_for_origin)?.into_stack(state)
    }),
    ("SetModelByPath", set_model_by_path),
    ("GetModelPath", |state| {
        let path = read(state, |model| model.model_path.clone())?;
        let path = create_string(state, path.as_deref().unwrap_or_default());
        path.into_stack(state)
    }),
    ("SetModelByHyperlink", stub_false),
    ("SetPlayerModelFromGlues", stub_false),
    (
        "SetFrontEndLobbyModelFromDefaultCharacterDisplay",
        stub_false,
    ),
    ("ReleaseFrontEndCharacterDisplays", stub_false),
    ("AttachToMount", stub_false),
    ("DetachFromMount", stub_false),
    ("CalculateMountScale", stub_one),
    ("ResetNextHandSlot", SKIP_3D_RENDERING),
    // No model loads, so there is no box; ModelSceneActorMixin.lua accepts nil here.
    ("GetMaxBoundingBox", SKIP_3D_RENDERING),
];

pub(super) fn register(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    register_list(state, table, METHODS)
}

pub(super) fn register_actor(state: &mut LuaState, table: GcRef<Table>) -> LuaResult<()> {
    register_list(state, table, ACTOR_METHODS)
}

fn register_list(
    state: &mut LuaState,
    table: GcRef<Table>,
    methods: &[(&'static str, RustFn)],
) -> LuaResult<()> {
    for (name, function) in methods {
        table_set_rust_fn(state, table, name, *function)?;
    }
    Ok(())
}

fn read<T: Default>(state: &LuaState, value: impl FnOnce(&ModelWidgetState) -> T) -> LuaResult<T> {
    let id = frame_id_from_stack(state, 1)?;
    let sim = borrow_state(state)?;
    Ok(sim
        .widgets
        .get(id)
        .map(|frame| value(frame.model_state()))
        .unwrap_or_default())
}

fn write(state: &LuaState, change: impl FnOnce(&mut ModelWidgetState)) -> LuaResult<u32> {
    let id = frame_id_from_stack(state, 1)?;
    if let Some(frame) = borrow_state_mut(state)?.widgets.get_mut_visual(id) {
        change(frame.model_state_mut());
    }
    Ok(0)
}

fn push_bool(state: &mut LuaState, value: fn(&ModelWidgetState) -> bool) -> LuaResult<u32> {
    read(state, value)?.into_stack(state)
}

fn push_number(state: &mut LuaState, value: fn(&ModelWidgetState) -> i32) -> LuaResult<u32> {
    f64::from(read(state, value)?).into_stack(state)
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

fn set_blend_operation(state: &mut LuaState) -> LuaResult<u32> {
    let operation = i32::from_stack(state, 2)?;
    if !matches!(operation, 0 | 1) {
        return Err(rilua::runtime_error("invalid ModelBlendOperation"));
    }
    write(state, |model| model.actor.blend_operation = operation)
}

fn set_spell_visual_kit(state: &mut LuaState) -> LuaResult<u32> {
    let kit = Option::<f64>::from_stack(state, 2)?.unwrap_or(0.0) as i32;
    write(state, |model| model.actor.spell_visual_kit = kit)
}

fn set_use_center_for_origin(state: &mut LuaState) -> LuaResult<u32> {
    let axes = (bool_arg(state, 2), bool_arg(state, 3), bool_arg(state, 4));
    write(state, |model| model.actor.center_for_origin = axes)
}

/// INFERRED: the path or file ID is kept, and the result says that the asset was accepted.
fn set_model_by_path(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(stack_val(state, 2), Val::Num(_)) {
        set_model_by_file_id(state)?;
    } else {
        set_model(state)?;
    }
    true.into_stack(state)
}
