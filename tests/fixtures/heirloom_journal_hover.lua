A_Admin.SetManualClock(100)
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
ToggleCollectionsJournal(4)
A_Admin.AdvanceTime(.3)
local journal = HeirloomsJournal
assert(journal:IsVisible())
journal:SetClassAndSpecFilters(0, 0)

local function findButton(id)
    local frame = EnumerateFrames()
    while frame do
        if frame:IsVisible() and frame.itemID == id and
            frame:GetScript('OnEnter') == HeirloomsJournalSpellButton_OnEnter then
            return frame
        end
        frame = EnumerateFrames(frame)
    end
end

for _, entry in ipairs({
    {122245, 'Polished Helm of Valor'},
    {122663, 'Eternal Amulet of the Redeemed'},
    {122384, 'Tattered Dreadmist Robe'},
    {122355, 'Polished Spaulders of Valor'},
    {122359, 'Preened Ironfeather Shoulders'},
    {122381, 'Polished Breastplate of Valor'},
}) do
    local id, name = unpack(entry)
    assert(C_Heirloom.PlayerHasHeirloom(id), 'not collected: '..id)
    journal.SearchBox:SetText(name)
    A_Admin.AdvanceTime(.4)
    local button = assert(findButton(id), 'no original visible heirloom button: '..id)
    GameTooltip:Hide()
    GameTooltip:ClearLines()
    A_Admin.SetMouseOverFrame(button)
    button:GetScript('OnEnter')(button)
    A_Admin.AdvanceTime(.3)
    assert(GameTooltip:IsVisible() and GameTooltip:NumLines() > 0, 'empty hover: '..id)
    assert(GameTooltip:GetLeftLine(1):GetText() == name, 'wrong hover title: '..id)
    assert(C_Item.GetItemNameByID(id) == name, 'wrong catalog name: '..id)
end
