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
    env.exec(
        r#"
        assert(C_Trophy.MonumentGetCount() == 1 and C_Trophy.MonumentGetSelectedTrophyID() == nil)
        assert(C_Trophy.MonumentGetTrophyInfoByIndex(1) == 7)
        C_Trophy.MonumentChangeAppearanceToTrophyID(7)
        C_Trophy.MonumentSaveSelection(7)
        assert(C_Trophy.MonumentGetSelectedTrophyID() == 7)
        "#,
    )
    .unwrap();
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
