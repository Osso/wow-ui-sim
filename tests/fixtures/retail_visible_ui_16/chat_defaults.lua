local pop=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if pop then pop:GetButton2():Click() end; A_Admin.SetManualClock(100);
JoinChannelByName('Audit Expedition'); JoinChannelByName('Audit Outriders'); JoinChannelByName('General'); AddChatWindowChannel(2,'General'); SetChatWindowName(1,'Audit General'); SetChatWindowSize(1,14); SetChatWindowName(2,'Audit Combat'); SetChatWindowSize(2,20); ShowUIPanel(ChatConfigFrame); ChatConfigFrame.ChatTabManager:UpdateSelection(1); A_Admin.AdvanceTime(.5); ChatConfigCategoryFrameButton3:Click(); A_Admin.AdvanceTime(.5); print('CHANNELS',ChatConfigChannelSettings:IsVisible(),GetChannelList()); assert(ChatConfigChannelSettings:IsVisible()); assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2);
ChangeChatColor('PARTY',0,0,0); ChangeChatColor('BN_WHISPER',1,0,0);
AddChatWindowMessages(1,'PET_BATTLE_COMBAT_LOG'); AddChatWindowMessages(2,'SAY');
local b=ChatConfigFrame.DefaultButton; assert(b:IsVisible() and b:IsEnabled()); b:Click(); A_Admin.AdvanceTime(.5);
local p=assert(StaticPopup_FindVisible('RESET_CHAT')); p:GetButton1():Click(); A_Admin.AdvanceTime(.5);
assert(not p:IsVisible()); local n1,s1=GetChatWindowInfo(1); local n2,s2=GetChatWindowInfo(2);
assert(n1==GENERAL and n2==COMBAT_LOG and s1==CHAT_FRAME_DEFAULT_FONT_SIZE and s2==CHAT_FRAME_DEFAULT_FONT_SIZE);
assert(GetChatWindowChannels(1)=='General' and select('#',GetChatWindowChannels(2))==0);
assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2);

local function rgb(name, expected)
 local c=assert(C_ChatInfo.GetColorForChatType(name));
 assert(math.floor(c.r*255+.5)*65536+math.floor(c.g*255+.5)*256+math.floor(c.b*255+.5)==expected,name);
end
-- R88h165 §6, all 72 named RGB rows.
for name in ('SYSTEM MONEY ACHIEVEMENT TARGETICONS BN_WHISPER_PLAYER_OFFLINE'):gmatch('%S+') do rgb(name,0xFFFF00) end
for name in ('SAY TRADESKILLS BATTLENET ARENA_POINTS'):gmatch('%S+') do rgb(name,0xFFFFFF) end
for name in ('PARTY MONSTER_PARTY PING'):gmatch('%S+') do rgb(name,0xAAAAFF) end
for name in ('RAID INSTANCE_CHAT'):gmatch('%S+') do rgb(name,0xFF7F00) end
for name in ('GUILD GUILD_ACHIEVEMENT GUILD_ITEM_LOOTED'):gmatch('%S+') do rgb(name,0x40FF40) end
for name in ('OFFICER'):gmatch('%S+') do rgb(name,0x40C040) end
for name in ('YELL MONSTER_YELL'):gmatch('%S+') do rgb(name,0xFF4040) end
for name in ('WHISPER WHISPER_FOREIGN WHISPER_INFORM AFK DND'):gmatch('%S+') do rgb(name,0xFF80FF) end
for name in ('EMOTE TEXT_EMOTE MONSTER_EMOTE QUEST_BOSS_EMOTE'):gmatch('%S+') do rgb(name,0xFF8040) end
for name in ('MONSTER_SAY'):gmatch('%S+') do rgb(name,0xFFFF9F) end
for name in ('MONSTER_WHISPER'):gmatch('%S+') do rgb(name,0xFFB5EB) end
for name in ('CHANNEL COMMUNITIES_CHANNEL'):gmatch('%S+') do rgb(name,0xFFC0C0) end
for name in ('CHANNEL_JOIN CHANNEL_LEAVE CHANNEL_LIST'):gmatch('%S+') do rgb(name,0xC08080) end
for name in ('CHANNEL_NOTICE CHANNEL_NOTICE_USER'):gmatch('%S+') do rgb(name,0xC0C0C0) end
for name in ('IGNORED BG_SYSTEM_HORDE FILTERED RESTRICTED'):gmatch('%S+') do rgb(name,0xFF0000) end
for name in ('SKILL'):gmatch('%S+') do rgb(name,0x5555FF) end
for name in ('LOOT CURRENCY'):gmatch('%S+') do rgb(name,0x00AA00) end
for name in ('OPENING PET_INFO COMBAT_MISC_INFO COMBAT_FACTION_CHANGE'):gmatch('%S+') do rgb(name,0x8080FF) end
for name in ('COMBAT_XP_GAIN'):gmatch('%S+') do rgb(name,0x6F6FFF) end
for name in ('COMBAT_HONOR_GAIN'):gmatch('%S+') do rgb(name,0xE0CA0A) end
for name in ('BG_SYSTEM_NEUTRAL'):gmatch('%S+') do rgb(name,0xFF780A) end
for name in ('BG_SYSTEM_ALLIANCE'):gmatch('%S+') do rgb(name,0x00AEEF) end
for name in ('RAID_LEADER INSTANCE_CHAT_LEADER'):gmatch('%S+') do rgb(name,0xFF4809) end
for name in ('RAID_WARNING'):gmatch('%S+') do rgb(name,0xFF4800) end
for name in ('RAID_BOSS_EMOTE RAID_BOSS_WHISPER ENCOUNTER_EVENT ENCOUNTER_RAID_BOSS_EMOTE ENCOUNTER_RAID_BOSS_WHISPER'):gmatch('%S+') do rgb(name,0xFFDD00) end
for name in ('PARTY_LEADER'):gmatch('%S+') do rgb(name,0x76C8FF) end
for name in ('BN_WHISPER BN_WHISPER_INFORM'):gmatch('%S+') do rgb(name,0x00FFF6) end
for name in ('BN_INLINE_TOAST_ALERT BN_INLINE_TOAST_BROADCAST BN_INLINE_TOAST_BROADCAST_INFORM BN_INLINE_TOAST_CONVERSATION'):gmatch('%S+') do rgb(name,0x82C5FF) end
for name in ('PET_BATTLE_COMBAT_LOG'):gmatch('%S+') do rgb(name,0xE7DEAB) end
for name in ('PET_BATTLE_INFO'):gmatch('%S+') do rgb(name,0xE1DE5D) end
for name in ('VOICE_TEXT'):gmatch('%S+') do rgb(name,0x9EFFFC) end
for name in ('GUILD_DISCORD'):gmatch('%S+') do rgb(name,0x727EFF) end
local function groups(i) local set={}; for _,name in ipairs({GetChatWindowMessages(i)}) do set[name]=true end; return set end
local general,combat=groups(1),groups(2);
assert(general.SAY and general.COMBAT_HONOR_GAIN and not general.OPENING and not general.PET_BATTLE_COMBAT_LOG);
assert(combat.OPENING and combat.COMBAT_HONOR_GAIN and not combat.SAY and not combat.PET_BATTLE_COMBAT_LOG);
assert(ChatFrame1:IsEventRegistered('CHAT_MSG_SAY') and not ChatFrame2:IsEventRegistered('CHAT_MSG_SAY'));
