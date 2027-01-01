local function groupButton(id)
    local f=EnumerateFrames()
    while f do
        if f:IsVisible() and f:IsObjectType('Button') and f.GetAttribute and f:GetAttribute('questID')==id and f:GetScript('OnClick') then return f end
        f=EnumerateFrames(f)
    end
end
for i, activity in ipairs({ExampleActivity.quests,ExampleActivity.dungeon}) do
    local id=990020+i
    A_Admin.SetQuestLogEntry(id,'Audit Group Quest '..i,false)
    A_Admin.SetQuestGroupCreatable(id,true)
    A_Admin.SetQuestGroupActivity(id,activity)
    A_Admin.SetQuestObjectives(id,{{text='Relic: 0/1',type='item',finished=false,numFulfilled=0,numRequired=1}})
    C_QuestLog.AddQuestWatch(id); A_Admin.FireEvent('QUEST_LOG_UPDATE')
    for j=1,5 do tick() end
    local b=assert(groupButton(id)); assert(b:IsEnabled()); b:Click(); tick()
    assert(PVEFrame:IsVisible() and LFGListFrame.SearchPanel:IsVisible())
    assert(LFGListFrame.EntryCreation.autoCreateActivityID==activity and LFGListFrame.EntryCreation.autoCreateContextID==id)
    HideUIPanel(PVEFrame); tick()
end
