#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod prefork_full_ui_preload;

use crate::common::blizzard_addon_harness::{blizzard_ui_dir, build_blizzard_addon_closure_env};
use wow_ui_sim::lua_api::WowLuaEnv;

fn load_full_game_ui() -> WowLuaEnv {
    prefork_full_ui_preload::load_full_game_ui()
        .expect("full Blizzard UI should load for the normal CommunitiesFrame path")
}

/// Run `body` on a fresh copy of the full game UI.
fn with_full_game_ui(body: impl FnOnce(&WowLuaEnv)) {
    crate::common::grouped_fixture::with_env(
        "social_restriction_consumers::full_game_ui",
        load_full_game_ui,
        body,
    );
}

#[test]
#[cfg(feature = "client-retail")]
fn original_lfg_ready_check_names_the_supplied_battleground() {
    with_full_game_ui(|env| {
        env.exec(LFG_READY_CHECK_PROMPT).unwrap();
        assert_eq!(env.state().borrow().lfg_ready_check.response, Some(true));
    });
}

#[cfg(feature = "client-retail")]
const LFG_READY_CHECK_PROMPT: &str = r#"
    local popup = assert(LFGReadyCheckPopup, 'original ready-check popup not loaded')
    for _, name in ipairs({'Warsong Gulch', 'Arathi Basin'}) do
        A_Admin.SetLFGReadyCheck(true, ('["%s","Alterac Valley"]'):format(name))
        A_Admin.FireEvent('LFG_READY_CHECK_SHOW', false)
        assert(popup:IsVisible(), 'ready-check popup did not open')
        assert(popup.Text:GetText() == CONFIRM_YOU_ARE_READY:format(name),
            'ready-check prompt omitted '..name..': '..popup.Text:GetText())
        A_Admin.FireEvent('LFG_READY_CHECK_HIDE')
        assert(not popup:IsShown(), 'server hide must close the popup')
    end
    A_Admin.FireEvent('LFG_READY_CHECK_SHOW', false)
    popup.YesButton:Click()
    assert(not popup:IsShown(), 'the real Ready button closes the prompt')
"#;

const GUILD_REWARDS_ROWS: &str = r#"
    A_Admin.SetGuildInfo('Rewards Guild', 'Member', 1)
    A_Admin.SetGuildReputationEnabled(true)
    A_Admin.SetGuildRequestTransportAvailable(true)
    A_Admin.SetPlayerBattleNetInfo('Rewards#1234', 42, nil, nil, nil, nil, nil, true, true)
    ToggleGuildFrame()
    local frame = CommunitiesFrame
    local guild = assert(C_Club.GetGuildClubId())
    for _, button in ipairs(frame.CommunitiesList.ScrollBox:GetFrames()) do
        if button.clubId == guild then
            button:Click('LeftButton')
            break
        end
    end
    assert(frame.GuildBenefitsTab:IsVisible(), 'original Guild Benefits tab not available')
    frame.GuildBenefitsTab:Click()
    local rewards = frame.GuildBenefitsFrame.Rewards
    assert(rewards:IsVisible(), 'Guild Rewards did not open')
    -- Forever has no guild cloak, so two of its own items stand for the rewards.
    local isForever = C_Item.GetItemInfo(65274) == nil
    for index, row in ipairs(isForever
        and {{25, 135274, 0, 'GUILD_REWARDS_LIST', 'Worn Shortsword'},
             {2589, 132889, 1250000, 'GUILD_REWARDS_LIST_UPDATE', 'Linen Cloth'}}
        or {{65274, 461815, 0, 'GUILD_REWARDS_LIST', 'Cloak of Coordination'},
            {65360, 461812, 1250000, 'GUILD_REWARDS_LIST_UPDATE', 'Cloak of Coordination'}}) do
        local item, icon, price, event, name = unpack(row)
        A_Admin.SetGuildRewards(('[{"itemID":%d,"reputationRank":3,"price":%d}]'):format(item, price))
        A_Admin.FireEvent(event)
        local button = assert(rewards.ScrollBox:GetFrames()[1], 'the server list did not display a guild reward')
        assert(button:IsVisible() and button.Name:GetText() == name, 'wrong guild reward name')
        assert(button.Icon:GetTexture() == icon, 'wrong guild reward icon')
        assert(button.Money:IsShown() == (index == 2), 'price visibility did not follow the reward')
    end
"#;

#[test]
fn original_guild_benefits_updates_supplied_reward_rows() {
    with_full_game_ui(|env| {
        let (before, errors) = {
            let sim = env.state().borrow();
            (
                sim.guild_request_inputs.submitted.len(),
                sim.lua_errors.len(),
            )
        };
        let result = env.exec(GUILD_REWARDS_ROWS);
        let sim = env.state().borrow();
        assert!(
            sim.lua_errors[errors..].is_empty(),
            "{:?}",
            &sim.lua_errors[errors..]
        );
        result.unwrap();
        let after = sim.guild_request_inputs.submitted.len();
        assert!(
            after > before,
            "opening the original rewards frame must submit a refresh"
        );
    });
}

#[test]
fn original_communities_rename_alert_uses_supplied_requirement() {
    with_full_game_ui(|env| {
        env.exec(r#"
        A_Admin.SetGuildInfo('Rename Guild', 'Guild Master', 1)
        A_Admin.SetGuildRoster(string.format([[ [{"name":"%s","guid":"%s","rankIndex":1,"online":true}] ]], UnitName('player'), UnitGUID('player')))
        assert(IsGuildLeader(), 'guild fixture')
        for _, required in ipairs({false, true, false}) do
            CommunitiesFrame:Hide()
            A_Admin.SetGuildRenameRequired(required)
            CommunitiesFrame:Show()
            CommunitiesFrame:SelectClub(nil)
            local guildID = C_Club.GetGuildClubId()
            CommunitiesFrame:SelectClub(guildID)
            assert(C_Club.GetClubInfo(guildID).clubType == Enum.ClubType.Guild, 'selected guild fixture')
            assert(CommunitiesFrame:GetNeedsGuildNameChange() == required, 'rename requirement')
            assert(CommunitiesFrame.GuildNameAlertFrame:IsShown() == required, 'guild rename alert: '..tostring(required))
            assert(select('#', GetGuildRenameRequired()) == 1 and GetGuildRenameRequired() == required, 'one rename Boolean')
        end
    "#).unwrap();
    });
}

#[test]
fn original_guild_roster_menu_follows_trade_skill_capability() {
    with_full_game_ui(|env| {
        env.exec(r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_Communities'))
        A_Admin.SetGuildInfo('Trade Guild', 'Member', 1)
        CommunitiesFrame:Show()
        for _, club in ipairs(C_Club.GetSubscribedClubs()) do
            if club.clubType == Enum.ClubType.Guild then CommunitiesFrame:SelectClub(club.clubId) end
        end
        local dropdown = assert(CommunitiesFrame.GuildMemberListDropdown)
        local function hasProfession()
            dropdown:Hide()
            dropdown:Show()
            local root = assert(dropdown:GetMenuDescription())
            for _, row in root:EnumerateElementDescriptions() do
                local data = row:GetData()
                if data and data.dropdownText == GUILD_ROSTER_DROPDOWN_PROFESSION then return true end
            end
            return false
        end
        assert(not hasProfession())
        A_Admin.SetGuildTradeSkillsEnabled(true)
        assert(hasProfession())
        A_Admin.SetGuildTradeSkillsEnabled(false)
        assert(not hasProfession())
        assert(not pcall(A_Admin.SetGuildTradeSkillsEnabled, 1))
    "#).unwrap();
    });
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_guild_recipes_open_only_for_a_line_of_the_guild() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        local shown = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("TRADE_SKILL_SHOW")
        frame:SetScript("OnEvent", function() shown = shown + 1 end)
        ViewGuildRecipes(164)
        assert(shown == 0 and not CanViewGuildRecipes(164))
        A_Admin.SetGuildRecipeLine(164, true)
        assert(CanViewGuildRecipes(164) and not CanViewGuildRecipes(171))
        assert(select("#", ViewGuildRecipes("164")) == 0)
        assert(shown == 1 and C_TradeSkillUI.IsTradeSkillGuild())
        C_TradeSkillUI.OpenTradeSkill(164)
        assert(not C_TradeSkillUI.IsTradeSkillGuild(), "the window of the player")
        ViewGuildRecipes(164)
        C_TradeSkillUI.CloseTradeSkill()
        assert(not C_TradeSkillUI.IsTradeSkillGuild())
        local ok, message = pcall(ViewGuildRecipes)
        assert(not ok and message:find("Usage: ViewGuildRecipes(skillLineID)", 1, true))
        "##,
    )
    .unwrap();
}

#[test]
fn trade_skill_providers_stay_published() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(type(C_TradeSkillUI.SetRecipeTracked) == 'function')
        assert(C_TradeSkillUI.GetProfessionSkillLineID(164) == 164)
        assert(not pcall(C_TradeSkillUI.GetProfessionSkillLineID, 'bad'))
        assert(not C_TradeSkillUI.IsGuildTradeSkillsEnabled())
        assert(type(C_TradeSkillUI.GetTradeSkillTexture) == 'function')
        assert(C_TradeSkillUI.GetTradeSkillDisplayName(164) == 'Blacksmithing')
        assert(type(C_TradeSkillUI.OpenTradeSkill) == 'function')
    "#,
    )
    .unwrap();
}

fn load_original_addon(addon: &str) -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let (env, loaded) = build_blizzard_addon_closure_env(&ui, &[addon], &[]);
    assert!(loaded.iter().any(|name| name == addon), "load {addon}");
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

fn load_original_friends_frame() -> WowLuaEnv {
    let ui = blizzard_ui_dir();
    let addons = [
        "Blizzard_FriendsFrame",
        "Blizzard_QuickJoin",
        "Blizzard_SocialUI",
    ];
    let (env, loaded) = build_blizzard_addon_closure_env(&ui, &addons, &[]);
    for addon in addons {
        assert!(loaded.iter().any(|name| name == addon), "load {addon}");
    }
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::settle_headless_startup(&env);
    env
}

const FRIENDS_AND_QUICK_JOIN_CONNECTION_TEST: &str = r#"
A_Admin.SetPlayerBattleNetInfo("Malfurion#1234", 42, nil, false, false, true, false, false, true)
assert(BNFeaturesEnabled() and not BNConnected())
FriendsFrame_CheckBattlenetStatus()
assert(FriendsFrameBattlenetFrame.UnavailableLabel:IsShown())
assert(not FriendsFrameBattlenetFrame.Tag:IsShown())
local menu = setmetatable({}, { __index = SocialUIBattleNetMenuButtonMixin })
assert(not menu:ShouldShowBroadcastMenuOption())

A_Admin.SetPlayerBattleNetInfo("Malfurion#1234", 42, nil, false, false, true, false, true, true)
assert(BNFeaturesEnabled() and BNConnected())
FriendsFrame_CheckBattlenetStatus()
assert(FriendsFrameBattlenetFrame.Tag:IsShown())
assert(menu:ShouldShowBroadcastMenuOption())
"#;

#[test]
fn original_friends_and_quick_join_consumers_follow_battle_net_connection() {
    let env = load_original_friends_frame();
    env.exec(FRIENDS_AND_QUICK_JOIN_CONNECTION_TEST).expect(
        "selected FriendsFrame, QuickJoin, and SocialUI paths follow supplied connection state",
    );
}

#[test]
fn original_social_restriction_dialogs_record_acknowledgement_and_choice() {
    with_full_game_ui(|env| {
        verify_age_dialog(env, true, "AGE_VERIFICATION_RESTRICTED_MINOR");
        verify_age_dialog(env, false, "AGE_VERIFICATION_RESTRICTED_UNVERIFIED");
        env.exec(
            r#"
        GameEvent.HandleAlertRegionalChatDisabled()
        assert(StaticPopup_FindVisible('REGIONAL_CHAT_DISABLED'))
        StaticPopup_Hide('REGIONAL_CHAT_DISABLED')
    "#,
        )
        .unwrap();
        verify_stream_transitions(env);
        let sim = env.state().borrow();
        assert!(sim.social_restrictions.age_verification_acknowledged);
        assert!(sim.social_restrictions.regional_chat_disabled_acknowledged);
        assert!(sim.social_restrictions.age_verification_restricted);
    });
}

fn verify_stream_transitions(env: &WowLuaEnv) {
    env.exec(r#"
        A_Admin.SetGuildInfo('Chat Guild', 'Member', 1)
        local guild = 'guild-0'
        local streams = C_Club.GetStreams(guild)
        assert(#streams == 2)
        for _, row in ipairs(streams) do assert(C_Club.FocusStream(guild, row.streamId)) end
        C_Club.UnfocusAllStreams(false)
        for _, row in ipairs(streams) do assert(C_Club.IsSubscribedToStream(guild, row.streamId)) end
        StaticPopupDialogs.CHAT_CONFIG_DISABLE_CHAT.OnAccept()
        assert(C_SocialRestrictions.IsChatDisabled())
        for _, row in ipairs(streams) do assert(not C_Club.IsSubscribedToStream(guild, row.streamId)) end
        C_SocialRestrictions.SetChatDisabled(false)
        ChatConfigFrame_OnChatDisabledChanged(false)
        assert(not C_SocialRestrictions.IsChatDisabled())
        for _, row in ipairs(streams) do assert(C_Club.IsSubscribedToStream(guild, row.streamId)) end
    "#).unwrap();
}

fn verify_age_dialog(env: &WowLuaEnv, minor: bool, expected: &str) {
    {
        let mut sim = env.state().borrow_mut();
        sim.social_restrictions.age_verification_restricted = true;
        sim.social_restrictions.age_verification_minor = minor;
        sim.social_restrictions.age_verification_acknowledged = false;
    }
    env.exec(&format!(
        r#"
        GameEvent.HandleAlertAgeVerificationRestricted()
        assert(StaticPopup_FindVisible('{expected}'))
        StaticPopup_Hide('{expected}')
    "#
    ))
    .unwrap();
    assert!(
        env.state()
            .borrow()
            .social_restrictions
            .age_verification_acknowledged
    );
}

fn supply_social_restrictions(env: &WowLuaEnv, muted: bool, age_restricted: bool, disabled: bool) {
    let mut sim = env.state().borrow_mut();
    sim.social_restrictions.is_muted = muted;
    sim.social_restrictions.age_verification_restricted = age_restricted;
    sim.social_restrictions.chat_disabled = disabled;
}

#[test]
fn original_social_settings_reads_chat_restrictions() {
    let env = load_original_addon("Blizzard_SettingsDefinitions_Frame");
    env.exec(
        r#"
        local setting = Settings.GetSetting("PROXY_DISABLE_CHAT")
        assert(setting ~= nil, "original Social.lua registered the disable-chat setting")
        assert(setting:GetValue() == false, "unrestricted account can disable chat")
    "#,
    )
    .expect("original Social.lua disable-chat consumer");
    supply_social_restrictions(&env, true, false, false);
    assert_social_setting(&env, true);
    supply_social_restrictions(&env, false, true, false);
    assert_social_setting(&env, true);
    supply_social_restrictions(&env, false, false, true);
    assert_social_setting(&env, true);
    supply_social_restrictions(&env, false, false, false);
    assert_social_setting(&env, false);
}

const COMMUNITIES_CHAT_ACCESSIBILITY_SCRIPT: &str = r#"
        assert(C_AddOns.IsAddOnLoaded("Blizzard_Communities"), "profile TOC selected Communities")
        assert(C_AddOns.IsAddOnLoaded("Blizzard_CommunitiesSecure"), "profile TOC selected create-club dialog")
        A_Admin.SetClubTypeAllowed(Enum.ClubType.BattleNet, false)
        CommunitiesAddDialog:SetAttribute("setshown", true)
        assert(not CommunitiesAddDialog.CreateBattleNetGroupButton:IsEnabled())
        A_Admin.SetClubTypeAllowed(Enum.ClubType.BattleNet, true)
        CommunitiesAddDialog:SetAttribute("setshown", false)
        CommunitiesAddDialog:SetAttribute("setshown", true)
        assert(CommunitiesAddDialog.CreateBattleNetGroupButton:IsEnabled())
        CommunitiesAddDialog:SetAttribute("setshown", false)
        local addedClubs = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("CLUB_ADDED")
        listener:SetScript("OnEvent", function(_, _, clubId)
            addedClubs[#addedClubs + 1] = clubId
        end)
        C_Club.CreateClub("Muted community", "Muted", "Muted", 1, 0)
        C_Club.CreateClub("Available community", "Available", "Available", 1, 0)
        local mutedClubId, availableClubId = addedClubs[1], addedClubs[2]
        assert(mutedClubId and availableClubId and mutedClubId ~= availableClubId, "two clubs were created")
        assert(C_Club.GetClubInfo(mutedClubId).name == "Muted community", "muted club data is available")
        assert(C_Club.GetClubInfo(availableClubId).name == "Available community", "available club data is available")
        A_Admin.SetChatDisabled(false)
        ToggleCommunitiesFrame()
        CommunitiesFrame:SelectClub(availableClubId)
        assert(CommunitiesFrame:GetSelectedClubId() == availableClubId, "unrestricted club selected")
        assert(CommunitiesFrame:IsChatAccessible(), "unrestricted club chat is accessible")
        assert(
            CommunitiesFrame:GetDisplayMode() == COMMUNITIES_FRAME_DISPLAY_MODES.CHAT,
            "unrestricted club opens in chat display mode"
        )

        A_Admin.SetAccountMutedClub(mutedClubId, true)
        CommunitiesFrame:SelectClub(mutedClubId)
        assert(CommunitiesFrame:GetSelectedClubId() == mutedClubId, "muted club selected")
        assert(not CommunitiesFrame:IsChatAccessible(), "account-muted club blocks chat")
        assert(
            CommunitiesFrame:GetDisplayMode() == COMMUNITIES_FRAME_DISPLAY_MODES.ROSTER,
            "account-muted club stays in roster display mode"
        )

        A_Admin.SetAccountMutedClub(mutedClubId, false)
        A_Admin.SetChatDisabled(true)
        CommunitiesFrame:SelectClub(availableClubId)
        assert(CommunitiesFrame:GetSelectedClubId() == availableClubId, "available club selected")
        assert(not CommunitiesFrame:IsChatAccessible(), "chat-disabled account blocks chat")
        assert(
            CommunitiesFrame:GetDisplayMode() == COMMUNITIES_FRAME_DISPLAY_MODES.ROSTER,
            "chat-disabled account stays in roster display mode"
        )

        A_Admin.SetChatDisabled(false)
        A_Admin.SetAccountMutedClub(mutedClubId, false)
        CommunitiesFrame:SelectClub(mutedClubId)
        assert(CommunitiesFrame:IsChatAccessible(), "unrestricted community chat is accessible")
        "#;

#[test]
fn original_communities_frame_reads_chat_accessibility_inputs() {
    with_full_game_ui(|env| {
        env.exec(COMMUNITIES_CHAT_ACCESSIBILITY_SCRIPT)
            .expect("original CommunitiesFrame follows supplied club and chat restrictions");
    });
}

#[test]
fn admin_supplies_guild_calendar_availability() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        assert(C_GuildInfo.AreGuildEventsEnabled() == false)
        A_Admin.SetGuildEventsEnabled(true)
        assert(C_GuildInfo.AreGuildEventsEnabled() == true)
        "#,
    )
    .expect("admin supplies guild calendar availability");
}

#[test]
fn admin_supplies_guild_preferred_play_settings_features() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        local canLocale, canDatacenter = C_GuildInfo.GetPreferredPlaySettingsFeatures()
        assert(not canLocale and not canDatacenter)
        A_Admin.SetGuildPreferredPlaySettingsFeatures(true, true)
        canLocale, canDatacenter = C_GuildInfo.GetPreferredPlaySettingsFeatures()
        assert(canLocale and canDatacenter)
        "#,
    )
    .expect("admin supplies guild preferred-play-setting features");
}

#[test]
fn admin_supplies_guild_reputation_availability() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        assert(C_GuildInfo.IsGuildReputationEnabled() == false)
        A_Admin.SetGuildReputationEnabled(true)
        assert(C_GuildInfo.IsGuildReputationEnabled() == true)
        "#,
    )
    .expect("admin supplies guild reputation availability");
}

#[test]
fn admin_supplies_voice_chat_accessibility() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        assert(C_VoiceChat.CanPlayerUseVoiceChat() == true)
        A_Admin.SetCanPlayerUseVoiceChat(false)
        assert(C_VoiceChat.CanPlayerUseVoiceChat() == false)
        "#,
    )
    .expect("admin supplies the voice-chat accessibility result");
}

#[test]
fn admin_supplies_community_voice_channel_errors() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        assert(C_VoiceChat.GetJoinClubVoiceChannelError("club") == nil)
        A_Admin.SetJoinClubVoiceChannelError("club", 7)
        assert(C_VoiceChat.GetJoinClubVoiceChannelError("club") == 7)
        A_Admin.SetJoinClubVoiceChannelError("club", nil)
        assert(C_VoiceChat.GetJoinClubVoiceChannelError("club") == nil)
        "#,
    )
    .expect("admin supplies community voice-channel error state");
}

#[test]
fn admin_supplies_pending_community_voice_joins() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        local channelType = Enum.ChatChannelType.Communities
        assert(not C_VoiceChat.IsChannelJoinPending(channelType, "club", 20))
        A_Admin.SetChannelJoinPending(channelType, "club", 20, true)
        assert(C_VoiceChat.IsChannelJoinPending(channelType, "club", 20))
        A_Admin.SetChannelJoinPending(channelType, "club", 20, false)
        assert(not C_VoiceChat.IsChannelJoinPending(channelType, "club", 20))
        "#,
    )
    .expect("admin supplies pending community voice joins");
}

#[test]
fn admin_supplies_allowed_community_types() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        assert(C_Club.ShouldAllowClubType(Enum.ClubType.BattleNet))
        assert(C_Club.ShouldAllowClubType(Enum.ClubType.Character))
        assert(not C_Club.ShouldAllowClubType(Enum.ClubType.Other))
        A_Admin.SetClubTypeAllowed(Enum.ClubType.Character, false)
        assert(not C_Club.ShouldAllowClubType(Enum.ClubType.Character))
        A_Admin.SetClubTypeAllowed(Enum.ClubType.Guild, false)
        assert(C_Club.ShouldAllowClubType(Enum.ClubType.Guild))
        A_Admin.SetClubTypeAllowed(Enum.ClubType.Other, true)
        assert(not C_Club.ShouldAllowClubType(Enum.ClubType.Other))
        A_Admin.SetClubTypeAllowed(9999, true)
        assert(not C_Club.ShouldAllowClubType(9999))
        "#,
    )
    .expect("Guild and Other policy overrides supplied club-type state");
}

const FRIENDS_FRAME_BNET_TEST: &str = r#"
local function assertCounts(total, online, favorite, favoriteOnline)
    local actualTotal, actualOnline, actualFavorite, actualFavoriteOnline = BNGetNumFriends()
    assert(actualTotal == total and actualOnline == online)
    assert(actualFavorite == favorite and actualFavoriteOnline == favoriteOnline)
end

assertCounts(2, 1, 1, 0)
A_Admin.SetBattleNetFriendState(1, false, false, false)
assertCounts(1, 0, 1, 0)
A_Admin.SetBattleNetFriendState(1, true, true, true)
assertCounts(2, 1, 2, 1)
A_Admin.SetBattleNetFriendInvite(1, 91, "Jaina", "Jaina#1234", 1, 1760000091)
assert(BNGetNumFriendInvites() == 1)
A_Admin.SetBattleNetFriendInvite(2, 92, "Thrall", "Thrall#2345", 2, 1760000092)
assert(BNGetNumFriendInvites() == 2)
local first = C_BattleNet.GetFriendInviteInfo(1)
local second = C_BattleNet.GetFriendInviteInfo(2)
assert(first.inviteID == 91 and first.accountName == "Jaina")
assert(first.battleTag == "Jaina#1234" and first.friendLevel == 1)
assert(first.creationTimestamp == 1760000091)
assert(second.inviteID == 92 and second.accountName == "Thrall")
assert(second.battleTag == "Thrall#2345" and second.friendLevel == 2)
assert(second.creationTimestamp == 1760000092)

ToggleFriendsFrame(1)
assert(FriendsFrame:IsShown() and FriendsListFrame:IsShown())
local friends, inviteHeaders, invites = 0, 0, 0
for _, row in FriendsListFrame.ScrollBox:EnumerateDataProviderEntireRange() do
    if row.buttonType == FRIENDS_BUTTON_TYPE_BNET then friends = friends + 1 end
    if row.buttonType == FRIENDS_BUTTON_TYPE_INVITE_HEADER then inviteHeaders = inviteHeaders + 1 end
    if row.buttonType == FRIENDS_BUTTON_TYPE_INVITE then invites = invites + 1 end
end
assert(friends == 2 and inviteHeaders == 1 and invites == 2)
"#;

#[test]
fn original_friends_frame_renders_supplied_battle_net_counts_and_invites() {
    let env = load_original_friends_frame();
    env.exec(FRIENDS_FRAME_BNET_TEST)
        .expect("original FriendsFrame renders supplied Battle.net friends and invites");
    assert_eq!(env.state().borrow().bnet_selected_friend_id, Some(100001));
}

/// Friend 100001 has the online game account 200001 that can be summoned.
const GROUP_REQUESTS_TEST: &str = r#"
local index
for i = 1, BNGetNumFriends() do
    if C_BattleNet.GetFriendAccountInfo(i).bnetAccountID == 100001 then index = i end
end
GetDisplayedInviteType = function() return "REQUEST_INVITE" end
FriendsFrame_InviteOrRequestToJoin("Player-1-00000001", 200001)
FriendsFrame_InviteOrRequestToJoin("Player-1-00000001", 999999)
local row = { id = index, buttonType = FRIENDS_BUTTON_TYPE_BNET }
FriendsFrame_ClickSummonButton({ GetParent = function() return row end })
"#;

#[test]
fn original_friends_frame_records_invite_request_and_summon() {
    let env = load_original_friends_frame();
    env.exec(GROUP_REQUESTS_TEST)
        .expect("original FriendsFrame requests a group invite and a summon");
    let state = env.state().borrow();
    assert_eq!(state.legacy_bnet.group_invite_requests, [200001]);
    assert_eq!(state.legacy_bnet.summon_requests, [100001]);
}

const BATTLE_NET_CONNECTION_AND_ACCOUNT_TEST: &str = r#"
assert(BNFeaturesEnabled() == true)
assert(BNConnected() == false)
assert(BNFeaturesEnabledAndConnected() == false)
assert(select(string.char(35), BNGetInfo()) == 0)

A_Admin.SetPlayerBattleNetInfo("Malfurion#1234", 42, nil, false, false, true, false, true, true)
assert(BNConnected() == true)
assert(BNFeaturesEnabledAndConnected() == true)
assert(select(string.char(35), BNGetInfo()) == 8)
local _, tag = BNGetInfo()
assert(tag == "Malfurion#1234")

A_Admin.SetPlayerBattleNetInfo(nil, 42, nil, false, false, true, false, true, true)
local count, _, tag = select(string.char(35), BNGetInfo()), BNGetInfo()
assert(count == 8 and tag == nil)
A_Admin.SetPlayerBattleNetInfo("", 42, nil, false, false, true, false, true, true)
local _, emptyTag = BNGetInfo()
assert(emptyTag == "")

A_Admin.SetPlayerBattleNetInfo("Malfurion#1234", 42, nil, false, false, true, false, true, false)
assert(BNFeaturesEnabled() == false)
assert(BNConnected() == false)
assert(select(string.char(35), BNGetInfo()) == 0)
"#;

#[test]
fn battle_net_globals_follow_supplied_connection_and_account_state() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    {
        let mut sim = env.state().borrow_mut();
        sim.bnet_connection.connected = false;
        sim.player_bnet_account_present = false;
    }
    env.exec(BATTLE_NET_CONNECTION_AND_ACCOUNT_TEST)
        .expect("Battle.net globals follow supplied account and connection state");
}

#[test]
fn unmatched_community_voice_stream_accepts_numeric_stream_id() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(r#"assert(C_VoiceChat.GetChannelForCommunityStream("club", 20) == nil)"#)
        .expect("unmatched community voice stream returns nil");
}

fn assert_social_setting(env: &WowLuaEnv, expected: bool) {
    env.exec(&format!(
        "assert(Settings.GetSetting('PROXY_DISABLE_CHAT'):GetValue() == {expected})"
    ))
    .expect("original Social.lua disable-chat value follows supplied restrictions");
}

#[test]
fn club_stream_focus_requires_a_supplied_club_stream() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r##"
        assert(C_Club.FocusStream("guild-0", 1) == true, "supplied guild stream focuses")
        assert(C_Club.FocusStream("guild-0", 999) == false, "missing stream does not focus")
        assert(C_Club.FocusStream("missing-club", 1) == false, "missing club does not focus")
        assert(select("#", C_Club.SetAutoAdvanceStreamViewMarker("guild-0", 1)) == 0)
        assert(select("#", C_Club.UnfocusStream("guild-0", 1)) == 0)
        assert(C_Club.FocusStream("guild-0", 1) == true)
        "##,
    )
    .expect("C_Club stream focus follows the supplied Rust club model");
}

#[test]
fn communities_finder_queries_report_unmodeled_postings() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r#"
        assert(C_ClubFinder.GetRecruitingClubInfoFromClubID("guild-0") == nil)
        C_ClubFinder.SetPlayerApplicantLocaleFlags(5)
        assert(C_ClubFinder.GetPlayerApplicantLocaleFlags() == 5)
        C_ClubFinder.SetPlayerApplicantLocaleFlags(9)
        assert(C_ClubFinder.GetPlayerApplicantLocaleFlags() == 9)
        "#,
    )
    .expect("C_ClubFinder returns supplied posting state or its empty default");
}

#[test]
fn original_social_settings_reads_chat_disabled_admin_input() {
    let env = load_original_addon("Blizzard_SettingsDefinitions_Frame");
    env.exec(
        r#"
        local setting = Settings.GetSetting("PROXY_DISABLE_CHAT")
        assert(setting ~= nil, "original Social.lua registered the disable-chat setting")
        A_Admin.SetChatDisabled(false)
        assert(setting:GetValue() == false, "enabled chat remains enabled")
        A_Admin.SetChatDisabled(true)
        assert(setting:GetValue() == true, "disabled chat is reflected in the original setting")
        "#,
    )
    .expect("original Social.lua setting follows A_Admin-supplied chat-disabled state");
}

#[test]
fn original_chat_config_reads_supplied_reception() {
    with_full_game_ui(|env| {
        env.exec(
            r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrame'))
        local say = CHAT_CONFIG_CHAT_LEFT[1]
        assert(say.type == 'SAY')
        A_Admin.SetCanReceiveChat(true)
        assert(not say.disabled())
        A_Admin.SetCanReceiveChat(false)
        assert(say.disabled())
        A_Admin.SetCanReceiveChat(true)
        assert(not say.disabled())
    "#,
        )
        .unwrap();
    });
}

#[cfg(feature = "client-retail")]
#[test]
fn original_chat_config_guild_discord_label_survives_reception_changes() {
    with_full_game_ui(|env| {
        env.exec(
            r#"
        ShowUIPanel(ChatConfigFrame)
        local discord = ChatConfigChatSettingsLeftCheckbox6Check
        local officer = ChatConfigChatSettingsLeftCheckbox5Check
        for _, canReceive in ipairs({true, false}) do
            A_Admin.SetCanReceiveChat(canReceive)
            ChatConfigChatSettings_UpdateCheckboxes()
            assert(ChatConfigChatSettingsLeftCheckbox6CheckText:GetText() == 'Guild Discord Chat')
            assert(ChatConfigChatSettingsLeftCheckbox5CheckText:GetText() == OFFICER_CHAT)
            assert(discord:IsEnabled() == canReceive and officer:IsEnabled() == canReceive)
        end
    "#,
        )
        .unwrap();
    });
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn original_played_command_displays_supplied_played_seconds() {
    with_full_game_ui(|env| {
        env.exec(
            r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
        local frame = DEFAULT_CHAT_FRAME
        AddChatWindowMessages(frame:GetID(), "SAY")
        AddChatWindowMessages(frame:GetID(), "SYSTEM")
        A_Admin.FireEvent("UPDATE_CHAT_WINDOWS")
        assert(frame:IsEventRegistered("CHAT_MSG_SAY"))
        assert(frame:IsEventRegistered("TIME_PLAYED_MSG"))
        local function check(total, level, totalText, levelText)
            frame:Clear()
            A_Admin.SetTimePlayed(total, level)
            SlashCmdList.PLAYED("")
            assert(frame:GetNumMessages() == 2, "played response must display two lines")
            assert(frame:GetMessageInfo(1) == format(TIME_PLAYED_TOTAL, totalText))
            assert(frame:GetMessageInfo(2) == format(TIME_PLAYED_LEVEL, levelText))
        end
        check(90062, 62, format(TIME_DAYHOURMINUTESECOND, 1, 1, 1, 2),
            format(TIME_DAYHOURMINUTESECOND, 0, 0, 1, 2))
        check(7265, 125, format(TIME_DAYHOURMINUTESECOND, 0, 2, 1, 5),
            format(TIME_DAYHOURMINUTESECOND, 0, 0, 2, 5))
    "#,
        )
        .unwrap();
    });
}

#[cfg(any(feature = "retail-12-0-5", feature = "client-wowforever"))]
#[test]
fn original_chat_sender_decoration_reads_supplied_timerunning_membership() {
    with_full_game_ui(|env| {
        env.exec(
            r#"
        assert(C_AddOns.IsAddOnLoaded('Blizzard_ChatFrameBase'))
        local guid = 'Player-1-00000001'
        local other = 'Player-1-00000002'
        local function decorated(id)
            return ChatFrameUtil.GetDecoratedSenderName('CHAT_MSG_SAY',
                'hello', 'Timerunner', '', '', '', '', 0, 0, '', 0, 1, id)
        end
        local plain = decorated(guid)
        local otherPlain = decorated(other)
        assert(not plain:find('timerunning-glues-icon', 1, true))
        assert(not otherPlain:find('timerunning-glues-icon', 1, true))
        A_Admin.SetChatTimerunningPlayer(guid, true)
        assert(decorated(guid):find('timerunning-glues-icon', 1, true))
        assert(decorated(other) == otherPlain)
        A_Admin.SetChatTimerunningPlayer(guid, false)
        assert(decorated(guid) == plain)
    "#,
        )
        .unwrap();
    });
}

#[test]
#[cfg(feature = "client-retail")]
fn original_newcomer_channel_detects_supplied_ruleset() {
    with_full_game_ui(|env| {
        env.exec(r#"
            local frame = { zoneChannelList = { 471 } }
            local mentor = Enum.ChatChannelRuleset.Mentor
            JoinChannelByName('Mentor Test')
            A_Admin.SetChatChannelRuleset(471, 'Mentor Test', mentor)
            assert(ChatFrameUtil.HasNewcomerChannelEnabled(frame))
            assert(ChatFrameUtil.GetFirstChannelIDOfChannelMatchingRuleset(mentor) == GetChannelName('Mentor Test'))
            A_Admin.SetChatChannelRuleset(471, 'Mentor Test', Enum.ChatChannelRuleset.None)
            assert(not ChatFrameUtil.HasNewcomerChannelEnabled(frame))
            assert(ChatFrameUtil.GetFirstChannelIDOfChannelMatchingRuleset(mentor) == nil)
        "#).unwrap();
    });
}

#[test]
#[cfg(feature = "client-retail")]
fn original_graduation_message_uses_server_channel_shortcut() {
    with_full_game_ui(|env| {
        env.exec(
            r#"
            LeaveChannelByName('General')
            assert(C_ChatInfo.GetGeneralChannelLocalID() == nil)
            local frame = DEFAULT_CHAT_FRAME
            for _, observation in ipairs({{471, 'Test-General-A'}, {472, 'Test-General-B'}}) do
                local id, shortcut = unpack(observation)
                A_Admin.SetGeneralChannelID(id)
                A_Admin.SetChatChannelShortcut(id, shortcut)
                ChatFrameUtil.ShowNewcomerGraduation('Join with %s')
                local expected = ('Join with %s %s'):format(SLASH_JOIN1, shortcut)
                assert(frame:GetMessageInfo(frame:GetNumMessages()) == expected)
            end
        "#,
        )
        .unwrap();
    });
}

#[test]
#[cfg(feature = "client-retail")]
fn original_unit_popup_targets_only_retained_chat_lines() {
    with_full_game_ui(|env| {
        env.exec(
            r#"
            local guid = UnitGUID('player')
            for _, line in ipairs({631, 632}) do
                local context = {lineID = line, guid = guid}
                A_Admin.SetChatLineRetained(line, true)
                local location = UnitPopupSharedUtil.TryCreatePlayerLocation(context)
                assert(location:IsChatLineID() and location:GetChatLineID() == line)
                A_Admin.SetChatLineRetained(line, false)
                location = UnitPopupSharedUtil.TryCreatePlayerLocation(context)
                assert(location:IsGUID() and location:GetGUID() == guid)
            end
        "#,
        )
        .unwrap();
    });
}

#[test]
#[cfg(feature = "client-retail")]
fn original_chat_rewrite_restores_retained_text() {
    with_full_game_ui(|env| {
        env.exec(
            r#"
        assert(LinkUtil.IsLinkHandlerRegistered(LinkTypes.CensoredMessageRewrite))
        A_Admin.SetManualClock(100)
        local frame = DEFAULT_CHAT_FRAME
        for id, text in pairs({[281] = 'See you at the bank', [492] = 'Meet at the inn'}) do
            A_Admin.SetRetainedChatLineText(id, text)
            local link = ('censoredmessagerewrite:%d:1:Friend'):format(id)
            assert(LinkUtil.ProcessLink(link, '', {frame = frame}) == LinkProcessorResponse.Handled)
            A_Admin.AdvanceTime(0.2)
            local edit = ChatFrameUtil.ChooseBoxForSend(frame)
            assert(edit:GetText() == text, "rewrite text: "..edit:GetText())
            assert(edit:GetTellTarget() == "Friend" and edit:GetChatType() == "WHISPER")
            A_Admin.SetChatLineRetained(id, false)
            assert(C_ChatInfo.GetChatLineText(id) == nil)
        end
        "#,
        )
        .unwrap();
    });
}

#[test]
fn original_chat_uncensor_reveals_selected_lines() {
    with_full_game_ui(|env| {
        env.exec(r#"
            for _, id in ipairs({281, 492}) do
                A_Admin.SetRetainedChatLineText(id, 'A message ' .. id)
                A_Admin.SetChatLineCensored(id, true)
            end
            assert(C_ChatInfo.IsChatLineCensored(281) and C_ChatInfo.IsChatLineCensored(492))
            for _, id in ipairs({281, 492}) do
                assert(LinkUtil.ProcessLink('censoredmessage:' .. id, '', {}) == LinkProcessorResponse.Handled)
                assert(not C_ChatInfo.IsChatLineCensored(id), 'uncensor did not clear selected line ' .. id)
                assert(C_ChatInfo.IsChatLineCensored(492) == (id == 281))
            end
        "#).unwrap();
    });
}

#[test]
fn original_chat_rewrite_drops_selected_pending_messages() {
    with_full_game_ui(|env| {
        env.exec(CAUTIONARY_REWRITE).unwrap();
    });
}

const CAUTIONARY_REWRITE: &str = r#"
    local ids = {631, 632}
    for _, id in ipairs(ids) do
        A_Admin.SetCautionaryChatMessagePending(id)
    end
    for _, id in ipairs(ids) do
        assert(A_Admin.GetCautionaryChatMessageResponse(id))
        local link = ('censoredmessagerewrite:%d:%d:Friend'):format(id, id)
        assert(LinkUtil.ProcessLink(link, '', {}) == LinkProcessorResponse.Handled)
        local pending, response = A_Admin.GetCautionaryChatMessageResponse(id)
        assert(not pending and response == false, 'rewrite did not drop pending message ' .. id)
        assert(A_Admin.GetCautionaryChatMessageResponse(632) == (id == 631))
    end
"#;

#[test]
fn original_chat_confirm_requests_selected_pending_messages() {
    with_full_game_ui(|env| {
        env.exec(CAUTIONARY_CONFIRM).unwrap();
    });
}

const CAUTIONARY_CONFIRM: &str = r#"
    local ids = {731, 732}
    for _, id in ipairs(ids) do
        A_Admin.SetCautionaryChatMessagePending(id)
    end
    for _, id in ipairs(ids) do
        assert(A_Admin.GetCautionaryChatMessageResponse(id))
        local link = ('censoredmessageconfirmsend:%d:%d:Friend'):format(id, id)
        assert(LinkUtil.ProcessLink(link, '', {}) == LinkProcessorResponse.Handled)
        local pending, response = A_Admin.GetCautionaryChatMessageResponse(id)
        assert(not pending and response == true, 'confirm did not request pending message ' .. id)
        assert(A_Admin.GetCautionaryChatMessageResponse(732) == (id == 731))
    end
"#;
