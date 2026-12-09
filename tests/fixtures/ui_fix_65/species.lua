local controls = {
    {'BattlePet-0-00000001', 39, 'Mechanical Squirrel'},
    {'BattlePet-0-00000002', 87, 'Sprite Darter Hatchling'},
}
for _, fixture in ipairs(controls) do
    local guid, species, name = unpack(fixture)
    local row = selectPet(guid)
    assert(select(1, C_PetJournal.GetPetInfoByPetID(guid)) == species)
    assert(row.name:GetText() == name, 'original pet row label does not match species '..species)
end
