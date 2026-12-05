local c = C_VoiceChat.GetChannelForChannelType(2)
        assert(c.channelID == 71 and c.name == 'Raid Voice' and c.volume == 0.75)
        assert(c.isActive and c.isTransmitting and not c.isMuted)
        assert(#c.members == 1 and c.members[1].memberID == 9 and c.members[1].isSpeaking)
        c.members[1].memberID = 99
        c.name = 'Changed'
        local same = C_VoiceChat.GetChannelForCommunityStream('9007199254740993', '20')
        assert(same.channelID == 71 and same.name == 'Raid Voice' and same.members[1].memberID == 9)
        assert(select('#', C_VoiceChat.GetChannelForCommunityStream('9007199254740992', '20')) == 0)
