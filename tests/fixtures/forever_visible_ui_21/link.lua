SetModifiedClick('CHATLINK','SHIFT'); SetModifiedClick('SPLITSTACK','CTRL')
for i,pet in ipairs(pets) do
    local r=selectPet(pet[3]); local b=i==1 and r or r.dragButton
    ChatFrameUtil.OpenChat('',ChatFrame1); tick()
    local e=assert(ChatFrameUtil.GetActiveWindow()); e:SetText('')
    A_Admin.SetShiftKeyDown(true); assert(IsModifiedClick('CHATLINK'))
    b:Click('LeftButton'); A_Admin.SetShiftKeyDown(false); tick()
    local text=e:GetText()
    local kind,options,name=LinkUtil.ExtractLink(text)
    assert(kind=='battlepet' and tonumber(strsplit(':',options))==pet[1] and name=='['..pet[2]..']', 'chat lacks selected pet link: '..text)
end
