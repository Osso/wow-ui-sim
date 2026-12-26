local LAST_TUTORIAL = 61

local function assert_all_flagged(expected, reason)
    for id = 1, LAST_TUTORIAL do
        assert(IsTutorialFlagged(id) == expected, reason .. ": " .. id)
    end
    assert(CanResetTutorials() == expected, reason)
end

local option = Settings.GetSetting("showTutorials")
for _, enabled in ipairs({ true, false }) do
    option:SetValue(enabled)
    assert(GetCVar("showTutorials") == (enabled and "1" or "0"), "the option must write the CVar")
    assert(GetTutorialsEnabled() == enabled, "the option must change the setting")
    assert_all_flagged(false, "the option must not change the seen tutorials")
end

TutorialFrame_Update(10)
assert(IsTutorialFlagged(10) == true, "the window must flag the tutorial that it shows")
assert(CanResetTutorials() == true, "a seen tutorial can be reset")

SetCVar("lastGarrisonMissionTutorial", "3")
InterfaceOverrides.ShowTutorialsOnButtonClick()
assert(GetTutorialsEnabled() == true, "the button must turn the setting on")
assert(GetCVar("lastGarrisonMissionTutorial") == "0", "the button must reset the tutorial CVars")
assert_all_flagged(false, "the button must reset the seen tutorials")

TutorialFrame:Show()
TutorialFrameCheckButton:SetChecked(false)
TutorialFrame:Hide()
assert(GetTutorialsEnabled() == false, "a window closed without the check mark must turn the setting off")
assert_all_flagged(true, "a window closed without the check mark must mark every tutorial as seen")
