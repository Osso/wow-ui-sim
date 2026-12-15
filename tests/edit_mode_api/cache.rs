use super::*;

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

    assert_eq!(active, 3);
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
    env.exec(
        r##"
        local layouts = C_EditMode.GetLayouts().layouts
        assert(#layouts == 1, "complete layout survives truncation")
        assert(layouts[1].layoutName == "Matt" and #layouts[1].systems == 1)
        local anchor = layouts[1].systems[1].anchorInfo
        assert(anchor.point == "BOTTOMLEFT" and anchor.offsetX == 35 and anchor.offsetY == 145)
        "##,
    )
    .expect("preserve the last complete Forever layout");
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
            for setting = Enum.EditModeAccountSetting.ShowGrid, Enum.EditModeAccountSetting.ShowLossOfControl do
                table.insert(values, tostring(setting) .. "=" .. tostring(settingMap[setting]))
            end
            return table.concat(values, ",")
            "#,
        )
        .expect("read account settings");

    // Cached ids 0..28 keep their values; ids 29..35 fill from the
    // VERIFIED Q5 seed (30,31,32 = 1; others 0). PTR/Forever id 36
    // (ShowLossOfControl) also seeds 0.
    let expected = "0=1,1=20,2=1,3=1,4=0,5=0,6=0,7=1,8=0,9=1,10=0,11=0,12=1,13=0,14=0,15=0,16=0,17=0,18=0,19=0,20=0,21=0,22=0,23=1,24=0,25=0,26=0,27=0,28=1,29=0,30=1,31=1,32=1,33=0,34=0,35=0";
    let expected = if matches!(
        wow_ui_sim::client_profile::ACTIVE,
        wow_ui_sim::client_profile::ClientProfile::Ptr
            | wow_ui_sim::client_profile::ClientProfile::WowForever
    ) {
        format!("{expected},36=0")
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
