ToggleCollectionsJournal(2); tick()
local function openPetMenu(label)
    if PetJournal.FilterDropdown:IsMenuOpen() then PetJournal.FilterDropdown:CloseMenu() end
    PetJournal.FilterDropdown:OpenMenu(); tick()
    local b=row(label)
    A_Admin.SetMouseOverFrame(b)
    if b:GetScript('OnMouseDown') then b:GetScript('OnMouseDown')(b,'LeftButton') end
    if b:GetScript('OnEnter') then b:GetScript('OnEnter')(b) end
    for i=1,3 do tick() end
end
local function visiblePet(id)
    for _, b in PetJournal.ScrollBox:EnumerateFrames() do
        if b:IsVisible() and b.petID==id and b.owned then return b end
    end
end
