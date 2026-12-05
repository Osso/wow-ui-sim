local function block(id)
    local f=EnumerateFrames()
    while f do
        if f.questID==id and f.popUpType=='COMPLETE' and f:IsVisible() and f:GetScript('OnMouseUp') then return f end
        f=EnumerateFrames(f)
    end
end
for i, name in ipairs({'Audit Relic','Audit Crystal'}) do
    local id=990010+i
    A_Admin.SetQuestLogEntry(id,name,false)
    A_Admin.SetQuestReadiness(id,false,true)
    A_Admin.SetQuestObjectives(id,{{text='Relic: 0/1',type='item',finished=false,numFulfilled=0,numRequired=1}})
    C_QuestLog.AddQuestWatch(id)
    A_Admin.FireEvent('QUEST_LOG_UPDATE'); tick()
    A_Admin.SetQuestObjectives(id,{{text='Relic: 1/1',type='item',finished=true,numFulfilled=1,numRequired=1}})
    for j=1,5 do tick() end
    local f=assert(block(id))
    f:GetScript('OnMouseUp')(f,'RightButton',true)
    assert(not QuestFrame:IsVisible() and block(id))
    f:GetScript('OnMouseUp')(f,'LeftButton',true); tick()
    assert(QuestFrame:IsVisible() and GetQuestID()==id and GetTitleText()==name)
    assert(C_QuestLog.IsOnQuest(id) and not block(id))
    HideUIPanel(QuestFrame); tick()
end
