local p=StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED'); if p then p:GetButton2():Click() end
A_Admin.SetManualClock(100)
local function tick() A_Admin.AdvanceTime(.4) end
local function send(text)
    local e=ChatFrame1EditBox
    ChatFrameUtil.OpenChat('',ChatFrame1); e:SetText(text); e:GetScript('OnEnterPressed')(e); tick()
end
A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1,'Audit Raider One',1,80)
A_Admin.SetPartyMember(2,'Audit Raider Two',8,80)
A_Admin.SetPartyPolicyFlags(true,true,false,false)
C_PartyInfo.ConvertToRaid(); tick()
A_Admin.FireEvent('GROUP_ROSTER_UPDATE'); tick()
assert(IsInRaid() and UnitIsGroupLeader('player'))
