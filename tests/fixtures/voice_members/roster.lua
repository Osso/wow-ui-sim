local entry = CreateFromMixins(CommunitiesMemberListEntryMixin)
for _, record in ipairs({{"Player-1-00000007", 7, true}, {"Player-1-00000012", 12, false}}) do
    entry.memberInfo = {guid = record[1]}
    entry:UpdateVoiceMemberInfo(1)
    assert(entry.voiceMemberID == record[2])
    assert(entry.voiceMemberInfo.memberID == record[2])
    assert(entry.voiceActive == record[3])
end
local button = CreateFromMixins(ChannelRosterButtonMixin)
button:SetVoiceChannelID(1)
button:SetVoiceMemberID(7)
assert(button:IsLocalPlayer() == true)
button:SetVoiceMemberID(12)
assert(button:IsLocalPlayer() == false)
local manager = CreateFromMixins(VoiceActivityManagerMixin)
manager.ShowNotifications = function() end
manager.ReleaseNotifications = function() end
manager:OnVoiceChatChannelTransmitChanged(1, true)
assert(manager.localPlayerTransmittingInfo.memberID == 7)
manager:OnVoiceChatChannelTransmitChanged(2, true)
assert(manager.localPlayerTransmittingInfo.memberID == 23)
