selectPet(1)
local dropdown = info.Specialization
local function selectSpec(label, id, ability)
    assert(dropdown:IsVisible() and dropdown:IsEnabled())
    dropdown:OpenMenu()
    tick()
    local menu = assert(Menu.GetManager():GetOpenMenu())
    for _, row in ipairs({menu:GetChildren()}) do
        if row.fontString and row.fontString:GetText() == label and row:IsVisible() then
            assert(row:IsEnabled())
            row:Click()
            tick()
            assert(not dropdown:IsMenuOpen() and dropdown:GetText() == label)
            local pet = C_StableInfo.GetStablePetInfo(1)
            assert(pet.specID == id and pet.specialization == label)
            assert(tContains(pet.specAbilities, ability))
            assert(C_StableInfo.GetActivePetList()[1].specID == id)
            return
        end
    end
    error('Original specialization radio missing: ' .. label)
end
selectSpec('Cunning', 79, 53271)
selectSpec('Tenacity', 81, 388035)
