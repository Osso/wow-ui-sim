-- BLIZZARD: Blizzard_MicroMenu/Mists/MicroMenuContainerOverrides.lua gives the order and
-- childXPadding -4; Classic/MainMenuBarMicroButtons.xml gives 29x37 buttons.
-- Blizzard_EditMode/Classic/EditModePresetLayouts.lua anchors the container BOTTOMLEFT to
-- MainMenuBarArtFrame BOTTOM at (36, 2); the 36 is in Mists/EditModePresetLayoutConstants.lua.
local BUTTONS = {
    "Character", "Spellbook", "Talent", "Achievement", "QuestLog", "Socials", "Guild",
    "PVP", "LFG", "Collections", "EJ", "Store", "MainMenu",
}
local ALWAYS_SHOWN = { "Character", "Spellbook", "Talent", "QuestLog", "MainMenu" }

local function check(actual, expected, what)
    assert(type(actual) == "number" and math.abs(actual - expected) <= 0.1,
        what .. "=" .. tostring(actual) .. " expected " .. tostring(expected))
end

UpdateMicroButtons()
MicroMenu:Layout()
MicroMenuContainer:Layout()

for _, name in ipairs(ALWAYS_SHOWN) do
    assert(_G[name .. "MicroButton"]:IsShown(), name .. " is hidden")
end

local artLeft, artBottom, artWidth = MainMenuBarArtFrame:GetRect()
local left, bottom, width, height = MicroMenuContainer:GetRect()
check(left, artLeft + artWidth / 2 + 36, "container_left")
check(bottom, artBottom + 2, "container_bottom")

local shown = 0
for _, name in ipairs(BUTTONS) do
    local button = _G[name .. "MicroButton"]
    if button:IsShown() then
        local l, b, w, h = button:GetRect()
        check(w, 29, name .. "_width")
        check(h, 37, name .. "_height")
        check(l, left + shown * 25, name .. "_left")
        check(b, bottom, name .. "_bottom")
        shown = shown + 1
    end
end

local menuLeft, menuBottom, menuWidth, menuHeight = MicroMenu:GetRect()
check(menuLeft, left, "menu_left")
check(menuBottom, bottom, "menu_bottom")
check(menuWidth, shown * 25 + 4, "menu_width")
check(menuHeight, 37, "menu_height")
check(width, menuWidth, "container_width")
check(height, menuHeight, "container_height")
