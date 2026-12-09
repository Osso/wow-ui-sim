A_Admin.SetPartySize(2)
A_Admin.SetPartyMember(1, 'Thrynn', 2, 42)
A_Admin.SetPartyMember(2, 'Kazzara', 8, 38)
A_Admin.SetPartyLeader(0)
tick()
local frames = {}
for frame in PartyFrame.PartyMemberFramePool:EnumerateActive() do
    frames[frame:GetUnit()] = frame
end
local unit = 'party' .. chosen
local owner = assert(frames[unit])
local other = assert(frames['party' .. (3 - chosen)])
local icon = owner.PartyMemberOverlay.LeaderIcon
assert(owner:IsVisible() and other:IsVisible() and UnitIsGroupLeader('player') and not icon:IsShown())
local popup = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if popup then popup:GetButton2():Click() end
local command = '/promote ' .. UnitName(unit)
ChatFrameUtil.OpenChat(command, ChatFrame1)
tick()
local edit = assert(ChatFrameUtil.GetActiveWindow())
assert(edit:IsVisible() and edit:GetText() == command)
edit:OnEnterPressed()
tick()
assert(edit:GetText() == '' and UnitIsGroupLeader(unit) and not UnitIsGroupLeader('player'))
assert(not other.PartyMemberOverlay.LeaderIcon:IsVisible(), 'the other member must not show a badge')
assert(icon:IsVisible(), ('promoted %s does not display a leader badge'):format(unit))
