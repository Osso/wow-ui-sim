SetCVar("showTutorials", "0")
assert(GetTutorialsEnabled() == false, "the setting is off")
assert(IsTutorialFlagged(10) == false, "the player did not see tutorial 10")

TutorialFrame_Update(10)
assert(IsTutorialFlagged(10) == true, "the window must flag the tutorial that it shows")

InterfaceOverrides.ShowTutorialsOnButtonClick()
assert(GetTutorialsEnabled() == true, "the button must turn the setting on")
assert(IsTutorialFlagged(10) == false, "the button must reset the seen tutorials")

TutorialFrame:Show()
TutorialFrameCheckButton:SetChecked(false)
TutorialFrame:Hide()
assert(GetTutorialsEnabled() == false, "a window closed without the check mark must turn the setting off")
