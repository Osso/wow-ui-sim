use super::*;
use std::path::Path;

#[test]
fn edit_mode_layout_api_persists_active_layout_and_saved_layouts() {
    let env = WowLuaEnv::new().expect("create Lua environment");

    let (initial_active, initial_count): (i32, i32) = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            return info.activeLayout, #info.layouts
            "#,
        )
        .expect("read initial edit mode layouts");

    assert_eq!(initial_active, 0, "VERIFIED (Q7): unset active layout is 0");
    assert_eq!(initial_count, 0);

    env.exec(
        r#"
        C_EditMode.SaveLayouts({
            activeLayout = 3,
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
        "#,
    )
    .expect("save edit mode layout state");

    let (active, count, name, offset_x, icon_size): (i32, i32, String, i32, i32) = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            local system = info.layouts[1].systems[1]
            return info.activeLayout,
                #info.layouts,
                info.layouts[1].layoutName,
                system.anchorInfo.offsetX,
                system.settings[1].value
            "#,
        )
        .expect("read saved edit mode layout state");

    // VERIFIED (Q10): 2 selects the only custom layout; 9 is out of
    // range for one saved layout and must be a silent no-op.
    assert_eq!(active, 2);
    assert_eq!(count, 1);
    assert_eq!(name, "Custom");
    assert_eq!(offset_x, 42);
    assert_eq!(icon_size, 4);
}

#[test]
fn edit_mode_layout_api_loads_wtf_cache_files() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        concat!(
            "2 2 1 100 ",
            "9 Custom 1 ",
            "0 0 0 4 4 UIParent 12.5 -34.0 -1 ##$$",
            "\0"
        ),
    )
    .expect("write account edit mode cache");
    // Five slots, no count token (VERIFIED Q3); spec index 2 selects slot 2 = 3.
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        "3 3 3 3 3\0",
    )
    .expect("write character edit mode cache");

    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 2))
        .expect("load edit mode cache");

    let (
        active,
        layout_count,
        grid_spacing,
        damage_meter_default,
        external_defensives_default,
        totem_action_bar_default,
        show_grid_default,
        settings_expanded_default,
        name,
        system,
        system_index,
        point,
        offset_x,
        setting_value,
    ): (
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        i32,
        String,
        i32,
        i32,
        String,
        f64,
        i32,
    ) = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            local settings = C_EditMode.GetAccountSettings()
            local accountSettingMap = {}
            for _, settingInfo in ipairs(settings) do
                accountSettingMap[settingInfo.setting] = settingInfo.value
            end
            local system = info.layouts[1].systems[1]
            return info.activeLayout,
                #info.layouts,
                accountSettingMap[Enum.EditModeAccountSetting.GridSpacing],
                accountSettingMap[Enum.EditModeAccountSetting.ShowDamageMeter],
                accountSettingMap[Enum.EditModeAccountSetting.ShowExternalDefensives],
                accountSettingMap[Enum.EditModeAccountSetting.ShowTotemActionBar],
                accountSettingMap[Enum.EditModeAccountSetting.ShowGrid],
                accountSettingMap[Enum.EditModeAccountSetting.SettingsExpanded],
                info.layouts[1].layoutName,
                system.system,
                system.systemIndex,
                system.anchorInfo.point,
                system.anchorInfo.offsetX,
                system.settings[2].value
            "#,
        )
        .expect("read imported edit mode cache");

    // Retail (EM2 literal 2): slot 3 with 1 custom resets to 0.
    // Forever (EM2): spec byte 0 != slot 2 -> preferred, modeled keep 3.
    // PTR (UNKNOWN): preset formula keeps 3. See spec.
    let expected_active = if matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Retail
    ) {
        0
    } else {
        3
    };
    assert_eq!(active, expected_active);
    assert_eq!(layout_count, 1);
    assert_eq!(grid_spacing, 100);
    assert_eq!(
        damage_meter_default, 1,
        "missing newer account settings should be filled from defaults"
    );
    assert_eq!(
        external_defensives_default, 1,
        "missing newer account settings should be filled from defaults"
    );
    assert_eq!(
        totem_action_bar_default, 0,
        "VERIFIED (Q5): ids without a seed default to 0"
    );
    assert_eq!(
        show_grid_default, 1,
        "cache-supplied ShowGrid value wins over the 0 seed (VERIFIED Q5 merge)"
    );
    assert_eq!(
        settings_expanded_default, 1,
        "VERIFIED (Q5): SettingsExpanded (id 2) seeds 1"
    );
    assert_eq!(name, "Custom");
    assert_eq!(system, 0);
    assert_eq!(
        system_index, 1,
        "WTF cache stores system indices zero-based, but Lua layout state must use EditMode enum values"
    );
    assert_eq!(point, "CENTER");
    assert_eq!(offset_x, 12.5);
    assert_eq!(setting_value, 1);
}

#[test]
fn edit_mode_cache_reads_layout_names_and_systems() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    // Version 2: <numericField> <name> <systemCount>; space-containing
    // names are legacy (< 2) byte-counted form (VERIFIED Q2).
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        concat!(
            "2 0 ",
            "15 Ellesmere 1 8 -1 1 6 6 UIParent 2.6 27.1 -1 ## ",
            "5 Empty 0 ",
            "8 Adjusted 1 8 -1 1 6 6 UIParent 35.0 145.0 -1 ##",
            "\0"
        ),
    )
    .expect("write account edit mode cache");
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        "0 0 0 0 4\0",
    )
    .expect("write character edit mode cache");
    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 1))
        .expect("load edit mode cache");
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
        assert(anchor.point == "BOTTOMLEFT" and anchor.relativePoint == "BOTTOMLEFT")
        assert(anchor.relativeTo == "UIParent" and anchor.offsetX == 35 and anchor.offsetY == 145)
        "##,
    )
    .expect("decode the Forever account cache");
}

#[test]
fn edit_mode_cache_keeps_complete_layout_before_truncated_record() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        "2 0 4 Matt 1 8 -1 1 6 6 UIParent 35 145 -1 ## 3 New 1",
    )
    .expect("write truncated account edit mode cache");
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        "0 0 0 0 0\0",
    )
    .expect("write character edit mode cache");
    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 1))
        .expect("load edit mode cache");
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
fn edit_mode_wtf_cache_decodes_frame_point_numbers_like_wow() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        concat!(
            "2 0 ",
            "9 Ultrawide 3 ",
            "2 -1 0 2 2 UIParent 0.0 0.0 -1 ## ",
            "0 0 0 8 8 UIParent 0.0 0.0 -1 ## ",
            "1 -1 0 4 4 UIParent 0.0 0.0 -1 ##",
            "\0"
        ),
    )
    .expect("write account edit mode cache");
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        "1 1 1 1 1\0",
    )
    .expect("write character edit mode cache");

    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 1))
        .expect("load edit mode cache");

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

    assert_eq!(minimap_point, "TOPRIGHT");
    assert_eq!(action_bar_point, "BOTTOMRIGHT");
    assert_eq!(cast_bar_point, "CENTER");
}

post_wrath_ui_fixture! {
#[test]
fn edit_mode_account_cache_preserves_all_legacy_values_and_fills_new_defaults() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        concat!(
            "2 29 ",
            "1 20 1 1 0 0 0 1 0 1 0 0 1 0 0 0 0 0 0 0 0 0 0 1 0 0 0 0 1",
            "\0"
        ),
    )
    .expect("write account edit mode cache");
    std::fs::write(character_path.join("edit-mode-cache-character.txt"), "1\0")
        .expect("write character edit mode cache");

    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 1))
        .expect("load edit mode cache");

    let saved_values: String = env
        .eval(
            r#"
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
            "#,
        )
        .expect("read account settings");

    // Cached ids 0..28 keep their values; ids 29..35 fill from the
    // VERIFIED Q5 seed (30,31,32 = 1; others 0). With a cache loaded,
    // PTR/Forever ids 36 and 37 (ShowLossOfControl, ShowSwingTimer)
    // also seed 0 (blocker 3: rows must survive the cached path).
    let expected = "0=1,1=20,2=1,3=1,4=0,5=0,6=0,7=1,8=0,9=1,10=0,11=0,12=1,13=0,14=0,15=0,16=0,17=0,18=0,19=0,20=0,21=0,22=0,23=1,24=0,25=0,26=0,27=0,28=1,29=0,30=1,31=1,32=1";
    // PTR/Forever declare ids 33..37; Retail declares only 0..32.
    let expected = if matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Ptr
            | wow_ui_sim::client_profile::ClientProfile::WowForever
    ) {
        format!("{expected},33=0,34=0,35=0,36=0,37=0")
    } else {
        expected.to_owned()
    };
    assert_eq!(saved_values, expected, "legacy values and new defaults");
}
}

#[test]
fn edit_mode_wtf_cache_normalizes_indexed_system_rows() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        concat!(
            "2 0 ",
            "10 Widescreen 6 ",
            "0 0 0 4 4 UIParent 0.0 0.0 -1 ## ",
            "3 7 0 4 4 UIParent 0.0 0.0 -1 ## ",
            "6 1 0 4 4 UIParent 0.0 0.0 -1 ## ",
            "15 1 0 4 4 UIParent 0.0 0.0 -1 ## ",
            "20 3 0 4 4 UIParent 0.0 0.0 -1 ## ",
            "1 -1 0 4 4 UIParent 0.0 0.0 -1 ##",
            "\0"
        ),
    )
    .expect("write account edit mode cache");
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        "1 1 1 1 1\0",
    )
    .expect("write character edit mode cache");

    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 2))
        .expect("load edit mode cache");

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
    // VERIFIED (shipped EditModeManagerDocumentation.lua:196): systemIndex
    // is Nilable. A singleton system has no index, so the v2 fixture's -1
    // sentinel reads nil rather than leaking the wire sentinel.
    assert_eq!(
        indices, "1,8,2,2,4,nil",
        "indexed WTF rows are zero-based, but singleton rows read nil"
    );
}

#[test]
fn edit_mode_cache_decodes_repeated_setting_chunks_as_large_value() {
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        concat!(
            "2 0 ",
            "1 Custom 1 ",
            "20 0 0 0 0 UIParent 0.0 0.0 -1 (-($",
            "\0"
        ),
    )
    .expect("write account edit mode cache");
    std::fs::write(
        character_path.join("edit-mode-cache-character.txt"),
        "1 1 1 1 1\0",
    )
    .expect("write character edit mode cache");

    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 2))
        .expect("load edit mode cache");

    let (settings_count, setting, value): (i32, i32, i32) = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            local settings = info.layouts[1].systems[1].settings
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
    let temp = tempfile::tempdir().expect("create temp dir");
    let wtf_path = temp.path().join("WTF");
    let account_path = wtf_path.join("Account/TestAccount");
    let character_path = account_path.join("Test Realm/Testchar");
    std::fs::create_dir_all(&character_path).expect("create WTF dirs");
    std::fs::write(
        account_path.join("edit-mode-cache-account.txt"),
        concat!(
            "2 0 ",
            "1 Hidden 1 ",
            "15 0 0 4 4 UIParent 0.0 0.0 -1 #",
            "\0"
        ),
    )
    .expect("write account edit mode cache");
    std::fs::write(character_path.join("edit-mode-cache-character.txt"), "1\0")
        .expect("write character edit mode cache");

    let env = WowLuaEnv::new().expect("create Lua environment");
    let mut saved_vars = SavedVariablesManager::with_storage_dir(temp.path().join("local-sv"));
    saved_vars.set_wtf_config(WtfConfig::new(
        &wtf_path,
        "TestAccount",
        "Test Realm",
        "Testchar",
    ));
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, 1))
        .expect("load edit mode cache");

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
        "StatusTrackingBar1 should preserve the WTF profile hidden marker"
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
    env.loader_env()
        .with_state(|state| saved_vars.load_edit_mode_cache(state, spec))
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
    // Slot layout mirrors the REVIEW reset-boundary case.
    let (_temp, env) = load_env_with_caches("2 0 7 A 0\0", "0 0 1.5 0 0\0", 3);
    let active: f64 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active layout");
    assert_eq!(active, 0.0);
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
        ClientProfile::Retail => 1,
        _ => 4,
    }
}

#[test]
fn edit_mode_cache_without_files_presets_still_initialize() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let (five_ok, four_ok): (bool, bool) = env
        .eval(
            r#"
            local info = C_EditMode.GetLayouts()
            return info.activeLayout == 0, C_EditMode.SetActiveLayout ~= nil
            "#,
        )
        .expect("read unset active layout");
    assert!(five_ok && four_ok, "VERIFIED (Q7): unset active is 0");
    // Trigger: no cache files. SetActiveLayout(4) must work on
    // PTR/Forever (3 presets + first custom) after SaveLayouts.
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
fn edit_mode_set_active_layout_equal_index_is_noop() {
    // VERIFIED (Q10/EM2): setting the already-active layout is a no-op.
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        C_EditMode.SaveLayouts({
            activeLayout = 2,
            layouts = {{
                layoutName = 'A',
                layoutType = Enum.EditModeLayoutType.Account,
                systems = {{}},
            }},
        })
        C_EditMode.SetActiveLayout(2)
        "#,
    )
    .expect("save and re-set active");
    let active: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active");
    assert_eq!(active, 2);
}

#[test]
fn edit_mode_live_spec_change_reselects_character_slot() {
    // Load slots "1 1 0 0 0" at spec 1 (saved index 1), then switch to
    // spec 2 via A_Admin.SetSpec: the getter must reselect slot 0.
    let (_temp, env) = load_env_with_caches("2 0 7 A 0\0", "1 1 0 0 0\0", 1);
    let before: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active at spec 1");
    assert_eq!(before, 1);
    // Player default spec is profile-dependent (Retail 2, Forever 1):
    // move to spec 1 first so the switch to 2 is a real change.
    env.exec("A_Admin.SetSpec(1); A_Admin.SetSpec(2)")
        .expect("switch spec");
    let after: i32 = env
        .eval("return C_EditMode.GetLayouts().activeLayout")
        .expect("read active at spec 2");
    assert_eq!(after, 0, "live spec change reselects the character slot");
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

#[test]
fn edit_mode_get_layouts_hides_character_bucket_without_rule() {
    // VERIFIED (Q4): kind-2 rows need game rule 14; kind-1 always shown.
    let env = WowLuaEnv::new().expect("create Lua environment");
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
    let names = layout_names(&env);
    assert_eq!(names, "Acct", "kind-2 hidden without rule 14");
    env.exec("A_Admin.SetGameRuleByID(14, 1)")
        .expect("set rule 14");
    let names = layout_names(&env);
    assert_eq!(names, "Acct,Char", "kind-1 first, kind-2 with rule 14");
}

#[test]
fn edit_mode_cache_merges_minus_one_continuation_settings() {
    // VERIFIED (Q2): systemId -1 merges settings into the previous entry.
    // Row: sys 0 idx 0 def 0 point 4 relPt 4 relTo UIParent 0 0 secondary -1
    // settings "##", then a -1 continuation with secondary -1 and "$#".
    let (_temp, env) = load_env_with_caches(
        "2 0 1 A 2 0 0 0 4 4 UIParent 0 0 -1 ## -1 0 0 -1 $#\0",
        "0 0 0 0 0\0",
        1,
    );
    let (count, setting_one): (i32, i32) = env
        .eval(
            r#"
            local systems = C_EditMode.GetLayouts().layouts[1].systems
            local settings = systems[1].settings
            local value = nil
            for _, row in ipairs(settings) do
                if row.setting == 1 then value = row.value end
            end
            assert(#systems == 2, "continuation row is kept as a merged clone")
            return #settings, value or -99
            "#,
        )
        .expect("read merged settings");
    assert_eq!(count, 2);
    assert_eq!(setting_one, 0);
}

#[test]
fn edit_mode_invalid_setting_digit_bytes_are_dropped() {
    // UNKNOWN native rejection; the model drops out-of-range pairs
    // instead of producing negative values (REVIEW coverage row).
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        local layouts = C_EditMode.GetLayouts().layouts
        assert(#layouts == 0)
        "#,
    )
    .expect("empty env");
    let (_temp, env) =
        load_env_with_caches("2 0 1 A 1 0 0 0 4 4 UIParent 0 0 -1 #!\0", "0 0 0 0 0\0", 1);
    let (count, value): (i32, i32) = env
        .eval(
            r#"
            local settings = C_EditMode.GetLayouts().layouts[1].systems[1].settings
            assert(#settings == 0, "out-of-range digit pair dropped")
            return #settings, 0
            "#,
        )
        .expect("read dropped settings");
    assert_eq!(count, 0);
    assert_eq!(value, 0);
}
