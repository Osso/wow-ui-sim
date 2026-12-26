local rolls = {[77] = {19168, 3000}, [78] = {2840, 7000}}
local function start(roll, duration)
    local item = rolls[roll][1]
    local name, link, quality, level, _, _, _, _, _, icon = C_Item.GetItemInfo(item)
    A_Admin.StartLootRoll(roll, duration, name, tostring(icon), quality, level, link)
    return name, link
end
local function card(roll)
    for _, frame in ipairs({GroupLootFrame1, GroupLootFrame2}) do
        if frame:IsVisible() and frame.rollID == roll then return frame end
    end
    error("missing original loot roll " .. roll)
end
local duration = rolls[ending][2]
local other = 155 - ending
local name, link = start(ending, duration)
local otherName, otherLink = start(other, 30000)
local expiredCard, activeCard = card(ending), card(other)
local need, activeNeed = expiredCard.LootButtonContainer.NeedButton, activeCard.LootButtonContainer.NeedButton
local function hover(frame, expected)
    frame.IconFrame:GetScript("OnEnter")(frame.IconFrame)
    assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText() == expected, expected)
    frame.IconFrame:GetScript("OnLeave")(frame.IconFrame)
end
A_Admin.AdvanceTime(1)
assert(expiredCard.Timer:GetValue() == duration - 1000 and need:IsEnabled() and need:IsVisible())
assert(GetLootRollItemLink(ending) == link)
hover(expiredCard, name)
assert(A_Admin.GetLastLootRollChoice() == nil)
A_Admin.AdvanceTime(duration / 1000 - 1)
assert(GetLootRollTimeLeft(ending) == 0)
local stale = expiredCard:IsVisible() or need:IsVisible() or GetLootRollItemLink(ending) ~= nil
if expiredCard:IsVisible() then need:Click() end
RollOnLoot(ending, 1)
assert(not stale and A_Admin.GetLastLootRollChoice() == nil,
    ("roll %d after deadline: stale card/link=%s, accepted choice=%s"):
        format(ending, tostring(stale), tostring(A_Admin.GetLastLootRollChoice())))
assert(activeCard:IsVisible() and activeCard.Timer:GetValue() == 30000 - duration)
assert(GetLootRollItemLink(other) == otherLink and activeNeed:IsVisible() and activeNeed:IsEnabled())
hover(activeCard, otherName)
activeNeed:Click()
assert(not activeCard:IsVisible() and A_Admin.GetLastLootRollChoice() == 1)
