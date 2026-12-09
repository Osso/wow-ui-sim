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
A_Admin.SetChallengeModeMapInfo(mapID, {name=dungeon, id=mapID, timeLimit=1800, texture=0, backgroundTexture=0, mapID=mapID})
assert(C_ChallengeMode.GetMapUIInfo(mapID) == dungeon, 'missing fixture challenge map')
local payload = ('keystone:180653:%d:%d:%s'):format(mapID, level, suffix)
local rows = openLink(payload, 'Audit label without the dungeon name or level')
local title = CHALLENGE_MODE_KEYSTONE_NAME:format(dungeon)
local power = CHALLENGE_MODE_ITEM_POWER_LEVEL:format(level)
assert(rows[title], 'missing keystone title: '..title)
assert(rows[power], 'missing keystone power level: '..power)
local visible = {}
for i = 1, ItemRefTooltip:NumLines() do visible[i] = ItemRefTooltip:GetLeftLine(i):GetText() end
local function count(text)
    local total = 0
    for _, row in ipairs(visible) do if row == text then total = total + 1 end end
    return total
end
assert(count(CHALLENGE_MODE_DUNGEON_MODIFIERS) == (resilient and 1 or 0), 'wrong affix heading count')
if resilient then
    assert(rows[RESILIENT_KEY_LEVEL:format(resilient)], 'missing explicit resilient level')
    local affixes = {}
    for _, row in ipairs(visible) do
        if row == '  Raging' or row == '  Tyrannical' then affixes[#affixes + 1] = row end
    end
    assert(table.concat(affixes, '/') == '  Tyrannical/  Raging/  Tyrannical', 'missing ordered affixes with a gap and duplicate')
end
