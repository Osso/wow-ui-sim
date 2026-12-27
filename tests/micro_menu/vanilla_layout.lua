-- BLIZZARD: Blizzard_MicroMenu/Vanilla/MicroMenuContainerOverrides.lua gives the order;
-- Classic/MicroMenuContainer.xml gives childXPadding -3; Classic/MainMenuBarMicroButtons.xml
-- gives 29x37 buttons. Blizzard_EditMode/Classic/EditModePresetLayouts.lua anchors the
-- container BOTTOMLEFT to MainMenuBarArtFrame BOTTOM at (40, 2); the 40 is in
-- Classic/EditModePresetLayoutConstants.lua.
local BUTTONS = {
    "Character", "Spellbook", "Talent", "QuestLog", "Socials", "Guild", "WorldMap",
    "MainMenu", "Help",
}
local ALWAYS_SHOWN = { "Character", "Spellbook", "QuestLog", "WorldMap", "MainMenu", "Help" }
local ANCHOR_X, STEP = 40, 26
