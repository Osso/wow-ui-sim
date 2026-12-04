local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end; A_Admin.SetManualClock(100);
local function tick() A_Admin.AdvanceTime(.4) end
local function findFrame(pred) local f=EnumerateFrames(); while f do if f:IsVisible() and pred(f) then return f end; f=EnumerateFrames(f) end end
local function shown(f) return f and f:IsVisible() end
local function menuRow(label)
 local menu=Menu.GetManager():GetOpenMenu(); assert(menu,'no original menu');
 local function scan(parent) for _,b in ipairs({parent:GetChildren()}) do if b.fontString and b.fontString:GetText()==label and b:IsObjectType('Button') and b:IsVisible() then return b end; local n=scan(b); if n then return n end end end
 local b=assert(scan(menu),'menu row missing: '..tostring(label)); print('AUDIT_ROW', label,b:IsEnabled(),b:GetRect()); assert(b:IsEnabled()); return b
end
A_Admin.SetGuildInfo('Vault Keepers','Guild Master',12); A_Admin.SetGuildRoster(string.format([=[ [{"name":"%s","guid":"%s","rankIndex":1,"online":true},{"name":"Audit Member","guid":"Player-0-00000031","rankIndex":3,"online":true},{"name":"Audit Officer","guid":"Player-0-00000032","rankIndex":2,"online":true}] ]=],UnitName('player'),UnitGUID('player'))); A_Admin.AddGuildBankTab('Audit General','Interface\\Icons\\INV_Misc_Bag_10',true,true,-1,-1,false); A_Admin.AddGuildBankTab('Audit Supplies','Interface\\Icons\\INV_Misc_Bag_10',true,false,3,2,false); A_Admin.OpenGuildBank(); A_Admin.SetGuildBankRankPermissions(2,100000,{3,1,0,0,0,0},{5,6,0,0,0,0},true); A_Admin.FireEvent('GUILD_ROSTER_UPDATE'); GuildControlUI_Show(); tick(); local f=GuildControlUI; 
assert(f:IsVisible() and GuildBankFrame:IsVisible() and IsGuildLeader())
f.dropdown:OpenMenu()
tick()
menuRow(GUILDCONTROL_BANK_PERMISSIONS):Click()
tick()
local first, second = GuildControlBankTab1.owned, GuildControlBankTab2.owned
assert(GuildControlUIRankBankFrame:IsVisible())
assert(first.tabName:GetText() == 'Audit General' and second.tabName:GetText() == 'Audit Supplies')
assert(first.depositCB:GetChecked() and not second.depositCB:GetChecked())
assert(tonumber(first.editBox:GetText()) == 5 and tonumber(second.editBox:GetText()) == 6)
