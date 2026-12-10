assert(C_AddOns.IsAddOnLoaded('Blizzard_FrameXMLUtil'))
A_Admin.SetQuestMapSnapshot([[{"lines":{"71":{"name":"First story","questIDs":[-2147483648,0,80104,80101,80104]},"72":{"name":"Second story","questIDs":[80101,80104]},"73":{"questIDs":[]}},"offers":[{"mapID":1,"questID":80104,"questLineID":71,"questName":"Second quest","x":0.31,"y":0.41,"presentation":{"displayable":true,"localStory":true}},{"mapID":1,"questID":80101,"questLineID":72,"questName":"First quest","x":0.62,"y":0.72,"presentation":{"displayable":true,"campaign":true}}]}]])
for _, case in ipairs({{71,80104,{-2147483648,0,80104,80101,80104},'First story','Second quest'}, {72,80101,{80101,80104},'Second story','First quest'}}) do
    local ids = C_QuestLine.GetQuestLineQuests(case[1])
    assert(#ids == #case[3])
    for i,id in ipairs(case[3]) do assert(ids[i] == id) end
    assert(QuestUtils_GetCurrentQuestLineQuest(case[1]) == case[2])
    local row = assert(C_QuestLine.GetQuestLineInfo(case[2],nil,true))
    assert(row.questLineName == case[4] and row.questName == case[5])
    local fields = {questLineName='string',questName='string',questLineID='number',questID='number',x='number',y='number',isHidden='boolean',isLegendary='boolean',isLocalStory='boolean',isDaily='boolean',isCampaign='boolean',isImportant='boolean',isAccountCompleted='boolean',isCombatAllyQuest='boolean',isMeta='boolean',inProgress='boolean',isQuestStart='boolean',floorLocation='number',startMapID='number'}
    local count = 0
    for k,v in pairs(row) do assert(type(v) == fields[k],k); count=count+1 end
    assert(count == 19)
end
assert(QuestUtils_GetCurrentQuestLineQuest(73) == 0)
