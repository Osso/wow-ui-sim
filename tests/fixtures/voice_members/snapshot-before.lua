assert(type(rawget(C_VoiceChat, 'GetChannelForChannelType')) == 'function')
        assert(type(rawget(C_VoiceChat, 'GetChannelForCommunityStream')) == 'function')
        assert(select('#', C_VoiceChat.GetChannelForChannelType(999)) == 0)
        assert(select('#', C_VoiceChat.GetChannelForCommunityStream('10', '20')) == 0)
