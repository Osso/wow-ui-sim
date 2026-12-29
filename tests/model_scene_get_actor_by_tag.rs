#![cfg(not(feature = "client-wrath"))]
//! `GetActorByTag` reads the actors that a transition registered by script tag.
//!
//! `GetActorByTag` is a method of the original `ModelSceneMixin` (`Blizzard_SharedXML/ModelSceneMixin.lua`),
//! not of the native ModelScene type: the scene must come from `ModelSceneMixinTemplate`. The Wrath
//! client does not ship this mixin.

use crate::common::env_with_model_scenes;

#[test]
fn get_actor_by_tag_comes_from_the_mixin_only() {
    env_with_model_scenes()
        .exec(
            r#"
            assert(type(NewScene().GetActorByTag) == "function")
            assert(CreateFrame("ModelScene").GetActorByTag == nil, "no native GetActorByTag")
            "#,
        )
        .unwrap();
}

#[test]
fn get_actor_by_tag_returns_the_active_actor_of_that_tag() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            local actor, active = scene:GetActorByTag(SCENE_TAG), false
            for candidate in scene:EnumerateActiveActors() do
                active = active or candidate == actor
            end
            assert(active and actor ~= scene:GetActorByTag("player"))
            "#,
        )
        .unwrap();
}

#[test]
fn get_actor_by_tag_returns_nil_without_a_match() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            assert(scene:GetActorByTag("no-such-race") == nil)
            assert(NewScene():GetActorByTag() == nil, "no tag and no actors")
            "#,
        )
        .unwrap();
}

#[test]
fn clear_scene_drops_tag_lookups() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene = NewScene()
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            scene:ClearScene()
            assert(scene:GetActorByTag(SCENE_TAG) == nil)
            "#,
        )
        .unwrap();
}

#[test]
fn tag_lookups_are_per_scene() {
    env_with_model_scenes()
        .exec(
            r#"
            local a, b = NewScene(), NewScene()
            a:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            assert(b:GetActorByTag(SCENE_TAG) == nil)
            b:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            assert(a:GetActorByTag(SCENE_TAG):GetParent() == a)
            assert(b:GetActorByTag(SCENE_TAG):GetParent() == b)
            "#,
        )
        .unwrap();
}
