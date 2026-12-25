#![cfg(not(feature = "client-wrath"))]
//! Integration tests for `Actor:SetModelByCreatureDisplayID`.
//!
//! Drives `AlliedRacesFrameMixin:UpdateModel`
//! (`Blizzard_AlliedRacesFrameUI.lua:146`):
//!
//! ```lua
//! local actor = self.ModelScene:GetActorByTag(actorTag);
//! if actor then
//!     actor:SetModelByCreatureDisplayID(modelID, true);
//! end
//! ```
//!
//! Real WoW renders the creature; the simulator only needs to swallow the
//! call without erroring and keep the display ID. A native actor has no
//! `GetDisplayInfo`, so the tests read the stored value. The scene methods come from the original `ModelSceneMixin`, which Wrath does not ship.

use crate::common::{actor_display_info, env_with_shared_xml};

#[test]
fn set_model_by_creature_display_id_method_exists_on_actor() {
    let env = env_with_shared_xml();
    let kind: String = env
        .eval(
            r#"
            local scene = CreateFrame("ModelScene", "TestActorMethodExists", UIParent, "ModelSceneMixinTemplate")
            scene:TransitionToModelSceneID(727, 1, 0, true)
            local actor = scene:GetActorByTag("player")
            return type(actor.SetModelByCreatureDisplayID)
            "#,
        )
        .unwrap();
    assert_eq!(kind, "function");
}

#[test]
fn set_model_by_creature_display_id_records_display_id_on_actor() {
    let env = env_with_shared_xml();
    env.exec(
            r#"
            local scene = CreateFrame("ModelScene", "TestActorRecordsDisplayId", UIParent, "ModelSceneMixinTemplate")
            scene:TransitionToModelSceneID(727, 1, 0, true)
            local actor = scene:GetActorByTag("voidelf-female")
            actor:SetModelByCreatureDisplayID(82735, true)
            "#,
    )
    .unwrap();
    assert_eq!(
        actor_display_info(
            &env,
            "TestActorRecordsDisplayId:GetActorByTag('voidelf-female')"
        ),
        Some(82735),
        "the actor must keep the value passed to SetModelByCreatureDisplayID"
    );
}

#[test]
fn set_model_by_creature_display_id_accepts_omitted_use_cached_flag() {
    let env = env_with_shared_xml();
    env.exec(
            r#"
            local scene = CreateFrame("ModelScene", "TestActorOmittedFlag", UIParent, "ModelSceneMixinTemplate")
            scene:TransitionToModelSceneID(727, 1, 0, true)
            local actor = scene:GetActorByTag("player")
            actor:SetModelByCreatureDisplayID(12345)
            "#,
    )
    .unwrap();
    assert_eq!(
        actor_display_info(&env, "TestActorOmittedFlag:GetActorByTag('player')"),
        Some(12345),
        "the useCachedModelIfAvailable arg is optional in real WoW; calling without it must not error"
    );
}

#[test]
fn allied_races_update_model_chain_runs_without_error() {
    // Mirrors the full AlliedRacesFrameMixin:UpdateModel flow:
    // ClearScene → TransitionToModelSceneID → GetActorByTag →
    // SetModelByCreatureDisplayID(modelID, true).
    let env = env_with_shared_xml();
    env.exec(
            r#"
            local scene = CreateFrame("ModelScene", "TestActorAlliedRacesChain", UIParent, "ModelSceneMixinTemplate")
            local modelID = 82735  -- voidelf-female live model id
            scene:ClearScene()
            scene:TransitionToModelSceneID(727, 1, 0, true)
            local actor = scene:GetActorByTag("voidelf-female") or scene:GetActorByTag("player")
            actor:SetModelByCreatureDisplayID(modelID, true)
            "#,
    )
    .unwrap();
    assert_eq!(
        actor_display_info(
            &env,
            "TestActorAlliedRacesChain:GetActorByTag('voidelf-female')"
        ),
        Some(82735),
        "the AlliedRaces UpdateModel chain must complete and the actor must keep the model id"
    );
}

#[test]
fn set_model_by_creature_display_id_overwrites_previous_display_id() {
    let env = env_with_shared_xml();
    env.exec(
            r#"
            local scene = CreateFrame("ModelScene", "TestActorOverwrite", UIParent, "ModelSceneMixinTemplate")
            scene:TransitionToModelSceneID(727, 1, 0, true)
            local actor = scene:GetActorByTag("player")
            actor:SetModelByCreatureDisplayID(11111, true)
            actor:SetModelByCreatureDisplayID(22222, false)
            "#,
    )
    .unwrap();
    assert_eq!(
        actor_display_info(&env, "TestActorOverwrite:GetActorByTag('player')"),
        Some(22222),
        "consecutive calls must overwrite — actors swap appearance every UpdateModel"
    );
}
