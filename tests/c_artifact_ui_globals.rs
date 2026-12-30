//! Integration tests for the `C_ArtifactUI` artifact-bar surface registered
//! in `src/c_api/c_artifact_ui.rs`.
#![cfg(not(feature = "client-mists"))]

use wow_ui_sim::lua_api::{ArtifactInfo, WowLuaEnv};

fn sample_artifact() -> ArtifactInfo {
    ArtifactInfo {
        item_id: 128_910,
        alt_item_id: 128_911,
        name: "Ashbringer".to_string(),
        icon: "Interface/Icons/inv_sword_2h_artifactashbringer_d_01".to_string(),
        total_xp: 12_500,
        points_spent: 7,
        quality: 6,
        artifact_appearance_id: 41,
        appearance_mod_id: 0,
        item_appearance_id: 0,
        alt_item_appearance_id: 0,
        alt_on_top: false,
        tier: 2,
        maxed: false,
        disabled: false,
        category: 1,
    }
}

#[test]
fn equipped_artifact_item_id_is_nil_when_no_artifact() {
    let env = WowLuaEnv::new().expect("env");
    let nil: bool = env
        .eval("return C_ArtifactUI.GetEquippedArtifactItemID() == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn equipped_artifact_item_id_returns_state_value() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().equipped_artifact = Some(sample_artifact());
    let id: f64 = env
        .eval("return C_ArtifactUI.GetEquippedArtifactItemID()")
        .unwrap();
    assert!((id - 128_910.0).abs() < 1e-6);
}

#[test]
fn equipped_artifact_info_returns_thirteen_values() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().equipped_artifact = Some(sample_artifact());
    env.exec(
        "id, alt, name, icon, xp, points, quality, appID, modID, itemAppID, altAppID, altTop, tier = C_ArtifactUI.GetEquippedArtifactInfo()",
    )
    .unwrap();
    let id: f64 = env.eval("return id").unwrap();
    let name: String = env.eval("return name").unwrap();
    let icon: String = env.eval("return icon").unwrap();
    let xp: f64 = env.eval("return xp").unwrap();
    let points: f64 = env.eval("return points").unwrap();
    let alt_top: bool = env.eval("return altTop").unwrap();
    let tier: f64 = env.eval("return tier").unwrap();
    assert!((id - 128_910.0).abs() < 1e-6);
    assert_eq!(name, "Ashbringer");
    assert!(icon.contains("artifactashbringer"));
    assert!((xp - 12_500.0).abs() < 1e-6);
    assert!((points - 7.0).abs() < 1e-6);
    assert!(!alt_top);
    assert!((tier - 2.0).abs() < 1e-6);
}

#[test]
fn equipped_artifact_info_returns_no_values_when_unequipped() {
    let env = WowLuaEnv::new().expect("env");
    let nil: bool = env
        .eval("return C_ArtifactUI.GetEquippedArtifactInfo() == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn is_equipped_artifact_maxed_reads_flag() {
    let env = WowLuaEnv::new().expect("env");
    let none_default: bool = env
        .eval("return C_ArtifactUI.IsEquippedArtifactMaxed()")
        .unwrap();
    assert!(!none_default);

    let mut artifact = sample_artifact();
    artifact.maxed = true;
    env.state().borrow_mut().equipped_artifact = Some(artifact);
    let maxed: bool = env
        .eval("return C_ArtifactUI.IsEquippedArtifactMaxed()")
        .unwrap();
    assert!(maxed);
}

#[test]
fn is_equipped_artifact_disabled_reads_flag() {
    let env = WowLuaEnv::new().expect("env");
    let none_default: bool = env
        .eval("return C_ArtifactUI.IsEquippedArtifactDisabled()")
        .unwrap();
    assert!(!none_default);

    let mut artifact = sample_artifact();
    artifact.disabled = true;
    env.state().borrow_mut().equipped_artifact = Some(artifact);
    let disabled: bool = env
        .eval("return C_ArtifactUI.IsEquippedArtifactDisabled()")
        .unwrap();
    assert!(disabled);
}

#[test]
fn get_cost_for_point_at_rank_returns_zero_when_unset() {
    let env = WowLuaEnv::new().expect("env");
    let cost: f64 = env
        .eval("return C_ArtifactUI.GetCostForPointAtRank(5, 1)")
        .unwrap();
    assert!(cost.abs() < 1e-6);
}

#[test]
fn get_cost_for_point_at_rank_reads_state_table() {
    let env = WowLuaEnv::new().expect("env");
    {
        let mut state = env.state().borrow_mut();
        state.artifact_point_costs.insert((5, 1), 1_000);
        state.artifact_point_costs.insert((5, 2), 5_000);
    }
    let tier_one: f64 = env
        .eval("return C_ArtifactUI.GetCostForPointAtRank(5, 1)")
        .unwrap();
    let tier_two: f64 = env
        .eval("return C_ArtifactUI.GetCostForPointAtRank(5, 2)")
        .unwrap();
    let missing_rank: f64 = env
        .eval("return C_ArtifactUI.GetCostForPointAtRank(6, 2)")
        .unwrap();
    assert!((tier_one - 1_000.0).abs() < 1e-6);
    assert!((tier_two - 5_000.0).abs() < 1e-6);
    assert!(missing_rank.abs() < 1e-6);
}

#[test]
fn xp_reward_target_info_is_nil_when_no_artifact_equipped() {
    let env = WowLuaEnv::new().expect("env");
    let nil: bool = env
        .eval("return C_ArtifactUI.GetArtifactXPRewardTargetInfo(1) == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn xp_reward_target_info_returns_name_and_icon_when_category_matches() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().equipped_artifact = Some(sample_artifact());
    env.exec("name, icon = C_ArtifactUI.GetArtifactXPRewardTargetInfo(1)")
        .unwrap();
    let name: String = env.eval("return name").unwrap();
    let icon: String = env.eval("return icon").unwrap();
    assert_eq!(name, "Ashbringer");
    assert!(icon.contains("artifactashbringer"));
}

#[test]
fn xp_reward_target_info_is_nil_when_category_mismatches() {
    let env = WowLuaEnv::new().expect("env");
    env.state().borrow_mut().equipped_artifact = Some(sample_artifact());
    let nil: bool = env
        .eval("return C_ArtifactUI.GetArtifactXPRewardTargetInfo(99) == nil")
        .unwrap();
    assert!(nil);
}

#[test]
fn xp_reward_target_info_uses_state_category_value() {
    let env = WowLuaEnv::new().expect("env");
    let mut artifact = sample_artifact();
    artifact.category = 7;
    env.state().borrow_mut().equipped_artifact = Some(artifact);
    let nil_for_one: bool = env
        .eval("return C_ArtifactUI.GetArtifactXPRewardTargetInfo(1) == nil")
        .unwrap();
    let name_for_seven: String = env
        .eval("return (C_ArtifactUI.GetArtifactXPRewardTargetInfo(7))")
        .unwrap();
    assert!(nil_for_one);
    assert_eq!(name_for_seven, "Ashbringer");
}

#[test]
fn artifact_bar_helper_consumes_costs() {
    let env = WowLuaEnv::new().expect("env");
    {
        let mut state = env.state().borrow_mut();
        state.equipped_artifact = Some(sample_artifact());
        state.artifact_point_costs.insert((7, 2), 3_000);
        state.artifact_point_costs.insert((8, 2), 6_000);
        state.artifact_point_costs.insert((9, 2), 12_000);
    }
    env.exec(
        r#"
        function ArtifactBarGetNumArtifactTraitsPurchasableFromXP(pointsSpent, artifactXP, artifactTier)
            local numPoints = 0
            local xpForNextPoint = C_ArtifactUI.GetCostForPointAtRank(pointsSpent, artifactTier)
            while artifactXP >= xpForNextPoint and xpForNextPoint > 0 do
                artifactXP = artifactXP - xpForNextPoint
                pointsSpent = pointsSpent + 1
                numPoints = numPoints + 1
                xpForNextPoint = C_ArtifactUI.GetCostForPointAtRank(pointsSpent, artifactTier)
            end
            return numPoints, artifactXP, xpForNextPoint
        end
        local _, _, _, _, totalXP, points, _, _, _, _, _, _, tier = C_ArtifactUI.GetEquippedArtifactInfo()
        np, leftover, nextCost = ArtifactBarGetNumArtifactTraitsPurchasableFromXP(points, totalXP, tier)
    "#,
    )
    .unwrap();
    let np: f64 = env.eval("return np").unwrap();
    let leftover: f64 = env.eval("return leftover").unwrap();
    let next_cost: f64 = env.eval("return nextCost").unwrap();
    assert!((np - 2.0).abs() < 1e-6);
    assert!((leftover - 3_500.0).abs() < 1e-6);
    assert!((next_cost - 12_000.0).abs() < 1e-6);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_status_tracking_manager_uses_equipped_artifact_record() {
    let env = WowLuaEnv::new().expect("env");
    crate::common::load_game_startup_inventory(&env);
    env.sync_addon_names_to_lua();
    env.apply_post_load_workarounds();
    let eligible = || {
        env.eval::<bool>(
            "return StatusTrackingManagerMixin:CanShowBar(StatusTrackingBarInfo.BarsEnum.Artifact)",
        )
        .unwrap()
    };
    assert!(!eligible());
    env.state().borrow_mut().equipped_artifact = Some(sample_artifact());
    assert!(eligible(), "equipped, enabled artifact must be eligible");
    env.state()
        .borrow_mut()
        .equipped_artifact
        .as_mut()
        .unwrap()
        .maxed = true;
    assert!(!eligible(), "maximum-level artifact must not be eligible");
    env.state().borrow_mut().equipped_artifact = None;
    assert!(!eligible());
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_equipped_art_metadata_drives_original_toast(env: &WowLuaEnv) {
    env.exec(r#"A_Admin.SetArtifactObservations([[{"equippedArt":{"128910":{"textureKit":"first","titleName":"First toast",
        "titleColor":{"r":1,"g":0,"b":0},"barConnectedColor":{"r":1,"g":0,"b":0},"barDisconnectedColor":{"r":0,"g":0,"b":0},"uiModelSceneId":0,"spellVisualKitId":0},
        "128911":{"textureKit":"second","titleName":"Second toast","titleColor":{"r":0,"g":1,"b":0},"barConnectedColor":{"r":0,"g":1,"b":0},"barDisconnectedColor":{"r":0,"g":0,"b":0},"uiModelSceneId":0,"spellVisualKitId":0}}}]])"#).unwrap();
    env.state().borrow_mut().artifact_point_costs.insert((7, 2), 100);
    for (id, expected) in [(128910, "First toast"), (128911, "Second toast")] {
        let mut artifact = sample_artifact();
        artifact.item_id = id;
        artifact.total_xp = 0;
        env.state().borrow_mut().equipped_artifact = Some(artifact);
        env.exec("ArtifactLevelUpToast:EvaluateTrigger()").unwrap();
        env.state().borrow_mut().equipped_artifact.as_mut().unwrap().total_xp = 100;
        env.exec("ArtifactLevelUpToast:EvaluateTrigger()").unwrap();
        let title: String = env.eval("return ArtifactLevelUpToast.ArtifactName:GetText()").unwrap();
        assert_eq!(title, expected);
        env.exec("ArtifactLevelUpToast:StopBanner(); TopBannerManager_BannerFinished()").unwrap();
    }
}
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_respec_cost_selects_original_prompt(env: &WowLuaEnv) {
    env.exec(r#"assert(C_AddOns.LoadAddOn('Blizzard_ArtifactUI')); A_Admin.SetArtifactObservations([[{"respecCosts":{"128910":12,"128911":42}}]])"#).unwrap();
    for (item_id, cost, dialog) in [(128910, 12, "CONFIRM_ARTIFACT_RESPEC"), (128911, 42, "NOT_ENOUGH_POWER_ARTIFACT_RESPEC")] {
        seed_respec_view(env, item_id);
        env.exec("GameEvent.HandleArtifactRespecPrompt()").unwrap();
        let (actual_cost, shown): (i64, bool) = env.eval(&format!(
            "return C_ArtifactUI.GetRespecCost(), StaticPopup_FindVisible('{dialog}') ~= nil"
        )).unwrap();
        assert_eq!(actual_cost, cost, "viewed artifact must survive panel opening");
        assert!(shown, "{dialog}");
        env.exec(&format!("StaticPopup_Hide('{dialog}')")).unwrap();
    }
}
}

#[cfg(feature = "client-retail")]
fn seed_respec_view(env: &WowLuaEnv, item_id: i32) {
    let mut artifact = sample_artifact();
    artifact.item_id = item_id;
    let mut sim = env.state().borrow_mut();
    sim.viewed_artifact.info = Some(artifact);
    sim.viewed_artifact.points_remaining = 20;
    sim.viewed_artifact.is_at_forge = true;
    sim.viewed_artifact.respec_npc_active = true;
    sim.viewed_artifact.total_purchased_ranks = 7;
}

#[cfg(feature = "client-wowforever")]
#[test]
fn supplied_artifact_observations_are_registered_in_forever() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, slot in ipairs({16, 17}) do
            A_Admin.SetArtifactObservations(([[{"remixSlots":[%d]}]]):format(slot))
            assert(C_RemixArtifactUI.ItemInSlotIsRemixArtifact(slot))
            assert(not C_RemixArtifactUI.ItemInSlotIsRemixArtifact(33-slot))
        end
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_remix_artifact_drives_original_panel_and_hide(env: &WowLuaEnv) {
    env.exec(REMIX_PANEL_LUA).unwrap();
}
}

#[cfg(feature = "client-retail")]
const REMIX_PANEL_LUA: &str = r#"
        assert(C_AddOns.LoadAddOn("Blizzard_RemixArtifactUI"))
        local frame = RemixArtifactFrame
        local observedTree
        EventRegistry:RegisterCallback("RemixArtifactFrame.SetTreeID", function(_, tree) observedTree = tree end, {})
        for i, fixture in ipairs({
            {128910, 124, 501, 128911, 601, true, "First artifact", "artifact-ashbringer"},
            {128911, 125, 502, nil, nil, false, "Second artifact", "artifact-dreadblades"},
        }) do
            local item, tree, camera, alt, altCamera, altOnTop, title, kit = unpack(fixture, 1, 8)
            local optional = alt and tostring(alt) or "null"
            local cameraField = altCamera and tostring(altCamera) or "null"
            A_Admin.SetArtifactObservations(([[{"currentRemix":{"item":{"itemId":%d,"altItemId":%s,
                "artifactAppearanceId":%d,"appearanceModId":0,"altOnTop":%s},"treeId":%d,"specIndex":%d,
                "art":{"titleName":"%s","textureKit":"%s","uiModelSceneID":0,"spellVisualKitID":0}},
                "remixSlots":[16],"remixAppearances":{"%d":{"uiCameraId":%d,"altHandUiCameraId":%s}}}]]):format(
                item,optional,i,tostring(altOnTop),tree,i,title,kit,i,camera,cameraField))
            frame:UpdateTraitTree()
            assert(frame.attachedItemID == item and observedTree == tree)
            frame:RefreshTitle(); frame:RefreshBackground(); frame:RefreshBackgroundModel()
            assert(frame.Header.Title:GetText() == title and frame.textureKit == kit)
            assert(frame.Model.uiCameraID == camera and frame.AltModel:IsShown() == (alt ~= nil))
            assert(frame.Model:GetFrameLevel() == (altOnTop and 500 or 505))
            if alt then assert(frame.AltModel.uiCameraID == altCamera and frame.AltModel:GetFrameLevel() == 505) end
            frame:OnHide()
            assert(C_RemixArtifactUI.GetCurrArtifactItemID() == nil and C_RemixArtifactUI.GetCurrTraitTreeID() == nil)
            assert(select('#', C_RemixArtifactUI.GetArtifactItemInfo()) == 0 and C_RemixArtifactUI.ItemInSlotIsRemixArtifact(16))
        end
    "#;

#[cfg(feature = "client-retail")]
prefork_full_ui_case! {
fn supplied_remix_slots_and_specs_drive_original_tutorial(env: &WowLuaEnv) {
    env.exec(r#"
        assert(C_AddOns.LoadAddOn("Blizzard_RemixArtifactTutorialUI"))
        local tutorial = RemixArtifactTutorialControllerFrame
        for i, slot in ipairs({16, 17}) do
            A_Admin.SetArtifactObservations(([[{"currentRemix":{"item":{"itemId":128910,"artifactAppearanceId":1,
                "appearanceModId":0,"altOnTop":false},"treeId":123,"specIndex":%d,
                "art":{"titleName":"Artifact","textureKit":"artifact-ashbringer","uiModelSceneID":0,"spellVisualKitID":0}},
                "remixAppearances":{"1":{"uiCameraId":501}},"remixSlots":[%d]}]]):format(i, slot))
            SetCVarBitfield("closedRemixArtifactTutorialFrames", i, true)
            assert(not tutorial:ShouldShowTutorial())
            tutorial:UpdateArtifactSlot(slot)
            assert(tutorial.currEquippedArtifactSlotID == slot)
            SetCVarBitfield("closedRemixArtifactTutorialFrames", i, false)
            assert(tutorial:ShouldShowTutorial())
            A_Admin.SetArtifactObservations("{}")
            tutorial:UpdateArtifactSlot(slot)
            assert(tutorial.currEquippedArtifactSlotID == nil and not tutorial:ShouldShowTutorial())
        end
    "#).unwrap();
}
}

#[cfg(feature = "client-retail")]
fn equipped_relic_fixture() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let mut sim = env.state().borrow_mut();
    sim.equipped_artifact = Some(sample_artifact());
    sim.equipped_relic_slots
        .extend([((128910, 70001, 1), true), ((128910, 70002, 2), false)]);
    drop(sim);
    env
}

#[cfg(feature = "client-retail")]
#[test]
fn relic_can_apply_depends_on_unlock_policy() {
    let env = equipped_relic_fixture();
    env.exec(
        r#"
        assert(C_ArtifactUI.CanApplyArtifactRelic(70001, true))
        assert(not C_ArtifactUI.CanApplyArtifactRelic(70002, true))
        assert(C_ArtifactUI.CanApplyArtifactRelic(70002, false))
        assert(not C_ArtifactUI.CanApplyArtifactRelic(70003, false))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn relic_can_apply_to_equipped_slot_checks_both_keys() {
    let env = equipped_relic_fixture();
    env.exec(
        r#"
        assert(C_ArtifactUI.CanApplyRelicItemIDToEquippedArtifactSlot(70001, 1))
        assert(not C_ArtifactUI.CanApplyRelicItemIDToEquippedArtifactSlot(70001, 2))
        assert(not C_ArtifactUI.CanApplyRelicItemIDToEquippedArtifactSlot(70002, 2))
    "#,
    )
    .unwrap();
}
