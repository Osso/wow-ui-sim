local manager = CreateFromMixins(VoiceActivityManagerMixin)
local alice, bob = {}, {}
manager.CreateNotification = function(self, memberID, channelID, template, isLocalPlayer, frame)
    return memberID, false
end
manager.guidToExternalNotificationInfo = {
    ["Player-1-00000007"] = {[alice] = {callback = function(frame, notification) frame.member = notification end}},
    ["Player-1-00000012"] = {[bob] = {callback = function(frame, notification) frame.member = notification end}},
}
manager:ShowExternalNotifications(7, 1, true)
assert(alice.member == 7 and bob.member == nil)
manager:ShowExternalNotifications(12, 1, false)
assert(bob.member == 12 and alice.member == 7)
local chat = DEFAULT_CHAT_FRAME
local count = chat:GetNumMessages()
ChannelFrameMixin.OnMemberActiveStateChanged({}, 7, 1, true)
assert(chat:GetNumMessages() == count)
ChannelFrameMixin.OnMemberActiveStateChanged({}, 12, 1, true)
assert(chat:GetMessageInfo(chat:GetNumMessages()) == VOICE_CHAT_CHANNEL_ANNOUNCE_MEMBER_ACTIVE:format("Bob"))
ChannelFrameMixin.OnMemberActiveStateChanged({}, 19, 1, false)
assert(chat:GetMessageInfo(chat:GetNumMessages()) == VOICE_CHAT_CHANNEL_ANNOUNCE_MEMBER_LEFT:format("Eve"))
