local parent = CreateFromMixins(UnitPopupVoiceLevelsMixin)
local slider = CreateFromMixins(PropertyBindingMixin, UnitPopupVoiceMemberInfoMixin, UnitPopupVoiceUserVolumeSliderMixin)
slider.GetParent = function() return parent end
slider:OnLoad()
local mute = CreateFromMixins(RosterMemberMuteButtonMixin)
mute.GetMemberPlayerLocation = function() return parent:GetContextData().playerLocation end
mute.GetVoiceMemberID = function() return parent:GetVoiceMemberID() end
mute.GetVoiceChannelID = function() return parent:GetVoiceChannelID() end
local eventFrame = CreateFrame("Frame")
local muted, volumes = {}, {}
eventFrame:RegisterEvent("VOICE_CHAT_CHANNEL_MEMBER_MUTE_FOR_ME_CHANGED")
eventFrame:RegisterEvent("VOICE_CHAT_CHANNEL_MEMBER_VOLUME_CHANGED")
eventFrame:SetScript("OnEvent", function(self, event, memberID, channelID, value)
    local events = event == "VOICE_CHAT_CHANNEL_MEMBER_MUTE_FOR_ME_CHANGED" and muted or volumes
    events[channelID .. ":" .. memberID] = value
end)
for _, record in ipairs({{"Player-1-00000019", 19, false, 35, 41}, {"Player-1-00000012", 12, true, 85, 67}}) do
    parent:SetContextData({playerLocation = PlayerLocation:CreateFromGUID(record[1]), voiceMemberID = record[2], voiceChannelID = 1})
    assert(mute:IsMuted() == record[3])
    assert(mute:IsSilenced() == record[3])
    mute:ToggleMuted()
    assert(mute:IsMuted() == not record[3])
    assert(mute:IsSilenced() == record[3])
    assert(slider:CallAccessor() == record[4])
    slider:CallMutator(record[5])
    assert(slider:CallAccessor() == record[5])
end
local other = CreateFromMixins(CommunitiesMemberListEntryMixin)
other.memberInfo = {guid = "Player-1-00000012"}
other:UpdateVoiceMemberInfo(2)
assert(other.voiceMemberID == 39 and other.voiceMemberInfo.isMutedForMe == false)
assert(muted["1:19"] == true and muted["1:12"] == false and muted["2:39"] == false)
assert(volumes["1:19"] == 41 and volumes["1:12"] == 67 and volumes["2:39"] == 67)
eventFrame:UnregisterAllEvents()
