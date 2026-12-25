-- Mists shows battleground queues on the LFG eye; Era and Anniversary have a button of
-- their own (MiniMap_BattleGroundQueueSeparateButton).
local separate = MiniMap_BattleGroundQueueSeparateButton()
local icon = separate and MiniMapBattlefieldFrame or LFGMinimapFrame

local function queue_entries()
    QueueStatusFrame:Update()
    local titles = {}
    for entry in QueueStatusFrame.statusEntriesPool:EnumerateActive() do
        titles[#titles + 1] = entry.Title:GetText()
    end
    return titles
end

BattlefieldFrame_UpdateStatus(false)
assert(not icon:IsShown(), "no minimap icon without a queue")
assert(#queue_entries() == 0, "no entry for an empty queue slot")
assert(MiniMapBattlefieldFrame.tooltip == nil, "no tooltip for an empty queue slot")

if separate then
    C_PvP.JoinBattlefield(0, false)
else
    assert(C_AddOns.LoadAddOn("Blizzard_PVPUI"))
    TogglePVPFrame()
    HonorQueueFrame_SetType("bonus")
    HonorQueueFrameBonusFrame_Update()
    HonorQueueFrame_Queue(false, true)
end
local status, name = GetBattlefieldStatus(1)
assert(status == "queued" and name ~= "", "the join must fill the first queue slot")
assert(icon:IsShown(), "the minimap icon must show the queue")
BattlefieldFrame_UpdateStatus(true)
assert(MiniMapBattlefieldFrame.tooltip:find(name, 1, true), "the tooltip must name the queue")
local titles = queue_entries()
if separate then
    assert(#titles == 0, "the separate button replaces the queue status entry")
else
    assert(#titles == 1 and titles[1] == name, "one status entry for the one queue")
end

-- An active battlefield reads the shutdown timer and the winner.
AcceptBattlefieldPort(1, true)
BattlefieldFrame_UpdateStatus(false)
PVP_UpdateStatus()
assert(QueueStatus_InActiveBattlefield() == true, "the queue slot must be active")
assert(BATTLEFIELD_SHUTDOWN_TIMER == 0, "no shutdown timer was supplied")

LeaveBattlefield()
BattlefieldFrame_UpdateStatus(false)
assert(not icon:IsShown(), "the minimap icon must hide after the queue ends")
assert(#queue_entries() == 0, "no entry stays after the queue ends")
