#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::panel_fixtures::setup_env;

const CASE: &str = r#"
    local category = Settings.GetCategory(Settings.AUDIO_CATEGORY_ID)
    local layout = SettingsPanel:GetLayout(category)
    local optionsFunc
    for _, initializer in ipairs(layout:GetInitializers()) do
        local setting = initializer.GetSetting and initializer:GetSetting()
        if setting and setting:GetVariable() == 'Sound_OutputDriverIndex' then
            optionsFunc = initializer:GetOptions()
            break
        end
    end
    assert(type(optionsFunc) == 'function')
    A_Admin.SetLegacySoundDrivers('{"gameOutput":["Speakers","Headphones"],"gameInput":["Mic"],"chatOutput":["Voice speakers"],"chatInput":["Voice mic","Voice USB"]}')
    local options = optionsFunc()
    assert(#options == 2 and options[1].value == 0 and options[1].label == 'Speakers')
    assert(options[2].value == 1 and options[2].label == 'Headphones')
    assert(Sound_GameSystem_GetNumOutputDrivers() == 2)
    assert(Sound_GameSystem_GetOutputDriverNameByIndex(0) == 'Speakers')
    assert(Sound_GameSystem_GetNumInputDrivers() == 1)
    assert(Sound_GameSystem_GetInputDriverNameByIndex(0) == 'Mic')
    assert(Sound_ChatSystem_GetNumOutputDrivers() == 1)
    assert(Sound_ChatSystem_GetOutputDriverNameByIndex(0) == 'Voice speakers')
    assert(Sound_ChatSystem_GetNumInputDrivers() == 2)
    assert(Sound_ChatSystem_GetInputDriverNameByIndex(1) == 'Voice USB')
    A_Admin.SetLegacySoundDrivers('{"gameOutput":["USB"],"gameInput":["Camera","Line"],"chatOutput":["Voice USB","Monitor"],"chatInput":["Voice line"]}')
    options = optionsFunc()
    assert(#options == 1 and options[1].value == 0 and options[1].label == 'USB')
    assert(Sound_GameSystem_GetNumOutputDrivers() == 1)
    assert(Sound_GameSystem_GetOutputDriverNameByIndex(1) == nil)
    assert(Sound_GameSystem_GetNumInputDrivers() == 2)
    assert(Sound_GameSystem_GetInputDriverNameByIndex(1) == 'Line')
    assert(Sound_ChatSystem_GetNumOutputDrivers() == 2)
    assert(Sound_ChatSystem_GetOutputDriverNameByIndex(1) == 'Monitor')
    assert(Sound_ChatSystem_GetNumInputDrivers() == 1)
    assert(Sound_ChatSystem_GetInputDriverNameByIndex(0) == 'Voice line')
    assert(Sound_ChatSystem_GetInputDriverNameByIndex(-1) == nil)
"#;

#[test]
fn sound_driver_catalog_updates_selected_audio_options() {
    let env = setup_env();
    env.exec(CASE).unwrap();
}
