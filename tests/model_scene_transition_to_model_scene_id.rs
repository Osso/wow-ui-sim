#![cfg(not(feature = "client-wrath"))]
//! `TransitionToModelSceneID` makes the actors of a scene row. `AlliedRacesFrameMixin:UpdateModel`
//! clears its scene, changes to a scene and reads the actor of the race by tag.
//!
//! `TransitionToModelSceneID` is a method of the original `ModelSceneMixin` (`Blizzard_SharedXML/ModelSceneMixin.lua`),
//! not of the native ModelScene type: the scene must come from `ModelSceneMixinTemplate`. The Wrath
//! client does not ship this mixin.

use crate::common::env_with_model_scenes;

/// The table row of the only camera of `SCENE_ID`; the other fields are 0.
const SCENE_CAMERA: &str = if cfg!(any(feature = "client-era", feature = "client-anniversary")) {
    "ROW = {id = 7, z = 0.2, yaw = 1.0471976, zoom = 8, min = 8, max = 8}"
} else if cfg!(any(feature = "client-mists", feature = "client-wowforever")) {
    "ROW = {id = 292, z = 1.02, yaw = 1.8325957, zoom = 3.9, min = 2, max = 3.9}"
} else {
    "ROW = {id = 711, z = 1.02, yaw = 1.8325957, zoom = 3.9, min = 2, max = 3.9}"
};

const NEAR: &str =
    "function near(a, b, what) assert(math.abs(a - b) < 0.001, what .. ' ' .. tostring(a)) end";

#[test]
fn a_camera_id_gives_the_documented_fields_of_its_row() {
    let env = env_with_model_scenes();
    env.exec(SCENE_CAMERA).unwrap();
    env.exec(NEAR).unwrap();
    env.exec(
        r#"
        local _, cameras = C_ModelInfo.GetModelSceneInfoByID(SCENE_ID)
        assert(#cameras == 1 and cameras[1] == ROW.id)
        local info = C_ModelInfo.GetModelSceneCameraInfoByID(ROW.id)
        assert(info.modelSceneCameraID == ROW.id and info.flags == 1)
        assert(info.scriptTag == "primary" and info.cameraType == "OrbitCamera")
        near(info.yaw, ROW.yaw, "yaw")
        near(info.zoomDistance, ROW.zoom, "zoom")
        near(info.minZoomDistance, ROW.min, "min")
        near(info.maxZoomDistance, ROW.max, "max")
        near(select(3, info.target:GetXYZ()), ROW.z, "target")
        for _, name in ipairs({"pitch", "roll", "zoomedYawOffset", "zoomedPitchOffset", "zoomedRollOffset"}) do
            assert(info[name] == 0, name)
        end
        assert(info.zoomedTargetOffset:GetXYZ() == 0)
        "#,
    )
    .unwrap();
}

/// Stock `OrbitCameraMixin` turns the row into the position and the direction of the native camera.
#[test]
fn transition_gives_the_scene_an_orbit_camera_that_looks_at_its_target() {
    let env = env_with_model_scenes();
    env.exec(SCENE_CAMERA).unwrap();
    env.exec(NEAR).unwrap();
    env.exec(
        r#"
        local scene = NewScene()
        scene:SetSize(400, 200)
        scene:SetPoint("CENTER")
        scene:TransitionToModelSceneID(SCENE_ID, CAMERA_TRANSITION_TYPE_IMMEDIATE, CAMERA_MODIFICATION_TYPE_DISCARD, true)
        local camera = scene:GetActiveCamera()
        assert(camera:GetCameraType() == "OrbitCamera" and scene:GetCameraByTag("primary") == camera)
        near(camera:GetYaw(), ROW.yaw, "yaw")
        near(camera:GetZoomDistance(), ROW.zoom, "zoom")

        local x, y, z = scene:GetCameraPosition()
        near(x, -ROW.zoom * math.cos(ROW.yaw), "x")
        near(y, -ROW.zoom * math.sin(ROW.yaw), "y")
        near(z, ROW.z, "z")

        local left, bottom, depth = scene:Transform3DPointTo2D(0, 0, ROW.z)
        local scale = scene:GetEffectiveScale()
        near(left, 200 * scale, "left")
        near(bottom, 100 * scale, "bottom")
        near(depth, (100 - ROW.zoom) / 99.8, "depth")
        assert(select(2, scene:Transform3DPointTo2D(0, 0, ROW.z + 1)) > bottom, "up is up")
        local _, _, behind = scene:Project3DPointTo2D(2 * x, 2 * y, ROW.z)
        near(behind, (100 + ROW.zoom) / 99.8, "behind the camera")
        scene:GetScript("OnUpdate")(scene, 0.1)
        "#,
    )
    .unwrap();
}

#[test]
fn transition_comes_from_the_mixin_only() {
    env_with_model_scenes()
        .exec(
            r#"
            assert(type(NewScene().TransitionToModelSceneID) == "function")
            assert(CreateFrame("ModelScene").TransitionToModelSceneID == nil, "no native method")
            "#,
        )
        .unwrap();
}

#[test]
fn transition_populates_the_actor_of_each_script_tag() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            for _, tag in ipairs(SCENE_TAGS) do
                assert(scene:GetActorByTag(tag), tag)
            end
            assert(scene.modelSceneID == SCENE_ID, "Reset reads modelSceneID")
            "#,
        )
        .unwrap();
}

#[test]
fn transition_to_unknown_scene_id_is_a_noop() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(999999, 1, 0, true)
            assert(scene:GetActorByTag("player") == nil and scene.modelSceneID == nil)
            "#,
        )
        .unwrap();
}

#[test]
fn transition_to_the_same_scene_reuses_the_tagged_actors() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            local actor = scene:GetActorByTag(SCENE_TAG)
            for _, force in ipairs({false, true}) do
                scene:TransitionToModelSceneID(SCENE_ID, 1, 0, force)
                assert(scene:GetActorByTag(SCENE_TAG) == actor and scene:GetNumActiveActors() == SCENE_ACTORS)
            end
            "#,
        )
        .unwrap();
}

#[test]
fn transition_does_not_invoke_reset_callback_directly() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene, calls = NewScene(), 0
            scene:SetResetCallback(function() calls = calls + 1 end)
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            assert(calls == 0, "only Reset calls it")
            "#,
        )
        .unwrap();
}

#[test]
fn an_id_without_a_row_gives_no_values() {
    env_with_model_scenes()
        .exec(
            r#"
            for _, name in ipairs({"", "Actor", "ActorDisplay", "Camera"}) do
                local get = C_ModelInfo["GetModelScene" .. name .. "InfoByID"]
                assert(select('#', get(999999)) == 0, name)
            end
            assert(select('#', C_ModelInfo.GetModelSceneInfoByID(SCENE_ID)) == 4)
            "#,
        )
        .unwrap();
}
