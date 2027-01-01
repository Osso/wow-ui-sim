//! Model and ModelScene widget methods (stubs + partial impl).

use sim_base::lua_api::frame::methods::widgets::model::SKIP_3D_RENDERING;
pub(super) use sim_base::lua_api::frame::methods::widgets::model::set_model;
pub(super) use sim_base::lua_api::frame::methods::widgets::model::stub_false;
pub(super) use sim_base::lua_api::frame::methods::widgets::model::stub_one;
pub(super) use sim_base::lua_api::frame::methods::widgets::model::stub_variadic;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::apply_spell_visual_kit;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::can_set_unit;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::clear_model;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_actor_pitch;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_actor_roll;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_camera_distance;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_camera_facing;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_camera_roll;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_camera_target;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_display_info;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_do_blend;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_facing;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_keep_model_on_hide;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_model;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_model_alpha;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_model_file_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_model_scale;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_position;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::get_shadow_effect;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::has_animation;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::play_anim_kit;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::refresh_camera;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::refresh_unit;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_actor_pitch;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_actor_roll;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_animation;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_camera_distance;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_camera_facing;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_camera_roll;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_camera_target;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_creature;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_display_info;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_do_blend;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_facing;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_item;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_item_appearance;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_keep_model_on_hide;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_model_alpha;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_model_by_creature_display_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_model_by_unit;
#[cfg(ptr_forever_api)]
use sim_frames::lua_api::frame::methods::widgets::model::set_model_by_unit_creature_display_id;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_model_scale;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_particles_enabled;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_position;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_sequence;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_sequence_time;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_shadow_effect;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::set_use_gbuffer;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::stop_anim_kit;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::stub_nil;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::stub_true;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::stub_zero;
pub(super) use sim_frames::lua_api::frame::methods::widgets::model::transform_camera_space_to_model_space;
#[cfg(not(feature = "client-wrath"))]
mod actor_transmog;
mod model_scene;
mod model_scene_actors;
#[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
mod model_unit_guid;
#[cfg(not(feature = "client-wrath"))]
mod read_back;
#[cfg(not(feature = "client-wrath"))]
mod sheathed;
use crate::lua_bridge::table_set_rust_fn;
use model_scene::*;
use model_scene_actors::*;
use rilua::LuaResult;
use rilua::vm::gc::arena::GcRef;
use rilua::vm::state::LuaState;
use rilua::vm::table::Table;

// ---------------------------------------------------------------------------
// register_model
// ---------------------------------------------------------------------------

const MODEL_METHODS: &[(&'static str, rilua::vm::closure::RustFn)] = &[
    // Model source + transform
    ("SetModel", set_model),
    ("GetModel", get_model),
    ("SetModelScale", set_model_scale),
    ("GetModelScale", get_model_scale),
    ("SetPosition", set_position),
    ("GetPosition", get_position),
    ("SetFacing", set_facing),
    ("GetFacing", get_facing),
    // Animation / display info
    ("SetAnimation", set_animation),
    ("ApplySpellVisualKit", apply_spell_visual_kit),
    ("SetDisplayInfo", set_display_info),
    ("GetDisplayInfo", get_display_info),
    (
        "SetModelByCreatureDisplayID",
        set_model_by_creature_display_id,
    ),
    ("SetCreature", set_creature),
    ("ClearModel", clear_model),
    ("GetModelFileID", get_model_file_id),
    #[cfg(any(feature = "retail-12-0-7", feature = "client-wowforever"))]
    ("GetModelUnitGUID", model_unit_guid::get_model_unit_guid),
    ("SetModelAlpha", set_model_alpha),
    ("GetModelAlpha", get_model_alpha),
    ("SetShadowEffect", set_shadow_effect),
    ("GetShadowEffect", get_shadow_effect),
    ("SetParticlesEnabled", set_particles_enabled),
    ("SetUseGBuffer", set_use_gbuffer),
    ("SetDoBlend", set_do_blend),
    ("GetDoBlend", get_do_blend),
    ("SetKeepModelOnHide", set_keep_model_on_hide),
    ("GetKeepModelOnHide", get_keep_model_on_hide),
    ("SetItem", set_item),
    ("SetItemAppearance", set_item_appearance),
    ("SetModelByUnit", set_model_by_unit),
    #[cfg(ptr_forever_api)]
    (
        "SetModelByUnitCreatureDisplayID",
        set_model_by_unit_creature_display_id,
    ),
    ("PlayAnimKit", play_anim_kit),
    ("StopAnimKit", stop_anim_kit),
    ("CanSetUnit", can_set_unit),
    ("HasAnimation", has_animation),
    ("SetSequence", set_sequence),
    ("SetSequenceTime", set_sequence_time),
    // Camera
    ("GetCameraDistance", get_camera_distance),
    ("SetCameraDistance", set_camera_distance),
    ("GetCameraFacing", get_camera_facing),
    ("SetCameraFacing", set_camera_facing),
    ("GetCameraTarget", get_camera_target),
    ("SetCameraTarget", set_camera_target),
    ("GetCameraRoll", get_camera_roll),
    ("SetCameraRoll", set_camera_roll),
    // 3D rendering is intentionally out of scope. These absorb visual-only
    // model/camera calls while preserving the Lua API surface.
    #[cfg(feature = "client-wrath")]
    ("SetAutoDress", SKIP_3D_RENDERING),
    ("SetCamDistanceScale", SKIP_3D_RENDERING),
    ("SetCamera", SKIP_3D_RENDERING),
    ("SetPortraitZoom", SKIP_3D_RENDERING),
    ("SetLight", SKIP_3D_RENDERING),
    ("ResetLights", SKIP_3D_RENDERING),
    ("ClearFog", SKIP_3D_RENDERING),
    ("RefreshUnit", refresh_unit),
    ("RefreshCamera", refresh_camera),
    (
        "TransitionToModelSceneID",
        scene_transition_to_model_scene_id,
    ),
    ("SetFromModelSceneID", stub_variadic),
    ("CycleVariation", SKIP_3D_RENDERING),
    ("AdvanceTime", SKIP_3D_RENDERING),
    ("ClearTransform", SKIP_3D_RENDERING),
    ("SetTransform", SKIP_3D_RENDERING),
    ("SetPitch", set_actor_pitch),
    ("GetPitch", get_actor_pitch),
    ("SetRoll", set_actor_roll),
    ("GetRoll", get_actor_roll),
    ("UseModelCenterToTransform", SKIP_3D_RENDERING),
    #[cfg(feature = "client-wrath")]
    ("SetViewTranslation", SKIP_3D_RENDERING),
    #[cfg(feature = "client-wrath")]
    ("SetModelDrawLayer", SKIP_3D_RENDERING),
    ("ReplaceIconTexture", SKIP_3D_RENDERING),
    ("SetGlow", SKIP_3D_RENDERING),
    ("SetGradientMask", SKIP_3D_RENDERING),
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    ("SetGradientMaskWithDyes", SKIP_3D_RENDERING),
    #[cfg(feature = "retail-12-0-5")]
    ("SetSheathedCategory", SKIP_3D_RENDERING),
    #[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
    ("UseUnitSheatheCategory", SKIP_3D_RENDERING),
    ("SetCustomCamera", SKIP_3D_RENDERING),
    ("MakeCurrentCameraCustom", SKIP_3D_RENDERING),
    // ModelSceneActorMixin lifecycle methods. The simulator does not render
    // 3D models, but Blizzard's ModelScene pools call these on acquired actors.
    // DressUpModel / transmog wardrobe — no real 3D, just absorb the calls
    #[cfg(feature = "client-wrath")]
    ("SetUseTransmogSkin", SKIP_3D_RENDERING),
    #[cfg(feature = "client-wrath")]
    ("SetUseTransmogChoices", SKIP_3D_RENDERING),
    #[cfg(feature = "client-wrath")]
    ("SetObeyHideInTransmogFlag", SKIP_3D_RENDERING),
    // FrameAPIDressUpModelDocumentation.lua of each client but Wrath.
    #[cfg(not(feature = "client-wrath"))]
    ("GetSheathed", sheathed::get_sheathed),
    #[cfg(not(feature = "client-wrath"))]
    ("SetSheathed", sheathed::set_sheathed),
    ("TryOn", SKIP_3D_RENDERING),
    ("UndressSlot", SKIP_3D_RENDERING),
    #[cfg(feature = "client-wrath")]
    ("Dress", SKIP_3D_RENDERING),
    ("Undress", SKIP_3D_RENDERING),
    ("UpdateCamera", SKIP_3D_RENDERING),
    ("FreezeAnimation", SKIP_3D_RENDERING),
    // Typed return stubs
    ("GetModelSceneID", stub_zero),
    ("GetCamDistanceScale", stub_one),
    ("HasCustomCamera", stub_false),
    ("HasAttachmentPoints", stub_false),
    ("GetLight", stub_nil),
    ("GetWorldScale", stub_one),
    (
        "TransformCameraSpaceToModelSpace",
        transform_camera_space_to_model_space,
    ),
    ("IsUsingModelCenterToTransform", stub_false),
    ("GetUpperEmblemTexture", stub_nil),
    ("GetLowerEmblemTexture", stub_nil),
    // Wardrobe gates appearance enumeration on these — must be true so
    // the items list populates and the geometry-ready code path runs.
    ("IsSlotAllowed", stub_true),
    // Lane retail-ui84 (INFERRED): `CollectionWardrobeUtil.GetSlotVisibilityWarning`
    // (`CollectionsUtil.lua:456`) asks the tooltip model whether the slot is
    // visible before warning; the default player has no hidden slots.
    ("IsSlotVisible", stub_true),
    ("IsGeoReady", stub_true),
    ("HasTrackableSource", stub_false),
    // ModelScene-specific (round-tripped state)
    ("SetCameraPosition", scene_set_camera_position),
    ("GetCameraPosition", scene_get_camera_position),
    (
        "SetCameraOrientationByAxisVectors",
        scene_set_camera_orientation_by_axis_vectors,
    ),
    (
        "SetCameraOrientationByYawPitchRoll",
        scene_set_camera_orientation_by_yaw_pitch_roll,
    ),
    ("GetCameraForward", scene_get_camera_forward),
    ("GetCameraRight", scene_get_camera_right),
    ("GetCameraUp", scene_get_camera_up),
    ("SetCameraFieldOfView", scene_set_camera_field_of_view),
    ("GetCameraFieldOfView", scene_get_camera_field_of_view),
    ("SetCameraNearClip", scene_set_camera_near_clip),
    ("GetCameraNearClip", scene_get_camera_near_clip),
    ("SetCameraFarClip", scene_set_camera_far_clip),
    ("GetCameraFarClip", scene_get_camera_far_clip),
    ("SetLightType", scene_set_light_type),
    ("GetLightType", scene_get_light_type),
    ("SetLightPosition", scene_set_light_position),
    ("GetLightPosition", scene_get_light_position),
    ("SetLightDirection", scene_set_light_direction),
    ("GetLightDirection", scene_get_light_direction),
    ("SetLightAmbientColor", scene_set_light_ambient_color),
    ("GetLightAmbientColor", scene_get_light_ambient_color),
    ("SetLightDiffuseColor", scene_set_light_diffuse_color),
    ("GetLightDiffuseColor", scene_get_light_diffuse_color),
    ("SetLightVisible", scene_set_light_visible),
    ("IsLightVisible", scene_is_light_visible),
    ("SetFogNear", scene_set_fog_near),
    ("GetFogNear", scene_get_fog_near),
    ("SetFogFar", scene_set_fog_far),
    ("GetFogFar", scene_get_fog_far),
    ("SetFogColor", scene_set_fog_color),
    ("GetFogColor", scene_get_fog_color),
    ("SetPaused", scene_set_paused),
    ("GetPaused", scene_get_paused),
    (
        "SetAllowOverlappedModels",
        scene_set_allow_overlapped_models,
    ),
    (
        "GetAllowOverlappedModels",
        scene_get_allow_overlapped_models,
    ),
    ("SetViewInsets", scene_set_view_insets),
    ("GetViewInsets", scene_get_view_insets),
    ("SetViewTranslation", scene_set_view_translation),
    ("Project3DPointTo2D", scene_project_3d_point_to_2d),
    ("CreateActor", scene_create_actor),
    ("GetNumActors", scene_get_num_actors),
    ("GetActorAtIndex", scene_get_actor_at_index),
    ("GetActorByTag", scene_get_actor_by_tag),
    ("GetPlayerActor", scene_get_player_actor),
    ("TakeActor", scene_take_actor),
    ("SetResetCallback", scene_set_reset_callback),
    ("ClearScene", scene_clear_scene),
];

pub(super) fn register_model(state: &mut LuaState, metatable: GcRef<Table>) -> LuaResult<()> {
    for (name, func) in MODEL_METHODS {
        table_set_rust_fn(state, metatable, name, *func)?;
    }
    #[cfg(not(feature = "client-wrath"))]
    {
        actor_transmog::register(state, metatable)?;
        read_back::register(state, metatable)?;
    }
    #[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
    {
        // Permanent: collision-bound preference has no effect in this 2D renderer.
        table_set_rust_fn(
            state,
            metatable,
            "SetPreferModelCollisionBounds",
            SKIP_3D_RENDERING,
        )?;
        table_set_rust_fn(
            state,
            metatable,
            "IsPreferringModelCollisionBounds",
            stub_false,
        )?;
    }
    Ok(())
}
