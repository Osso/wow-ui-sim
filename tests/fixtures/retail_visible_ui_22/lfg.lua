A_Admin.SetPartySize(1); A_Admin.SetPartyMember(1,'Audit Partner',1,80)
A_Admin.SetPartyPolicyFlags(true,true,false,false)
A_Admin.SetLfgPartySlot(slot,LE_LFG_CATEGORY_LFD,true,false,false)
if leaving then A_Admin.SetInstanceInfo('Dungeon','party',1,5,slot) else A_Admin.SetInInstance(false) end
A_Admin.FireEvent('LFG_UPDATE'); A_Admin.FireEvent('GROUP_ROSTER_UPDATE'); tick()
assert(IsPartyLFG() and IsAllowedToUserTeleport() and QueueStatusButton:IsVisible())
QueueStatusButton:Click('RightButton'); tick()
local key=leaving and GameRulesUtil.QueueStatusModeKey.TeleportOutText or GameRulesUtil.QueueStatusModeKey.TeleportInText
local label=GameRulesUtil.GetQueueStatusInfo(key)
local menu=assert(Menu.GetManager():GetOpenMenu())
local function scan(parent)
    for _,b in ipairs({parent:GetChildren()}) do
        if b.fontString and b.fontString:GetText()==label and b:IsObjectType('Button') and b:IsVisible() then return b end
        local n=scan(b); if n then return n end
    end
end
local b=assert(scan(menu)); assert(b:IsEnabled()); b:Click(); tick()
assert(not Menu.GetManager():GetOpenMenu() and IsInLFGDungeon()==leaving and GetPartyLFGID()==slot)
