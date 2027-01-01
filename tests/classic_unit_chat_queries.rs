//! Unit presentation and chat type queries that Mists, Era and Anniversary declare
//! (`UnitDocumentation.lua`, `ChatInfoDocumentation.lua`) and their stock UI calls.
#![cfg(classic_client_api)]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;

fn run(lua: &str) {
    let env = classic_env();
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
}

#[test]
fn a_name_plate_shows_the_name_that_the_unit_displays() {
    run(r#"
        local frame = {unit = 'player', optionTable = {displayName = true, displayNameByPlayerNameRules = true}}
        assert(ShouldShowName(frame) == true)
        A_Admin.SetUnitObservations('{"units":{"player":{"showName":false,"widgetSet":17,"widgetsOnly":true,"pvpClassification":2}}}')
        assert(not ShouldShowName(frame))
        assert(UnitWidgetSet('player') == 17 and UnitNameplateShowsWidgetsOnly('player') == true)
        assert(UnitPvpClassification('player') == 2)
        A_Admin.SetUnitObservations('{}')
        assert(UnitWidgetSet('player') == nil and UnitNameplateShowsWidgetsOnly('player') == false)
        assert(UnitIsTrivial('player') == false and UnitNumPowerBarTimers('player') == 0)
        assert(UnitIsPVPSanctuary() == false)
    "#);
}

#[test]
fn only_party_channels_support_voice_from_a_text_button() {
    run(r#"
        local kinds = Enum.ChatChannelType
        local function voice(kind)
            return ChannelButtonTextMixin.ChannelSupportsVoice({GetChannelType = function() return kind end})
        end
        UIParentLoadAddOn('Blizzard_Channels')
        assert(voice(kinds.PrivateParty) and voice(kinds.PublicParty))
        assert(not voice(kinds.Custom) and not voice(kinds.Communities) and not voice(kinds.None))
        assert(C_ChatInfo.GetChatTypeName(GetChatTypeIndex('GUILD')) == 'GUILD')
        assert(C_ChatInfo.GetChatTypeName(0) == nil)
    "#);
}

#[test]
fn names_that_the_classic_clients_lack_stay_absent() {
    run(r#"
        assert(UnitIsMercenary == nil and UnitChromieTimeID == nil)
        assert(UnitInPartyShard == nil and UnitAlliedRaceInfo == nil)
        assert(AcknowledgeAutoAcceptQuest == nil and QuestGetAutoAccept == nil)
        assert(ProcessQuestLogRewardFactions == nil)
        assert(GetUnitHealthModifier('pet') == 1 and GetUnitPowerModifier('pet') == 1)
    "#);
}

/// `PartyMemberFrame.lua`, `UpdateNotPresentIcon`.
#[test]
fn a_party_member_in_another_group_has_the_group_icon() {
    run(r#"
        A_Admin.SetPartySize(4)
        PartyFrame:UpdatePartyFrames()
        local member = PartyFrame.MemberFrame1
        A_Admin.SetUnitInOtherParty("party1", true)
        assert(member.NotPresentIcon:IsShown())
        assert(member.NotPresentIcon.tooltip == PARTY_IN_PUBLIC_GROUP_MESSAGE)
        assert(math.abs(member:GetAlpha() - 0.6) < 0.01)
        A_Admin.SetUnitInOtherParty("party1", false)
        assert(not member.NotPresentIcon:IsShown() and member:GetAlpha() == 1)
    "#);
}

/// The glue screens start and stop music and ambience.
#[test]
fn glue_audio_requests_reach_the_host() {
    let env = classic_env();
    env.exec(
        r#"
        PlayGlueMusic(701)
        PlayGlueAmbience(702, 2)
        StopGlueMusic()
        local ok, message = pcall(PlayGlueMusic)
        assert(not ok and message:find("Usage: PlayGlueMusic(soundKitID)", 1, true), message)
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));
    assert!(!env.state().borrow().glue_state.audio.requests.is_empty());
}
