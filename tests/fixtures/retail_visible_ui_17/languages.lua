local pop = StaticPopup_FindVisible('RPE_TURNSTRAFE_CHANGED')
if pop then pop:GetButton2():Click() end
A_Admin.SetManualClock(100)
SetCVar('textLocale', 'enUS')
SetCVar('audioLocale', 'enUS')
SettingsPanel:Open()
local function find(list)
    for _, c in ipairs(list) do
        if c:GetName() == 'Languages' then return c end
        if c.subcategories then local s = find(c.subcategories); if s then return s end end
    end
end
SettingsPanel:SelectCategory(assert(find(SettingsPanel:GetAllCategories())), true)
A_Admin.AdvanceTime(.3)
local text
for _, f in ipairs(SettingsPanel:GetSettingsList().ScrollBox:GetFrames()) do
    local d = f:GetElementData()
    local s = d and d.GetSetting and d:GetSetting()
    if s and s:GetVariable() == 'textLocale' then text = f.Control.Dropdown end
end
assert(text:IsVisible())
for _, locale in ipairs({'enUS', 'frFR'}) do
    SetCVar('textLocale', locale)
    text:OpenMenu()
    A_Admin.AdvanceTime(.2)
    assert(text:IsMenuOpen(), 'menu must open for '..locale)
    text:CloseMenu()
end
local locales = {GetAvailableLocales()}
local seen = {}
for _, locale in ipairs(locales) do seen[locale] = true end
assert(seen.enUS and seen.frFR)
