#![cfg(not(feature = "client-wrath"))]
//! `TransitionToModelSceneID` makes the actors of a scene row. `AlliedRacesFrameMixin:UpdateModel`
//! clears its scene, changes to scene 727 and reads the actor of the race by tag.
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
            scene:TransitionToModelSceneID(727, 1, 0, true)
            for _, tag in ipairs({"player", "voidelf-female", "earthendwarf-female"}) do
                assert(scene:GetActorByTag(tag), tag)
            end
            assert(scene.modelSceneID == 727, "Reset reads modelSceneID")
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
            scene:TransitionToModelSceneID(727, 1, 0, true)
            local actor = scene:GetActorByTag("voidelf-female")
            for _, force in ipairs({false, true}) do
                scene:TransitionToModelSceneID(727, 1, 0, force)
                assert(scene:GetActorByTag("voidelf-female") == actor and scene:GetNumActiveActors() == 16)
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
            scene:TransitionToModelSceneID(727, 1, 0, true)
            assert(calls == 0, "only Reset calls it")
            "#,
        )
        .unwrap();
}
