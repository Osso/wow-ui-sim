local pop=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if pop then pop:GetButton2():Click() end; A_Admin.SetManualClock(100);
JoinChannelByName('Audit Expedition'); JoinChannelByName('Audit Outriders'); JoinChannelByName('General'); AddChatWindowChannel(2,'General'); SetChatWindowName(1,'Audit General'); SetChatWindowSize(1,14); SetChatWindowName(2,'Audit Combat'); SetChatWindowSize(2,20); ShowUIPanel(ChatConfigFrame); ChatConfigFrame.ChatTabManager:UpdateSelection(1); A_Admin.AdvanceTime(.5); ChatConfigCategoryFrameButton3:Click(); A_Admin.AdvanceTime(.5); print('CHANNELS',ChatConfigChannelSettings:IsVisible(),GetChannelList()); assert(ChatConfigChannelSettings:IsVisible()); assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2);
local b=ChatConfigFrame.DefaultButton; assert(b:IsVisible() and b:IsEnabled()); b:Click(); A_Admin.AdvanceTime(.5);
local p=assert(StaticPopup_FindVisible('RESET_CHAT')); p:GetButton1():Click(); A_Admin.AdvanceTime(.5);
assert(not p:IsVisible()); local n1,s1=GetChatWindowInfo(1); local n2,s2=GetChatWindowInfo(2);
assert(n1==GENERAL and n2==COMBAT_LOG and s1==CHAT_FRAME_DEFAULT_FONT_SIZE and s2==CHAT_FRAME_DEFAULT_FONT_SIZE);
assert(GetChatWindowChannels(1)=='General' and select('#',GetChatWindowChannels(2))==0);
assert(GetChannelName('Audit Expedition')==1 and GetChannelName('Audit Outriders')==2);
