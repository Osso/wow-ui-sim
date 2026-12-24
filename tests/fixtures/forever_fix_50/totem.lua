A_Admin.SetPlayerClass(7)
local slots = {
    {name="Searing Totem", startTime=100, duration=40, modRate=2, icon=135825, spellID=3599, cannotDismiss=false},
    {name="Earthbind Totem", startTime=100, duration=30, modRate=.5, icon=136102, spellID=2484, cannotDismiss=false},
}
local record = slots[slot]
local function supply()
    A_Admin.SetTotem(slot, record)
    local button
    for frame in TotemFrame.totemPool:EnumerateActive() do
        if frame.slot == slot then button = frame end
    end
    assert(button and button:IsVisible(), "missing original totem button")
    return button
end
local function full_hover(button)
    button:GetScript("OnEnter")(button)
    assert(GameTooltip:IsVisible() and GameTooltipTextLeft1:GetText() == record.name)
end
local button = supply()
full_hover(button)
local startMs, durationMs = button.Icon.Cooldown:GetCooldownTimes()
assert(startMs == record.startTime * 1000 and durationMs == record.duration * 1000)
GameTooltip:Hide()
if checkDuration then
    local duration = GetTotemDuration(slot)
    assert(duration:GetStartTime() == record.startTime, "configured start changed")
    assert(duration:GetTotalDuration() == record.duration, "configured duration changed")
    assert(duration:GetTotalDuration(Enum.DurationTimeModifier.BaseTime) == record.duration / record.modRate,
        "base duration is not duration / modRate")
    assert(duration:GetModRate() == record.modRate,
        ("totem %d: expected configured rate %g, got %g"):format(slot, record.modRate, duration:GetModRate()))
else
    record.spellID = 0
    button = supply()
    button:GetScript("OnEnter")(button)
    assert(not GameTooltip:IsVisible() or GameTooltip:NumLines() == 0,
        ("totem %d: original hover drew a tooltip for a slot with no primary spell ID"):format(slot))
end
