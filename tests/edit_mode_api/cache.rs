use super::*;
use std::path::Path;

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};

fn is_forever() -> bool {
    ACTIVE == ClientProfile::WowForever
}

/// The active layout of an unset slot: VERIFIED 1 on Retail, Forever (item 55) and PTR,
/// 2 on Mists (item 66c). INFERRED: Era and Anniversary follow Mists.
fn unset_layout() -> i32 {
    match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever => 1,
        _ => 2,
    }
}

/// The preset among the first two that is not active on an unset slot.
fn other_preset() -> i32 {
    3 - unset_layout()
}

// Retail/PTR fixtures carry the verified 10-token row (point + relativePoint).
// Forever rows carry 4 ints, relativeTo string, two floats, then settings;
// the secondary block is only present for layout type >= 5.
fn system_row(
    system: i32,
    index: i32,
    default: i32,
    point: i32,
    relative_point: i32,
    relative_to: &str,
    x: f64,
    y: f64,
    secondary: i32,
    settings: &str,
) -> String {
    if is_forever() {
        format!("{system} {index} {default} {point} {relative_to} {x} {y} {settings}")
    } else {
        format!(
            "{system} {index} {default} {point} {relative_point} {relative_to} {x} {y} {secondary} {settings}"
        )
    }
}

// Layout header numeric field is not published. Forever uses it as the layout
// type (2 keeps the Retail-shaped fixtures in the type<4 path).
fn layout_entry(token1: i32, name: &str, systems: &[String]) -> String {
    let head = if is_forever() {
        format!("2 {name} {}", systems.len())
    } else {
        format!("{token1} {name} {}", systems.len())
    };
    if systems.is_empty() {
        head
    } else {
        format!("{head} {}", systems.join(" "))
    }
}

fn account_cache(settings: &str, layouts: &[String]) -> String {
    let mut parts = vec!["2".to_owned()];
    if settings.is_empty() {
        parts.push("0".to_owned());
    } else {
        let count = settings.split_whitespace().count();
        parts.push(count.to_string());
        parts.push(settings.to_owned());
    }
    parts.extend(layouts.iter().cloned());
    format!("{}\0", parts.join(" "))
}

fn load_cache(account: &str, character: &str, spec: i32) -> (tempfile::TempDir, WowLuaEnv) {
    load_env_with_caches(account, character, spec)
}

const SAVE_CUSTOM_LAYOUT_LUA: &str = r#"
        C_EditMode.SaveLayouts({
            layouts = {
                {
                    layoutName = "Custom",
                    layoutType = Enum.EditModeLayoutType.Account,
                    systems = {
                        {
                            system = Enum.EditModeSystem.ActionBar,
                            systemIndex = Enum.EditModeActionBarSystemIndices.MainBar,
                            isInDefaultPosition = false,
                            anchorInfo = {
                                point = "CENTER",
                                relativeTo = "UIParent",
                                relativePoint = "CENTER",
                                offsetX = 42,
                                offsetY = -7,
                            },
                            settings = {
                                {
                                    setting = Enum.EditModeActionBarSetting.IconSize,
                                    value = 4,
                                },
                            },
                        },
                    },
                },
            },
        })
        C_EditMode.SetActiveLayout(2)
        C_EditMode.SetActiveLayout(9)
"#;

const READ_CUSTOM_LAYOUT_LUA: &str = r#"
            local info = C_EditMode.GetLayouts()
            local system = info.layouts[1].systems[1]
            return info.activeLayout,
                #info.layouts,
                info.layouts[1].layoutName,
                system.anchorInfo.offsetX,
                system.settings[1].value
"#;

#[test]
fn edit_mode_layout_api_persists_active_layout_and_saved_layouts() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let (initial_active, initial_count): (i32, i32) = env
        .eval("local info = C_EditMode.GetLayouts() return info.activeLayout, #info.layouts")
        .expect("read initial edit mode layouts");
    assert_eq!(initial_active, unset_layout());
    assert_eq!(initial_count, 0);
    env.exec(SAVE_CUSTOM_LAYOUT_LUA).expect("save layout state");
    let (active, count, name, offset_x, icon_size): (i32, i32, String, i32, i32) = env
        .eval(READ_CUSTOM_LAYOUT_LUA)
        .expect("read saved layout state");
    // VERIFIED (item 56d): 2 is accepted; 9 is out of range and a no-op.
    assert_eq!(
        (active, count, name.as_str(), offset_x, icon_size),
        (2, 1, "Custom", 42, 4)
    );
}

#[test]
fn edit_mode_set_specialization_uses_current_spec_slot() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let (first, second) = (other_preset(), unset_layout());
    env.exec(&format!(
        r#"
        assert(SetSpecialization(1))
        C_EditMode.SetActiveLayout({first})
        A_Admin.SetSpec(2)
        C_EditMode.SetActiveLayout({second})
        assert(SetSpecialization(1))
        local active = C_EditMode.GetLayouts().activeLayout
        assert(active == {first}, "legacy spec switch must read current spec slot, got " .. tostring(active))
        "#,
    ))
    .expect("legacy specialization uses the current spec slot");
}

type CacheMap = std::collections::BTreeMap<String, String>;

const READ_ACCOUNT_CACHE_LUA: &str = r#"
            local info = C_EditMode.GetLayouts()
            local settings = {}
            for _, settingInfo in ipairs(C_EditMode.GetAccountSettings()) do
                settings[settingInfo.setting] = settingInfo.value
            end
            local system = info.layouts[1].systems[1]
            return {
                active = tostring(info.activeLayout),
                layout_count = tostring(#info.layouts),
                grid_spacing = tostring(settings[Enum.EditModeAccountSetting.GridSpacing]),
                damage_meter_default = tostring(settings[Enum.EditModeAccountSetting.ShowDamageMeter]),
                external_defensives_default = tostring(settings[Enum.EditModeAccountSetting.ShowExternalDefensives]),
                totem_action_bar_default = tostring(settings[Enum.EditModeAccountSetting.ShowTotemActionBar]),
                show_grid_default = tostring(settings[Enum.EditModeAccountSetting.ShowGrid]),
                settings_expanded_default = tostring(settings[Enum.EditModeAccountSetting.SettingsExpanded]),
                name = info.layouts[1].layoutName,
                system = tostring(system.system),
                system_index = tostring(system.systemIndex),
                point = system.anchorInfo.point,
                offset_x = tostring(system.anchorInfo.offsetX),
                setting_value = tostring(system.settings[2].value),
            }
"#;

fn read_account_cache(env: &WowLuaEnv) -> CacheMap {
    env.eval(READ_ACCOUNT_CACHE_LUA)
        .expect("read imported cache")
}

fn cache_num(cache: &CacheMap, key: &str) -> i32 {
    cache[key].parse().expect("numeric cache field")
}

fn assert_account_cache_defaults(c: &CacheMap) {
    // File slot 3 is the second saved layout after two presets, so the Retail
    // import resets it and Mists reads the default (item 66c). It is the first
    // saved layout after three presets.
    let active = match ACTIVE {
        ClientProfile::Ptr | ClientProfile::WowForever => 4,
        _ => unset_layout(),
    };
    assert_eq!(cache_num(c, "active"), active, "profile reset rule");
    assert_account_cache_settings(c);
    assert_account_cache_system(c);
}

fn assert_account_cache_settings(c: &CacheMap) {
    assert_eq!(
        (cache_num(c, "layout_count"), cache_num(c, "grid_spacing")),
        (1, 100)
    );
    let defaults = (
        cache_num(c, "damage_meter_default"),
        cache_num(c, "external_defensives_default"),
    );
    assert_eq!(defaults, (1, 1));
    assert_eq!(cache_num(c, "totem_action_bar_default"), 0);
    assert_eq!(
        cache_num(c, "show_grid_default"),
        1,
        "cache ShowGrid wins over seed"
    );
    assert_eq!(cache_num(c, "settings_expanded_default"), 1);
}

fn assert_account_cache_system(c: &CacheMap) {
    let sys = (
        c["name"].as_str(),
        cache_num(c, "system"),
        cache_num(c, "system_index"),
    );
    assert_eq!(sys, ("Custom", 0, 1));
    let anchor = (
        c["point"].as_str(),
        c["offset_x"].as_str(),
        cache_num(c, "setting_value"),
    );
    assert_eq!(anchor, ("CENTER", "12.5", 1));
}

#[test]
fn edit_mode_layout_api_loads_wtf_cache_files() {
    let row = system_row(0, 0, 0, 4, 4, "UIParent", 12.5, -34.0, -1, "##$$");
    let account = account_cache("1 100", &[layout_entry(9, "Custom", &[row])]);
    // Five slots, no count token (VERIFIED Q3); spec 1 selects slot 0 = 3,
    // whose Forever header spec byte 0 keeps the selected layout.
    let (_temp, env) = load_cache(&account, "3 3 3 3 3\0", 1);
    assert_account_cache_defaults(&read_account_cache(&env));
}

fn assert_decoded_layouts(env: &WowLuaEnv) {
    env.exec(
        r##"
        local info = C_EditMode.GetLayouts()
        assert(#info.layouts == 3, "all three layouts decoded")
        assert(info.layouts[1].layoutName == "Ellesmere")
        assert(#info.layouts[1].systems == 1)
        assert(info.layouts[2].layoutName == "Empty" and #info.layouts[2].systems == 0)
        assert(info.layouts[3].layoutName == "Adjusted" and #info.layouts[3].systems == 1)
        local chat = info.layouts[3].systems[1]
        local anchor = chat.anchorInfo
        assert(chat.system == 8 and chat.systemIndex == nil)
        assert(anchor.point == "BOTTOMLEFT")
        assert(anchor.relativeTo == "UIParent" and anchor.offsetX == 35 and anchor.offsetY == 145)
        "##,
    )
    .expect("decode the profile account cache");
    if !is_forever() {
        env.exec(
            r##"
            local anchor = C_EditMode.GetLayouts().layouts[3].systems[1].anchorInfo
            assert(anchor.relativePoint == "BOTTOMLEFT", "Retail t5 relativePoint")
            "##,
        )
        .expect("Retail relativePoint token is decoded");
    }
}

#[test]
fn edit_mode_cache_reads_layout_names_and_systems() {
    let row = |system: i32, point: i32, x: f64, y: f64| {
        system_row(system, -1, 1, point, 6, "UIParent", x, y, -1, "##")
    };
    let layouts = [
        layout_entry(15, "Ellesmere", &[row(8, 1, 2.6, 27.1)]),
        layout_entry(5, "Empty", &[]),
        layout_entry(8, "Adjusted", &[row(8, 6, 35.0, 145.0)]),
    ];
    let account = account_cache("", &layouts);
    let (_temp, env) = load_cache(&account, "0 0 0 0 4\0", 1);
    assert_decoded_layouts(&env);
}

#[test]
fn edit_mode_cache_keeps_complete_layout_before_truncated_record() {
    let row = system_row(8, -1, 1, 6, 6, "UIParent", 35.0, 145.0, -1, "##");
    let mut account = account_cache("", &[layout_entry(4, "Matt", &[row])]);
    account.pop();
    account.push_str(" 3 New 1");
    let (_temp, env) = load_cache(&account, "0 0 0 0 0\0", 1);
    assert_truncated_cache_layout(&env);
}

fn assert_truncated_cache_layout(env: &WowLuaEnv) {
    env.exec(
        r##"
        local layouts = C_EditMode.GetLayouts().layouts
        assert(#layouts == 1, "complete layout survives truncation")
        assert(layouts[1].layoutName == "Matt" and #layouts[1].systems == 1)
        local anchor = layouts[1].systems[1].anchorInfo
        assert(anchor.point == "BOTTOMLEFT" and anchor.offsetX == 35 and anchor.offsetY == 145)
        "##,
    )
    .expect("preserve the last complete layout");
}

#[test]
fn edit_mode_cache_keeps_validated_row_before_truncated_alternative() {
    let (_temp, env) = load_env_with_caches("2 0 4 1 A 0 3 New 1\0", "0 0 0 0 0\0", 1);
    let name: String = env
        .eval(
            r#"
            local layouts = C_EditMode.GetLayouts().layouts
            assert(#layouts == 1, "validated row kept before truncated row")
            return layouts[1].layoutName
            "#,
        )
        .expect("read recovered row");
    assert_eq!(name, "A");
}

#[test]
fn edit_mode_wtf_cache_decodes_frame_point_numbers_like_wow() {
    let systems = [
        system_row(2, -1, 0, 2, 2, "UIParent", 0.0, 0.0, -1, "##"),
        system_row(0, 0, 0, 8, 8, "UIParent", 0.0, 0.0, -1, "##"),
        system_row(1, -1, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##"),
    ];
    let account = account_cache("", &[layout_entry(9, "Ultrawide", &systems)]);
    let (_temp, env) = load_cache(&account, "1 1 1 1 1\0", 1);
    let (minimap_point, action_bar_point, cast_bar_point): (String, String, String) = env
        .eval(
            r#"
            local systems = C_EditMode.GetLayouts().layouts[1].systems
            return systems[1].anchorInfo.point,
                systems[2].anchorInfo.point,
                systems[3].anchorInfo.point
            "#,
        )
        .expect("read decoded frame points");
    assert_eq!(
        (
            minimap_point.as_str(),
            action_bar_point.as_str(),
            cast_bar_point.as_str()
        ),
        ("TOPRIGHT", "BOTTOMRIGHT", "CENTER")
    );
}

post_wrath_ui_fixture! {
const READ_LEGACY_SETTINGS_LUA: &str = r#"
            local settingMap = {}
            for _, settingInfo in ipairs(C_EditMode.GetAccountSettings()) do
                settingMap[settingInfo.setting] = settingInfo.value
            end
            local values = {}
            local maxSetting = Enum.EditModeAccountSetting.ShowSwingTimer or Enum.EditModeAccountSetting.ShowExternalDefensives
            for setting = Enum.EditModeAccountSetting.ShowGrid, maxSetting do
                table.insert(values, tostring(setting) .. "=" .. tostring(settingMap[setting]))
            end
            return table.concat(values, ",")
"#;

fn expected_legacy_settings() -> String {
    // Cached ids 0..28 keep their values; ids 29..35 fill from the
    // VERIFIED Q5 seed. PTR/Forever declare ids 33..37; Retail only 0..32.
    let base = "0=1,1=20,2=1,3=1,4=0,5=0,6=0,7=1,8=0,9=1,10=0,11=0,12=1,13=0,14=0,15=0,16=0,17=0,18=0,19=0,20=0,21=0,22=0,23=1,24=0,25=0,26=0,27=0,28=1,29=0,30=1,31=1,32=1";
    if matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever) {
        format!("{base},33=0,34=0,35=0,36=0,37=0")
    } else {
        base.to_owned()
    }
}

post_wrath_ui_fixture! {
#[test]
fn edit_mode_account_cache_preserves_all_legacy_values_and_fills_new_defaults() {
    let settings = "1 20 1 1 0 0 0 1 0 1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1";
    let account = account_cache(settings, &[]);
    let (_temp, env) = load_cache(&account, "1\0", 1);
    let saved_values: String = env.eval(READ_LEGACY_SETTINGS_LUA).expect("read settings");
    assert_eq!(saved_values, expected_legacy_settings(), "legacy values and defaults");
}
}

}

#[test]
fn edit_mode_wtf_cache_normalizes_indexed_system_rows() {
    let systems = [
        system_row(0, 0, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##"),
        system_row(3, 7, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##"),
        system_row(6, 1, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##"),
        system_row(15, 1, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##"),
        system_row(20, 3, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##"),
        system_row(1, -1, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##"),
    ];
    let account = account_cache("", &[layout_entry(10, "Widescreen", &systems)]);
    let (_temp, env) = load_cache(&account, "1 1 1 1 1\0", 2);
    let (layout_name, indices): (String, String) = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            local layout = info.layouts[1]
            local values = {}
            for _, systemInfo in ipairs(layout.systems) do
                table.insert(values, tostring(systemInfo.systemIndex))
            end
            return layout.layoutName, table.concat(values, ",")
            "#,
        )
        .expect("read normalized edit mode indices");
    assert_eq!(layout_name, "Widescreen");
    // VERIFIED (EditModeManagerDocumentation.lua:196): systemIndex is
    // Nilable; -1 reads nil, other stored indices are zero-based.
    assert_eq!(indices, "1,8,2,2,4,nil");
}

#[test]
fn edit_mode_cache_decodes_repeated_setting_chunks_as_large_value() {
    let row = system_row(20, 0, 0, 0, 0, "UIParent", 0.0, 0.0, -1, "(-($");
    let account = account_cache("", &[layout_entry(1, "Custom", std::slice::from_ref(&row))]);
    let (_temp, env) = load_cache(&account, "1 1 1 1 1\0", 2);
    let (settings_count, setting, value): (i32, i32, i32) = env
        .eval(
            r#"
            local settings = C_EditMode.GetLayouts().layouts[1].systems[1].settings
            return #settings, settings[1].setting, settings[1].value
            "#,
        )
        .expect("read decoded edit mode settings");
    assert_eq!(settings_count, 1);
    assert_eq!(setting, 5);
    // VERIFIED (Q2): radix-93 most-significant-first: 10*93 + 1 = 931.
    assert_eq!(value, 931);
}

#[test]
fn edit_mode_wtf_cache_marks_hidden_status_tracking_bar_systems() {
    let row = system_row(15, 0, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "#");
    let account = account_cache("", &[layout_entry(1, "Hidden", &[row])]);
    let (_temp, env) = load_cache(&account, "1\0", 1);
    let (system, system_index, hidden): (i32, i32, bool) = env
        .eval(
            r#"
            local system = C_EditMode.GetLayouts().layouts[1].systems[1]
            return system.system, system.systemIndex, system.hidden == true
            "#,
        )
        .expect("read hidden status tracking system");
    assert_eq!(system, 15);
    assert_eq!(system_index, 1);
    assert!(
        hidden,
        "StatusTrackingBar1 should preserve the WTF hidden marker"
    );
}

fn load_caches_from_wtf(temp: &tempfile::TempDir, wtf_path: &Path, spec: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.state().borrow_mut().player.active_spec_index = spec;
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state))
        .expect("load edit mode cache");
    env
}

fn load_env_with_caches(
    account: &str,
    character: &str,
    spec: i32,
) -> (tempfile::TempDir, WowLuaEnv) {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(account_path.join("edit-mode-cache-account.txt"), account)
        .expect("write account edit mode cache");
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        character,
    )
    .expect("write character edit mode cache");
    let env = load_caches_from_wtf(&temp, &wtf_path, spec);
    (temp, env)
}

#[test]
fn edit_mode_cache_stops_at_nul_terminator() {
    // VERIFIED (Q2): layouts run until NUL; rows after it are ignored.
    let (_temp, env) = load_env_with_caches("2 0 1 A 0 1 B 0\0 1 C 0", "0 0 0 0 0\0", 1);
    let names: String = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            local values = {}
            for _, layout in ipairs(info.layouts) do
                table.insert(values, layout.layoutName)
            end
            assert(#values == 2, "rows after NUL must not be read")
            return table.concat(values, ",")
            "#,
        )
        .expect("read NUL-bounded layouts");
    assert_eq!(names, "A,B");
}

#[test]
fn edit_mode_cache_preserves_both_rows_under_three_token_grammar() {
    let (_temp, env) = load_env_with_caches("2 0 4 7 0 0 B 0\0", "0 0 0 0 0\0", 1);
    let names: String = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            local values = {}
            for _, layout in ipairs(info.layouts) do
                table.insert(values, layout.layoutName)
            end
            return table.concat(values, ",")
            "#,
        )
        .expect("read recovered layout stream");
    assert_eq!(names, "7,B", "full stream keeps both complete rows");
}

#[test]
fn edit_mode_cache_recovers_mixed_optional_header_rows() {
    let (_temp, env) = load_env_with_caches("2 0 4 1 A 0 4 7 0\0", "0 0 0 0 0\0", 1);
    let names = layout_names(&env);
    assert_eq!(names, "A,7", "per-row optional reading keeps complete rows");
}

#[test]
fn edit_mode_cache_recovers_numeric_named_rows_without_truncation() {
    let (_temp, env) = load_env_with_caches("2 0 4 7 0 0 8 0\0", "0 0 0 0 0\0", 1);
    assert_eq!(
        layout_names(&env),
        "7,8",
        "numeric names keep both complete rows"
    );
}

#[test]
fn edit_mode_cache_recovers_numeric_named_rows_before_truncated_row() {
    let (_temp, env) = load_env_with_caches("2 0 4 7 0 0 8 0 3 New 1\0", "0 0 0 0 0\0", 1);
    assert_eq!(
        layout_names(&env),
        "7,8",
        "truncated row must not hide earlier numeric-named rows"
    );
}

#[test]
fn edit_mode_legacy_cache_reads_counted_name_with_numeric_field() {
    // INFERRED legacy form: <len> <name> <numericField> <systemCount>.
    // "1 0 1 1 1 0" = len 1, name "1", numeric field 1, zero systems.
    let (_temp, env) = load_env_with_caches("1 0 1 1 1 0", "0 0 0 0 0\0", 1);
    let (name, count): (String, i32) = env
        .eval(
            r#"
            local layouts = C_EditMode.GetLayouts().layouts
            assert(#layouts == 1, "one legacy layout")
            return layouts[1].layoutName, #layouts[1].systems
            "#,
        )
        .expect("read legacy layout");
    assert_eq!(name, "1");
    assert_eq!(count, 0);
}

#[test]
fn edit_mode_version_above_two_applies_nothing() {
    // VERIFIED (Q2): version > 2 aborts before committing settings.
    let (_temp, env) = load_env_with_caches("3 2 1", "0 0 0 0 0\0", 1);
    let setting0: i32 = env
        .eval(
            r#"
            local map = {}
            for _, row in ipairs(C_EditMode.GetAccountSettings()) do
                map[row.setting] = row.value
            end
            return map[0]
            "#,
        )
        .expect("read setting 0");
    assert_eq!(setting0, 0, "aborted load must not commit setting 0");
}

#[test]
fn edit_mode_character_slots_parse_integers_only() {
    // Slots are ints (VERIFIED Q3); "1.5" must not become active 1.5.
    let (_temp, env) = load_env_with_caches("2 0 7 A 0\0", "0 0 1.5 0 0\0", 3);
    let active: f64 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active layout");
    assert_eq!(active, 1.0);
}

fn save_one_layout(env: &WowLuaEnv) {
    env.exec(
        r#"
        C_EditMode.SaveLayouts({
            activeLayout = 1,
            layouts = {{
                layoutName = 'A',
                layoutType = Enum.EditModeLayoutType.Account,
                systems = {{}},
            }},
        })
        "#,
    )
    .expect("save one layout");
}

fn no_cache_expected_active(profile: wow_ui_sim::client_profile::ClientProfile) -> i32 {
    use wow_ui_sim::client_profile::ClientProfile;
    match profile {
        ClientProfile::Ptr | ClientProfile::WowForever => 4,
        _ => unset_layout(),
    }
}

#[test]
fn edit_mode_cache_without_files_presets_still_initialize() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let unset: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read unset active layout");
    assert_eq!(unset, unset_layout());
    // Trigger: no cache files. SetActiveLayout(4) is valid only with
    // three presets plus the saved custom row (PTR/Forever).
    save_one_layout(&env);
    env.exec("C_EditMode.SetActiveLayout(4)")
        .expect("set active");
    let active: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active after set");
    let profile = wow_ui_sim::client_profile::ACTIVE;
    let expected = no_cache_expected_active(profile);
    assert_eq!(active, expected, "no-cache preset initialization");
}

#[test]
fn edit_mode_set_active_layout_reads_back_each_layout() {
    // VERIFIED (item 56c). Forever and PTR (item 66c) remap preset 3 without the
    // gamepad interface; the other clients have no third preset.
    let env = WowLuaEnv::new().expect("create Lua environment");
    save_one_layout(&env);
    let presets: i32 = env
        .eval("return Enum.EditModePresetLayoutsMeta.NumValues")
        .expect("read preset count");
    for index in 1..=presets + 1 {
        env.exec(&format!("C_EditMode.SetActiveLayout({index})"))
            .expect("select the layout");
        let active: i32 = env
            .eval("return C_EditMode.GetLayouts().activeLayout")
            .expect("read back the active layout");
        let remapped = presets == 3 && index == 3;
        let expected = if remapped { 1 } else { index };
        assert_eq!(active, expected);
    }
}

#[test]
fn edit_mode_set_active_layout_equal_index_preserves_minus_one_slots() {
    let account = account_cache("", &[layout_entry(1, "A", &[])]);
    let other = other_preset();
    let slots = format!("-1 {} -1 -1 -1\0", other - 1);
    let (_temp, env) = load_cache(&account, &slots, 2);
    env.exec(&format!(
        "C_EditMode.SetActiveLayout({other}); A_Admin.SetSpec(3); A_Admin.SetSpec(1)"
    ))
    .expect("equal setter leaves minus-one slots unchanged");
    let after_equal: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active after equal setter");
    assert_eq!(
        after_equal,
        unset_layout(),
        "equal setter must not write -1 slots"
    );
    env.exec(&format!(
        "C_EditMode.SetActiveLayout({other}); A_Admin.SetSpec(3)"
    ))
    .expect("non-equal setter persists to every unset slot");
    let after_write: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active after write");
    assert_eq!(
        after_write, other,
        "non-equal setter must write unset slots"
    );
}

#[test]
fn edit_mode_live_selection_survives_spec_switch_after_file_import() {
    let layouts = [layout_entry(1, "A", &[]), layout_entry(2, "B", &[])];
    let account = account_cache("", &layouts);
    let (_temp, env) = load_cache(&account, "1 1 1 1 1\0", 1);
    env.exec(
        "C_EditMode.SetActiveLayout(4); A_Admin.SetSpec(3); C_EditMode.SetActiveLayout(3); A_Admin.SetSpec(1)",
    )
    .expect("select spec-owned indices and return to spec 1");
    let active: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active after spec round-trip");
    assert_eq!(
        active, 4,
        "live spec reselection must restore the spec 1 slot"
    );
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
#[test]
fn edit_mode_deleted_layout_clears_and_shifts_in_range_slots() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        local presets = Enum.EditModePresetLayoutsMeta.NumValues
        local function save(names, active)
            local layouts = {}
            for _, name in ipairs(names) do
                table.insert(layouts, {
                    layoutName = name,
                    layoutType = Enum.EditModeLayoutType.Account,
                    systems = {},
                })
            end
            C_EditMode.SaveLayouts({ activeLayout = active, layouts = layouts })
        end
        A_Admin.SetSpec(1)
        save({'A', 'B'}, 1)
        C_EditMode.SetActiveLayout(presets + 1)
        A_Admin.SetSpec(2)
        save({'B'}, 1)
        C_EditMode.OnLayoutDeleted(presets + 1)
        A_Admin.SetSpec(1)
        local active = C_EditMode.GetLayouts().activeLayout
        assert(active == 1, 'deleted in-range index must read 1, got ' .. tostring(active))
        "#,
    )
    .expect("deleted in-range index clears");
}

/// Records `active:layouts:reconcile` for each published layout event.
fn record_layout_events(env: &WowLuaEnv) {
    env.exec(
        r#"
        LayoutEvents = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('EDIT_MODE_LAYOUTS_UPDATED')
        listener:SetScript('OnEvent', function(_, _, info, reconcile)
            assert(info.activeLayout == C_EditMode.GetLayouts().activeLayout)
            table.insert(LayoutEvents,
                info.activeLayout .. ':' .. #info.layouts .. ':' .. tostring(reconcile))
        end)
        "#,
    )
    .expect("record layout events");
}

/// Runs `code` and returns the events published before it returned.
fn layout_events_during(env: &WowLuaEnv, code: &str) -> String {
    env.exec(&format!("table.wipe(LayoutEvents); {code}"))
        .expect("run Edit Mode call");
    env.eval("return table.concat(LayoutEvents, ' ')")
        .expect("read layout events")
}

/// Publish the event of the first load, then open the gate.
fn enter_world(env: &WowLuaEnv) {
    env.fire_edit_mode_layouts_updated()
        .expect("publish the loaded layouts");
    env.state().borrow_mut().in_world = true;
}

#[test]
fn edit_mode_set_active_layout_publishes_before_it_returns() {
    // VERIFIED (items 56a, b, d).
    let env = WowLuaEnv::new().expect("create Lua environment");
    save_one_layout(&env);
    record_layout_events(&env);
    let closed = layout_events_during(&env, "C_EditMode.SetActiveLayout(2)");
    assert_eq!(closed, "", "no event before world entry");
    enter_world(&env);
    for (index, expected) in [
        (1, "1:1:false"),
        (1, "1:1:false"),
        (2, "2:1:false"),
        (0, "2:1:false"),
        (99, "2:1:false"),
    ] {
        let events = layout_events_during(&env, &format!("C_EditMode.SetActiveLayout({index})"));
        assert_eq!(events, expected, "index {index}");
    }
    let rejected = layout_events_during(
        &env,
        "for _, index in ipairs({ -1, 2 ^ 32, math.huge }) do \
         assert(not pcall(C_EditMode.SetActiveLayout, index)) end",
    );
    assert_eq!(rejected, "", "argument errors publish nothing");
}

#[test]
fn edit_mode_set_active_layout_publishes_the_active_layout_of_unset_slots() {
    // VERIFIED (item 65 Retail, item 56 Forever).
    let env = WowLuaEnv::new().expect("create Lua environment");
    enter_world(&env);
    record_layout_events(&env);
    let events = layout_events_during(&env, "C_EditMode.SetActiveLayout(1)");
    assert_eq!(events, "1:0:false");
}

#[test]
fn edit_mode_set_active_layout_without_a_valid_specialization_writes_no_slot() {
    // VERIFIED (item 65 Retail; item 61 Forever for 0; item 66c: Mists publishes 1).
    // INFERRED: 6 on Forever, PTR, Era and Anniversary.
    let env = WowLuaEnv::new().expect("create Lua environment");
    enter_world(&env);
    record_layout_events(&env);
    for spec in [0, 6] {
        let code = format!("A_Admin.SetSpec({spec}); C_EditMode.SetActiveLayout(2)");
        let events = layout_events_during(&env, &code);
        assert_eq!(events, "1:0:false", "specialization {spec}");
        env.exec(&format!(
            "for spec = 1, 5 do A_Admin.SetSpec(spec) \
             assert(C_EditMode.GetLayouts().activeLayout == {}, 'slot ' .. spec) end",
            unset_layout()
        ))
        .expect("every slot is still unset");
    }
}

#[test]
fn edit_mode_set_active_layout_stores_the_layout_before_world_entry() {
    // VERIFIED (item 56a): a closed gate stops only the event.
    let env = WowLuaEnv::new().expect("create Lua environment");
    let other = other_preset();
    let active: i32 = env
        .eval(&format!(
            "C_EditMode.SetActiveLayout({other}); return C_EditMode.GetLayouts().activeLayout"
        ))
        .expect("read the stored layout");
    assert_eq!(active, other);
}

#[test]
fn edit_mode_layout_changes_publish_one_event_each() {
    // VERIFIED (items 56e, f, 62a).
    let env = WowLuaEnv::new().expect("create Lua environment");
    enter_world(&env);
    record_layout_events(&env);
    let silent = layout_events_during(
        &env,
        "C_EditMode.SaveLayouts({ layouts = { { layoutName = 'A', \
         layoutType = Enum.EditModeLayoutType.Account, systems = {} } } }) A_Admin.SetSpec(2)",
    );
    assert_eq!(
        silent, "",
        "saving and a specialization change publish nothing"
    );
    let first = "Enum.EditModePresetLayoutsMeta.NumValues + 1";
    let active = unset_layout();
    for (call, reconcile) in [
        (
            format!("C_EditMode.OnLayoutAdded({first}, false, false)"),
            false,
        ),
        (
            format!("C_EditMode.OnLayoutAdded({first}, false, true)"),
            true,
        ),
        (format!("C_EditMode.OnLayoutDeleted({first})"), false),
    ] {
        let expected = format!("{active}:1:{reconcile}");
        assert_eq!(layout_events_during(&env, &call), expected, "{call}");
    }
}

#[test]
fn edit_mode_import_before_world_entry_reconciles_at_the_next_event() {
    // VERIFIED (item 62a, Forever). INFERRED for the other clients.
    let env = WowLuaEnv::new().expect("create Lua environment");
    save_one_layout(&env);
    env.fire_edit_mode_layouts_updated()
        .expect("clear the flag of the first load");
    record_layout_events(&env);
    let closed = layout_events_during(
        &env,
        "C_EditMode.OnLayoutAdded(Enum.EditModePresetLayoutsMeta.NumValues + 1, false, true) \
         C_EditMode.SetActiveLayout(2)",
    );
    assert_eq!(closed, "", "no event before world entry");
    enter_world(&env);
    let entry: String = env
        .eval("return table.concat(LayoutEvents, ' ')")
        .expect("read the world entry event");
    assert_eq!(entry, "2:1:true");
    let later = layout_events_during(&env, "C_EditMode.SetActiveLayout(1)");
    assert_eq!(later, "1:1:false", "the entry event cleared the flag");
}

/// Records the layout events, PLAYER_LOGIN and PLAYER_ENTERING_WORLD in order.
fn record_world_entry(env: &WowLuaEnv) {
    env.exec(
        r#"
        EntryLog = {}
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('EDIT_MODE_LAYOUTS_UPDATED')
        listener:RegisterEvent('PLAYER_LOGIN')
        listener:RegisterEvent('PLAYER_ENTERING_WORLD')
        listener:SetScript('OnEvent', function(_, event, first, second)
            if event == 'EDIT_MODE_LAYOUTS_UPDATED' then
                first = first.activeLayout .. ':' .. #first.layouts
            end
            table.insert(EntryLog, strjoin(' ', event, tostring(first), tostring(second)))
        end)
        "#,
    )
    .expect("record world entry");
}

fn world_entry_log(env: &WowLuaEnv) -> String {
    wow_ui_sim::startup::fire_startup_events_headless(env);
    env.eval("return table.concat(EntryLog, ', ')")
        .expect("read world entry")
}

#[test]
fn edit_mode_selection_inside_the_world_entry_event_publishes_again() {
    // INFERRED from the open world gate (items 56a, 62b).
    let env = WowLuaEnv::new().expect("create Lua environment");
    save_one_layout(&env);
    record_world_entry(&env);
    let (unset, other) = (unset_layout(), other_preset());
    env.exec(&format!(
        r#"
        local selected = false
        local listener = CreateFrame('Frame')
        listener:RegisterEvent('EDIT_MODE_LAYOUTS_UPDATED')
        listener:SetScript('OnEvent', function()
            if not selected then
                selected = true
                C_EditMode.SetActiveLayout({other})
            end
        end)
        "#,
    ))
    .expect("select a layout inside the event");
    assert_eq!(
        world_entry_log(&env),
        format!(
            "EDIT_MODE_LAYOUTS_UPDATED {unset}:1 true, \
             EDIT_MODE_LAYOUTS_UPDATED {other}:1 false, \
             PLAYER_LOGIN nil nil, PLAYER_ENTERING_WORLD true false"
        )
    );
}

#[test]
fn edit_mode_layouts_are_published_before_login_and_survive_a_reload() {
    // VERIFIED (item 62; PTR first load, item 66c). INFERRED: the first load of the
    // other clients, and the event itself on Mists, Era and Anniversary.
    let mut env = WowLuaEnv::new().expect("create Lua environment");
    env.set_reload_loader(|env, _| {
        record_world_entry(env);
        Ok(())
    });
    save_one_layout(&env);
    record_world_entry(&env);
    assert_eq!(
        world_entry_log(&env),
        format!(
            "EDIT_MODE_LAYOUTS_UPDATED {}:1 true, PLAYER_LOGIN nil nil, \
             PLAYER_ENTERING_WORLD true false",
            unset_layout()
        )
    );
    let saved: i32 = env
        .eval(
            "local index = Enum.EditModePresetLayoutsMeta.NumValues + 1 \
             C_EditMode.SetActiveLayout(index) ReloadUI() return index",
        )
        .expect("select the saved layout and request a reload");
    assert!(env.service_reload(&mut None).expect("reload the UI"));
    assert_eq!(
        world_entry_log(&env),
        format!(
            "EDIT_MODE_LAYOUTS_UPDATED {saved}:1 false, PLAYER_LOGIN nil nil, \
             PLAYER_ENTERING_WORLD false true"
        )
    );
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
fn save_named_layouts(env: &WowLuaEnv, names: &[&str], active: i32) {
    let rows = names
        .iter()
        .map(|name| {
            format!(
                "{{ layoutName = '{name}', layoutType = Enum.EditModeLayoutType.Account, systems = {{}} }}"
            )
        })
        .collect::<Vec<_>>()
        .join(",");
    env.exec(&format!(
        "C_EditMode.SaveLayouts({{ activeLayout = {active}, layouts = {{ {rows} }} }})"
    ))
    .expect("save named layouts");
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
#[test]
fn edit_mode_deleted_earlier_layout_shifts_higher_spec_slots() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let presets: i32 = env
        .eval("return Enum.EditModePresetLayoutsMeta.NumValues")
        .expect("read preset count");
    env.exec("A_Admin.SetSpec(1)").expect("select spec 1");
    save_named_layouts(&env, &["A", "B"], 1);
    env.exec(&format!("C_EditMode.SetActiveLayout({})", presets + 2))
        .expect("select second custom layout");
    env.exec("A_Admin.SetSpec(2)").expect("select spec 2");
    save_named_layouts(&env, &["B"], 1);
    env.exec(&format!("C_EditMode.OnLayoutDeleted({})", presets + 1))
        .expect("delete earlier layout");
    env.exec("A_Admin.SetSpec(1)").expect("return to spec 1");
    let (active, first_name): (i32, String) = env
        .eval(
            "local info = C_EditMode.GetLayouts() \
             return info.activeLayout, info.layouts[1].layoutName",
        )
        .expect("read shifted selection");
    assert_eq!(
        active,
        presets + 1,
        "higher selection shifts with surviving row"
    );
    assert_eq!(first_name, "B", "shifted selection is B");
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
#[test]
fn edit_mode_deleted_layout_clears_obsolete_spec_slot() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        A_Admin.SetSpec(1)
        C_EditMode.SaveLayouts({
            activeLayout = 1,
            layouts = {{
                layoutName = 'A',
                layoutType = Enum.EditModeLayoutType.Account,
                systems = {{}},
            }},
        })
        C_EditMode.SetActiveLayout(3)
        A_Admin.SetSpec(2)
        C_EditMode.SetActiveLayout(1)
        C_EditMode.SaveLayouts({activeLayout = 1, layouts = {}})
        C_EditMode.OnLayoutDeleted(3)
        A_Admin.SetSpec(1)
        local active = C_EditMode.GetLayouts().activeLayout
        assert(active == 1, 'deleted layout index must read 1, got ' .. tostring(active))
        "#,
    )
    .expect("deleted layout index does not return");
}

#[test]
fn edit_mode_live_spec_change_reselects_character_slot() {
    let (_temp, env) = load_env_with_caches("2 0 7 A 0\0", "1 1 0 0 0\0", 1);
    let before: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active at spec 1");
    assert_eq!(before, 2, "file slots are zero-based (item 55)");
    env.exec("A_Admin.SetSpec(3)").expect("switch spec");
    let after: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active at spec 3");
    assert_eq!(after, 1, "live spec change reselects the character slot");
}

fn layout_names(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
        local values = {}
        for _, layout in ipairs(C_EditMode.GetLayouts().layouts) do
            table.insert(values, layout.layoutName)
        end
        return table.concat(values, ",")
        "#,
    )
    .expect("read visible layouts")
}

fn save_mixed_buckets(env: &WowLuaEnv) {
    env.exec(
        r#"
        C_EditMode.SaveLayouts({
            activeLayout = 1,
            layouts = {
                {
                    layoutName = 'Char',
                    layoutType = Enum.EditModeLayoutType.Character,
                    systems = {},
                },
                {
                    layoutName = 'Acct',
                    layoutType = Enum.EditModeLayoutType.Account,
                    systems = {},
                },
            },
        })
        "#,
    )
    .expect("save mixed buckets");
}

fn assert_rule_14_zero_visibility(env: &WowLuaEnv) {
    env.exec("A_Admin.SetGameRule('CharacterlessLogin', 0)")
        .expect("store zero rule 14 value");
    let rule_active: bool = env
        .eval("return C_GameRules.IsGameRuleActive(14)")
        .expect("read rule 14 activity");
    let expected = if rule_active { "Acct,Char" } else { "Acct" };
    assert_eq!(
        layout_names(env),
        expected,
        "GetLayouts matches C_GameRules"
    );
    assert_eq!(
        rule_active,
        ACTIVE != ClientProfile::WowForever,
        "zero value is presence-active only outside Forever"
    );
}

#[test]
fn edit_mode_get_layouts_hides_character_bucket_without_rule() {
    // VERIFIED (Q4): kind-2 rows need active game rule 14; C_GameRules
    // tests the value on Forever and presence on other profiles.
    let env = WowLuaEnv::new().expect("create Lua environment");
    save_mixed_buckets(&env);
    assert_eq!(layout_names(&env), "Acct", "kind-2 hidden without rule 14");
    assert_rule_14_zero_visibility(&env);
    env.exec("A_Admin.SetGameRule('CharacterlessLogin', nil)")
        .expect("remove rule 14");
    assert_eq!(layout_names(&env), "Acct", "removed rule hides kind-2");
    env.exec("A_Admin.SetGameRule('CharacterlessLogin', 1)")
        .expect("set active rule 14");
    assert_eq!(
        layout_names(&env),
        "Acct,Char",
        "kind-1 first, kind-2 with active rule 14"
    );
}

fn rule_14_character_offset() -> i32 {
    2
}

fn select_rule_14_character_row(env: &WowLuaEnv) {
    let offset = rule_14_character_offset();
    env.exec(&format!(
        r#"
        A_Admin.SetGameRule('CharacterlessLogin', 1)
        local presets = Enum.EditModePresetLayoutsMeta.NumValues
        local index = presets + {offset}
        C_EditMode.SetActiveLayout(index)
        local info = C_EditMode.GetLayouts()
        assert(info.activeLayout == index, "rule-14 row selected")
        assert(info.layouts[index - presets].layoutName == "Char",
            "combined index selects the Character row")
        "#,
    ))
    .expect("select visible character row");
}

fn assert_rule_14_removal_clears(env: &WowLuaEnv) {
    env.exec("A_Admin.SetGameRule('CharacterlessLogin', nil)")
        .expect("remove rule 14");
    let (rule_active, active, count): (bool, i32, i32) = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            return C_GameRules.IsGameRuleActive(14), info.activeLayout, #info.layouts
            "#,
        )
        .expect("read after rule removal");
    assert!(!rule_active);
    assert_eq!(
        (active, count),
        (unset_layout(), 1),
        "removed rule hides the selection"
    );
}

#[test]
fn edit_mode_rule_14_deactivation_does_not_publish_hidden_index() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    save_mixed_buckets(&env);
    select_rule_14_character_row(&env);
    env.exec("A_Admin.SetGameRule('CharacterlessLogin', 0)")
        .expect("store zero rule 14 value");
    let offset = rule_14_character_offset();
    let (rule_active, active, index): (bool, i32, i32) = env
        .eval(&format!(
            r#"
            local presets = Enum.EditModePresetLayoutsMeta.NumValues
            return C_GameRules.IsGameRuleActive(14), C_EditMode.GetLayouts().activeLayout, presets + {offset}
            "#,
        ))
        .expect("read rule activity and active layout");
    if rule_active {
        assert_eq!(active, index, "presence-active rule keeps the row visible");
    } else {
        assert_eq!(
            active,
            unset_layout(),
            "a hidden selection reads the default"
        );
    }
    assert_rule_14_removal_clears(&env);
}

#[test]
fn edit_mode_filtered_character_bucket_does_not_count_hidden_rows() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let offset = rule_14_character_offset();
    let unset = unset_layout();
    let source = format!(
        r#"
        local presets = Enum.EditModePresetLayoutsMeta.NumValues
        C_EditMode.SaveLayouts({{
            activeLayout = 1,
            layouts = {{
                {{ layoutName = 'Char', layoutType = Enum.EditModeLayoutType.Character, systems = {{}} }},
                {{ layoutName = 'Acct', layoutType = Enum.EditModeLayoutType.Account, systems = {{}} }},
            }},
        }})
        local index = presets + {offset}
        C_EditMode.SetActiveLayout(index)
        assert(C_EditMode.GetLayouts().activeLayout == {unset},
            'hidden character row must not extend the selectable range')
        A_Admin.SetGameRule('CharacterlessLogin', 1)
        C_EditMode.SetActiveLayout(index)
        return C_EditMode.GetLayouts().activeLayout, index
        "#
    );
    let (active, index): (i32, i32) = env.eval(&source).expect("filtered character bucket");
    assert_eq!(active, index, "active rule exposes the character row");
}

#[test]
fn edit_mode_cache_merges_minus_one_continuation_settings() {
    // INFERRED (Q2): systemId -1 merges settings into the previous entry.
    let row = system_row(0, 0, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "##");
    let systems = [row, "-1 0 0 -1 $#".to_owned()];
    let account = account_cache("", &[layout_entry(1, "A", &systems)]);
    let (_temp, env) = load_cache(&account, "0 0 0 0 0\0", 1);
    let (count, setting_zero, setting_one): (i32, i32, i32) = env
        .eval(
            r#"
            local systems = C_EditMode.GetLayouts().layouts[1].systems
            assert(#systems == 1, "continuation merges into the previous system")
            local settings = systems[1].settings
            local zero, one = -99, -99
            for _, row in ipairs(settings) do
                if row.setting == 0 then zero = row.value end
                if row.setting == 1 then one = row.value end
            end
            return #settings, zero, one
            "#,
        )
        .expect("read merged settings");
    assert_eq!(count, 2);
    assert_eq!((setting_zero, setting_one), (0, 0));
}

#[test]
fn edit_mode_invalid_setting_digit_bytes_are_dropped() {
    // UNKNOWN native rejection; the model drops out-of-range pairs
    // instead of producing negative values.
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec("assert(#C_EditMode.GetLayouts().layouts == 0)")
        .expect("empty env");
    let row = system_row(1, 0, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "#!");
    let account = account_cache("", &[layout_entry(1, "A", &[row])]);
    let (_temp, env) = load_cache(&account, "0 0 0 0 0\0", 1);
    let count: i32 = env
        .eval(
            r#"
            local settings = C_EditMode.GetLayouts().layouts[1].systems[1].settings
            assert(#settings == 0, "out-of-range digit pair dropped")
            return #settings
            "#,
        )
        .expect("read dropped settings");
    assert_eq!(count, 0);
}

#[test]
fn edit_mode_settings_minus_one_escape_folds_into_previous_value() {
    // Q2: pair bytes (35,36),(34,37) = setting 0 value 1 + 90*2 = 181.
    let row = system_row(0, -1, 0, 4, 4, "UIParent", 0.0, 0.0, -1, "#$\"%");
    let account = account_cache("", &[layout_entry(1, "A", &[row])]);
    let (_temp, env) = load_cache(&account, "0 0 0 0 0\0", 1);
    let (count, setting, value): (i32, i32, i32) = env
        .eval(
            r#"
            local settings = C_EditMode.GetLayouts().layouts[1].systems[1].settings
            return #settings, settings[1].setting, settings[1].value
            "#,
        )
        .expect("read folded setting");
    assert_eq!((count, setting, value), (1, 0, 181));
}

#[test]
fn edit_mode_set_active_layout_seeds_current_spec_slot() {
    let profile = wow_ui_sim::client_profile::ACTIVE;
    let (other, back) = if profile == wow_ui_sim::client_profile::ClientProfile::WowForever {
        (2, 1)
    } else {
        (1, 2)
    };
    let env = WowLuaEnv::new().expect("create Lua environment");
    save_one_layout(&env);
    env.exec(&format!(
        "C_EditMode.SetActiveLayout(Enum.EditModePresetLayoutsMeta.NumValues + 1); \
         A_Admin.SetSpec({other}); C_EditMode.SetActiveLayout(2); A_Admin.SetSpec({back})"
    ))
    .expect("set active and switch specs");
    let reselected: bool = env
        .eval("return C_EditMode.GetLayouts().activeLayout == Enum.EditModePresetLayoutsMeta.NumValues + 1")
        .expect("read active on original spec");
    assert!(reselected, "returning must reselect the original spec slot");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_rejected_selection_reads_the_default() {
    // Three presets and no saved rows: file slot 4 names no layout.
    for spec in 1..=3 {
        let (_temp, env) = load_cache(&account_cache("", &[]), "4 4 4 4 4\0", spec);
        let (active, default_layout): (i32, i32) = env
            .eval("return C_EditMode.GetLayouts().activeLayout, C_EditMode.GetEditModeDefaultLayout()")
            .expect("read the default layout");
        // GetEditModeDefaultLayout is 0-based (item 55).
        assert_eq!((active, default_layout), (1, 0), "spec {spec}");
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_default_follows_the_experience_preset_and_interface() {
    // Item 55: 1; 2 with the experience preset; 3 with the gamepad interface.
    let env = WowLuaEnv::new().expect("create Lua environment");
    let read = || -> (i32, i32) {
        env.eval(
            "return C_EditMode.GetLayouts().activeLayout, C_EditMode.GetEditModeDefaultLayout()",
        )
        .expect("read the default layout")
    };
    assert_eq!(read(), (1, 0));
    env.seed_edit_mode_default_layout_fixture(1);
    assert_eq!(read(), (2, 1));
    select_gamepad_interface(&env);
    assert_eq!(read(), (3, 2));
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_getter_validates_row_on_every_read() {
    let account = "2 0 4 1 A 0 4 1 B 0\0";
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 1);
    let active: i32 = env
        .eval(
            r#"
            C_EditMode.SetActiveLayout(4)
            return C_EditMode.GetLayouts().activeLayout
            "#,
        )
        .expect("read validated active layout");
    assert_eq!(
        active, 1,
        "a gamepad row must read the default without the gamepad interface"
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_gamepad_preset_needs_the_gamepad_interface() {
    let account = account_cache("", &[layout_entry(2, "A", &[])]);
    let (_temp, env) = load_cache(&account, "2 2 2 2 2\0", 1);
    let active = || -> i32 {
        env.eval("return C_EditMode.GetLayouts().activeLayout")
            .expect("read the Gamepad preset slot")
    };
    assert_eq!(active(), 1);
    env.seed_edit_mode_default_layout_fixture(1);
    assert_eq!(active(), 2);
    select_gamepad_interface(&env);
    assert_eq!(active(), 3);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_save_round_trip_preserves_spec_bytes() {
    let account = "2 0 4 1 A 1 8 -1 1 6 UIParent 35 145 ## 4 1 B 0\0";
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 1);
    let active: i32 = env
        .eval(
            r#"
            C_EditMode.SaveLayouts(C_EditMode.GetLayouts())
            C_EditMode.SetActiveLayout(4)
            return C_EditMode.GetLayouts().activeLayout
            "#,
        )
        .expect("read round-tripped row bytes");
    assert_eq!(active, 1, "saved rows keep byte 1 and stay gamepad rows");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_save_round_trip_keeps_equal_row_bytes() {
    let account = "2 0 4 1 A 1 8 -1 1 6 UIParent 35 145 ## 4 0 A 1 8 -1 1 6 UIParent 35 145 ##\0";
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 1);
    let active: i32 = env
        .eval(
            r#"
            C_EditMode.SaveLayouts(C_EditMode.GetLayouts())
            C_EditMode.SetActiveLayout(5)
            return C_EditMode.GetLayouts().activeLayout
            "#,
        )
        .expect("read equal row bytes after round trip");
    assert_eq!(
        active, 5,
        "equal rows consume separate occurrences and keep bytes 1 and 0"
    );
}

#[cfg(feature = "client-wowforever")]
fn saved_after_deleting_b(spec: i32) -> (tempfile::TempDir, WowLuaEnv) {
    let account = "2 0 4 0 A 0 4 0 B 0 4 1 C 0\0";
    let (temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", spec);
    env.exec(
        r#"
        local t = C_EditMode.GetLayouts()
        table.remove(t.layouts, 2)
        t.activeLayout = 1
        C_EditMode.SaveLayouts(t)
        C_EditMode.OnLayoutDeleted(5)
        "#,
    )
    .expect("save and delete layout");
    (temp, env)
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_spec_bytes_follow_saved_rows_and_deletion() {
    let (_temp_a, env_a) = saved_after_deleting_b(1);
    let active_a: i32 = env_a
        .eval(
            r#"
            C_EditMode.SetActiveLayout(4)
            return C_EditMode.GetLayouts().activeLayout
            "#,
        )
        .expect("read surviving byte-0 row A");
    assert_eq!(active_a, 4, "row A keeps byte 0 after save and deletion");
    let (_temp_c, env_c) = saved_after_deleting_b(2);
    select_gamepad_interface(&env_c);
    let active_c: i32 = env_c
        .eval(
            r#"
            C_EditMode.SetActiveLayout(5)
            return C_EditMode.GetLayouts().activeLayout
            "#,
        )
        .expect("read shifted byte-1 row C");
    assert_eq!(
        active_c, 5,
        "shifted row C keeps byte 1 after save and deletion"
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_first_saved_slot_checks_the_row_style() {
    let account = "2 0 4 1 A 0\0";
    let (_temp, env) = load_env_with_caches(account, "3 3 3 3 3\0", 3);
    let active: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read a gamepad row without the gamepad interface");
    assert_eq!(active, 1);
    select_gamepad_interface(&env);
    env.exec("C_EditMode.SetActiveLayout(4)")
        .expect("select the gamepad row");
    let active: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read the first saved layout");
    assert_eq!(active, 4);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_type_above_five_is_rejected_with_zero_systems() {
    let (_temp, env) = load_cache("2 0 7 A 0\0", "0 0 0 0 0\0", 1);
    let count: i32 = env
        .eval("return #C_EditMode.GetLayouts().layouts")
        .expect("read layouts");
    assert_eq!(count, 0, "Forever rejects layout type > 5 before systems");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_forever_type_five_reads_secondary_block_without_overwriting_anchor() {
    // Q2: Forever type>=5 secondary token count is consumed; its
    // anchorInfo2 mapping is UNKNOWN and primary anchor fields stay intact.
    let row = "0 1 0 4 UIParent 1.5 2.5 2 8 UIParent 3.5 4.5 #$";
    let account = format!("2 0 5 Secondary 1 {row}\0");
    let (_temp, env) = load_cache(&account, "1 1 1 1 1\0", 1);
    env.exec(
        r#"
        local system = C_EditMode.GetLayouts().layouts[1].systems[1]
        local anchor = system.anchorInfo
        assert(anchor.point == "CENTER" and anchor.relativeTo == "UIParent")
        assert(anchor.offsetX == 1.5 and anchor.offsetY == 2.5)
        assert(#system.settings == 1, "trailing setting proves secondary tokens consumed")
        assert(system.settings[1].setting == 0 and system.settings[1].value == 1)
        "#,
    )
    .expect("type 5 secondary block");
}

const READ_STREAM_SUMMARY_LUA: &str = r#"
    local layouts = C_EditMode.GetLayouts().layouts
    local names = {}
    for _, layout in ipairs(layouts) do table.insert(names, layout.layoutName) end
    assert(#layouts[#layouts].systems == 1, "layout has one system")
    local system = layouts[#layouts].systems[1]
    local anchor = system.anchorInfo
    local setting = system.settings[1]
    return table.concat(names, ",") .. "|" .. system.system .. "|" .. system.systemIndex
        .. "|" .. tostring(system.isInDefaultPosition) .. "|" .. tostring(system.hidden)
        .. "|" .. anchor.point .. "|" .. anchor.relativeTo
        .. "|" .. anchor.offsetX .. "|" .. anchor.offsetY
        .. "|" .. #system.settings .. "|" .. setting.setting .. "|" .. setting.value
"#;

fn read_stream_summary(account: &str) -> String {
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 1);
    env.eval(READ_STREAM_SUMMARY_LUA)
        .expect("read layout stream summary")
}

#[test]
fn edit_mode_cache_prefers_complete_stream_over_incomplete_rows() {
    let complete = if is_forever() {
        "2 0 4 1 0 1 8 0 1 6 UIParent 35 145 ##\0"
    } else {
        "2 0 4 1 0 1 8 0 1 6 6 UIParent 35 145 -1 ##\0"
    };
    let varied = if is_forever() {
        "2 0 4 0 Varied 1 5 2 0 4 WorldFrame 12.5 -3 #$\0"
    } else {
        "2 0 4 0 Varied 1 5 2 0 4 4 WorldFrame 12.5 -3 -1 #$\0"
    };
    assert_eq!(
        read_stream_summary(complete),
        "0|8|1|true|false|BOTTOMLEFT|UIParent|35|145|1|0|0"
    );
    assert_eq!(
        read_stream_summary(varied),
        "Varied|5|3|false|false|CENTER|WorldFrame|12.5|-3|1|0|1"
    );
}

/// Forever accepts rows with byte 1 only for the gamepad interface.
fn select_gamepad_interface(_env: &WowLuaEnv) {
    #[cfg(feature = "client-wowforever")]
    _env.state().borrow_mut().set_input_interface_style(
        wow_ui_sim::c_api::c_input_interface_style::InputInterfaceStyle::Gamepad,
    );
}

fn delete_equal_row(remove: i32) -> (i32, i32, i32) {
    let account = "2 0 4 1 A 0 4 0 A 0 4 1 A 0\0";
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 2);
    select_gamepad_interface(&env);
    env.eval(&format!(
        r#"
        local presets = Enum.EditModePresetLayoutsMeta.NumValues
        local t = C_EditMode.GetLayouts()
        table.remove(t.layouts, {remove})
        t.activeLayout = 1
        C_EditMode.SaveLayouts(t)
        C_EditMode.OnLayoutDeleted(presets + {remove})
        C_EditMode.SetActiveLayout(presets + 2)
        local info = C_EditMode.GetLayouts()
        return info.activeLayout, #info.layouts, presets
        "#
    ))
    .expect("delete equal row")
}

#[test]
fn edit_mode_cache_deleting_equal_row_keeps_survivor_bytes() {
    let (active, count, presets) = delete_equal_row(2);
    assert_eq!(count, 2, "middle deletion removes exactly one saved row");
    assert_eq!(
        active,
        presets + 2,
        "deleting middle equal row keeps both survivor bytes 1"
    );
    let (active, count, presets) = delete_equal_row(3);
    assert_eq!(count, 2, "last deletion removes exactly one saved row");
    let expected = if is_forever() { 3 } else { presets + 2 };
    assert_eq!(
        active, expected,
        "deleting last equal row keeps the second survivor byte 0"
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_cache_forever_complete_short_stream_beats_incomplete_optional_rows() {
    assert_eq!(
        read_stream_summary("2 0 4 7 0 0 1 0 0 B 1 8 0 1 6 UIParent 35 145 ##\0"),
        "7,1,B|8|1|true|false|BOTTOMLEFT|UIParent|35|145|1|0|0"
    );
    assert_eq!(
        read_stream_summary("2 0 4 9 0 0 2 0 0 C 1 5 2 0 8 WorldFrame 12.5 -3 #$\0"),
        "9,2,C|5|3|false|false|BOTTOMRIGHT|WorldFrame|12.5|-3|1|0|1"
    );
}

#[cfg(feature = "client-wowforever")]
const MIXED_EQUAL_DELETE_LUA: &str = r#"
    local presets = Enum.EditModePresetLayoutsMeta.NumValues
    A_Admin.SetGameRule('CharacterlessLogin', {rule})
    local info = C_EditMode.GetLayouts()
    local a0, a1 = info.layouts[1], info.layouts[2]
    local char = {
        layoutName = 'Char',
        layoutType = Enum.EditModeLayoutType.Character,
        systems = {},
    }
    C_EditMode.SaveLayouts({ activeLayout = 1, layouts = { a0, char, a1 } })
    local t = C_EditMode.GetLayouts()
    table.remove(t.layouts, {delete_visible})
    t.activeLayout = 1
    C_EditMode.SaveLayouts(t)
    C_EditMode.OnLayoutDeleted(presets + {delete_visible})
    C_EditMode.SetActiveLayout(presets + 1)
    local info = C_EditMode.GetLayouts()
    return info.activeLayout, #info.layouts
"#;

#[cfg(feature = "client-wowforever")]
const EXACT_EQUAL_DELETE_LUA: &str = r#"
    local presets = Enum.EditModePresetLayoutsMeta.NumValues
    local info = C_EditMode.GetLayouts()
    local char = {
        layoutName = 'Char',
        layoutType = Enum.EditModeLayoutType.Character,
        systems = {},
    }
    C_EditMode.SaveLayouts({
        activeLayout = 1,
        layouts = { char, info.layouts[1], info.layouts[2] },
    })
    A_Admin.SetGameRule('CharacterlessLogin', 0)
    local t = C_EditMode.GetLayouts()
    table.remove(t.layouts, 1)
    t.activeLayout = 1
    C_EditMode.SaveLayouts(t)
    C_EditMode.OnLayoutDeleted(presets + 1)
    C_EditMode.SetActiveLayout(presets + 1)
    local info = C_EditMode.GetLayouts()
    return info.activeLayout, #info.layouts, info.layouts[1].layoutName
"#;

#[cfg(feature = "client-wowforever")]
fn delete_equal_account_scenario(
    rule_active: bool,
    delete_visible: i32,
    gamepad: bool,
) -> (i32, i32) {
    let account = "2 0 4 0 A 0 4 1 A 0\0";
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 1);
    if gamepad {
        select_gamepad_interface(&env);
    }
    let lua = MIXED_EQUAL_DELETE_LUA
        .replace("{rule}", &i32::from(rule_active).to_string())
        .replace("{delete_visible}", &delete_visible.to_string());
    env.eval(&lua)
        .expect("delete equal Account in mixed storage")
}

#[cfg(feature = "client-wowforever")]
fn assert_equal_account_delete_contrasts() {
    let hidden_delete = delete_equal_account_scenario(false, 1, true);
    assert_eq!(
        hidden_delete,
        (4, 1),
        "hidden Character storage deletes A0 and keeps survivor A1 byte 1"
    );
    let visible_first = delete_equal_account_scenario(true, 1, true);
    assert_eq!(
        visible_first,
        (4, 2),
        "deleting visible A0 leaves A1 byte 1 in mixed storage"
    );
    let visible_second = delete_equal_account_scenario(true, 2, false);
    assert_eq!(
        visible_second,
        (4, 2),
        "deleting visible A1 leaves A0 byte 0 in mixed storage"
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_cache_forever_deleting_equal_account_with_hidden_character_keeps_survivor_byte() {
    let account = "2 0 4 0 A 0 4 1 A 0\0";
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 2);
    select_gamepad_interface(&env);
    let (active, count, name): (i32, i32, String) = env
        .eval(EXACT_EQUAL_DELETE_LUA)
        .expect("delete equal Account with hidden Character");
    assert_eq!((count, name.as_str()), (1, "A"));
    assert_eq!(active, 4, "surviving second equal Account keeps byte 1");
}

#[cfg(feature = "client-wowforever")]
#[test]
fn edit_mode_cache_forever_deleting_character_keeps_account_spec_byte() {
    let account = "2 0 4 1 Acct 0\0";
    let (_temp, env) = load_env_with_caches(account, "0 0 0 0 0\0", 2);
    select_gamepad_interface(&env);
    let (name, count, active, presets): (String, i32, i32, i32) = env
        .eval(
            r#"
            A_Admin.SetGameRule('CharacterlessLogin', 1)
            local acct = C_EditMode.GetLayouts().layouts[1]
            local char = { layoutName = 'Char', layoutType = Enum.EditModeLayoutType.Character, systems = {} }
            C_EditMode.SaveLayouts({ activeLayout = 1, layouts = { char, acct } })
            local t = C_EditMode.GetLayouts()
            assert(t.layouts[1].layoutName == 'Acct' and t.layouts[2].layoutName == 'Char')
            assert(table.remove(t.layouts, 2).layoutName == 'Char')
            t.activeLayout = 1
            C_EditMode.SaveLayouts(t)
            C_EditMode.OnLayoutDeleted(5)
            C_EditMode.SetActiveLayout(4)
            local info = C_EditMode.GetLayouts()
            return info.layouts[1].layoutName, #info.layouts, info.activeLayout,
                Enum.EditModePresetLayoutsMeta.NumValues
            "#,
        )
        .expect("delete visible character row");
    assert_eq!(presets, 3);
    assert_eq!((name.as_str(), count), ("Acct", 1));
    assert_eq!(active, presets + 1, "surviving Account layout keeps byte 1");
    assert_equal_account_delete_contrasts();
}

#[cfg(not(feature = "client-wowforever"))]
const REQUIRED_SYSTEM_ASSERT_LUA: &str = r#"
    local layouts = C_EditMode.GetLayouts().layouts
    assert(#layouts == 1 and layouts[1].layoutName == "A")
    local system = layouts[1].systems[1]
    assert(system.system == 0 and system.systemIndex == 2)
    assert(system.isInDefaultPosition == false and system.hidden == false)
    local anchor = system.anchorInfo
    assert(anchor.point == "CENTER" and anchor.relativePoint == "CENTER")
    assert(anchor.relativeTo == "UIParent")
    assert(anchor.offsetX == 12.5 and anchor.offsetY == -34)
    assert(#system.settings == 1 and system.settings[1].setting == 0
        and system.settings[1].value == 0)
"#;

#[cfg(not(feature = "client-wowforever"))]
fn assert_required_system_control() {
    let (_temp, env) = load_env_with_caches(
        "2 0 2 A 1 0 1 0 4 4 UIParent 12.5 -34 -1 ##\0",
        "0 0 0 0 0\0",
        1,
    );
    env.exec(REQUIRED_SYSTEM_ASSERT_LUA)
        .expect("required system control");
}

#[cfg(not(feature = "client-wowforever"))]
fn ambiguous_account_stream(
    blocks: usize,
    count_for: impl Fn(usize) -> usize,
    tail: &str,
) -> String {
    let mut text = String::from("2 0 2 A 0 2 B 0");
    for index in 0..blocks {
        let count = count_for(blocks - index);
        text.push_str(&format!(" 4 7 0 {count} 8 2 0 4 1 X 0 0 3 0"));
    }
    text.push_str(tail);
    text
}

#[cfg(not(feature = "client-wowforever"))]
fn assert_ambiguous_rows(env: &WowLuaEnv, blocks: usize) {
    env.exec(&format!(
        r#"
        local layouts = C_EditMode.GetLayouts().layouts
        assert(#layouts == {total}, "all ambiguous rows parse")
        local names = {{"A", "B"}}
        for _ = 1, {blocks} do
            for _, name in ipairs({{"7", "2", "X", "3"}}) do table.insert(names, name) end
        end
        table.insert(names, "7")
        table.insert(names, "X")
        for index, name in ipairs(names) do
            assert(layouts[index].layoutName == name, "row name at " .. index)
            assert(#layouts[index].systems == 0, "zero systems at " .. index)
        end
        "#,
        total = 2 + 4 * blocks + 2,
        blocks = blocks,
    ))
    .expect("read ambiguous rows");
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn edit_mode_cache_retail_ambiguous_blocks_keep_rows_linear() {
    let blocks = 99;
    let account = ambiguous_account_stream(blocks, |k| k, " 4 7 0 0 X 0\0");
    let (_temp, env) = load_env_with_caches(&account, "0 0 0 0 0\0", 1);
    assert_ambiguous_rows(&env, blocks);
    assert_required_system_control();
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn edit_mode_cache_adversarial_ambiguous_blocks_keep_rows_linear() {
    let blocks = 137;
    let account = ambiguous_account_stream(blocks, |_| blocks + 50, " 4 7 0 0 X 0\0");
    let (_temp, env) = load_env_with_caches(&account, "0 0 0 0 0\0", 1);
    assert_ambiguous_rows(&env, blocks);
    assert_required_system_control();
}
