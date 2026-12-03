#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

#[path = "common/prefork_full_ui_preload.rs"]
mod preload;

use wow_ui_sim::c_api::club_model::{MEMBER, Member, OWNER};
use wow_ui_sim::c_api::club_self_invitations::{InvitedClub, SelfInvitation};
use wow_ui_sim::lua_api::WowLuaEnv;

fn communities() -> WowLuaEnv {
    let env = preload::load_full_game_ui().expect("load selected game UI");
    env.exec("assert(C_AddOns.IsAddOnLoaded('Blizzard_Communities'))")
        .unwrap();
    env
}

#[test]
fn original_stream_preferences_and_removal() {
    let env = communities();
    env.exec(r#"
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
    "#).unwrap();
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

#[test]
fn original_invitation_actions_and_club_removal() {
    let env = communities();
    env.state().borrow_mut().clubs.self_invitations = vec![
        invitation("accepted-a", "Orchard"),
        invitation("declined-b", "Workshop"),
    ];
    env.exec(r#"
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
    "#).unwrap();
}

#[test]
fn original_favorite_and_destroy_actions() {
    let env = communities();
    env.exec(
        r#"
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
    "#,
    )
    .unwrap();
}
