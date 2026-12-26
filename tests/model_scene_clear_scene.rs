#![cfg(not(feature = "client-wrath"))]
//! `ClearScene` releases the actors of a scene. `AlliedRacesFrameMixin:UpdateModel` calls it before
//! it selects the scene of a race.
//!
//! `ClearScene` is a method of the original `ModelSceneMixin` (`Blizzard_SharedXML/ModelSceneMixin.lua`),
//! not of the native ModelScene type: the scene must come from `ModelSceneMixinTemplate`. The Wrath
//! client does not ship this mixin.

use crate::common::env_with_model_scenes;

#[test]
fn clear_scene_comes_from_the_mixin_only() {
    env_with_model_scenes()
        .exec(
            r#"
            assert(type(NewScene().ClearScene) == "function")
            assert(CreateFrame("ModelScene").ClearScene == nil, "no native ClearScene")
            "#,
        )
        .unwrap();
}

#[test]
fn clear_scene_releases_every_actor_and_forgets_the_scene() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(727, 1, 0, true)
            assert(scene:GetNumActiveActors() == 16)
            scene:ClearScene()
            assert(scene:GetNumActiveActors() == 0)
            assert(scene:GetActorByTag("player") == nil and scene.modelSceneID == nil)
            "#,
        )
        .unwrap();
}

#[test]
fn clear_scene_on_empty_pool_is_a_noop() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:ClearScene()
            assert(scene:GetNumActiveActors() == 0)
            "#,
        )
        .unwrap();
}

#[test]
fn clear_scene_lets_the_next_transition_repopulate() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(727, 1, 0, true)
            scene:ClearScene()
            scene:TransitionToModelSceneID(727, 1, 0, true)
            assert(scene:GetNumActiveActors() == 16, "no actor of the first transition stays active")
            assert(scene:GetActorByTag("player"):IsShown())
            "#,
        )
        .unwrap();
}

#[test]
fn clear_scene_is_per_scene() {
    env_with_model_scenes()
        .exec(
            r#"
            local a, b = NewScene(), NewScene()
            a:TransitionToModelSceneID(727, 1, 0, true)
            b:TransitionToModelSceneID(727, 1, 0, true)
            a:ClearScene()
            assert(a:GetNumActiveActors() == 0 and b:GetNumActiveActors() == 16)
            "#,
        )
        .unwrap();
}

#[test]
fn clear_scene_hides_the_actors_and_keeps_them_in_the_pool() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(727, 1, 0, true)
            local actor = scene:GetActorByTag("player")
            assert(actor:IsShown())
            scene:ClearScene()
            assert(not actor:IsShown() and actor:GetParent() == scene)
            "#,
        )
        .unwrap();
}
