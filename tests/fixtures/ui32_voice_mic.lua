local list=SettingsPanel:GetSettingsList()
list:ScrollToElementByName(VOICE_CHAT_TEST_MIC_DEVICE)
local row=assert(list.ScrollBox:FindFrameByPredicate(function(f) return f.ToggleTest and f.VUMeter end))
assert(row:IsVisible() and row.ToggleTest:IsEnabled())
local play=row.ToggleTest.Texture:GetTexture()
for _,energy in ipairs({.25,.75}) do
    row.ToggleTest:Click()
    assert(row.data.isTesting and row.ToggleTest.Texture:GetTexture()~=play)
    A_Admin.FireEvent('VOICE_CHAT_AUDIO_CAPTURE_ENERGY',true,energy)
    assert(math.abs(row.VUMeter.Status:GetValue()-energy)<.01)
    row.ToggleTest:Click()
    assert(not row.data.isTesting and row.ToggleTest.Texture:GetTexture()==play and row.VUMeter.Status:GetValue()==0)
end
