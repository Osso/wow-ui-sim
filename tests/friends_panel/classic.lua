-- Mists, Era and Anniversary: FriendsList_Update of Classic/FriendsFrame.lua fills a
-- HybridScrollFrame. The legacy friend system is their only one, so WoW friends have rows too.
ToggleSocialPanel()
FriendsList_Update(true)
assert(FriendsFrame:IsShown() and FriendsListFrame:IsShown(), "native friends panel must open")

local kinds = {
    [FRIENDS_BUTTON_TYPE_WOW] = "wow",
    [FRIENDS_BUTTON_TYPE_BNET] = "bnet",
    [FRIENDS_BUTTON_TYPE_DIVIDER] = "divider",
}
local scrollFrame = FriendsFrameFriendsScrollFrame
local rows = {}
for index = 1, scrollFrame.numFriendListEntries do
    local button = assert(scrollFrame.buttons[index], "the whole list fits without a scroll")
    local kind = assert(kinds[button.buttonType], "unexpected row type")
    if kind == "divider" then
        rows[index] = kind
    else
        assert(button:IsShown(), "friend row " .. index .. " must be visible")
        rows[index] = kind .. ":" .. button.name:GetText():match("^[^ ,]+")
    end
end
return table.concat(rows, "|")
