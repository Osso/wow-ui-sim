-- BLIZZARD: Blizzard_ActionBar/Classic/StatusTrackingBar.xml, StatusTrackingBarTemplate.xml
-- and StatusTrackingManagerOverrides.lua; the container anchors are in
-- Blizzard_EditMode/Classic/EditModePresetLayouts.lua. GetRect is in the scale of the frame.
local function check(actual, expected, what)
    assert(type(actual) == "number" and math.abs(actual - expected) <= 0.1,
        what .. "=" .. tostring(actual) .. " expected " .. tostring(expected))
end

local function check_anchor(frame, point, relative, relativePoint, y, what)
    assert(frame:GetNumPoints() == 1, what .. "_points=" .. frame:GetNumPoints())
    local p, r, rp, ox, oy = frame:GetPoint(1)
    assert(p == point and (r or frame:GetParent()) == relative and rp == relativePoint,
        what .. "_anchor=" .. tostring(p) .. "," .. tostring(rp))
    check(ox, 0, what .. "_x")
    check(oy, y, what .. "_y")
end

local function check_size(frame, width, height, what)
    assert(frame:IsShown(), what .. "_hidden")
    local _, _, w, h = frame:GetRect()
    check(w, width, what .. "_width")
    check(h, height, what .. "_height")
end

local manager = StatusTrackingBarManager
manager:UpdateBarsShown()
check_anchor(manager, "BOTTOM", MainMenuBar, "TOP", -13, "manager")
check_size(manager, 1024, 23, "manager")
local wrath = ClassicExpansionAtLeast(LE_EXPANSION_WRATH_OF_THE_LICH_KING)
check(manager:GetScale(), wrath and 1.015 or 1, "manager_scale")

local bars = StatusTrackingBarInfo.BarsEnum
for _, expected in ipairs({
    { container = manager.MainStatusTrackingBarContainer, y = 0, bar = bars.Experience, what = "main" },
    { container = manager.SecondaryStatusTrackingBarContainer, y = 10, bar = bars.Reputation, what = "secondary" },
}) do
    local container, what = expected.container, expected.what
    check_anchor(container, "BOTTOM", manager, "BOTTOM", expected.y, what)
    check_size(container, 1024, 13, what)
    assert(container.shownBarIndex == expected.bar, what .. "_bar=" .. tostring(container.shownBarIndex))

    local bar = container.bars[expected.bar]
    check_size(bar, 1024, 13, what .. "_bar")
    check(bar:GetLeft(), container:GetLeft(), what .. "_bar_left")
    check(bar:GetBottom(), container:GetBottom(), what .. "_bar_bottom")
    check_anchor(bar.StatusBar, "RIGHT", bar, "RIGHT", 0, what .. "_status")
    check_size(bar.StatusBar, 1024, 13, what .. "_status")
end
