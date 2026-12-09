local manager, bar = EditModeManagerFrame, MainActionBar
local setting = Enum.EditModeActionBarSetting.IconSize
local function tick()
    for _ = 1, 8 do A_Admin.AdvanceTime(.05) end
end
if save then
    manager.LayoutDropdown:OpenMenu(); tick()
    menuRow(EditModeLayoutManagerUtil.GetNewLayoutText(false)):Click()
    EditModeLayoutDialog.LayoutNameEditBox:SetText('Exit regression'); tick()
    assert(EditModeLayoutDialog.AcceptButton:IsEnabled())
    EditModeLayoutDialog.AcceptButton:Click(); tick()
    assert(manager:GetActiveLayoutInfo().layoutName == 'Exit regression')
end
assert(bar:GetSettingValue(setting) == 100 and ActionButton1:GetEffectiveScale() == 1)
manager:SelectSystem(bar)
assert(EditModeSystemSettingsDialog:IsVisible())
EditModeSystemSettingsDialog:OnSettingValueChanged(setting, size); tick()
assert(bar:GetSettingValue(setting) == size and manager:HasActiveChanges())
manager.CloseButton:Click(); tick()
local dialog = EditModeUnsavedChangesDialog
assert(dialog:IsVisible())
local button = save and dialog.SaveAndProceedButton or dialog.ProceedButton
assert(button:GetText() == (save and HUD_EDIT_MODE_SAVE_AND_EXIT or HUD_EDIT_MODE_EXIT))
button:Click(); tick()
assert(not manager:IsVisible() and not manager:IsEditModeActive())
local expected = save and size or 100
assert(bar:GetSettingValue(setting) == expected and math.abs(ActionButton1:GetEffectiveScale() - expected / 100) < .001,
    ('exit with save=%s left icon size %s, expected %d'):format(tostring(save), tostring(bar:GetSettingValue(setting)), expected))
assert(not manager:HasActiveChanges())
if save then
    ShowUIPanel(manager); tick()
    assert(bar:GetSettingValue(setting) == size and not manager:HasActiveChanges())
end
