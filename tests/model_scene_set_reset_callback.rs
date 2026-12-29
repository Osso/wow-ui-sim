#![cfg(not(feature = "client-wrath"))]
//! `Reset` repeats the last transition and then calls the callback of `SetResetCallback`
//! (`AlliedRacesFrameMixin:OnShow` sets one).
//!
//! `SetResetCallback` is a method of the original `ModelSceneMixin` (`Blizzard_SharedXML/ModelSceneMixin.lua`),
//! not of the native ModelScene type: the scene must come from `ModelSceneMixinTemplate`. The Wrath
//! client does not ship this mixin.

use crate::common::env_with_model_scenes;

#[test]
fn set_reset_callback_comes_from_the_mixin_only() {
    env_with_model_scenes()
        .exec(
            r#"
            assert(type(NewScene().SetResetCallback) == "function")
            assert(CreateFrame("ModelScene").SetResetCallback == nil, "no native SetResetCallback")
            "#,
        )
        .unwrap();
}

#[test]
fn reset_calls_the_callback_with_the_scene() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene, seen = NewScene(), {}
            scene:SetResetCallback(function(self) seen[#seen + 1] = self end)
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            scene:Reset()
            assert(#seen == 1 and seen[1] == scene)
            "#,
        )
        .unwrap();
}

#[test]
fn set_reset_callback_accepts_nil_to_clear() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene, calls = NewScene(), 0
            scene:SetResetCallback(function() calls = calls + 1 end)
            scene:SetResetCallback(nil)
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            scene:Reset()
            assert(calls == 0 and scene.resetCallback == nil)
            "#,
        )
        .unwrap();
}

#[test]
fn set_reset_callback_is_per_frame() {
    env_with_model_scenes()
        .exec(
            r#"
            local a, b, calls = NewScene(), NewScene(), {}
            a:SetResetCallback(function() calls.a = true end)
            b:SetResetCallback(function() calls.b = true end)
            a:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            a:Reset()
            assert(calls.a and not calls.b)
            "#,
        )
        .unwrap();
}

#[test]
fn allied_races_on_show_closure_receives_its_owner() {
    env_with_model_scenes()
        .exec(
            r#"
            local scene, owner = NewScene(), { resets = 0 }
            function owner:OnModelSceneReset() self.resets = self.resets + 1 end
            scene:SetResetCallback(GenerateClosure(owner.OnModelSceneReset, owner))
            scene:TransitionToModelSceneID(SCENE_ID, 1, 0, true)
            scene:Reset()
            assert(owner.resets == 1)
            "#,
        )
        .unwrap();
}
