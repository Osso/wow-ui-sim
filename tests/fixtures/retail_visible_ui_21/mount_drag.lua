ToggleCollectionsJournal(1); tick()
local b=MountJournal.SummonRandomFavoriteSpellFrame.Button
assert(b:IsVisible() and b:IsEnabled())
local ids={}
for _,r in MountJournal.ScrollBox:EnumerateFrames() do if r:IsVisible() and r.mountID and #ids<2 then ids[#ids+1]=r.mountID end end
assert(#ids==2 and ids[1]~=ids[2])
for _,id in ipairs(ids) do
    local r
    for _,v in MountJournal.ScrollBox:EnumerateFrames() do if v:IsVisible() and v.mountID==id then r=v; break end end
    assert(r and r.DragButton:IsEnabled()); r.DragButton:Click('RightButton'); tick(); row(BATTLE_PET_FAVORITE):Click(); tick()
    for _,v in MountJournal.ScrollBox:EnumerateFrames() do if v:IsVisible() and v.mountID==id then r=v; break end end
    assert(C_MountJournal.GetIsFavorite(r.index))
    r.DragButton:GetScript('OnDragStart')(r.DragButton); tick(); local kind,mid=GetCursorInfo(); assert(kind=='mount' and mid==id)
    ClearCursor(); b:GetScript('OnDragStart')(b); tick(); local kind,_,_,spell=GetCursorInfo(); assert(kind=='spell' and spell==MountJournal.SummonRandomFavoriteSpellFrame.spellID)
    ClearCursor(); assert(not GetCursorInfo())
end
