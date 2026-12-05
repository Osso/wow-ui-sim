local function visibleOrder()
    local out={}
    for _,b in PetJournal.ScrollBox:EnumerateFrames() do
        if b:IsVisible() and b.owned then out[#out+1]=b.petID end
    end
    return table.concat(out,',')
end
local prior=visibleOrder()
for _, criterion in ipairs({{LEVEL,LE_SORT_BY_LEVEL},{NAME,LE_SORT_BY_NAME}}) do
    openPetMenu(RAID_FRAME_SORT_LABEL); row(criterion[1]):Click(); tick()
    assert(C_PetJournal.GetPetSortParameter()==criterion[2])
    assert(visibleOrder()~=prior)
    prior=visibleOrder()
end
