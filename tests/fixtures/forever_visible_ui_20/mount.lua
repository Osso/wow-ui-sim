ToggleCollectionsJournal(1); A_Admin.AdvanceTime(.3)
ChatFrameUtil.OpenChat('',ChatFrame1); A_Admin.AdvanceTime(.3)
local edit=assert(ChatFrameUtil.GetActiveWindow())
SetModifiedClick('CHATLINK','SHIFT'); SetModifiedClick('SPLITSTACK','CTRL')
local function buttonFor(name)
    local f=EnumerateFrames()
    while f do
        local p=f:GetParent()
        if f:IsVisible() and f:GetScript('OnDragStart') and p and p.DragButton==f and f:IsEnabled() and p.index then
            if C_MountJournal.GetDisplayedMountInfo(p.index)==name then return f end
        end
        f=EnumerateFrames(f)
    end
    error('mount button not visible: '..name)
end
for _,mount in ipairs({{'Brown Horse',458},{'Swift Palomino',23227}}) do
    edit:SetText('')
    local b=buttonFor(mount[1])
    local _,spell,_,_,_,_,_,_,_,_,owned=C_MountJournal.GetDisplayedMountInfo(b:GetParent().index)
    assert(owned and spell==mount[2]); A_Admin.SetShiftKeyDown(true)
    assert(IsModifiedClick('CHATLINK')); b:Click('LeftButton'); A_Admin.SetShiftKeyDown(false)
    A_Admin.AdvanceTime(.3)
    local text=edit:GetText()
    assert(text:find('['..mount[1]..']',1,true), 'chat edit lacks selected mount: '..text)
    assert(text:find(':'..spell..'|h',1,true), 'chat edit lacks selected spell ID: '..text)
    assert(text==C_MountJournal.GetMountLink(spell))
end
