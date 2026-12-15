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
//! Fresh-env selectors are RED on base 664d87013b (partial load): Forever has a
//! stub `GetOrCreateSettingsGroup` and noop previews; Retail and Forever both
//! have seeded `INTERFACE_CATEGORY_ID`/`AUDIO_CATEGORY_ID` = 1/2. Full-startup
//! selectors other than ping first repeat the fresh-env absence (so they fail
//! at base or under a restored fabrication), then assert the shipped
//! producer's output through the normal opener. The ping selector checks the
//! shipped initializer only and passes on Forever at base. PTR is a preservation selector (passes at base).

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

fn full_startup_env() -> WowLuaEnv {
    let env = env();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

const NO_CATEGORY_CONSTANTS: &str = r#"
assert(rawget(Settings, "INTERFACE_CATEGORY_ID") == nil,
    "seeded interface category constant must not be fabricated")
assert(rawget(Settings, "AUDIO_CATEGORY_ID") == nil,
    "seeded audio category constant must not be fabricated")
"#;

const NO_GROUP_FACTORY: &str = r#"
assert(rawget(Settings, "GetOrCreateSettingsGroup") == nil,
    "group factory stub must not be fabricated on model profiles")
"#;

const NO_NOOP_PREVIEWS: &str = r#"
assert(rawget(SettingsPanel, "AccessibilityFontPreview") == nil,
    "noop accessibility preview must not be fabricated")
assert(rawget(SettingsPanel, "QuestTextPreview") == nil,
    "noop quest-text preview must not be fabricated")
"#;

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

const SHIPPED_CATEGORY_IDS_AND_SELECTION: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Frame"),
    "shipped Interface registrant must load")
assert(type(Settings.INTERFACE_CATEGORY_ID) == "number",
    "shipped Interface.lua must assign INTERFACE_CATEGORY_ID")
assert(type(Settings.AUDIO_CATEGORY_ID) == "number",
    "shipped Audio.lua must assign AUDIO_CATEGORY_ID")
local function findByName(want)
    local walk
    walk = function(cat)
        if cat:GetName() == want then return cat end
        for _, sub in ipairs(cat.subcategories or {}) do
            local hit = walk(sub)
            if hit then return hit end
        end
    end
    for _, tbl in ipairs(SettingsPanel:GetCategoryList().groups) do
        for _, cat in ipairs(tbl.categories or {}) do
            local hit = walk(cat)
            if hit then return hit end
        end
    end
end
local interfaceCat = findByName(INTERFACE_LABEL)
local audioCat = findByName(AUDIO_LABEL)
assert(interfaceCat and audioCat,
    "category list must hold the shipped Interface/Audio label categories")
assert(Settings.INTERFACE_CATEGORY_ID == interfaceCat:GetID(),
    "INTERFACE_CATEGORY_ID must equal the Interface label category ID")
assert(Settings.AUDIO_CATEGORY_ID == audioCat:GetID(),
    "AUDIO_CATEGORY_ID must equal the Audio label category ID")
Settings.OpenToCategory(interfaceCat:GetID())
assert(SettingsPanel:IsShown(), "normal opener must show the panel")
local current = SettingsPanel:GetCurrentCategory()
assert(current and current:GetID() == interfaceCat:GetID(),
    "normal opener must select the independently found Interface category")
"#;

const SHIPPED_AUDIO_DROPDOWN_OPTIONS: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Shared"),
    "shipped Audio definitions must load")
assert(type(Settings.AUDIO_CATEGORY_ID) == "number",
    "shipped Audio.lua must assign AUDIO_CATEGORY_ID")
local layout = SettingsPanel:GetLayout(
    Settings.GetCategory(Settings.AUDIO_CATEGORY_ID))
assert(layout, "shipped Audio layout must exist")
local outputInitializer = nil
for _, initializer in ipairs(layout:GetInitializers()) do
    local setting = initializer.GetSetting and initializer:GetSetting()
    if setting and setting:GetVariable() == "Sound_OutputDriverIndex" then
        outputInitializer = initializer
        break
    end
end
assert(outputInitializer,
    "shipped Audio.lua must register the output driver dropdown")
local getOptions = outputInitializer:GetOptions()
assert(type(getOptions) == "function",
    "shipped output dropdown must expose a live options function")
assert(A_Admin and type(A_Admin.SetLegacySoundDrivers) == "function",
    "supported sound driver catalog input must exist")
local function optionsAre(want)
    local options = getOptions()
    assert(type(options) == "table" and #options == #want,
        "live output dropdown must reflect the supplied catalog size")
    for i, label in ipairs(want) do
        assert(options[i].value == i - 1 and options[i].label == label,
            "live output dropdown must reflect the supplied catalog labels")
    end
end
A_Admin.SetLegacySoundDrivers('{"gameOutput":["Retire94Speakers","Retire94Headphones"],"gameInput":["Retire94Mic"],"chatOutput":["Retire94Voice"],"chatInput":["Retire94VoiceMic"]}')
optionsAre({"Retire94Speakers", "Retire94Headphones"})
A_Admin.SetLegacySoundDrivers('{"gameOutput":["Retire94USB"],"gameInput":["Retire94Cam"],"chatOutput":["Retire94Mon"],"chatInput":["Retire94Line"]}')
optionsAre({"Retire94USB"})
"#;

const SHIPPED_GROUP_FACTORY: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Shared"),
    "shipped Groups.lua must load")
assert(type(Settings.GetOrCreateSettingsGroup) == "function",
    "shipped Settings must define GetOrCreateSettingsGroup")
local before = {}
for _, group in ipairs(SettingsPanel:GetCategoryList().groups) do
    before[group.groupText] = group.order
end
assert(before[SETTING_GROUP_SYSTEM] ~= nil
    and before[SETTING_GROUP_ACCESSIBILITY] ~= nil
    and before[SETTING_GROUP_GAMEPLAY] ~= nil,
    "shipped Groups.lua must already create the game groups")
assert(select('#', Settings.GetOrCreateSettingsGroup(
    SETTING_GROUP_SYSTEM, before[SETTING_GROUP_SYSTEM])) == 0,
    "shipped group factory returns zero values")
assert(before[SETTING_GROUP_SYSTEM] == 3
    and before[SETTING_GROUP_ACCESSIBILITY] == 2
    and before[SETTING_GROUP_GAMEPLAY] == 1,
    "in-game shipped group orders must match Groups.lua")
assert(select('#', Settings.GetOrCreateSettingsGroup(
    "Retire94ProbeGroup", 7)) == 0,
    "shipped group factory returns zero values for a new group")
local found = false
for _, group in ipairs(SettingsPanel:GetCategoryList().groups) do
    if group.groupText == "Retire94ProbeGroup" then
        found = group.order == 7
    end
end
assert(found, "shipped factory must create the group through the panel list")
"#;

const SHIPPED_PREVIEWS: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Shared"),
    "shipped Text definitions must load")
local fontPreview = SettingsPanel.AccessibilityFontPreview
local questPreview = SettingsPanel.QuestTextPreview
assert(fontPreview and questPreview,
    "shipped preview XML must create both preview frames")
assert(fontPreview.RegisterWithSettingInitializer
    == AccessibilitySettingsPreviewMixin.RegisterWithSettingInitializer,
    "font preview must use the shipped mixin, not the noop")
assert(fontPreview.SetValueAccessor
    == AccessibilitySettingsPreviewMixin.SetValueAccessor,
    "font preview must use the shipped accessor setter")
assert(fontPreview.UpdatePreview
    == AccessibilityFontPreviewMixin.UpdatePreview,
    "font preview must use the shipped preview update")
assert(questPreview.RegisterWithSettingInitializer
    == AccessibilitySettingsPreviewMixin.RegisterWithSettingInitializer,
    "quest preview must use the shipped mixin, not the noop")
assert(questPreview.SetValueAccessor
    == AccessibilitySettingsPreviewMixin.SetValueAccessor,
    "quest preview must use the shipped accessor setter")
assert(questPreview.UpdatePreview
    == QuestTextPreviewMixin.UpdatePreview,
    "quest preview must use the shipped preview update")
assert(type(fontPreview.accessor) == "function",
    "Text.lua must register the font preview accessor")
assert(type(questPreview.accessor) == "function",
    "Text.lua must register the quest preview accessor")
assert(fontPreview:GetValue() == TextSizeManager:GetSettingValue(),
    "font preview accessor must read the shipped text-size setting")
assert(questPreview:GetValue() == GetCVarNumberOrDefault("questTextContrast"),
    "quest preview accessor must read the shipped contrast setting")
assert(fontPreview:GetObjectType() == "Frame"
    and questPreview:GetObjectType() == "Frame",
    "shipped preview XML must create real frames, not plain tables")
assert(fontPreview:GetParent() == SettingsPanel
    and questPreview:GetParent() == SettingsPanel,
    "shipped preview XML frames must be parented to SettingsPanel")
assert(fontPreview.TitleText:GetObjectType() == "FontString"
    and questPreview.TitleText:GetObjectType() == "FontString",
    "shipped preview XML must create TitleText font strings")
assert(fontPreview.BodyText:GetObjectType() == "FontString"
    and questPreview.BodyText:GetObjectType() == "FontString",
    "shipped preview XML must create BodyText font strings")
assert(questPreview.Background:GetObjectType() == "Texture",
    "shipped quest preview XML must create the Background texture")
"#;

const SHIPPED_PING_INITIALIZER: &str = r#"
assert(C_AddOns.IsAddOnLoaded("Blizzard_SettingsDefinitions_Shared"),
    "shipped Audio definitions must load")
assert(Settings.PingSoundsInitializer ~= nil,
    "shipped AudioOverrides must publish PingSoundsInitializer")
local initializer = Settings.PingSoundsInitializer
local cbSetting = initializer.data and initializer.data.cbSetting
local sliderSetting = initializer.data and initializer.data.sliderSetting
assert(cbSetting and cbSetting:GetVariable() == "Sound_EnablePingSounds",
    "shipped ping initializer must wrap the ping-sounds checkbox setting")
assert(sliderSetting and sliderSetting:GetVariable() == "Sound_PingVolume",
    "shipped ping initializer must wrap the ping-volume slider setting")
assert(type(Settings.PINGSYSTEM_CATEGORY_ID) == "number",
    "shipped PingSystem.lua must assign PINGSYSTEM_CATEGORY_ID")
local pingLayout = SettingsPanel:GetLayout(
    Settings.GetCategory(Settings.PINGSYSTEM_CATEGORY_ID))
assert(pingLayout, "shipped PingSystem layout must exist")
local mirrored = false
for _, entry in ipairs(pingLayout:GetInitializers()) do
    if entry == initializer then
        mirrored = true
    end
end
assert(mirrored, "PingSystem must mirror the shipped ping initializer")
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_shipped_category_ids_and_interface_selection() {
    test_timeout! {
        env().exec(NO_CATEGORY_CONSTANTS)
            .expect("seeded category constants must stay unfabricated");
        full_startup_env()
            .exec(SHIPPED_CATEGORY_IDS_AND_SELECTION)
            .expect("normal opener must select the shipped Interface category");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_shipped_audio_dropdown_has_live_options() {
    test_timeout! {
        env().exec(NO_CATEGORY_CONSTANTS)
            .expect("seeded audio constant must stay unfabricated");
        full_startup_env()
            .exec(SHIPPED_AUDIO_DROPDOWN_OPTIONS)
            .expect("live audio dropdown must have options");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_shipped_group_factory_returns_shipped_group() {
    test_timeout! {
        env().exec(NO_GROUP_FACTORY)
            .expect("group factory stub must stay unfabricated");
        full_startup_env()
            .exec(SHIPPED_GROUP_FACTORY)
            .expect("shipped group factory must create the shipped group");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_shipped_previews_are_xml_frames() {
    test_timeout! {
        env().exec(NO_NOOP_PREVIEWS)
            .expect("noop previews must stay unfabricated");
        full_startup_env()
            .exec(SHIPPED_PREVIEWS)
            .expect("shipped XML previews must be wired by Text.lua");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_shipped_ping_initializer_is_non_nil() {
    test_timeout! {
        full_startup_env()
            .exec(SHIPPED_PING_INITIALIZER)
            .expect("shipped ping initializer must be published and mirrored");
    }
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
