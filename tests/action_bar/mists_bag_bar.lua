-- BLIZZARD: Blizzard_MainMenuBarBagButtons/Classic/MainMenuBarBagButtons.xml hides the expand
-- toggle and has no reagent slot; Shared/BagsBar.lua chains the slots. The 30px size is in
-- Mists/MainMenuBarBagButtonsConsts.lua; the padding 2 and the x offset -4 are in
-- Blizzard_EditMode/Mists/EditModePresetLayoutConstants.lua.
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
assert(not KeyRingButton:IsShown(), "Mists has no keyring")

BagsBar:Layout()
check_anchor(BagsBar, "BOTTOMRIGHT", MainMenuBarArtFrame, "BOTTOMRIGHT", -4, 2)
-- Five 30px buttons and four gaps of 2px.
check_size(BagsBar, 158, 37)
check_anchor(MainMenuBarBackpackButton, "RIGHT", BagsBar, "RIGHT", 0, 0)
check_size(MainMenuBarBackpackButton, 30, 30)

local previous = MainMenuBarBackpackButton
for index = 0, 3 do
    local slot = _G["CharacterBag" .. index .. "Slot"]
    check_anchor(slot, "RIGHT", previous, "LEFT", -2, 0)
    check_size(slot, 30, 30)
    previous = slot
end
check(previous:GetLeft(), BagsBar:GetLeft(), "last_slot_left")
