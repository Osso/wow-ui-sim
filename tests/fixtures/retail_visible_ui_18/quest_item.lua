A_Admin.SetManualClock(100)
local function useQuestItem(id, title, item, slot)
    A_Admin.SetQuestLogEntry(id, title, false)
    local index = assert(C_QuestLog.GetLogIndexForQuestID(id))
    A_Admin.AddBagItem(0, slot, item, 1)
    local count = C_Item.GetItemCount(item)
    A_Admin.SetQuestLogSpecialItem(index, item)
    C_QuestLog.AddQuestWatch(id)
    A_Admin.FireEvent('QUEST_LOG_UPDATE')
    A_Admin.AdvanceTime(.4)
    local button = EnumerateFrames()
    while button do
        if button:IsVisible() and button.OnClick == QuestObjectiveItemButtonMixin.OnClick and
            button:GetAttribute('questLogIndex') == index then break end
        button = EnumerateFrames(button)
    end
    assert(button and button:IsEnabled())
    button:Click()
    local quest, requested = A_Admin.GetLastQuestSpecialItemUseRequest()
    assert(quest == id and requested == item)
    assert(C_Item.GetItemCount(item) == count and button:IsVisible())
end
useQuestItem(880001, 'Audit Supply Signal', 6948, 3)
useQuestItem(880002, 'Audit Copper Signal', 2840, 4)
