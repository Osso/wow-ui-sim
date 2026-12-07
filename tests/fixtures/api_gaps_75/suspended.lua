local name = ...
local entry = CreateFrame('Frame', nil, UIParent, 'QueueStatusEntryTemplate')
QueueStatusEntry_SetUpLFG(entry, LE_LFG_CATEGORY_LFD)
assert(entry.ExtraText:IsShown() and entry.ExtraText:GetText() == RAID_MEMBER_NOT_READY:format(name))
