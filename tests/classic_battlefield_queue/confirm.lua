-- The host offers the port to Warsong Gulch in slot 1, with 80 seconds to enter.
local seconds = GetBattlefieldPortExpiration(1)
assert(seconds > 60 and seconds <= 80, "the offer must have its time")

local function shows(remaining)
    local text = format(BATTLEFIELD_QUEUE_CONFIRM, "Warsong Gulch", SecondsToTime(remaining))
    return MiniMapBattlefieldFrame.tooltip:find(text, 1, true)
end
-- The clock can go on between the event and this line.
local shown = false
for remaining = seconds, 80 do
    shown = shown or shows(remaining)
end
assert(shown, "the minimap must show the time to enter")
assert(PVPReadyDialog:IsShown(), "the client must ask the player to enter")
