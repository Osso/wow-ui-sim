//! The state of the talking head, monument, obliterum, Trading Post, dungeon score and photo
//! panels, which Forever shares with Retail (docs/specs/talking-head-state.md,
//! docs/specs/perks-program-supplied-state.md, docs/specs/wowless-pass-w9-w10.md).
#![cfg(feature = "client-wowforever")]

use wow_ui_sim::c_api::c_talking_head::TalkingHeadLine;
use wow_ui_sim::c_api::c_trophy::{MATCH_CONDITION_SUCCESS, MonumentTrophy};
use wow_ui_sim::lua_api::WowLuaEnv;

fn check(lua: &str) {
    WowLuaEnv::new().unwrap().exec(lua).unwrap();
}

#[test]
fn the_talking_head_gives_the_supplied_line() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(select('#', C_TalkingHead.GetCurrentLineInfo()) == 0)")
        .unwrap();
    env.state().borrow_mut().talking_head.current_line = Some(TalkingHeadLine {
        display_info: 123.0,
        camera_id: 456.0,
        voiceover: None,
        duration: 2.5,
        line_number: 1.0,
        number_of_lines: 2.0,
        name: "Speaker".into(),
        text: "Hello.".into(),
        is_new: true,
        texture_kit: None,
        animation: Default::default(),
    });
    env.exec(
        r#"
        local display, _, _, duration, line, count, name, text = C_TalkingHead.GetCurrentLineInfo()
        assert(display == 123 and duration == 2.5 and line == 1 and count == 2)
        assert(name == "Speaker" and text == "Hello.")
        C_TalkingHead.IgnoreCurrentTalkingHead()
        assert(C_TalkingHead.IsCurrentTalkingHeadIgnored() == true)
        C_TalkingHead.SetConversationsDeferred(true)
        assert(C_TalkingHead.GetConversationsDeferred() == true)
        "#,
    )
    .unwrap();
}

#[test]
fn the_monument_keeps_the_saved_trophy() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(C_Trophy.MonumentGetCount() == 0)")
        .unwrap();
    env.state()
        .borrow_mut()
        .monument
        .trophies
        .push(MonumentTrophy {
            id: 7,
            name: Some("Statue".into()),
            lock_code: MATCH_CONDITION_SUCCESS,
            lock_reason: 0,
        });
    // `Enum.PlayerInteractionType.Trophy`.
    env.state()
        .borrow_mut()
        .active_player_interactions
        .insert(36);
    env.exec(
        r#"
        assert(C_Trophy.MonumentGetCount() == 1 and C_Trophy.MonumentGetSelectedTrophyID() == nil)
        assert(C_Trophy.MonumentGetTrophyInfoByIndex(1) == 7)
        C_Trophy.MonumentChangeAppearanceToTrophyID(7)
        C_Trophy.MonumentSaveSelection(7)
        assert(C_Trophy.MonumentGetSelectedTrophyID() == 7)
        local hidden
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("PLAYER_INTERACTION_MANAGER_FRAME_HIDE")
        frame:SetScript("OnEvent", function(_, _, kind) hidden = hidden or kind end)
        assert(C_PlayerInteractionManager.IsInteractingWithNpcOfType(Enum.PlayerInteractionType.Trophy))
        C_Trophy.MonumentCloseMonumentUI()
        assert(hidden == Enum.PlayerInteractionType.Trophy)
        "#,
    )
    .unwrap();
}

#[test]
fn the_obliterum_forge_takes_only_an_eligible_item() {
    check(
        r##"
        local count = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("OBLITERUM_FORGE_PENDING_ITEM_CHANGED")
        frame:SetScript("OnEvent", function() count = count + 1 end)
        local drop, pending = C_TradeSkillUI.DropPendingObliterateItemFromCursor, C_TradeSkillUI.GetPendingObliterateItemID
        local function locked() return C_Container.GetContainerItemInfo(0, 5).isLocked end
        assert(C_TradeSkillUI.GetObliterateSpellID() == 193024)
        A_Admin.AddBagItem(0, 5, 6948, 1)
        C_Container.PickupContainerItem(0, 5)
        assert(drop() == false and CursorHasItem() and pending() == nil and count == 0)
        assert(C_TradeSkillUI.CanObliterateCursorItem() == false)
        A_Admin.SetObliterateItemEligible(6948, true)
        assert(C_TradeSkillUI.CanObliterateCursorItem() == true and pending() == nil and count == 0)
        assert(drop() == true and not CursorHasItem() and pending() == 6948 and count == 1)
        assert(locked(), "the pending item is locked")
        assert(drop() == true and pending() == nil and count == 2, "an empty cursor resets the item")
        assert(not locked() and drop() == true and count == 2)
        A_Admin.SetPlayerPresent(false)
        assert(select("#", drop()) == 0)
        "##,
    );
}

#[test]
fn the_obliterum_forge_clears_its_item() {
    check(
        r#"
        A_Admin.SetPendingObliterateItem(1001, "link")
        assert(C_TradeSkillUI.GetPendingObliterateItemID() == 1001)
        assert(C_TradeSkillUI.GetPendingObliterateItemLink() == "link")
        C_TradeSkillUI.ClearPendingObliterateItem()
        assert(C_TradeSkillUI.GetPendingObliterateItemID() == nil)
        "#,
    );
}

#[test]
fn the_trading_post_holds_one_catalog_item() {
    check(
        r#"
        A_Admin.SetPerksProgramVendorItems('[{"perksVendorItemID":101,"perksVendorCategoryID":1}]')
        C_PerksProgram.PickupPerksVendorItem(999)
        assert(C_PerksProgram.GetDraggedPerksVendorItem() == 0)
        C_PerksProgram.PickupPerksVendorItem(101)
        assert(C_PerksProgram.GetDraggedPerksVendorItem() == 101)
        C_PerksProgram.ResetHeldItemDragAndDrop()
        assert(C_PerksProgram.GetDraggedPerksVendorItem() == 0)
        assert(C_PerksProgram.IsFrozenPerksVendorItem(101) == false)
        A_Admin.SetPerksProgramFrozenItem(101)
        assert(C_PerksProgram.IsFrozenPerksVendorItem(101) == true)
        "#,
    );
}

#[test]
fn a_score_without_color_steps_has_no_color() {
    check(
        r#"
        for _, name in ipairs({ "GetSpecificDungeonOverallScoreRarityColor",
            "GetSpecificDungeonScoreRarityColor", "GetKeystoneLevelRarityColor" }) do
            assert(C_ChallengeMode[name](10) == nil and not pcall(C_ChallengeMode[name]))
        end
        "#,
    );
}

#[test]
fn photo_requests_leave_the_account_link_as_it_is() {
    check(
        r#"
        C_PhotoSharing.BeginAuthorizationFlow()
        C_PhotoSharing.TakePhoto()
        assert(C_PhotoSharing.IsAuthorized() == false and C_PhotoSharing.GetPhotoSharingAuthURL() == "")
        "#,
    );
}

#[test]
fn the_island_queue_keeps_only_supplied_difficulties() {
    check(
        r#"
        A_Admin.SetIslandsQueueScenario(3, nil, '[{"difficultyId":1,"previewRewardQuestId":54321}]', nil)
        C_IslandsQueue.QueueForIsland(1)
        C_IslandsQueue.QueueForIsland(9)
        local requests = A_Admin.GetIslandQueueRequests()
        assert(#requests == 1 and requests[1] == 1)
        "#,
    );
}

#[test]
fn the_avatar_list_has_the_supplied_avatars_of_the_club_type() {
    check(
        r#"
        assert(C_Club.GetAvatarIdList(Enum.ClubType.Character) == nil)
        A_Admin.SetClubAvatar(Enum.ClubType.Character, 12, 134400)
        A_Admin.SetClubAvatar(Enum.ClubType.Character, 5, 134400)
        local ids = C_Club.GetAvatarIdList(Enum.ClubType.Character)
        assert(#ids == 2 and ids[1] == 5 and ids[2] == 12)
        assert(C_Club.GetAvatarIdList(Enum.ClubType.BattleNet) == nil)
        "#,
    );
}

/// The account flag starts one notice, and only for keys that are not the legacy pair.
#[test]
fn the_turn_strafe_update_gives_one_notice() {
    check(
        r#"
        local notices = 0
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("NOTIFY_TURN_STRAFE_CHANGE")
        listener:SetScript("OnEvent", function() notices = notices + 1 end)
        C_KeyBindings.SetTurnStrafeStyle(Enum.TurnStrafeStyle.Modern)
        assert(C_CVar.GetCVarBool("accountNeedsTurnStrafeDialog"))
        C_KeyBindings.UpdateTurnStrafeBindingsForCharacter()
        C_KeyBindings.UpdateTurnStrafeBindingsForCharacter()
        assert(notices == 1, notices)
        assert(not C_CVar.GetCVarBool("accountNeedsTurnStrafeDialog"))
        "#,
    );
}

#[test]
fn the_caster_name_options_get_their_defaults() {
    check(
        r#"
        local process = C_AuraContainerUtil.ProcessCustomAuraButtonCasterNameOptions
        local options = process({ showRealmName = true })
        assert(options.showRealmName == true and options.useClassColors == false)
        assert(not pcall(process, 5))
        "#,
    );
}

#[test]
fn the_inspected_player_has_the_supplied_appearances() {
    check(
        r#"
        local read = C_TransmogCollection.GetInspectItemTransmogInfoList
        assert(read() == nil)
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyMember(1, "Jaina", 8, 18)
        A_Admin.SetInspectTransmog(UnitGUID("party1"),
            {{appearanceID = 100, secondaryAppearanceID = 0, illusionID = 7}})
        NotifyInspect("party1")
        local list = read()
        assert(#list == 1 and list[1].appearanceID == 100 and list[1].illusionID == 7)
        "#,
    );
}

#[test]
fn a_reset_by_currency_keeps_the_ranks_of_other_currencies() {
    check(
        r#"
        local config = C_ClassTalents.GetActiveConfigID()
        local tree = C_Traits.GetConfigInfo(config).treeIDs[1]
        local node
        for _, id in ipairs(C_Traits.GetTreeNodes(tree)) do
            local info = C_Traits.GetNodeInfo(config, id)
            if info.isVisible and info.ranksPurchased == 0 and C_Traits.GetNodeCost(config, id)[1] then
                node = id
                break
            end
        end
        assert(node, "no visible node without ranks")
        local currency = C_Traits.GetNodeCost(config, node)[1].ID
        local function ranks() return C_Traits.GetNodeInfo(config, node).ranksPurchased end
        A_Admin.SetTalentRank(node, 1)
        assert(C_Traits.ResetTreeByCurrency(config, tree, currency + 100000) and ranks() == 1)
        assert(C_Traits.ResetTreeByCurrency(config, tree, currency) and ranks() == 0)
        assert(C_Traits.ResetTreeByCurrency(config, tree + 100000, currency) == false)
        "#,
    );
}

#[test]
fn a_collected_pet_shows_its_count_and_release_permission() {
    let env = WowLuaEnv::new().unwrap();
    let (guid, species) = {
        let mut sim = env.state().borrow_mut();
        let pets = &mut sim.world.pets;
        let species = pets[0].species_id;
        for pet in pets.iter_mut() {
            pet.is_collected = false;
            pet.is_favorite = false;
        }
        pets[0].is_collected = true;
        (pets[0].pet_id.clone(), species)
    };
    env.exec(&format!(
        r#"
        local guid, species = "{guid}", {species}
        assert(C_PetJournal.GetOwnedBattlePetString(species) == nil)
        A_Admin.SetPetSpeciesLimit(species, 3)
        assert(C_PetJournal.GetOwnedBattlePetString(species) == ITEM_PET_KNOWN:format(1, 3))
        assert(C_PetJournal.PetCanBeReleased(guid) == false)
        A_Admin.SetPetReleaseAllowed(guid, true)
        assert(C_PetJournal.PetCanBeReleased(guid) == true)
        assert(C_PetJournal.GetSummonRandomFavoritePetGUID() == nil)
        "#
    ))
    .unwrap();
    env.state().borrow_mut().world.pets[0].is_favorite = true;
    let favorite: String = env
        .eval("return C_PetJournal.GetSummonRandomFavoritePetGUID()")
        .unwrap();
    assert_eq!(favorite, guid);
}

#[test]
fn the_war_game_list_has_the_battlegrounds_of_the_level() {
    let env = WowLuaEnv::new().unwrap();
    env.state().borrow_mut().player.level = 25;
    env.exec(
        r#"
        assert(GetNumWarGameTypes() == 0)
        UpdateWarGamesList()
        assert(GetNumWarGameTypes() == 3)
        assert(GetWarGameTypeInfo(1) == "header")
        local name, kind, _, id = GetWarGameTypeInfo(2)
        assert(name == "Warsong Gulch" and kind == 3 and id == 2)
        assert(select(4, GetWarGameTypeInfo(3)) == 3)
        SetSelectedWarGameType(3)
        assert(GetSelectedWarGameType() == 3)
        CollapseWarGameHeader(1)
        assert(GetNumWarGameTypes() == 1 and GetSelectedWarGameType() == 0)
        ExpandWarGameHeader(1)
        assert(GetSelectedWarGameType() == 3)
        "#,
    )
    .unwrap();
}
