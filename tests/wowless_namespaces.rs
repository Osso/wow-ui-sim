#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn unavailable_match_returns_one_empty_table() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local get = C_EndOfMatchUI.GetEndOfMatchDetails
        assert(select('#', get()) == 1)
        assert(next(get()) == nil)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn token_sale_only_submits_item_guids() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(select('#', C_WowTokenUI.StartTokenSell('Player-1-100')) == 0)")
        .unwrap();
    assert!(env.state().borrow().wow_token.sale_request.is_none());
    env.exec("C_WowTokenUI.StartTokenSell('Item-0-2-122270')")
        .unwrap();
    assert_eq!(
        env.state().borrow().wow_token.sale_request.as_deref(),
        Some("Item-0-2-122270")
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_event_namespaces_and_survey_dialog_methods_are_published() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(next(C_TalkingHead) == nil and next(C_Trophy) == nil)
        assert(type(C_WowSurvey.OpenSurvey) == 'function')
        assert(type(C_WowSurvey.TriggerSurveyServe) == 'function')
        assert(type(C_ExpansionTrial.OnTrialLevelUpDialogClicked) == 'function')
        assert(type(C_ExpansionTrial.OnTrialLevelUpDialogShown) == 'function')
    "#,
    )
    .unwrap();
}

/// Clean-room answer 516.
#[test]
fn levels_are_squished_with_the_client_table() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local player, follower = C_LevelSquish.ConvertPlayerLevel, C_LevelSquish.ConvertFollowerLevel
        for level, expected in pairs({ [-5] = 0, [1] = 1, [60] = 25, [110] = 45, [120] = 50, [500] = 50 }) do
            assert(player(level) == expected, level)
        end
        assert(not pcall(player) and not pcall(follower, 100))
        assert(follower(100, 100) == 40 and follower(95, 100) == 35)
        assert(follower(1, 100) == 30, "ten levels below the maximum at most")
        assert(follower(103, 100) == 43, "no cap at the maximum")
        assert(follower(500, 500) == 430, "only the maximum is clamped")
    "#,
    )
    .unwrap();
}

/// Clean-room answer 516.
#[test]
fn a_hidden_ui_system_is_not_visible_until_it_is_shown_again() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local navigation = Enum.UISystemType.InGameNavigation
        local isVisible = C_SystemVisibilityManager.IsSystemVisible
        local events, atEvent = 0, nil
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("SYSTEM_VISIBILITY_CHANGED")
        frame:SetScript("OnEvent", function(_, _, ...)
            assert(select("#", ...) == 0)
            events, atEvent = events + 1, isVisible(navigation)
        end)
        assert(isVisible(navigation) == true and events == 0)
        A_Admin.SetSystemVisible(navigation, false)
        assert(isVisible(navigation) == false and events == 1 and atEvent == false)
        A_Admin.SetSystemVisible(navigation, true)
        assert(isVisible(navigation) == true and events == 2 and atEvent == true)
        assert(not pcall(isVisible) and not pcall(isVisible, 1))
    "##,
    )
    .unwrap();
}

/// Clean-room answer 516.
#[test]
fn services_without_data_give_the_client_results() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local function count(...) return select("#", ...) end
        assert(count(C_InterfaceFileManifest.GetInterfaceArtFiles()) == 0)
        for _, submit in ipairs({ C_UserFeedback.SubmitBug, C_UserFeedback.SubmitSuggestion }) do
            assert(submit("") == false and submit("text") == false and not pcall(submit))
        end
        local filled
        for slot = 1, C_Container.GetContainerNumSlots(0) do
            if C_Container.GetContainerItemID(0, slot) then
                filled = { bagID = 0, slotIndex = slot }
                break
            end
        end
        assert(filled, "the backpack has an item")
        local canUse = C_QuestItemUse.CanUseQuestItemOnObject
        assert(canUse(filled, "player") == false and canUse(filled, "target", false) == false)
        for _, wrong in ipairs({ { bagID = 0, slotIndex = 999 }, {}, 5 }) do
            local ok, message = pcall(canUse, wrong, "player")
            assert(not ok and message:find("bad argument #1", 1, true), message)
        end
        assert(not pcall(canUse, filled))
    "##,
    )
    .unwrap();
}
