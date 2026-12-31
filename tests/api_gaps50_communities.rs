//! Community windows of every client that has `Blizzard_Communities`.
#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    classic_client_api
))]

#[cfg(not(classic_client_api))]
#[path = "common/prefork_full_ui_preload.rs"]
mod preload;
#[cfg(classic_client_api)]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::c_api::club_model::{Club, MEMBER, Member, OWNER};
use wow_ui_sim::c_api::club_self_invitations::{InvitedClub, SelfInvitation};
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(not(classic_client_api))]
fn game_ui() -> WowLuaEnv {
    preload::load_full_game_ui().expect("load selected game UI")
}

#[cfg(classic_client_api)]
fn game_ui() -> WowLuaEnv {
    selected_game_ui::load_selected_game_ui("", &["Blizzard_Communities"])
}

fn communities() -> WowLuaEnv {
    let env = game_ui();
    env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_Communities'))")
        .unwrap();
    env
}

const ORIGINAL_STREAM_PREFERENCES_AND_REMOVAL: &str = r#"
        C_Club.CreateClub('Lane streams', 'Lane', '', Enum.ClubType.Character, 7)
        local club
        for _, row in ipairs(C_Club.GetSubscribedClubs()) do
            if row.name == 'Lane streams' then club = row.clubId end
        end
        assert(club)
        C_Club.CreateStream(club, 'Raids', 'Weekend', false)
        C_Club.CreateStream(club, 'Crafting', 'Orders', true)
        local streams = C_Club.GetStreams(club)
        assert(#streams == 2 and streams[1].name == 'Raids' and streams[2].name == 'Crafting')
        assert(streams[1].streamType == Enum.ClubStreamType.Other)
        local a, b = streams[1].streamId, streams[2].streamId
        assert(a ~= b and streams[2].leadersAndModeratorsOnly)
        C_Club.EditStream(club, a, 'Progression', nil, true)
        C_Club.EditStream(club, b, nil, 'Guild commissions', false)
        assert(C_Club.GetStreamInfo(club,a).name == 'Progression')
        assert(C_Club.GetStreamInfo(club,a).subject == 'Weekend')
        assert(C_Club.GetStreamInfo(club,b).subject == 'Guild commissions')
        assert(not C_Club.GetStreamInfo(club,b).leadersAndModeratorsOnly)
        local dialog = CommunitiesFrame.NotificationSettingsDialog
        dialog.clubId = club
        dialog:Refresh()
        dialog.ScrollFrame.Child.QuickJoinButton:SetChecked(true)
        dialog:SetAll(Enum.ClubStreamNotificationFilter.All)
        dialog:SaveSettings()
        local settings = C_Club.GetClubStreamNotificationSettings(club)
        assert(#settings == 2 and settings[1].filter == 2 and settings[2].filter == 2)
        assert(C_Club.GetClubInfo(club).socialQueueingEnabled == true)
        dialog.ScrollFrame.Child.QuickJoinButton:SetChecked(false)
        dialog:SetAll(Enum.ClubStreamNotificationFilter.Mention)
        dialog:SaveSettings()
        settings = C_Club.GetClubStreamNotificationSettings(club)
        assert(#settings == 2 and settings[1].filter == 1 and settings[2].filter == 1)
        assert(C_Club.GetClubInfo(club).socialQueueingEnabled == false)
        StaticPopupDialogs.CONFIRM_DESTROY_COMMUNITY_STREAM.OnAccept(nil, {clubId=club,streamId=a})
        assert(C_Club.GetStreamInfo(club,a) == nil and C_Club.GetStreamInfo(club,b).name == 'Crafting')
        StaticPopupDialogs.CONFIRM_DESTROY_COMMUNITY_STREAM.OnAccept(nil, {clubId=club,streamId=b})
        assert(#C_Club.GetStreams(club) == 0 and #C_Club.GetClubStreamNotificationSettings(club) == 0)
    "#;

#[test]
fn original_stream_preferences_and_removal() {
    let env = communities();
    env.exec(ORIGINAL_STREAM_PREFERENCES_AND_REMOVAL).unwrap();
}

fn invitation(id: &str, name: &str) -> SelfInvitation {
    SelfInvitation {
        id: format!("invite-{id}"),
        club: InvitedClub {
            id: id.into(),
            name: name.into(),
            description: format!("About {name}"),
            broadcast: format!("Welcome to {name}"),
            club_type: 0,
            avatar_id: 7,
        },
        inviter: Member::new(&format!("owner-{id}"), name, OWNER, false),
        leaders: vec![],
    }
}

const ORIGINAL_INVITATION_ACTIONS_AND_CLUB_REMOVAL: &str = r#"
        local frame = CommunitiesFrame.InvitationFrame
        frame.clubId = 'accepted-a'
        frame:OnEvent('CLUB_MEMBERS_UPDATED', 'accepted-a')
        assert(frame.Name:GetText() == 'Orchard')
        frame:AcceptInvitation()
        assert(C_Club.GetInvitationInfo('accepted-a') == nil)
        assert(C_Club.GetClubInfo('accepted-a').name == 'Orchard')
        assert(C_Club.GetMemberInfoForSelf('accepted-a').role == Enum.ClubRoleIdentifier.Member)
        frame.clubId = 'declined-b'
        frame:OnEvent('CLUB_MEMBERS_UPDATED', 'declined-b')
        assert(frame.Name:GetText() == 'Workshop')
        frame:DeclineInvitation()
        assert(C_Club.GetInvitationInfo('declined-b') == nil and C_Club.GetClubInfo('declined-b') == nil)
        StaticPopupDialogs.CONFIRM_LEAVE_COMMUNITY.OnAccept(nil, {clubId='accepted-a'})
        assert(C_Club.GetClubInfo('accepted-a') == nil)
    "#;

#[test]
fn original_invitation_actions_and_club_removal() {
    let env = communities();
    env.state().borrow_mut().clubs.self_invitations = vec![
        invitation("accepted-a", "Orchard"),
        invitation("declined-b", "Workshop"),
    ];
    env.exec(ORIGINAL_INVITATION_ACTIONS_AND_CLUB_REMOVAL)
        .unwrap();
}

const ORIGINAL_FAVORITE_AND_DESTROY_ACTIONS: &str = r#"
        C_Club.CreateClub('Favorite A', 'A', '', Enum.ClubType.Character, 7)
        C_Club.CreateClub('Favorite B', 'B', '', Enum.ClubType.Character, 7)
        local a,b
        for _, row in ipairs(C_Club.GetSubscribedClubs()) do
            if row.name == 'Favorite A' then a = row.clubId end
            if row.name == 'Favorite B' then b = row.clubId end
        end
        local list = CommunitiesFrame.CommunitiesList
        C_Club.SetFavorite(a, true)
        assert(list:IsClubFavorite(C_Club.GetClubInfo(a)))
        assert(not list:IsClubFavorite(C_Club.GetClubInfo(b)))
        C_Club.SetFavorite(a, false)
        C_Club.SetFavorite(b, true)
        assert(not list:IsClubFavorite(C_Club.GetClubInfo(a)))
        assert(list:IsClubFavorite(C_Club.GetClubInfo(b)))
        StaticPopupDialogs.CONFIRM_LEAVE_AND_DESTROY_COMMUNITY.OnAccept(nil, {clubId=a})
        assert(C_Club.GetClubInfo(a) == nil and C_Club.GetClubInfo(b).name == 'Favorite B')
        StaticPopupDialogs.CONFIRM_LEAVE_AND_DESTROY_COMMUNITY.OnAccept(nil, {clubId=b})
        assert(C_Club.GetClubInfo(b) == nil)
    "#;

#[test]
fn original_favorite_and_destroy_actions() {
    let env = communities();
    env.exec(ORIGINAL_FAVORITE_AND_DESTROY_ACTIONS).unwrap();
}

fn seed_chat_community(env: &WowLuaEnv, id: &str) {
    env.state().borrow_mut().clubs.clubs.insert(
        id.into(),
        Club {
            id: id.into(),
            name: id.into(),
            description: String::new(),
            club_type: 1,
            avatar_id: 7,
            members: vec![Member::new(&format!("owner-{id}"), "Player", OWNER, true)],
            candidates: Default::default(),
            invitations: Vec::new(),
            streams: Vec::new(),
        },
    );
}

/// `C_ChatInfo.GetClubStreamIDs` is a modern name; the older clients list the streams.
const ORIGINAL_CHAT_CHANNELS: &str = r#"
    local streamIDs = C_ChatInfo.GetClubStreamIDs or function(club)
        local ids = {}
        for _, stream in ipairs(C_Club.GetStreams(club)) do table.insert(ids, stream.streamId) end
        return ids
    end
    local function add_channel(club, name)
        C_Club.CreateStream(club, name, '', false)
        local streams = C_Club.GetStreams(club)
        local stream = streams[#streams].streamId
        ChatFrameUtil.AddNewCommunitiesChannel(1, club, stream, false)
        local channel = ChatFrameUtil.GetCommunitiesChannelName(club, stream)
        assert(ChatFrame1:ContainsChannel(channel))
        assert(GetChannelName(channel) > 0)
        return channel, stream
    end
    local a, idA = add_channel('chat-alpha', 'Raids')
    local b, idB = add_channel('chat-alpha', 'Crafting')
    local c, idC = add_channel('chat-beta', 'Mythic')
    local ids = streamIDs('chat-alpha')
    assert(#ids == 2 and ids[1] == idA and ids[2] == idB)
    ids = streamIDs('chat-beta')
    assert(#ids == 1 and ids[1] == idC)
    StaticPopupDialogs.CONFIRM_LEAVE_AND_DESTROY_COMMUNITY.OnAccept(nil, {clubId='chat-alpha'})
    -- Only the modern `ChatFrameOverrides.lua` takes the channels of a left community off a frame.
    local kept = C_ChatInfo.GetClubStreamIDs == nil
    assert(ChatFrame1:ContainsChannel(a) == kept and ChatFrame1:ContainsChannel(b) == kept)
    assert(ChatFrame1:ContainsChannel(c))
    assert(#streamIDs('chat-alpha') == 0 and GetChannelName(a) == 0)
    assert(streamIDs('chat-beta')[1] == idC)
    StaticPopupDialogs.CONFIRM_LEAVE_AND_DESTROY_COMMUNITY.OnAccept(nil, {clubId='chat-beta'})
    assert(ChatFrame1:ContainsChannel(c) == kept and #streamIDs('chat-beta') == 0)
"#;

#[test]
fn original_chat_frame_removes_joined_community_channels() {
    let env = communities();
    seed_chat_community(&env, "chat-alpha");
    seed_chat_community(&env, "chat-beta");
    env.exec(ORIGINAL_CHAT_CHANNELS).unwrap();
}

const ORIGINAL_TICKET_MANAGER: &str = r#"
    local function createClub(name)
        C_Club.CreateClub(name, name, '', Enum.ClubType.Character, 7)
        for _, club in ipairs(C_Club.GetSubscribedClubs()) do
            if club.name == name then return club.clubId end
        end
    end
    local a,b = createClub('Ticket A'), createClub('Ticket B')
    for _, id in ipairs({a,b}) do A_Admin.SetClubTicketPrivileges(id, true, true, true) end
    local dialog = CommunitiesTicketManagerDialog
    dialog:SetClubId(a)
    dialog:GenerateLink(2, 3600)
    dialog:SetClubId(b)
    dialog:GenerateLink(0, 0)
    dialog:Show()
    local second = dialog:GetFirstTicketInfo()
    assert(second.allowedRedeemCount == 0 and second.expirationTime == 0)
    assert(dialog.UsesText:GetText() == COMMUNITIES_INVITE_MANAGER_USES_UNLIMITED)
    assert(dialog.ExpiresText:GetText() == COMMUNITIES_INVITE_MANAGER_EXPIRES_NEVER)
    dialog:Hide()
    dialog:SetClubId(a)
    dialog:Show()
    local first = dialog:GetFirstTicketInfo()
    assert(first.ticketId ~= second.ticketId and first.allowedRedeemCount == 2)
    assert(first.expirationTime - first.creationTime == 3600000000)
    assert(tonumber(dialog.UsesText:GetText()) == 2)
    local function revoke(expected)
        local entry
        dialog.InviteManager.ScrollBox:ForEachFrame(function(frame, data)
            if data.ticketId == expected then entry = frame end
        end)
        assert(entry, 'original ticket entry not realized')
        entry:RevokeTicket()
        assert(#C_Club.GetTickets(dialog:GetClubId()) == 0)
        assert(#dialog:GetTickets() == 0)
    end
    revoke(first.ticketId)
    assert(C_Club.GetTickets(b)[1].ticketId == second.ticketId)
    dialog:Hide()
    dialog:SetClubId(b)
    dialog:Show()
    revoke(second.ticketId)
    dialog:Hide()
"#;

#[test]
fn original_ticket_manager_generates_reads_and_revokes_distinct_links() {
    communities().exec(ORIGINAL_TICKET_MANAGER).unwrap();
}

const ORIGINAL_TICKET_HYPERLINK: &str = r#"
    local success = Enum.ClubErrorType.ErrorCommunitiesNone
    A_Admin.SetClubTicketOffer('offer-a', success, false, 'remote-a', 'Orchard', 'Apples', Enum.ClubType.Character, 7, 'Welcome')
    A_Admin.SetClubTicketOffer('offer-b', success, false, 'remote-b', 'Workshop', 'Tools', Enum.ClubType.Character, 8, 'Welcome')
    local list = CommunitiesFrame.CommunitiesList
    local frame = CommunitiesFrame.TicketFrame
    for _, pair in ipairs({{'offer-a', 'remote-a', 'Orchard'}, {'offer-b', 'remote-b', 'Workshop'}}) do
        assert(C_Club.GetLastTicketResponse(pair[1]) == nil)
        CommunitiesHyperlink.OnClickLink(pair[1])
        local entry = list:GetTicketInfoForClubId(pair[2])
        assert(entry and entry.ticketId == pair[1] and entry.clubInfo.name == pair[3])
        assert(frame.Name:GetText() == pair[3])
        frame:AcceptTicket()
        assert(list:GetTicketInfoForClubId(pair[2]) == nil)
    end
    local requested = A_Admin.GetClubTicketRequests(false)
    local redeemed = A_Admin.GetClubTicketRequests(true)
    assert(#requested == 2 and requested[1] == 'offer-a' and requested[2] == 'offer-b')
    assert(#redeemed == 2 and redeemed[1] == 'offer-a' and redeemed[2] == 'offer-b')
"#;

#[test]
fn original_ticket_hyperlink_displays_and_redeems_distinct_remote_offers() {
    communities().exec(ORIGINAL_TICKET_HYPERLINK).unwrap();
}

const ORIGINAL_CLUB_SETTINGS: &str = r#"
    C_Club.CreateClub('Settings A', 'Alpha', '', Enum.ClubType.Character, 7)
    C_Club.CreateClub('Settings B', 'Beta', '', Enum.ClubType.Character, 8)
    local a,b
    for _, club in ipairs(C_Club.GetSubscribedClubs()) do
        if club.name == 'Settings A' then a = club.clubId end
        if club.name == 'Settings B' then b = club.clubId end
    end
    C_Club.EditClub(a,nil,nil,nil,nil,nil,true)
    C_Club.EditClub(b,nil,nil,nil,nil,nil,true)
    A_Admin.SetClubOppositeFactionMembers(a,true)
    A_Admin.SetClubOppositeFactionMembers(b,false)
    local d = CommunitiesSettingsDialog
    d:SetClubId(a)
    assert(d.ShortNameEdit:GetText() == 'Alpha')
    assert(d.CrossFactionToggle.CheckButton:GetChecked() and not d.CrossFactionToggle.CheckButton:IsEnabled())
    d:SetClubId(b)
    assert(d.ShortNameEdit:GetText() == 'Beta')
    assert(d.CrossFactionToggle.CheckButton:GetChecked() and d.CrossFactionToggle.CheckButton:IsEnabled())
    d.NameEdit:SetText('Changed B')
    d.ShortNameEdit:SetText('CB')
    d.Description.EditBox:SetText('New description')
    d.MessageOfTheDay.EditBox:SetText('Welcome B')
    d.CrossFactionToggle.CheckButton:SetChecked(false)
    CommunitiesSettingsDialogAcceptButton_OnClick(d.Accept)
    local ca,cb = C_Club.GetClubInfo(a), C_Club.GetClubInfo(b)
    assert(ca.name == 'Settings A' and ca.shortName == 'Alpha' and ca.crossFaction)
    assert(cb.name == 'Changed B' and cb.shortName == 'CB' and not cb.crossFaction)
    assert(cb.description == 'New description' and cb.broadcast == 'Welcome B')
    A_Admin.SetClubNameResultText(Enum.ValidateNameResult.NoName, 'Supply a community name')
    d:SetClubId(b)
    d.NameEdit:SetText('')
    CommunitiesSettingsDialogAcceptButton_OnEnter(d.Accept)
    assert(GameTooltip:IsShown())
"#;

#[test]
fn original_club_settings_projects_edits_faction_and_validation() {
    let env = communities();
    env.exec(ORIGINAL_CLUB_SETTINGS).unwrap();
    {
        let sim = env.state().borrow();
        let id = sim.widgets.get_id_by_name("GameTooltip").unwrap();
        assert!(
            sim.tooltips[&id].lines[0]
                .left_text
                .contains("Supply a community name")
        );
    }
    env.exec(
        r#"
        local d = CommunitiesSettingsDialog
        d.NameEdit:SetText('Valid Name')
        CommunitiesSettingsDialogAcceptButton_OnEnter(d.Accept)
        assert(not GameTooltip:IsShown())
    "#,
    )
    .unwrap();
}
