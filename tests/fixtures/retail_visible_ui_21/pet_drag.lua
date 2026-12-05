for _,id in ipairs(pets) do
    favorite(id,true)
    local r=selectPet(id); r:GetScript('OnDragStart')(r); tick(); local kind,pid=GetCursorInfo(); assert(kind=='battlepet' and pid==id)
    ClearCursor(); b:GetScript('OnDragStart')(b); tick()
    local kind,_,_,spell=GetCursorInfo(); assert(kind=='spell' and spell==PetJournal.SummonRandomPetSpellFrame.spellID)
    ClearCursor(); assert(not GetCursorInfo()); favorite(id,false)
end
