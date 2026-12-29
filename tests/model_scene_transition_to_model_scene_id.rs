#![cfg(not(feature = "client-wrath"))]
//! `TransitionToModelSceneID` makes the actors of a scene row. `AlliedRacesFrameMixin:UpdateModel`
//! clears its scene, changes to a scene and reads the actor of the race by tag.
//!
//! `TransitionToModelSceneID` is a method of the original `ModelSceneMixin` (`Blizzard_SharedXML/ModelSceneMixin.lua`),
//! not of the native ModelScene type: the scene must come from `ModelSceneMixinTemplate`. The Wrath
//! client does not ship this mixin.

use crate::common::env_with_model_scenes;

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
