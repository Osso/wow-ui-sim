-- BLIZZARD: Blizzard_MainMenuBarBagButtons/Classic/MainMenuBarBagButtons.xml hides the expand
-- toggle, has no reagent slot and gives the 18x39 keyring; Shared/BagsBar.lua chains the slots.
-- The slot size is in {Classic,Mists}/MainMenuBarBagButtonsConsts.lua; the padding and the x
-- offset are in Blizzard_EditMode/{Classic,Mists}/EditModePresetLayoutConstants.lua.
local hasKeyring = not ClassicExpansionAtLeast(LE_EXPANSION_MISTS_OF_PANDARIA)
local size, padding, offsetX = 30, 2, -4
if hasKeyring then
    size, padding, offsetX = 37, 5, -6
end
-- GetBagBarLength also counts a registered keyring that is hidden.
local keyringLength = hasKeyring and 18 + padding or 0

local function check(actual, expected, what)
    assert(type(actual) == "number" and math.abs(actual - expected) <= 0.1,
        what .. "=" .. tostring(actual) .. " expected " .. tostring(expected))
end

local function check_anchor(frame, point, relative, relativePoint, x, y)
    local what = frame:GetName()
    assert(frame:GetNumPoints() == 1, what .. "_points=" .. frame:GetNumPoints())
    local p, r, rp, ox, oy = frame:GetPoint(1)
    assert(p == point and (r or frame:GetParent()) == relative and rp == relativePoint,
        what .. "_anchor=" .. tostring(p) .. "," .. tostring(rp))
    check(ox, x, what .. "_x")
    check(oy, y, what .. "_y")
end

local function check_size(frame, width, height)
    assert(frame:IsShown(), frame:GetName() .. "_hidden")
    local _, _, w, h = frame:GetRect()
    check(w, width, frame:GetName() .. "_width")
    check(h, height, frame:GetName() .. "_height")
end

assert(BagBarExpandToggle == nil, "the classic bag bar has no expand toggle")
assert(CharacterReagentBag0Slot == nil, "the classic bag bar has no reagent slot")
assert(IsKeyRingEnabled() == hasKeyring, "keyring capability")
assert(not KeyRingButton:IsShown(), "the keyring is shown before the player has a key")

BagsBar:Layout()
check_anchor(BagsBar, "BOTTOMRIGHT", MainMenuBarArtFrame, "BOTTOMRIGHT", offsetX, 2)
check_size(BagsBar, 5 * size + 4 * padding + keyringLength, 37)
check_anchor(MainMenuBarBackpackButton, "RIGHT", BagsBar, "RIGHT", 0, 0)
check_size(MainMenuBarBackpackButton, size, size)

local previous = MainMenuBarBackpackButton
for index = 0, 3 do
    local slot = _G["CharacterBag" .. index .. "Slot"]
    check_anchor(slot, "RIGHT", previous, "LEFT", -padding, 0)
    check_size(slot, size, size)
    previous = slot
end
check(previous:GetLeft(), BagsBar:GetLeft() + keyringLength, "last_slot_left")

if hasKeyring then
    -- Blizzard_ActionBar/Classic/MainMenuBar.lua:144-153; KeyringMixin:OnShow runs the layout.
    SetCVar("showKeyring", 1)
    MainMenuBar_UpdateKeyRing()
    check_anchor(KeyRingButton, "RIGHT", previous, "LEFT", -padding, 0)
    check_size(KeyRingButton, 18, 39)
    check(KeyRingButton:GetLeft(), BagsBar:GetLeft(), "keyring_left")
end
