local _,name=C_ToyBox.GetToyInfo(item)
assert(name and #name>0)
A_Admin.SetToyCollected(item,true)
ToggleCollectionsJournal(3); tick(); assert(ToyBox:IsVisible())
ToyBox.searchBox:SetText(name); tick()
local button
for i=1,18 do local b=ToyBox.iconsFrame['spellButton'..i]; if b.itemID==item and b:IsVisible() then button=b; break end end
assert(button and button:IsVisible() and PlayerHasToy(item), 'toy not visible')
local cd = assert(button.cooldown)
assert(not cd:IsShown() and select(2, cd:GetCooldownTimes()) == 0)
local bagUpdates = 0
local events = CreateFrame('Frame')
events:RegisterEvent('BAG_UPDATE_COOLDOWN')
events:SetScript('OnEvent', function() bagUpdates = bagUpdates + 1 end)
local function tooltip_contains(text)
    GameTooltip:Hide()
    GameTooltip:ClearLines()
    GameTooltip:ClearHandlerInfo()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button)
    tick()
    assert(GameTooltip:IsVisible())
    local found = false
    for index = 1, GameTooltip:NumLines() do
        local line = GameTooltip:GetLeftLine(index)
        found = found or (line and line:GetText():find(text, 1, true))
    end
    button:GetScript('OnLeave')(button)
    return found
end
A_Admin.SetItemCooldown(item, seconds)
tick()
assert(cd:IsVisible() and select(2, cd:GetCooldownTimes()) == seconds * 1000, 'toy overlay did not refresh before hover')
local cooldownText = ITEM_COOLDOWN_TIME:format(SECONDS_ABBR:format(tonumber(expected))):gsub('|4(.-):(.-);', '%2')
assert(tooltip_contains(cooldownText), 'toy hover did not show the supplied cooldown')
assert(bagUpdates == 1, 'bag cooldown event was lost')
cd:Hide()
A_Admin.FireEvent('SPELL_UPDATE_COOLDOWN')
assert(cd:IsVisible() and select(2, cd:GetCooldownTimes()) == seconds * 1000, 'original explicit event stopped refreshing')
A_Admin.SetItemCooldown(item, 0)
tick()
assert(not cd:IsShown() and select(2, cd:GetCooldownTimes()) == 0, 'toy overlay did not clear')
assert(not tooltip_contains('Cooldown remaining:') and bagUpdates == 2, 'tooltip or bag update did not clear')
