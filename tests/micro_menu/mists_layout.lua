-- BLIZZARD: Blizzard_MicroMenu/Mists/MicroMenuContainerOverrides.lua gives the order and
-- childXPadding -4; Classic/MainMenuBarMicroButtons.xml gives 29x37 buttons.
-- Blizzard_EditMode/Classic/EditModePresetLayouts.lua anchors the container BOTTOMLEFT to
-- MainMenuBarArtFrame BOTTOM at (36, 2); the 36 is in Mists/EditModePresetLayoutConstants.lua.
local BUTTONS = {
    "Character", "Spellbook", "Talent", "Achievement", "QuestLog", "Socials", "Guild",
    "PVP", "LFG", "Collections", "EJ", "Store", "MainMenu",
}
local ALWAYS_SHOWN = { "Character", "Spellbook", "Talent", "QuestLog", "MainMenu" }
local ANCHOR_X, STEP = 36, 25
