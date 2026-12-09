local chat = ChatFrame1
assert(chat:IsVisible())
local click = assert(chat:GetScript('OnHyperlinkClick'))
local function openLink(payload, label)
    local text = '|cffa335ee|H'..payload..'|h['..label..']|h|r'
    chat:AddMessage(text)
    ItemRefTooltip:Hide()
    ItemRefTooltip:ClearHandlerInfo()
    ItemRefTooltip:ClearLines()
    click(chat, payload, text, 'LeftButton')
    tick()
    assert(ItemRefTooltip:IsVisible())
    local rows = {}
    for i = 1, ItemRefTooltip:NumLines() do
        rows[ItemRefTooltip:GetLeftLine(i):GetText()] = true
    end
    return rows
end

local item = openLink('item:1728', 'Teebu\'s Blazing Longsword')
assert(item["Teebu's Blazing Longsword"], 'ordinary item link lost its title')
assert(C_ChallengeMode.GetMapUIInfo(mapID) == dungeon)
local payload = ('keystone:180653:%d:%d:0:0:0:0:0'):format(mapID, level)
local rows = openLink(payload, 'Audit label without the dungeon name or level')
local title = CHALLENGE_MODE_KEYSTONE_NAME:format(dungeon)
local power = CHALLENGE_MODE_ITEM_POWER_LEVEL:format(level)
assert(rows[title], 'missing keystone title: '..title)
assert(rows[power], 'missing keystone power level: '..power)
