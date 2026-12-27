SetModifiedClick('CHATLINK','SHIFT'); SetModifiedClick('SPLITSTACK','CTRL')
for i,pet in ipairs(pets) do
    local r=selectPet(pet[3]); local b=i==1 and r or r.dragButton
    ChatFrameUtil.OpenChat('',ChatFrame1); tick()
    local e=assert(ChatFrameUtil.GetActiveWindow()); e:SetText('')
    A_Admin.SetShiftKeyDown(true); assert(IsModifiedClick('CHATLINK'))
    b:Click('LeftButton'); A_Admin.SetShiftKeyDown(false); tick()
    local text=e:GetText()
    -- Classic/Blizzard_PetCollection.lua:391-401: the journal of Forever makes this link itself.
    local expected=('|cffffd200|Hnonbattlepet:%d|h[%s]|h|r'):format(pet[1],pet[2])
    assert(text==expected, 'chat lacks selected pet link: '..text)
end
