local chat = ChatFrame1
assert(chat:IsVisible(), 'original chat is not visible')
local click = assert(chat:GetScript('OnHyperlinkClick'))
local function openLink(payload, label)
    local text = '|cffa335ee|H'..payload..'|h['..label..']|h|r'
    chat:AddMessage(text)
    ItemRefTooltip:Hide()
    ItemRefTooltip:ClearHandlerInfo()
    ItemRefTooltip:ClearLines()
    click(chat, payload, text, 'LeftButton')
    tick()
    assert(ItemRefTooltip:IsVisible(), 'original ItemRefTooltip did not open for '..payload)
    local rows = {}
    for i = 1, ItemRefTooltip:NumLines() do
        rows[ItemRefTooltip:GetLeftLine(i):GetText()] = true
    end
    return rows
end

local item = openLink('item:1728', 'Teebu\'s Blazing Longsword')
assert(item["Teebu's Blazing Longsword"], 'ordinary item link lost its title')
local dungeon = assert(C_ChallengeMode.GetMapUIInfo(mapID), 'missing shipped challenge map')
local prefix = ('keystone:180653:%d:%d:'):format(mapID, level)
local payload = prefix..'0:0:0:0:0'
local rows = openLink(payload, 'Audit label without the dungeon name or level')
local title = CHALLENGE_MODE_KEYSTONE_NAME:format(dungeon)
local power = CHALLENGE_MODE_ITEM_POWER_LEVEL:format(level)
assert(rows[title], 'missing keystone title: '..title)
assert(rows[power], 'missing keystone power level: '..power)
assert(not rows[CHALLENGE_MODE_DUNGEON_MODIFIERS], 'zero affixes added a heading')
if checkAffixes then
    local resilient = 12
    local extra = openLink(prefix..'9:0:6:9:'..resilient, 'Audit ordered affixes and resilience')
    assert(extra[title] and extra[power], 'optional rows changed the dungeon or power level')
    assert(extra[RESILIENT_KEY_LEVEL:format(resilient)], 'missing explicit resilient level')
    local headingCount, affixes = 0, {}
    for i = 1, ItemRefTooltip:NumLines() do
        local row = ItemRefTooltip:GetLeftLine(i):GetText()
        if row == CHALLENGE_MODE_DUNGEON_MODIFIERS then headingCount = headingCount + 1 end
        if row == '  Raging' or row == '  Tyrannical' then affixes[#affixes + 1] = row end
    end
    assert(headingCount == 1, 'wrong affix heading count')
    assert(table.concat(affixes, '/') == '  Tyrannical/  Raging/  Tyrannical', 'missing ordered affixes with a gap and duplicate')
end
