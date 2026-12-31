//! Guild commands of the older clients change the roster and tell the panels.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::event_log;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::lua_api::WowLuaEnv;

/// The player is the guild master of a guild with an officer and two members.
fn guild_env() -> WowLuaEnv {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.SetGuildInfo('Vault Keepers', 'Guild Leader', 3)
        A_Admin.SetGuildRoster(string.format([[ [
            {"name":"%s","guid":"%s","rankIndex":1,"online":true},
            {"name":"Birch","guid":"Player-1-000000B1","rankIndex":2,"online":true},
            {"name":"Cedar","guid":"Player-1-000000C1","rankIndex":3,"online":true}
        ] ]], UnitName('player'), UnitGUID('player')))

        function typeLine(text)
            local editBox = DEFAULT_CHAT_FRAME.editBox
            editBox:SetText(text)
            editBox:SendText()
        end
        -- The roster gives zero-based ranks.
        function rankOf(index)
            return (select(3, GetGuildRosterInfo(index)))
        end
        "#,
    )
    .unwrap();
    env.process_timers().expect("deliver the startup events");
    event_log::install(&env);
    env
}

/// Mists only: the loop counts to `MAX_GUILDBANK_TABS`, which is 8, but `FriendsFrame.xml` has 6 tab
/// buttons. `classic_guild_bank_permissions` proves the same stock error.
const STOCK_TAB_LOOP_ERROR: &str = "FriendsFrame.lua:2637: attempt to index local 'tab'";

fn assert_no_lua_errors(env: &WowLuaEnv) {
    let mut errors = recorded_lua_errors(env);
    if cfg!(feature = "client-mists") {
        errors.retain(|error| !error.contains(STOCK_TAB_LOOP_ERROR));
    }
    assert_eq!(errors, Vec::<String>::new());
}

#[test]
fn a_demoted_member_loses_one_rank_down_to_the_lowest() {
    let env = guild_env();
    env.exec("typeLine('/gdemote birch'); assert(rankOf(2) == 2)")
        .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 1);
    event_log::take(&env);
    env.exec(
        r#"
        C_GuildInfo.Demote('Birch')
        C_GuildInfo.Demote('Nobody')
        C_GuildInfo.Demote(UnitName('player'))
        assert(rankOf(1) == 0 and rankOf(2) == 2)
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 0);
    assert_no_lua_errors(&env);
}

/// Era and Anniversary: the alert of the stock guild window takes the new name.
#[cfg(vanilla_client_api)]
#[test]
fn a_guild_with_a_refused_name_gets_a_new_one() {
    let env = guild_env();
    env.exec(
        r#"
        SubmitRequiredGuildRename('Too Early')
        assert(GetGuildInfo('player') == 'Vault Keepers' and not GetGuildRenameRequired())
        ToggleGuildFrame()
        A_Admin.SetGuildRenameRequired(true)
        assert(GuildNameChangeAlertFrame:IsShown() and GetGuildRenameRequired())
        function submit(name)
            GuildNameChangeFrame.editBox:SetText(name)
            GuildNameChangeFrame.button:GetScript('OnClick')(GuildNameChangeFrame.button)
        end
        submit('')
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec("assert(GetGuildRenameRequired()); submit('Night Watch')")
        .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        assert(GetGuildInfo('player') == 'Night Watch' and not GetGuildRenameRequired())
        assert(not GuildNameChangeAlertFrame:IsShown())
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_guild_master_passes_the_leadership_once() {
    let env = guild_env();
    env.exec(
        r#"
        C_GuildInfo.SetLeader('Nobody')
        assert(IsGuildLeader())
        typeLine('/gleader Cedar')
        assert(rankOf(3) == 0 and rankOf(1) == 1)
        assert(not IsGuildLeader() and select(2, GetGuildInfo('player')) == 'Officer')
        C_GuildInfo.SetLeader('Birch')
        assert(rankOf(2) == 1, 'only the guild master gives the leadership')
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 1);
    assert_no_lua_errors(&env);
}

#[test]
fn the_note_dialog_writes_the_public_note() {
    let env = guild_env();
    env.exec(
        r#"
        local guid = 'Player-1-000000B1'
        local data = { guid = guid, currentNote = '' }
        local dialog = StaticPopup_Show('SET_GUILDPLAYERNOTE', nil, nil, data)
        dialog:GetEditBox():SetText('Herbs')
        dialog:GetButton1():Click()
        local function notes()
            local _, _, _, _, _, _, public, officer = GetGuildRosterInfo(2)
            return public, officer
        end
        assert(notes() == 'Herbs')

        A_Admin.SetGuildIsOfficer(false)
        C_GuildInfo.SetNote(guid, 'Late', false)
        assert(select(2, notes()) == '', 'an officer note needs the right')
        A_Admin.SetGuildIsOfficer(true)
        C_GuildInfo.SetNote(guid, 'Late', false)
        assert(notes() == 'Herbs' and select(2, notes()) == 'Late')
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 2);
    assert_no_lua_errors(&env);
}

#[test]
fn only_the_guild_master_disbands_the_guild() {
    let env = guild_env();
    env.exec(
        r#"
        typeLine('/gdisband')
        local dialog = select(2, StaticPopup_Visible('CONFIRM_GUILD_DISBAND'))
        dialog:GetButton1():Click()
        assert(not IsInGuild() and GetNumGuildMembers() == 0)
        "#,
    )
    .unwrap();
    assert!(
        event_log::take(&env).contains(&"PLAYER_GUILD_UPDATE|player".to_string()),
        "the guild tag of the player changes"
    );
    assert_no_lua_errors(&env);

    let env = guild_env();
    env.exec(
        r#"
        C_GuildInfo.SetLeader('Birch')
        C_GuildInfo.Disband()
        assert(IsInGuild())
        "#,
    )
    .unwrap();
}

#[test]
fn the_remove_dialog_takes_only_a_lower_member_out_of_the_guild() {
    let env = guild_env();
    env.exec(
        r#"
        local function remove(guid)
            local dialog = StaticPopup_Show('REMOVE_GUILDMEMBER', nil, nil, { guid = guid, name = 'Name' })
            dialog:GetButton1():Click()
        end
        remove(UnitGUID('player'))
        assert(GetNumGuildMembers() == 3, 'the guild master stays')
        remove('Player-1-000000B1')
        assert(GetNumGuildMembers() == 2)
        assert(C_GuildInfo.MemberExistsByName('Cedar') and not C_GuildInfo.MemberExistsByName('Birch'))
        assert(C_GuildInfo.GetGuildRankOrder('Player-1-000000C1') == 3)
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_ROSTER_UPDATE"), 1);
    assert_no_lua_errors(&env);
}

/// `GUILD_INVITE` of `UIParent.lua` on Era and Anniversary, `GuildInviteFrame` on Mists.
#[test]
fn the_invitation_window_accepts_and_declines() {
    let env = classic_env();
    env.exec(
        r#"
        local function answer(name, accept)
            A_Admin.OfferGuildInvite({
                inviter = 'Birch', guildName = name, guildAchievementPoints = 0,
                oldGuildName = '', isNewGuild = false, rankName = 'Initiate', numMembers = 4,
            })
            if GuildInviteFrame then
                assert(GuildInviteFrameGuildName:GetText() == name)
                local button = accept and GuildInviteFrameJoinButton or GuildInviteFrameDeclineButton
                button:Click()
                assert(not GuildInviteFrame:IsShown())
            else
                local _, dialog = StaticPopup_Visible('GUILD_INVITE')
                if accept then dialog:GetButton1():Click() else dialog:GetButton2():Click() end
                assert(not dialog:IsShown())
            end
        end
        A_Admin.LeaveGuild()
        answer('Orchard', false)
        assert(not IsInGuild())
        answer('Workshop', true)
        assert(IsInGuild() and GetGuildInfo('player') == 'Workshop')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_guild_info_command_writes_the_name_and_the_numbers() {
    let env = guild_env();
    env.exec(
        r#"
        A_Admin.SetGuildInfo('Vault Keepers', 'Guild Leader', 3, 12, 30, 24, 2)
        local lines = {}
        local reader = CreateFrame('Frame')
        reader:RegisterEvent('CHAT_MSG_SYSTEM')
        reader:SetScript('OnEvent', function(_, _, text) table.insert(lines, text) end)
        typeLine('/ginfo')
        assert(#lines == 2, #lines)
        assert(lines[1] == GUILD_NAME_TEMPLATE:format('Vault Keepers'))
        assert(lines[2] == GUILD_INFO_TEMPLATE:format(12, 30, 24, 3, 2))
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_news_filter_boxes_store_their_choice() {
    let env = guild_env();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_Communities'))
        local frame = CommunitiesGuildNewsFiltersFrame
        frame:Show()
        local box = frame.GuildNewsFilterButtons[4]
        assert(box:GetChecked())
        box:Click()
        assert(select(box:GetID(), GetGuildNewsFilters()) == false)
        frame:Hide()
        frame:Show()
        assert(not box:GetChecked())
        assert(frame.GuildAchievement:IsShown() == C_AchievementInfo.AreGuildAchievementsEnabled())
        "#,
    )
    .unwrap();
    assert_eq!(event_log::count_after_pass(&env, "GUILD_NEWS_UPDATE"), 1);
    assert_no_lua_errors(&env);
}

#[test]
fn the_benefits_panel_lists_the_supplied_perks_and_rewards() {
    let env = guild_env();
    env.exec(
        r#"
        assert(C_AddOns.LoadAddOn('Blizzard_Communities'))
        A_Admin.SetGuildPerks(430, 1, 1064, 2)
        local perks = CreateFrame('Frame', nil, UIParent, 'CommunitiesGuildPerksFrameTemplate')
        perks:SetSize(300, 200)
        perks:SetPoint('CENTER')
        CommunitiesGuildPerks_Update(perks)
        assert(perks.ScrollBox:GetDataProviderSize() == 2)

        A_Admin.SetGuildRewards('[{"itemID":6948,"reputationRank":3,"price":500}]')
        assert(GetNumGuildRewards() == 1)
        local achievement, item, name, icon, standing, price = GetGuildRewardInfo(1)
        assert(achievement == 0 and item == 6948 and name == GetItemInfo(6948))
        assert(icon and standing == 4 and price == 500)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_registrar_window_sells_one_charter() {
    let env = classic_env();
    env.exec(
        r#"
        A_Admin.LeaveGuild()
        A_Admin.SetMoney(5000)
        ShowUIPanel(GuildRegistrarFrame)
        GuildRegistrar_ShowPurchaseFrame()
        GuildRegistrarFrameEditBox:SetText('Orchard')
        GuildRegistrarFramePurchaseButton:Click()
        assert(GetMoney() == 5000 - GetGuildCharterCost())
        assert(GetItemCount(5863) == 1)
        BuyGuildCharter('Workshop')
        assert(GetItemCount(5863) == 1, 'one charter')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// Era has these globals but no guild bank window.
#[test]
fn the_guild_bank_money_moves_within_the_allowance() {
    let env = guild_env();
    env.exec("A_Admin.SetMoney(5000)").unwrap();
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.guild_bank_money = 1000;
        sim.guild_bank_withdraw_money_remaining = 600;
        sim.guild_bank_can_repair = true;
    }
    env.exec(
        r#"
        assert(CanGuildBankRepair() and GetGuildBankWithdrawMoney() == 600)
        DepositGuildBankMoney(200)
        assert(GetMoney() == 4800 and GetGuildBankMoney() == 1200)
        WithdrawGuildBankMoney(700)
        assert(GetGuildBankMoney() == 1200, 'more than the allowance')
        WithdrawGuildBankMoney(500)
        assert(GetMoney() == 5300 and GetGuildBankMoney() == 700)
        assert(GetGuildBankWithdrawMoney() == 100)
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

/// Era and Anniversary open the guild list in the friends window; Mists has the same frame.
fn open_guild_list(env: &WowLuaEnv) {
    env.exec(
        r#"
        A_Admin.SetGuildRoster(string.format([[ [
            {"name":"%s","guid":"%s","rankIndex":1,"online":true},
            {"name":"Birch","guid":"Player-1-000000B1","rankIndex":3,"online":false,"offlineHours":50},
            {"name":"Aspen","guid":"Player-1-000000A1","rankIndex":2,"online":false,"offlineHours":3}
        ] ]], UnitName('player'), UnitGUID('player')))
        -- Mists shows the guild tab only with this option.
        SetCVar('useClassicGuildUI', '1')
        FriendsFrame.selectedTab = FRIEND_TAB_GUILD or 3
        ShowUIPanel(FriendsFrame)
        FriendsFrame_Update()
        assert(GuildFrame:IsVisible())
        function listed()
            local names = {}
            for index = 1, 3 do names[index] = (GetGuildRosterInfo(index)) end
            return table.concat(names, ' ')
        end
        "#,
    )
    .unwrap();
}

#[test]
fn the_column_headers_of_the_guild_list_sort_the_members() {
    let env = guild_env();
    open_guild_list(&env);
    env.exec(
        r#"
        local me = UnitName('player')
        SetGuildRosterSelection(2)
        GuildFrameGuildListToggleButton:Click()
        GuildFrameGuildStatusColumnHeader2:Click()
        assert(listed() == me .. ' Aspen Birch', listed())
        assert(GetGuildRosterSelection() == 3, 'Birch stays selected')
        GuildFrameGuildStatusColumnHeader2:Click()
        assert(listed() == 'Birch Aspen ' .. me, listed())
        assert(IsGuildLeader(), 'the order changes no rank')
        GuildFrameGuildStatusColumnHeader4:Click()
        assert(listed() == me .. ' Aspen Birch', listed())
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec(
        r#"
        local hours = GuildFrameGuildStatusButton2Online:GetText()
        assert(hours == '3 hours', hours)
        local days = GuildFrameGuildStatusButton3Online:GetText()
        assert(days == '2 days', days)
        assert(select('#', GetGuildRosterLastOnline(1)) == 0, 'the player is online')
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_offline_box_of_the_guild_list_stores_its_choice() {
    let env = guild_env();
    open_guild_list(&env);
    env.exec(
        r#"
        local box = GuildFrameLFGButton
        assert(box:GetChecked() and GetGuildRosterShowOffline())
        box:Click()
        assert(not GetGuildRosterShowOffline())
        box:Click()
        assert(GetGuildRosterShowOffline())
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}

#[test]
fn the_player_takes_the_place_of_an_absent_guild_master() {
    let env = guild_env();
    env.exec(
        r#"
        C_GuildInfo.SetLeader('Birch')
        ReplaceGuildMaster()
        assert(not IsGuildLeader(), 'not permitted')
        A_Admin.SetCanReplaceGuildMaster(true)
        StaticPopup_Show('GUILD_IMPEACH'):GetButton1():Click()
        assert(IsGuildLeader() and rankOf(2) == 1)
        assert(not CanReplaceGuildMaster())
        "#,
    )
    .unwrap();
    assert_no_lua_errors(&env);
}
