local pop=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if pop then pop:GetButton2():Click() end; A_Admin.SetManualClock(100);
JoinChannelByName('Audit Expedition'); JoinChannelByName('Audit Outriders'); JoinChannelByName('General'); AddChatWindowChannel(2,'General'); SetChatWindowName(1,'Audit General'); SetChatWindowSize(1,14); SetChatWindowName(2,'Audit Combat'); SetChatWindowSize(2,20); ShowUIPanel(ChatConfigFrame); ChatConfigFrame.ChatTabManager:UpdateSelection(1); A_Admin.AdvanceTime(.5); ChatConfigFrame.ChatTabManager:UpdateSelection(2); A_Admin.AdvanceTime(.5); ChatConfigCategoryFrameButton2:Click(); A_Admin.AdvanceTime(.5);
for _,name in ipairs({'Audit Filter','Dungeon Log',string.rep('A',40),string.rep('B',36)}) do
 local count=#Blizzard_CombatLog_Filters.filters;
 local b=ChatConfigCombatSettingsFiltersAddFilterButton; assert(b:IsVisible() and b:IsEnabled()); b:Click(); A_Admin.AdvanceTime(.5);
 local p=assert(StaticPopup_FindVisible('CREATE_COMBAT_FILTER')); local edit=p:GetEditBox(); assert(edit:GetMaxLetters()==32); edit:SetText(name); assert(edit:GetText()==name:sub(1,32)); assert(p:GetButton1():IsEnabled());
 p:GetButton1():Click(); A_Admin.AdvanceTime(.5);
 assert(not p:IsVisible() and #Blizzard_CombatLog_Filters.filters==count+1 and Blizzard_CombatLog_Filters.filters[count+1].name==name:sub(1,32));
end
