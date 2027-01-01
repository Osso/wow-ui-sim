//! The chat tab menu, Open All mail and the rated PvP rewards at the original
//! windows of Mists, Era and Anniversary.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

fn assert_no_lua_errors(env: &WowLuaEnv) {
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

/// Right-clicks the tab of the default chat window and reads the New Window row.
const NEW_WINDOW_ROW: &str = r#"
    function newWindowRow()
        Menu.GetManager():CloseMenus()
        ChatFrame1Tab:Click('RightButton')
        for _, row in ipairs({Menu.GetManager():GetOpenMenu():GetChildren()}) do
            if row.fontString and row.fontString:GetText() == NEW_CHAT_WINDOW then return row end
        end
        error('the tab menu has no New Window row')
    end
"#;

#[test]
fn the_default_chat_tab_menu_opens_a_new_window() {
    let env = classic_env();
    env.exec(NEW_WINDOW_ROW).unwrap();
    env.exec(
        r#"
        assert(C_ChatInfo.GetNumReservedChatWindows() == 0)
        assert(newWindowRow():IsEnabled(), 'a free window can open')
        newWindowRow():Click()
        assert(StaticPopup_FindVisible('NAME_CHAT'), 'the client asks for the name')
        StaticPopup_Hide('NAME_CHAT')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn reserved_chat_windows_disable_the_new_window_row() {
    let env = classic_env();
    env.exec(NEW_WINDOW_ROW).unwrap();
    let max: u32 = env
        .eval("return Constants.ChatFrameConstants.MaxChatWindows")
        .unwrap();
    env.state().borrow_mut().chat_reserved_windows = max;
    env.exec(
        r#"
        assert(FCF_IsChatWindowIndexReserved(Constants.ChatFrameConstants.MaxChatWindows))
        assert(not newWindowRow():IsEnabled(), 'every window is reserved')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// The original edit box sends the emote, and the original frame changes the icon words.
#[test]
fn an_emote_and_an_icon_word_reach_the_chat_window() {
    let env = classic_env();
    env.exec(
        r#"
        local function lastLine() return (ChatFrame1:GetMessageInfo(ChatFrame1:GetNumMessages())) end
        for command, line in pairs({
            ['/wave'] = 'You wave.', ['/dance'] = 'You burst into dance.',
            ['/cheer Vela'] = 'You cheer at Vela.',
        }) do
            ChatFrameUtil.OpenChat(command, ChatFrame1)
            local edit = assert(ChatFrameUtil.GetActiveWindow())
            edit:SetText(command)
            edit:GetScript('OnEnterPressed')(edit)
            assert(lastLine():find(line, 1, true), lastLine())
        end
        A_Admin.FireEvent('CHAT_MSG_SAY', '{star} first', 'Someone', '', '', '', '', 0, 0, '', 0, 1)
        assert(lastLine():find('UI-RaidTargetingIcon_1:0|t first', 1, true), lastLine())
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn open_all_mail_takes_the_money_and_items_of_two_letters() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.SetManualClock(100)
        A_Admin.ClearBags(); A_Admin.SetMoney(100000); A_Admin.ClearInbox()
        A_Admin.AddMail('First Sender', 'Supplies', 'Body', 12345, {{item_id=2840, count=8}}, 12)
        A_Admin.AddMail('Second Sender', 'More supplies', 'Body', 400, {{item_id=2840, count=3}}, 12)
        A_Admin.OpenMailbox(); A_Admin.AdvanceTime(.6)
        assert(OpenAllMail:IsVisible() and OpenAllMail:IsEnabled())
        local sawPending = false
        OpenAllMail:HookScript('OnEvent', function(_, event)
            if event == 'MAIL_INBOX_UPDATE' and C_Mail.IsCommandPending() then sawPending = true end
        end)
        OpenAllMail:Click()
        assert(not OpenAllMail:IsEnabled())
        for _ = 1, 8 do A_Admin.AdvanceTime(1) end
        assert(GetMoney() == 112745, GetMoney())
        assert(C_Item.GetItemCount(2840) == 11, C_Item.GetItemCount(2840))
        assert(OpenAllMail:IsEnabled() and OpenAllMail:GetText() == OPEN_ALL_MAIL_BUTTON)
        assert(sawPending and C_Mail.IsCommandPending() == false)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// Conquest points are currency 390.
const RATED_OFFERS: &str = r#"
    A_Admin.SetRatedPvpRewards([[{
        "arena": {"2": {"reward": {"honor": 19, "experience": 7,
            "currencies": [{"id": 390, "quantity": 18000}]}}},
        "ratedBg": {"reward": {"honor": 95, "currencies": [{"id": 390, "quantity": 40000}]}}
    }]])
"#;

#[test]
fn rated_rewards_follow_the_offers_of_the_host() {
    let env = classic_env();
    env.exec(
        r#"
        local honor, experience, items, currencies, shortage = C_PvP.GetRatedBGRewards()
        assert(honor == 0 and experience == 0 and shortage == nil)
        assert(select('#', C_PvP.GetArenaRewards(2)) == 0, 'no offer for this team size')
        "#,
    )
    .unwrap();
    env.exec(RATED_OFFERS).unwrap();
    env.exec(
        r#"
        local honor, experience, _, currencies = C_PvP.GetArenaRewards(2)
        assert(honor == 19 and experience == 7)
        assert(currencies[1].id == 390 and currencies[1].quantity == 18000)
        assert(select('#', C_PvP.GetArenaRewards(3)) == 0)
        assert(C_PvP.GetRatedBGRewards() == 95)
        "#,
    )
    .unwrap();
}

/// Mists, Era and Anniversary have a win and a loss query for the random and the holiday battleground.
#[test]
fn each_battleground_reward_query_gives_its_own_five_values() {
    let env = classic_env();
    let queries = [
        "GetRandomBGRewards",
        "GetRandomBGLossRewards",
        "GetHolidayBGRewards",
        "GetHolidayBGLossRewards",
    ];
    for query in queries {
        env.exec(&format!(
            r#"
            local count = select('#', C_PvP.{query}())
            local honor, experience, items, currencies, shortage = C_PvP.{query}()
            assert(count == 5 and honor == 0 and experience == 0, "{query}")
            assert(items == nil and currencies == nil and shortage == nil, "{query}")
            "#
        ))
        .unwrap();
    }
    {
        let state = env.state();
        let caches = &mut state.borrow_mut().pvp_reward_caches;
        caches.random_bg.honor = 11;
        caches.random_bg_loss.honor = 12;
        caches.holiday_bg.honor = 13;
        caches.holiday_bg_loss.honor = 14;
    }
    for (query, honor) in queries.into_iter().zip(11..) {
        let actual: i32 = env.eval(&format!("return (C_PvP.{query}())")).unwrap();
        assert_eq!(actual, honor, "{query}");
    }
}

/// The battlemaster window is the only path to `Cata/PVPFrame.lua` on Mists.
#[cfg(feature = "client-mists")]
#[test]
fn the_battlemaster_window_shows_the_arena_reward_of_the_group() {
    let env = classic_env();
    env.exec(RATED_OFFERS).unwrap();
    env.exec(
        r#"
        A_Admin.SetPlayerLevel(90)
        A_Admin.SetPartySize(1)
        A_Admin.SetPartyLeader(0)
        A_Admin.FireEvent('BATTLEFIELDS_SHOW', false, 1)
        assert(PVPFrame:IsShown(), 'the battlemaster opens the PvP window')
        PVPFrameTab2:Click()
        assert(PVPFrame.lowLevelFrame:IsShown(), 'no arena season')
        assert(not PVPConquestFrame:IsVisible())
        A_Admin.SetCurrentArenaSeason(15)
        PVPFrameTab1:Click()
        PVPFrameTab2:Click()
        assert(PVPConquestFrame:IsVisible() and PVPConquestFrame.mode == 'Arena')
        assert(PVPConquestFrame.winReward:IsShown())
        assert(PVPConquestFrame.winReward.winAmount:GetText() == '180')
        assert(PVPConquestFrame_ConfigureConquestRewards(C_PvP.GetRatedBGRewards()) == 400)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// `PVPHonorFrame_OnShow` sorts the list and reads it in the next line.
#[cfg(feature = "client-mists")]
#[test]
fn the_battlemaster_window_lists_the_sorted_battlegrounds() {
    let env = classic_env();
    env.exec(
        r#"
        local function listed()
            local ids = {}
            for _, row in PVPHonorFrame.bgTypeScrollBox:GetDataProvider():Enumerate() do
                ids[#ids + 1] = row.battleGroundID
                assert(select(5, GetBattlegroundInfo(row.pvpID)) == row.battleGroundID)
            end
            return table.concat(ids, ' ')
        end
        A_Admin.SetManualClock(100)
        A_Admin.SetPlayerLevel(90)
        A_Admin.FireEvent('BATTLEFIELDS_SHOW', false, 2)
        A_Admin.AdvanceTime(.1)
        assert(PVPHonorFrame:IsVisible())
        local order = listed()
        assert(order:find('^32 2 '), order)
        assert(PVPHonorFrame.bgTypeScrollBox.selectionID == 2)
        assert(PVPHonorFrame.selectedPvpID == 2, 'row 2 is Warsong Gulch')

        assert(select('#', SortBGList()) == 0)
        HonorFrameSpecificList_Update()
        assert(listed() == order and PVPHonorFrame.selectedPvpID == 2)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// Tab 3 is the arena page, tab 4 the war games.
#[cfg(feature = "client-mists")]
#[test]
fn the_battlemaster_window_opens_its_arena_and_war_game_pages() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.SetPlayerLevel(90)
        A_Admin.SetCurrentArenaSeason(15)
        A_Admin.FireEvent('BATTLEFIELDS_SHOW', false, 2)
        PVPFrameTab3:Click()
        assert(PVPTeamManagementFrame:IsVisible())
        PVPTeam_OnEnter(PVPTeam1)
        assert(not PVPTeam1Highlight:IsShown(), 'no arena team')
        PVPTeam_OnLeave(PVPTeam1)
        PVPFrameTab4:Click()
        assert(WarGamesFrame:IsVisible())
        assert(GetNumWarGameTypes() > 0)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}
