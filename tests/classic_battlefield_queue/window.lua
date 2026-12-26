-- The battlemaster offers Warsong Gulch with the instances 11 and 12.
assert(BattlefieldFrame:IsShown(), "the battlemaster must open the window")
assert(C_PvP.GetSelectedBattlefieldIndex() == 1, "the window must select the first line")
assert(BattlefieldZone1:GetText() == FIRST_AVAILABLE)
assert(BattlefieldZone2:GetText() == "Warsong Gulch 11")
assert(BattlefieldZone3:GetText() == "Warsong Gulch 12")
assert(not BattlefieldZone4:IsShown(), "the window must list only the offered instances")
assert(BattlefieldFrameGroupJoinButton:IsShown(), "the battlemaster accepts groups")

BattlefieldZone3:Click()
assert(C_PvP.GetSelectedBattlefieldIndex() == 3, "a click must select the line")
BattlefieldFrameJoinButton:Click()
assert(not BattlefieldFrame:IsShown(), "the join must close the window")

local slot
for index = 1, GetMaxBattlefieldID() do
    local status, name, instance = GetBattlefieldStatus(index)
    if status == "queued" then
        assert(name == "Warsong Gulch" and instance == 12, "the queue must name the instance")
        slot = index
    end
end
assert(slot, "the join must start a queue")
assert(MiniMapBattlefieldFrame:IsShown(), "the minimap must show the queue")
assert(MiniMapBattlefieldFrame.tooltip:find("Warsong Gulch 12", 1, true))
BattlefieldFrame_Update()
assert(BattlefieldZone3Status:GetText() == BATTLEFIELD_QUEUE_STATUS, "line 3 must show the queue")
assert((BattlefieldZone2Status:GetText() or "") == "", "line 2 has no queue")

AcceptBattlefieldPort(slot, true)
assert(MiniMapBattlefieldFrame.status == "active", "the port must enter the battleground")
LeaveBattlefield()
assert(not MiniMapBattlefieldFrame:IsShown(), "the minimap icon must hide after the player leaves")
