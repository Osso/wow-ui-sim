#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-94: on Retail/Forever the temporary Settings bootstrap
//! no longer fabricates the settings-group factory, noop previews, the seeded
//! category constants/entries, or the hardcoded audio initializer. See
//! docs/specs/settings-surface-retire-workarounds-94.md.
//!
//! RED on base 664d87013b (fresh env = partial load): Forever has a stub
//! `GetOrCreateSettingsGroup` and noop previews; Retail and Forever both have
//! seeded `INTERFACE_CATEGORY_ID`/`AUDIO_CATEGORY_ID` = 1/2. PTR is a
//! preservation selector (base publication unchanged) and passes at base.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_fabricate_no_group_factory_or_seeded_categories() {
    let env = env();
    env.exec(
        r#"
        assert(rawget(Settings, "GetOrCreateSettingsGroup") == nil,
            "group factory stub must not be fabricated on model profiles")
        assert(rawget(Settings, "INTERFACE_CATEGORY_ID") == nil,
            "seeded interface category constant must not be fabricated")
        assert(rawget(Settings, "AUDIO_CATEGORY_ID") == nil,
            "seeded audio category constant must not be fabricated")
        assert(rawget(SettingsPanel, "AccessibilityFontPreview") == nil,
            "noop accessibility preview must not be fabricated")
        assert(rawget(SettingsPanel, "QuestTextPreview") == nil,
            "noop quest-text preview must not be fabricated")
        "#,
    )
    .expect("model profiles must not fabricate retired Settings items");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_fabricate_no_seeded_category_state_or_audio_initializer() {
    let env = env();
    env.exec(
        r#"
        local categories = rawget(Settings, "_categories")
        if categories ~= nil then
            assert(categories[1] == nil and categories[2] == nil,
                "seeded Interface/Audio category entries must not exist")
        end
        local layouts = rawget(SettingsPanel, "_layouts")
        if layouts ~= nil then
            assert(layouts[1] == nil and layouts[2] == nil,
                "seeded Interface/Audio layouts must not exist")
        end
        assert(Settings.GetCategory(2) == nil,
            "fallback must not resolve the fabricated audio category 2")
        "#,
    )
    .expect("model profiles must not fabricate seeded category state");
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_publication_stays_equal_to_base() {
    let env = env();
    env.exec(
        r#"
        assert(type(Settings.GetOrCreateSettingsGroup) == "function",
            "PTR group factory stub must stay published")
        assert(Settings.INTERFACE_CATEGORY_ID == 1 and Settings.AUDIO_CATEGORY_ID == 2,
            "PTR seeded category constants must stay at base values")
        assert(SettingsPanel.AccessibilityFontPreview ~= nil
            and SettingsPanel.QuestTextPreview ~= nil,
            "PTR noop previews must stay published")
        local audio = Settings.GetCategory(2)
        assert(audio ~= nil and audio:GetName() == "Audio",
            "PTR seeded audio category must stay published")
        local layout = SettingsPanel:GetLayout(audio)
        assert(layout ~= nil, "PTR seeded audio layout must stay published")
        local found = false
        for _, initializer in ipairs(layout:GetInitializers()) do
            local setting = initializer.GetSetting and initializer:GetSetting()
            if setting and setting:GetVariable() == "Sound_OutputDriverIndex" then
                found = true
            end
        end
        assert(found, "PTR fabricated audio initializer must stay published")
        "#,
    )
    .expect("PTR base publication should be preserved");
}
