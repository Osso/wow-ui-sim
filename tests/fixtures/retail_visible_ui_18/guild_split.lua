local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100);
local function tick() A_Admin.AdvanceTime(.4) end
local function findFrame(pred) local f=EnumerateFrames(); while f do if f:IsVisible() and pred(f) then return f end; f=EnumerateFrames(f) end end
local function shown(f) return f and f:IsVisible() end
A_Admin.SetGuildInfo('Vault Keepers','Banker',12); A_Admin.AddGuildBankTab('General','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false); A_Admin.AddGuildBankTab('Supplies','Interface\\Icons\\INV_Misc_Bag_10',true,false,3,2,false); A_Admin.AddGuildBankItem(1,1,2840,8); A_Admin.AddGuildBankItem(1,14,19019,2); A_Admin.AddGuildBankItem(2,5,2840,8); A_Admin.SetGuildBankMoney(1234567); A_Admin.OpenGuildBank(); tick(); assert(GuildBankFrame:IsVisible());  
local function split(slot, item, quantity, size)
    local b = assert(findFrame(function(f) return f:GetID() == slot and f.OnClick == GuildBankItemButtonMixin.OnClick end))
    assert(b:IsEnabled())
    A_Admin.SetShiftKeyDown(true)
    b:Click('LeftButton')
    A_Admin.SetShiftKeyDown(false)
    tick()
    local s = StackSplitFrame
    assert(s:IsVisible() and s.maxStack == size)
    for _ = 2, quantity do s.RightButton:Click() end
    s.OkayButton:Click()
    tick()
    assert(not s:IsVisible() and select(2, GetGuildBankItemInfo(1, slot)) == size - quantity)
    assert(select(2, GetCursorInfo()) == item)
    ClearCursor()
end
split(1, 2840, 3, 8)
split(14, 19019, 1, 2)
