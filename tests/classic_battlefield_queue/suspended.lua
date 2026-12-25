-- QueueStatusFrame.lua:381 reads the suspend flag as the ninth value.
local entry = QueueStatusFrame:GetEntry(1)
QueueStatusEntry_SetUpBattlefield(entry, 1)
assert(entry.Title:GetText() == "Warsong Gulch", "the entry must name the queue")
assert(entry.Status:GetText() == QUEUED_STATUS_SUSPENDED, "the entry must show the suspended queue")
