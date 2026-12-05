ToggleCollectionsJournal(3); tick()
local id=166779
local function toy()
    for _,f in ipairs({ToyBox.iconsFrame:GetChildren()}) do
        if f:IsVisible() and f.itemID==id and PlayerHasToy(id) then return f end
    end
    error('owned visible toy not found')
end
assert(not C_ToyBox.GetIsFavorite(id) and not toy().cooldownWrapper.slotFavorite:IsVisible())
for _,favorite in ipairs({true,false}) do
    toy():Click('RightButton'); tick()
    local button=row(favorite and BATTLE_PET_FAVORITE or BATTLE_PET_UNFAVORITE)
    assert(button:IsEnabled()); button:Click(); tick()
    assert(C_ToyBox.GetIsFavorite(id)==favorite)
    assert(toy().cooldownWrapper.slotFavorite:IsVisible()==favorite, 'favorite star did not refresh')
end
