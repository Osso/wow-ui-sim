//! State of a `ModelScene` and its actors. Wrath has no `ModelScene`.
#![cfg(not(feature = "client-wrath"))]

use crate::widget_methods_model::named_widget_id;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn model_scene_clear_fog_absorbs_the_visual_reset() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        CreateFrame("ModelScene"):ClearFog()
        "#,
    )
    .unwrap();
}

const CONFIGURE_MODEL_SCENE: &str = r#"
        local scene = CreateFrame("ModelScene", "TestModelSceneState", UIParent)
        scene:SetCameraPosition(1.5, -2.25, 3.75)
        scene:SetCameraOrientationByAxisVectors(0, 0, 1, 1, 0, 0, 0, 1, 0)
        scene:SetCameraFieldOfView(1.125)
        scene:SetCameraNearClip(0.25)
        scene:SetCameraFarClip(250.0)
        scene:SetLightType(2)
        scene:SetLightPosition(4.5, 5.5, -6.5)
        scene:SetLightDirection(0.1, -0.2, 0.3)
        scene:SetLightAmbientColor(0.11, 0.22, 0.33)
        scene:SetLightDiffuseColor(0.44, 0.55, 0.66)
        scene:SetLightVisible(false)
        scene:SetFogNear(7.5)
        scene:SetFogFar(8.5)
        scene:SetFogColor(0.7, 0.8, 0.9)
        scene:SetPaused(true, false)
        scene:SetViewInsets(10, 20, 30, 40)
    "#;

fn assert_scene_camera_orientation_lua(env: &WowLuaEnv) {
    let camera_position: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetCameraPosition()")
        .unwrap();
    let camera_forward: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetCameraForward()")
        .unwrap();
    let camera_right: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetCameraRight()")
        .unwrap();
    let camera_up: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetCameraUp()")
        .unwrap();
    assert!((camera_position.0 - 1.5).abs() < 0.001);
    assert!((camera_position.1 + 2.25).abs() < 0.001);
    assert!((camera_position.2 - 3.75).abs() < 0.001);
    assert_eq!(camera_forward, (0.0, 0.0, 1.0));
    assert_eq!(camera_right, (1.0, 0.0, 0.0));
    assert_eq!(camera_up, (0.0, 1.0, 0.0));
}

fn assert_scene_camera_clip_lua(env: &WowLuaEnv) {
    let field_of_view: f64 = env
        .eval("return TestModelSceneState:GetCameraFieldOfView()")
        .unwrap();
    let near_clip: f64 = env
        .eval("return TestModelSceneState:GetCameraNearClip()")
        .unwrap();
    let far_clip: f64 = env
        .eval("return TestModelSceneState:GetCameraFarClip()")
        .unwrap();
    assert!((field_of_view - 1.125).abs() < 0.001);
    assert!((near_clip - 0.25).abs() < 0.001);
    assert!((far_clip - 250.0).abs() < 0.001);
}

fn assert_scene_light_direction_lua(env: &WowLuaEnv) {
    let light_type: i64 = env
        .eval("return TestModelSceneState:GetLightType()")
        .unwrap();
    let light_position: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetLightPosition()")
        .unwrap();
    let light_direction: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetLightDirection()")
        .unwrap();
    assert_eq!(light_type, 2);
    assert!((light_position.0 - 4.5).abs() < 0.001);
    assert!((light_position.1 - 5.5).abs() < 0.001);
    assert!((light_position.2 + 6.5).abs() < 0.001);
    assert!((light_direction.0 - 0.1).abs() < 0.001);
    assert!((light_direction.1 + 0.2).abs() < 0.001);
    assert!((light_direction.2 - 0.3).abs() < 0.001);
}

fn assert_scene_light_color_lua(env: &WowLuaEnv) {
    let ambient_color: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetLightAmbientColor()")
        .unwrap();
    let diffuse_color: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetLightDiffuseColor()")
        .unwrap();
    let light_visible: bool = env
        .eval("return TestModelSceneState:IsLightVisible()")
        .unwrap();
    assert!((ambient_color.0 - 0.11).abs() < 0.001);
    assert!((ambient_color.1 - 0.22).abs() < 0.001);
    assert!((ambient_color.2 - 0.33).abs() < 0.001);
    assert!((diffuse_color.0 - 0.44).abs() < 0.001);
    assert!((diffuse_color.1 - 0.55).abs() < 0.001);
    assert!((diffuse_color.2 - 0.66).abs() < 0.001);
    assert!(!light_visible);
}

fn assert_scene_fog_and_view_lua(env: &WowLuaEnv) {
    let fog_near: f64 = env.eval("return TestModelSceneState:GetFogNear()").unwrap();
    let fog_far: f64 = env.eval("return TestModelSceneState:GetFogFar()").unwrap();
    let fog_color: (f64, f64, f64) = env
        .eval("return TestModelSceneState:GetFogColor()")
        .unwrap();
    let view_insets: (f64, f64, f64, f64) = env
        .eval("return TestModelSceneState:GetViewInsets()")
        .unwrap();
    assert!((fog_near - 7.5).abs() < 0.001);
    assert!((fog_far - 8.5).abs() < 0.001);
    assert!((fog_color.0 - 0.7).abs() < 0.001);
    assert!((fog_color.1 - 0.8).abs() < 0.001);
    assert!((fog_color.2 - 0.9).abs() < 0.001);
    assert_eq!(view_insets, (10.0, 20.0, 30.0, 40.0));
}

fn assert_scene_camera_state(frame: &wow_ui_sim::widget::Frame) {
    let camera = &frame.model_state().model_scene_state.camera;
    assert!((camera.position.0 - 1.5).abs() < 0.001);
    assert!((camera.position.1 + 2.25).abs() < 0.001);
    assert!((camera.position.2 - 3.75).abs() < 0.001);
    assert_eq!(camera.forward, (0.0, 0.0, 1.0));
    assert_eq!(camera.right, (1.0, 0.0, 0.0));
    assert_eq!(camera.up, (0.0, 1.0, 0.0));
    assert!((camera.field_of_view - 1.125).abs() < 0.001);
    assert!((camera.near_clip - 0.25).abs() < 0.001);
    assert!((camera.far_clip - 250.0).abs() < 0.001);
}

fn assert_scene_light_state(frame: &wow_ui_sim::widget::Frame) {
    let light = &frame.model_state().model_scene_state.light;
    assert_eq!(light.light_type, 2);
    assert!((light.position.0 - 4.5).abs() < 0.001);
    assert!((light.position.1 - 5.5).abs() < 0.001);
    assert!((light.position.2 + 6.5).abs() < 0.001);
    assert!((light.direction.0 - 0.1).abs() < 0.001);
    assert!((light.direction.1 + 0.2).abs() < 0.001);
    assert!((light.direction.2 - 0.3).abs() < 0.001);
    assert!((light.ambient_color.r - 0.11).abs() < 0.001);
    assert!((light.ambient_color.g - 0.22).abs() < 0.001);
    assert!((light.ambient_color.b - 0.33).abs() < 0.001);
    assert!((light.diffuse_color.r - 0.44).abs() < 0.001);
    assert!((light.diffuse_color.g - 0.55).abs() < 0.001);
    assert!((light.diffuse_color.b - 0.66).abs() < 0.001);
    assert!(!light.visible);
}

fn assert_scene_fog_and_view_state(frame: &wow_ui_sim::widget::Frame) {
    assert!((frame.model_state().model_scene_state.fog.near - 7.5).abs() < 0.001);
    assert!((frame.model_state().model_scene_state.fog.far - 8.5).abs() < 0.001);
    assert!((frame.model_state().model_scene_state.fog.color.r - 0.7).abs() < 0.001);
    assert!((frame.model_state().model_scene_state.fog.color.g - 0.8).abs() < 0.001);
    assert!((frame.model_state().model_scene_state.fog.color.b - 0.9).abs() < 0.001);
    assert!(frame.model_state().model_scene_state.paused);
    assert_eq!(
        frame.model_state().model_scene_state.view_insets,
        (10.0, 20.0, 30.0, 40.0)
    );
}

#[test]
fn test_model_scene_camera_light_and_fog_methods_persist_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(CONFIGURE_MODEL_SCENE).unwrap();
    assert_scene_camera_orientation_lua(&env);
    assert_scene_camera_clip_lua(&env);
    assert_scene_light_direction_lua(&env);
    assert_scene_light_color_lua(&env);
    assert_scene_fog_and_view_lua(&env);
    let scene_id = named_widget_id(&env, "TestModelSceneState");
    let state = env.state().borrow();
    let frame = state.widgets.get(scene_id).unwrap();
    assert_scene_camera_state(frame);
    assert_scene_light_state(frame);
    assert_scene_fog_and_view_state(frame);
}

#[test]
fn test_model_scene_overlap_flag_persists_state() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(
        r#"
        local scene = CreateFrame("ModelScene", "TestModelSceneOverlap", UIParent)
        scene:SetAllowOverlappedModels(true)
    "#,
    )
    .unwrap();

    let allow: bool = env
        .eval("return TestModelSceneOverlap:GetAllowOverlappedModels()")
        .unwrap();
    assert!(allow);

    let scene_id = named_widget_id(&env, "TestModelSceneOverlap");
    let state = env.state().borrow();
    let frame = state.widgets.get(scene_id).unwrap();
    assert!(
        frame
            .model_state()
            .model_scene_state
            .allow_overlapped_models
    );
}

/// Clean-room answers 489 and 491. The scene is 400 by 200; insets and translation have no effect.
#[test]
fn test_model_scene_project_3d_point_uses_camera_projection() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r##"
            local scene = CreateFrame("ModelScene", nil, UIParent)
            scene:SetSize(400, 200)
            scene:SetPoint("CENTER")
            scene:SetCameraPosition(1, 2, 3)
            scene:SetCameraFieldOfView(1)
            scene:SetViewInsets(10, 20, 30, 40)
            scene:SetViewTranslation(12, -6)
            local OFFSET = 87.9470
            local function check(name, point, ...)
                local scale = scene:GetEffectiveScale()
                local x, y, depth = scene:Project3DPointTo2D(unpack(point))
                for place, value in ipairs({x / scale, y / scale, depth}) do
                    local expected = select(place, ...)
                    assert(math.abs(value - expected) < 0.01, name .. " " .. place .. ": " .. value)
                end
            end
            local function check_all()
                check("center", {11, 2, 3}, 200, 100, 90 / 99.8)
                check("left and up", {11, 4, 5}, 200 - OFFSET, 100 + OFFSET, 90 / 99.8)
                check("behind the camera", {-9, 4, 5}, 200 + OFFSET, 100 - OFFSET, 110 / 99.8)
                check("after the far plane", {201, 2, 3}, 200, 100, -100 / 99.8)
            end
            check_all()
            scene:SetScale(0.5)
            check_all()
            local x, y, depth = scene:Project3DPointTo2D(1, 4, 5)
            assert(x == -math.huge and y == math.huge, "depth 0")
            assert(math.abs(depth - 100 / 99.8) < 0.001, "third value at depth 0")
            x, y = scene:Project3DPointTo2D(1, 2, 3)
            assert(x ~= x and y ~= y, "place of the camera")
            scene:SetCameraFarClip(scene:GetCameraNearClip())
            check("equal clip planes", {11, 2, 3}, 200, 100, 0)
            scene:ClearAllPoints()
            assert(select("#", scene:Project3DPointTo2D(11, 2, 3)) == 0, "no rectangle")
            "##,
        )
        .unwrap();
}

#[test]
fn a_new_model_scene_has_the_native_camera_values() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local scene = CreateFrame("ModelScene")
            local x, y, z = scene:GetCameraPosition()
            assert(x == 0 and y == 0 and z == 0, "position")
            assert(math.abs(scene:GetCameraFieldOfView() - 0.94247788) < 1e-6, "field of view")
            assert(math.abs(scene:GetCameraNearClip() - 0.2) < 1e-6, "near")
            assert(scene:GetCameraFarClip() == 100, "far")
            assert(scene:GetCameraForward() == 1, "forward")
            assert(select(2, scene:GetCameraRight()) == 1, "right")
            assert(select(3, scene:GetCameraUp()) == 1, "up")
            "#,
        )
        .unwrap();
}

/// Forward, "right" (+Y) and up after stock `OrbitCameraMixin` gives angles in radians.
#[test]
fn yaw_pitch_and_roll_turn_the_camera_axes() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local scene, quarter = CreateFrame("ModelScene"), math.pi / 2
            local function check(angles, forward, right, up)
                scene:SetCameraOrientationByYawPitchRoll(unpack(angles))
                for name, axis in pairs({Forward = forward, Right = right, Up = up}) do
                    local value = {scene["GetCamera" .. name](scene)}
                    for i = 1, 3 do
                        assert(math.abs(value[i] - axis[i]) < 0.001, name .. i .. " " .. value[i])
                    end
                end
            end
            check({0, 0, 0}, {1, 0, 0}, {0, 1, 0}, {0, 0, 1})
            check({quarter, 0, 0}, {0, 1, 0}, {-1, 0, 0}, {0, 0, 1})
            check({0, quarter, 0}, {0, 0, -1}, {0, 1, 0}, {1, 0, 0})
            check({0, 0, quarter}, {1, 0, 0}, {0, 0, 1}, {0, -1, 0})
            "#,
        )
        .unwrap();
}

/// The Era table has no scene with a player.
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
#[test]
fn test_model_scene_mixin_transition_resolves_collectionator_player_actor() {
    let env = crate::common::env_with_model_scenes();

    env.exec(
        r#"
        local scene = NewScene("TestCollectionatorPlayerModelScene")
        scene:TransitionToModelSceneID(290, CAMERA_TRANSITION_TYPE_IMMEDIATE, CAMERA_MODIFICATION_TYPE_DISCARD, true)
        local actor = scene:GetPlayerActor()

        _G.collectionator_player_actor_state = {
            actor_exists = actor ~= nil,
            actor_type = actor and actor:GetObjectType(),
            set_model_by_unit = actor and actor:SetModelByUnit("player"),
            human_male_actor = scene:GetActorByTag("human-male") ~= nil,
            human_actor = scene:GetActorByTag("human") ~= nil,
            player_actor = scene:GetActorByTag("player") ~= nil,
            tauren_actor = scene:GetActorByTag("tauren-male") ~= nil,
        }
    "#,
    )
    .unwrap();

    let actor_state: (bool, String, bool, bool, bool, bool, bool) = env
        .eval(
            r#"
            local s = _G.collectionator_player_actor_state
            return s.actor_exists,
                   s.actor_type,
                   s.set_model_by_unit,
                   s.human_male_actor,
                   s.human_actor,
                   s.player_actor,
                   s.tauren_actor
        "#,
        )
        .unwrap();

    assert!(actor_state.0);
    assert_eq!(actor_state.1, "ModelSceneActor");
    assert!(actor_state.2);
    assert!(!actor_state.3);
    assert!(!actor_state.4);
    assert!(actor_state.5);
    assert!(actor_state.6);
}

const RUN_SCENE_ACTOR_OPERATIONS: &str = r#"
        local scene = CreateFrame("ModelScene", "TestModelSceneActors", UIParent)
        local actor1 = scene:CreateActor("FirstActor")
        local actor2 = scene:CreateActor("SecondActor")
        local count_after_create = scene:GetNumActors()
        local actor1_is_index1 = scene:GetActorAtIndex(1) == actor1
        local actor2_is_index2 = scene:GetActorAtIndex(2) == actor2
        local missing = scene:GetActorAtIndex(3)
        local taken = scene:TakeActor()

        _G.actor_scene_state = {
            actor1_ok = actor1 ~= nil,
            actor2_ok = actor2 ~= nil,
            count_after_create = count_after_create,
            actor1_is_index1 = actor1_is_index1,
            actor2_is_index2 = actor2_is_index2,
            missing_is_nil = missing == nil,
            taken_is_actor2 = taken == actor2,
            count_after_take = scene:GetNumActors(),
            actor1_still_index1 = scene:GetActorAtIndex(1) == actor1,
            actor2_removed = scene:GetActorAtIndex(2) == nil,
        }
    "#;

const READ_SCENE_ACTOR_OPERATIONS: &str = r#"
            local s = _G.actor_scene_state
            return s.actor1_ok,
                   s.actor2_ok,
                   s.count_after_create,
                   s.actor1_is_index1,
                   s.actor2_is_index2,
                   s.missing_is_nil,
                   s.taken_is_actor2,
                   s.count_after_take,
                   s.actor1_still_index1,
                   s.actor2_removed
        "#;

fn assert_scene_actor_operations_lua(env: &WowLuaEnv) {
    let actor_state: (bool, bool, i64, bool, bool, bool, bool, i64, bool, bool) =
        env.eval(READ_SCENE_ACTOR_OPERATIONS).unwrap();

    assert!(actor_state.0);
    assert!(actor_state.1);
    assert_eq!(actor_state.2, 2);
    assert!(actor_state.3);
    assert!(actor_state.4);
    assert!(actor_state.5);
    assert!(actor_state.6);
    assert_eq!(actor_state.7, 1);
    assert!(actor_state.8);
    assert!(actor_state.9);
}

fn assert_scene_actor_registry(env: &WowLuaEnv) {
    let scene_id = named_widget_id(env, "TestModelSceneActors");
    let first_actor_id = named_widget_id(env, "FirstActor");
    let second_actor_id = named_widget_id(env, "SecondActor");
    let state = env.state().borrow();
    let scene = state.widgets.get(scene_id).unwrap();
    assert_eq!(
        scene.model_state().model_scene_actor_ids,
        vec![first_actor_id]
    );

    let first_actor = state.widgets.get(first_actor_id).unwrap();
    assert_eq!(first_actor.parent_id, Some(scene_id));
    assert_eq!(
        first_actor.object_type_name.as_deref(),
        Some("ModelSceneActor")
    );

    let second_actor = state.widgets.get(second_actor_id).unwrap();
    assert_eq!(second_actor.parent_id, None);
    assert_eq!(
        second_actor.object_type_name.as_deref(),
        Some("ModelSceneActor")
    );
}

#[test]
fn test_model_scene_actor_management_tracks_created_indexed_and_taken_actors() {
    let env = WowLuaEnv::new().unwrap();

    env.exec(RUN_SCENE_ACTOR_OPERATIONS).unwrap();
    assert_scene_actor_operations_lua(&env);
    assert_scene_actor_registry(&env);
}

/// The client gives an actor no script methods (clean-room answer 249).
#[test]
fn model_scene_actor_has_no_script_methods() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local actor = CreateFrame("ModelScene"):CreateActor("ScriptedActor")
        for _, name in ipairs({"SetScript", "GetScript", "HasScript", "HookScript"}) do
            assert(actor[name] == nil, name)
        end
        actor.SetScript = function() return "mixin" end
        assert(actor:SetScript() == "mixin")
    "#,
    )
    .unwrap();
}

#[test]
fn model_scene_lists_an_actor_only_as_an_actor() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local scene = CreateFrame("ModelScene")
        local actor = scene:CreateActor("ListedActor")
        local child = CreateFrame("Frame", nil, scene)
        local region = scene:CreateTexture()
        assert(scene:GetNumChildren() == 1)
        assert(select("#", scene:GetChildren()) == 1 and scene:GetChildren() == child)
        assert(scene:GetNumRegions() == 1)
        assert(select("#", scene:GetRegions()) == 1 and scene:GetRegions() == region)
        assert(scene:GetNumActors() == 1 and scene:GetActorAtIndex(1) == actor)
        assert(actor:GetParent() == scene)
    "##,
    )
    .unwrap();
}

#[test]
fn model_scene_actor_reports_supplied_pitch_values() {
    let env = WowLuaEnv::new().expect("env");
    let values: (f64, f64) = env
        .eval(
            r#"
            local actor = CreateFrame("ModelScene"):CreateActor()
            actor:SetPitch(0.25)
            local first = actor:GetPitch()
            actor:SetPitch(-0.75)
            return first, actor:GetPitch()
            "#,
        )
        .unwrap();
    assert_eq!(values, (0.25, -0.75));
}

#[test]
fn model_scene_actor_reports_supplied_roll_values() {
    let env = WowLuaEnv::new().expect("env");
    let values: (f64, f64) = env
        .eval(
            r#"
            local actor = CreateFrame("ModelScene"):CreateActor()
            actor:SetRoll(-0.5)
            local first = actor:GetRoll()
            actor:SetRoll(1.25)
            return first, actor:GetRoll()
            "#,
        )
        .unwrap();
    assert_eq!(values, (-0.5, 1.25));
}

#[test]
fn model_scene_actor_reports_supplied_yaw_values() {
    let env = WowLuaEnv::new().expect("env");
    let values: (f64, f64) = env
        .eval(
            r#"
            local actor = CreateFrame("ModelScene"):CreateActor()
            actor:SetYaw(0.5)
            local first = actor:GetYaw()
            actor:SetYaw(-1.25)
            return first, actor:GetYaw()
            "#,
        )
        .unwrap();
    assert_eq!(values, (0.5, -1.25));
}

#[test]
fn model_scene_actor_reports_supplied_particle_override_scales() {
    let env = WowLuaEnv::new().expect("env");
    let values: (f64, f64) = env
        .eval(
            r#"
            local actor = CreateFrame("ModelScene"):CreateActor()
            actor:SetParticleOverrideScale(0.5)
            local first = actor:GetParticleOverrideScale()
            actor:SetParticleOverrideScale(2.25)
            return first, actor:GetParticleOverrideScale()
            "#,
        )
        .unwrap();
    assert_eq!(values, (0.5, 2.25));
}
