local notice = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if notice then notice:GetButton2():Click() end
A_Admin.SetManualClock(100)
local function graphics(categories)
    for _, category in ipairs(categories) do
        if category:GetName() == 'Graphics' then return category end
        local found = category.subcategories and graphics(category.subcategories)
        if found then return found end
    end
end
SettingsPanel:Open()
SettingsPanel:SelectCategory(assert(graphics(SettingsPanel:GetAllCategories())), true)
A_Admin.AdvanceTime(.4)
local control
for _, row in ipairs(SettingsPanel:GetSettingsList().ScrollBox:GetFrames()) do
    local setting = row.GetSetting and row:GetSetting()
    if setting and setting:GetVariable() == 'PROXY_DISPLAY_MODE' then control = row.Control end
end
assert(control)
local function changeMode(old)
    assert(GetCVarBool('gxMaximize') == old)
    local step = old and control.IncrementButton or control.DecrementButton
    assert(step:IsVisible() and step:IsEnabled())
    step:Click()
    A_Admin.AdvanceTime(.4)
    assert(GetCVarBool('gxMaximize') == old and SettingsPanel.ApplyButton:IsEnabled())
    SettingsPanel.ApplyButton:Click()
    A_Admin.AdvanceTime(.4)
    assert(GetCVarBool('gxMaximize') ~= old)
    return assert(StaticPopup_FindVisible('GAME_SETTINGS_TIMED_CONFIRMATION'))
end
local start = GetCVarBool('gxMaximize')
local keep = changeMode(start)
keep:GetButton1():Click()
assert(not StaticPopup_FindVisible('GAME_SETTINGS_TIMED_CONFIRMATION'))
assert(GetCVarBool('gxMaximize') ~= start)
local revert = changeMode(not start)
assert(revert:IsVisible())
A_Admin.AdvanceTime(9)
assert(not StaticPopup_FindVisible('GAME_SETTINGS_TIMED_CONFIRMATION'))
assert(GetCVarBool('gxMaximize') ~= start)
