local function start(roll, item)
    local name, link, quality, level, _, _, _, _, _, texture = C_Item.GetItemInfo(item)
    assert(name and link)
    A_Admin.StartLootRoll(roll, 60000, name, tostring(texture), quality, level, link)
    return link
end
local links = {[77] = start(77, 19168), [78] = start(78, 2840)}
local function card(roll)
    return find(function(f) return f.rollID == roll and f.LootButtonContainer and f.Timer end)
end
local other = ending == 77 and 78 or 77
A_Admin.AdvanceTime(5)
local ended, active = card(ending), card(other)
local need = ended.LootButtonContainer.NeedButton
assert(need:IsVisible() and need:IsEnabled())
assert(ended.Timer:GetValue() == 55000 and active.Timer:GetValue() == 55000)
assert(A_Admin.GetLastLootRollChoice() == nil)

A_Admin.EndLootRoll(ending)
A_Admin.AdvanceTime(3)
assert(GetLootRollTimeLeft(ending) == 0 and GetLootRollItemLink(ending) == nil)
local visible = ended:IsVisible() or need:IsVisible()
-- Send the same request the Need handler would have sent, even though its card is gone.
RollOnLoot(ending, 1)
local late = A_Admin.GetLastLootRollChoice()
assert(not visible and late == nil, ('roll %d: ended card visible=%s, late choice=%s'):
    format(ending, tostring(visible), tostring(late)))
assert(active:IsVisible() and active.Timer:GetValue() == 52000)
assert(GetLootRollItemLink(other) == links[other])
local activeNeed = active.LootButtonContainer.NeedButton
assert(activeNeed:IsVisible() and activeNeed:IsEnabled())
activeNeed:Click()
tick()
assert(not active:IsVisible() and A_Admin.GetLastLootRollChoice() == 1)
