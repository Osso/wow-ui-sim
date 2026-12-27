ToggleCollectionsJournal(1); tick()
local row=assert(MountJournal.ScrollBox:FindFrameByPredicate(function(f) return f.spellID==spell end))
local _,_,_,_,usable,_,_,_,_,_,owned,mountID=C_MountJournal.GetDisplayedMountInfo(row.index)
assert(row:IsVisible() and owned and usable and mountID==id)
row.DragButton:Click('LeftButton'); assert(GetCursorInfo()=='mount')
local b=ActionButton1; b:GetScript('OnReceiveDrag')(b); tick()
local kind,token=GetActionInfo(1); assert(kind=='summonmount' and token==id and b:IsVisible())
function clickAction(button)
    local handler=assert(button:GetScript('OnClick'))
    handler(button,'LeftButton',true); handler(button,'LeftButton',false)
end
function waitForMount(message)
    assert(not IsMounted() and UnitCastingInfo('player')==C_MountJournal.GetMountInfoByID(id), message)
    A_Admin.AdvanceTime(3)
end
function dismountAgain(message)
    assert(IsMounted() and select(4,C_MountJournal.GetMountInfoByID(id)), message)
    Dismount(); tick(); assert(not IsMounted())
end
MountJournal_SelectByMountID(id); MountJournal.MountButton:Click('LeftButton')
waitForMount('the journal button did not cast '..id)
--@ the cast ends
dismountAgain('the journal button did not summon')
ToggleCollectionsJournal(1); A_Admin.AdvanceTime(.4)
clickAction(ActionButton1); waitForMount('the mount action did not cast')
--@ the cast ends
dismountAgain('the mount action did not summon')
UseAction(1); waitForMount('UseAction did not cast')
--@ the cast ends
dismountAgain('UseAction did not summon')
A_Admin.SetActionSlot(3,19750); A_Admin.AdvanceTime(.4)
clickAction(ActionButton3)
assert(UnitCastingInfo('player')=='Flash of Light'); SpellStopCasting(); A_Admin.AdvanceTime(.4)
