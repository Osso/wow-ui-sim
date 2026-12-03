#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::panel_fixtures::setup_env;

const CASE: &str = r#"
    SlashCmdList.JOIN('SimulationAlpha')
    SlashCmdList.JOIN('SimulationBeta')
    local alpha = GetChannelName('SimulationAlpha')
    local beta = GetChannelName('SimulationBeta')
    assert(alpha > 0 and beta > 0 and alpha ~= beta)
    SetSelectedDisplayChannel(alpha)
    assert(GetSelectedDisplayChannel() == alpha and IsDisplayChannelOwner() and IsDisplayChannelModerator())
    ChannelInvite('SimulationAlpha','Alice')
    ChannelInvite('SimulationAlpha','Bob')
    assert(GetNumChannelMembers()==3)
    ChannelBan('SimulationAlpha','Bob')
    ChannelInvite('SimulationAlpha','Bob')
    assert(GetNumChannelMembers()==2)
    ChannelUnban('SimulationAlpha','Bob')
    ChannelInvite('SimulationAlpha','Bob')
    assert(GetNumChannelMembers()==3)
    local notices={}
    EventRegistry:RegisterFrameEventAndCallback('CHAT_MSG_CHANNEL_NOTICE_USER', function(_, reason, player, language, channel)
        notices[#notices+1]={reason=reason,channel=channel}
    end)
    SlashCmdList.CHAT_ANNOUNCE('SimulationAlpha')
    assert(#notices==1 and notices[1].reason=='ANNOUNCEMENTS_OFF' and notices[1].channel==alpha..'. SimulationAlpha')
    SlashCmdList.CHAT_ANNOUNCE('SimulationAlpha')
    assert(#notices==2 and notices[2].reason=='ANNOUNCEMENTS_ON' and notices[2].channel==alpha..'. SimulationAlpha')
    SetChannelOwner('SimulationAlpha','Alice')
    assert(not IsDisplayChannelOwner() and not IsDisplayChannelModerator())
    SetSelectedDisplayChannel(beta)
    assert(GetSelectedDisplayChannel()==beta and IsDisplayChannelOwner() and IsDisplayChannelModerator())
    assert(GetNumChannelMembers()==1)
    SlashCmdList.LEAVE('SimulationAlpha')
    assert(GetChannelName('SimulationAlpha')==0)
    beta=GetChannelName('SimulationBeta')
    assert(GetSelectedDisplayChannel()==beta)
    LeaveChannelByLocalID(beta)
    assert(GetChannelName('SimulationBeta')==0 and GetSelectedDisplayChannel()==nil)
    -- R88h137: no selected row has no nonzero member-count source.
    assert(GetNumChannelMembers()==nil and not IsDisplayChannelOwner() and not IsDisplayChannelModerator())
"#;

#[test]
fn original_channel_commands_update_local_membership_and_selection() {
    let env = setup_env();
    env.exec(CASE).unwrap();
}
