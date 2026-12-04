local list=SettingsPanel:GetSettingsList()
list:ScrollToElementByName(VOICE_CHAT_VOLUME)
local row=assert(list.ScrollBox:FindFrameByPredicate(function(f) return f.data and f.data.name==VOICE_CHAT_VOLUME end))
local slider=row.SliderWithSteppers.Slider; local st=Settings.GetSetting('PROXY_VOICE_OUTPUT_VOLUME')
assert(row:IsVisible() and slider:IsEnabled())
for _,value in ipairs({27,83}) do
    slider:SetValue(value); A_Admin.AdvanceTime(.2)
    assert(st:GetValue()==value and slider:GetValue()==value and C_VoiceChat.GetOutputVolume()==value)
end
