local chat=ChatFrame1
local tip=ItemRefTooltip
local click=assert(chat:GetScript('OnHyperlinkClick'))
for _, case in ipairs({{12,"The People's Militia"},{9,'The Killing Fields'}}) do
    local id,title=unpack(case)
    local text=assert(GetQuestLink(id))
    local payload=assert(text:match('|H([^|]+)|h'))
    chat:AddMessage(text)
    local function check()
        tip:Hide(); tip:ClearHandlerInfo(); tip:ClearLines()
        click(chat,payload,text,'LeftButton'); A_Admin.AdvanceTime(.4)
        assert(tip:IsVisible() and tip:GetLeftLine(1):GetText()==title, 'missing retained quest '..id)
    end
    check()
    C_QuestLog.SetSelectedQuest(id); C_QuestLog.SetAbandonQuest(); C_QuestLog.AbandonQuest()
    assert(not C_QuestLog.GetLogIndexForQuestID(id))
    assert(GetQuestLink(id)==text)
    check()
end

assert(not C_TooltipInfo.GetHyperlink('quest:2147483647'), 'unknown quest record')
