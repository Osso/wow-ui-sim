local manager, bar = EditModeManagerFrame, MainActionBar
local setting = Enum.EditModeActionBarSetting.IconSize
local function tick()
    for _ = 1, 8 do A_Admin.AdvanceTime(.05) end
end
if save or savedSize ~= 100 then
    manager.LayoutDropdown:OpenMenu(); tick()
    menuRow(EditModeLayoutManagerUtil.GetNewLayoutText(false)):Click()
    EditModeLayoutDialog.LayoutNameEditBox:SetText('Exit regression'); tick()
    assert(EditModeLayoutDialog.AcceptButton:IsEnabled())
    EditModeLayoutDialog.AcceptButton:Click(); tick()
    assert(manager:GetActiveLayoutInfo().layoutName == 'Exit regression')
end
local function preview(iconSize)
    manager:SelectSystem(bar)
    assert(EditModeSystemSettingsDialog:IsVisible())
    EditModeSystemSettingsDialog:OnSettingValueChanged(setting, iconSize); tick()
    assert(bar:GetSettingValue(setting) == iconSize and manager:HasActiveChanges())
end
if savedSize ~= 100 then
    preview(savedSize)
    manager.SaveChangesButton:Click(); tick()
    assert(not manager:HasActiveChanges())
end
assert(bar:GetSettingValue(setting) == savedSize and math.abs(ActionButton1:GetEffectiveScale() - savedSize / 100) < .001)
local layout = C_EditMode.GetLayouts().activeLayout
local exitSize
EventRegistry:RegisterCallback('EditMode.Exit', function() exitSize = bar:GetSettingValue(setting) end)
preview(size)
manager.CloseButton:Click(); tick()
local dialog = EditModeUnsavedChangesDialog
assert(dialog:IsVisible())
local button = save and dialog.SaveAndProceedButton or dialog.ProceedButton
assert(button:GetText() == (save and HUD_EDIT_MODE_SAVE_AND_EXIT or HUD_EDIT_MODE_EXIT))
button:Click(); tick()
assert(not manager:IsVisible() and not manager:IsEditModeActive())
local expected = save and size or savedSize
assert(bar:GetSettingValue(setting) == expected and math.abs(ActionButton1:GetEffectiveScale() - expected / 100) < .001,
    ('exit with save=%s left icon size %s, expected %d'):format(tostring(save), tostring(bar:GetSettingValue(setting)), expected))
assert(not manager:HasActiveChanges() and exitSize == expected)
assert(C_EditMode.GetLayouts().activeLayout == layout, 'exit switched away from the active layout')
if save then
    ShowUIPanel(manager); tick()
    assert(bar:GetSettingValue(setting) == size and not manager:HasActiveChanges())
end
