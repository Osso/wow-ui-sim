SetCVar('onlyShowCollectedItemsInJournal','0')
ToggleCollectionsJournal(2); A_Admin.AdvanceTime(.4)
local dropdown = PetJournal.FilterDropdown
assert(dropdown:IsVisible())
local function clickFilter(label)
    dropdown:GenerateMenu(); dropdown:OpenMenu()
    local menu = assert(Menu.GetManager():GetOpenMenu())
    for _, row in ipairs({menu:GetChildren()}) do
        if row.fontString and row.fontString:GetText() == label then
            assert(row:IsVisible()); row:Click(); A_Admin.AdvanceTime(.4); return
        end
    end
    error('missing ownership filter '..label)
end
for _, case in ipairs({{COLLECTED,1,false,true},{NOT_COLLECTED,9,true,false}}) do
    local label, count, collected, notCollected = unpack(case)
    assert(C_PetJournal.GetNumPets()==10)
    clickFilter(label)
    local total, owned = C_PetJournal.GetNumPets()
    assert(total==count and owned==9, 'visible list count '..total)
    assert(PetJournalFilterDropdown_GetCollectedFilter()==collected)
    assert(PetJournalFilterDropdown_GetNotCollectedFilter()==notCollected)
    for index=1,total do
        local _, _, own = C_PetJournal.GetPetInfoByIndex(index)
        assert(own==collected, 'wrong companion shown')
    end
    clickFilter(label)
    assert(C_PetJournal.GetNumPets()==10)
end

clickFilter(COLLECTED)
clickFilter(NOT_COLLECTED)
local total, owned = C_PetJournal.GetNumPets()
assert(total==0 and owned==9, 'both-off counts')
PetJournalFilterDropdown_SetCollectedFilter(true)
PetJournalFilterDropdown_SetNotCollectedFilter(true)
assert(C_PetJournal.GetNumPets()==10, 'restored both categories')
