use crate::common;

#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
use wow_ui_sim::c_api::c_character_creation::{StartingZoneChoiceInput, StartingZoneChoicesInput};
#[cfg(all(feature = "optional-tests", feature = "retail-12-1-5"))]
use wow_ui_sim::c_api::store_catalog_model::{StoreProductInput, StoreProductSharedData};
use wow_ui_sim::loader::{discover_blizzard_addons_for_screen, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::{run_extra_update_ticks, settle_headless_startup};

#[cfg(feature = "client-retail")]
const SHOW_SUPPLIED_TRIAL_TOKEN: &str = r#"
    A_Admin.SetAccountType({accountType=5, restricted=true, expansionTrial=true,
        expansionTrialExpiry=GetTime()+%REMAINING%, restrictedLevel=20, restrictedMoney=100000})
    CharacterServicesMaster_UpdateServiceButton()
    assert(CharacterSelect.VASPools:GetNumActive() == 1, 'original UI must show one trial token')
    for frame in CharacterSelect.VASPools:EnumerateActive() do
        assert(frame:IsShown() and frame.data.isExpansionTrial)
        assert(math.abs(frame.remainingTime - %REMAINING%) < 1)
    end
"#;

#[test]
#[cfg(feature = "client-retail")]
fn original_glue_trial_token_uses_supplied_service_display_rows() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for duration in [90, 310] {
        env.exec(r#"A_Admin.SetCharacterServiceDisplayCatalog('[{"serviceID":0,"priority":1,"isVAS":false}]')"#).unwrap();
        env.exec(&SHOW_SUPPLIED_TRIAL_TOKEN.replace("%REMAINING%", &duration.to_string()))
            .unwrap();
        env.exec(
            r#"
            A_Admin.SetCharacterServiceDisplayCatalog('[]')
            CharacterServicesMaster_UpdateServiceButton()
            assert(CharacterSelect.VASPools:GetNumActive() == 0)
        "#,
        )
        .unwrap();
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_select_registers_undelete_event_on_load() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let registered: bool = env.eval("return CharacterSelect:IsEventRegistered('CHARACTER_UNDELETE_STARTED')").unwrap();
        assert!(registered);
        let errors = env.state().borrow().lua_errors.clone();
        assert!(
            !errors.iter().any(|error| error.contains("[OnLoad] CharacterSelect:") && error.contains("RegisterEvent")),
            "CharacterSelect event registration failed: {errors:#?}"
        );
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn retail_shared_upgrade_inventory_drives_original_glue_selection() {
    let ui = common::blizzard_addon_harness::blizzard_ui_dir();
    let toc_path = wow_ui_sim::loader::find_toc_file(&ui.join("Blizzard_GlueXML")).unwrap();
    let toc = wow_ui_sim::toc::TocFile::from_file(&toc_path).unwrap();
    assert!(toc.allows_screen(ScreenKind::CharacterSelect));
    assert!(
        toc.files
            .iter()
            .any(|file| file.ends_with("Mainline/CharacterServices.lua"))
    );
    common::blizzard_addon_harness::with_blizzard_addon_glue_smoke_shape(
        &["Blizzard_GlueXML"],
        &[],
        |env, loaded| {
            assert!(loaded.iter().any(|name| name == "Blizzard_GlueXML"));
            seed_upgrade_consumer_dependencies(env);
            for (boost_type, amount) in [(5, 2), (8, 3)] {
                env.state()
                    .borrow_mut()
                    .shared_character_services
                    .upgrade_distributions = [(boost_type, amount)].into();
                let actual: (i32, i32) = env.eval(&format!(
                    "local types = GetAvailableBoostTypesForCharacterByGUID('fixture-character'); assert(#types == 1); return types[1], C_SharedCharacterServices.GetUpgradeDistributions()[{boost_type}].amount"
                )).unwrap();
                assert_eq!(actual, (boost_type, amount as i32));
            }
        },
    );
}

#[cfg(feature = "client-retail")]
fn seed_upgrade_consumer_dependencies(env: &WowLuaEnv) {
    env.exec(r#"
        assert(debug.getinfo(GetAvailableBoostTypesForCharacterByGUID, 'S').source:find('CharacterServices.lua', 1, true))
        C_CharacterServices.GetCharacterServiceDisplayData = function()
            return { level = 80, flowTitle = 'Fixture Upgrade', iconTextureKit = 'FixtureUpgrade' }
        end
        GetBasicCharacterInfo = function() return { experienceLevel = 60 } end
        GetServiceCharacterInfo = function()
            return { boostInProgress = false, isTrialBoost = false,
                isRevokedCharacterUpgrade = false, vasServiceInProgress = false }
        end
    "#).unwrap();
}

#[test]
#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
fn retail_character_services_consumer_uses_test_display_provider() {
    test_timeout! {
        let ui = common::blizzard_addon_harness::blizzard_ui_dir();
        let glue_dir = ui.join("Blizzard_GlueXML");
        let toc_path = wow_ui_sim::loader::find_toc_file(&glue_dir)
            .expect("GlueXML has a selected profile TOC");
        let toc = wow_ui_sim::toc::TocFile::from_file(&toc_path)
            .expect("selected GlueXML TOC parses");
        assert!(toc.allows_screen(ScreenKind::CharacterSelect));
        assert!(toc.files.iter().any(|file| {
            file.file_name().is_some_and(|name| name == "CharacterServices.lua")
        }));

        common::blizzard_addon_harness::with_blizzard_addon_glue_smoke_shape(
            &["Blizzard_GlueXML"],
            &[],
            |env, loaded| {
                assert!(loaded.iter().any(|name| name == "Blizzard_GlueXML"));
                env.exec(
                    r#"
                    local info = debug.getinfo(GetAvailableBoostTypesForCharacterByGUID, "S")
                    assert(info and info.source:find("CharacterServices.lua", 1, true))

                    local displayData = {
                        level = 80,
                        flowTitle = "Fixture Upgrade",
                        iconTextureKit = "FixtureUpgrade",
                    }
                    C_SharedCharacterServices.GetUpgradeDistributions = function()
                        return { [5] = { amount = 1 } }
                    end
                    C_CharacterServices.GetCharacterServiceDisplayData = function(boostType)
                        assert(boostType == 5)
                        return displayData
                    end
                    GetBasicCharacterInfo = function(guid)
                        assert(guid == "fixture-character")
                        return { experienceLevel = 60 }
                    end
                    GetServiceCharacterInfo = function(guid)
                        assert(guid == "fixture-character")
                        return {
                            boostInProgress = false,
                            isTrialBoost = false,
                            isRevokedCharacterUpgrade = false,
                            vasServiceInProgress = false,
                        }
                    end

                    local function texture()
                        return { SetAtlas = function(self, atlas) self.atlas = atlas end }
                    end
                    local function noop() end
                    characterServiceButton = {
                        Icon = texture(),
                        Highlight = { Icon = texture() },
                        Timer = { StartTimer = noop, StopTimer = noop },
                        Ring = { Show = noop, Hide = noop },
                        Number = { Show = noop, Hide = noop, SetText = noop },
                        SetAlpha = noop,
                        Show = noop,
                    }
                    CharacterSelect.VASPools = {
                        Acquire = function(_, template)
                            assert(template == "CharacterBoostTemplate")
                            return characterServiceButton
                        end,
                        GetNumActive = function() return 1 end,
                    }
                    "#,
                )
                .expect("original character-service consumers should load with test providers");

                let (available_count, boost_type, blocked_count, title, atlas):
                    (i32, i32, i32, String, String) = env
                    .eval(
                        r#"
                        local available = GetAvailableBoostTypesForCharacterByGUID("fixture-character")
                        local available_count, boost_type = #available, available[1]
                        C_CharacterServices.GetCharacterServiceDisplayData(5).level = 60
                        local blocked = GetAvailableBoostTypesForCharacterByGUID("fixture-character")
                        C_CharacterServices.GetCharacterServiceDisplayData(5).level = 80
                        CharacterServicesMaster_UpdateBoostButtons(
                            { { isVAS = false, serviceID = 5 } },
                            { [5] = { amount = 1 } }
                        )
                        return available_count, boost_type, #blocked,
                            CharacterVASMixin.NarrationGetName(characterServiceButton),
                            characterServiceButton.Icon.atlas
                        "#,
                    )
                    .expect("original character-service consumers should read the supplied fields");

                assert_eq!(available_count, 1);
                assert_eq!(boost_type, 5);
                assert_eq!(blocked_count, 0, "the original filter must use displayData.level");
                assert_eq!(title, "Fixture Upgrade");
                assert_eq!(atlas, "FixtureUpgrade-small");

                env.exec(
                    "C_CharacterServices.GetCharacterServiceDisplayData = function() return nil end",
                )
                .expect("nil-provider fixture should install");
                let nil_consumer = env
                    .exec("GetAvailableBoostTypesForCharacterByGUID('fixture-character')");
                assert!(
                    nil_consumer.is_err(),
                    "the original consumer dereferences flowData.level when a boost exists"
                );
            },
        );
    }
}

#[test]
#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
fn retail_catalog_shop_owner_precedes_character_select_toggle() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let (owner_loaded, original_inbound): (bool, bool) = env
            .eval(
                r#"
                local info = debug.getinfo(CatalogShopInboundInterface.SetShown, "S")
                return C_AddOns.IsAddOnLoaded("Blizzard_CatalogShop"),
                    info ~= nil and info.source:find("Blizzard_CatalogShop_Inbound.lua", 1, true) ~= nil
                "#,
            )
            .expect("the selected CatalogShop inbound owner should be queryable");
        assert!(owner_loaded);
        assert!(original_inbound);

        env.set_server_mirrored_cvar("shop2Enabled", "1")
            .expect("Shop2 should be enabled for this fixture");
        env.exec(
            r#"
            CharacterSelectUtil.IsStoreAvailable = function() return true end
            ToggleStoreUI("character-select-probe")
            "#,
        )
        .expect("original CharacterSelect toggle should call the CatalogShop inbound owner");

        let (action, context_key): (String, String) = env
            .eval(
                "return CatalogShopFrame:GetAttribute('action'), CatalogShopFrame:GetAttribute('contextkey')",
            )
            .expect("CatalogShop action attributes should be readable");
        assert_eq!(action, "Show");
        assert_eq!(context_key, "character-select-probe");
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn retail_fonts_follow_screen_phase() {
    test_timeout! {
        common::blizzard_addon_harness::with_blizzard_addon_glue_smoke_shape(
            &["Blizzard_Fonts_Shared"], &[], |env, loaded| {
                assert!(loaded.iter().any(|name| name == "Blizzard_Fonts_Shared"));
                let game_font_script_absent: bool = env.eval("return UNIT_NAME_FONT_KOREAN == nil").unwrap();
                assert!(game_font_script_absent);
            },
        );
        common::blizzard_addon_harness::with_blizzard_addon_closure(
            &["Blizzard_Fonts_Shared"], &[], |env, loaded| {
                assert!(loaded.iter().any(|name| name == "Blizzard_Fonts_Shared"));
                let game_font_script_loaded: bool = env.eval("return UNIT_NAME_FONT_KOREAN ~= nil").unwrap();
                assert!(game_font_script_loaded);
            },
        );
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_enus_glue_excludes_declension_addon() {
    test_timeout! {
        let addons = discover_blizzard_addons_for_screen(&blizzard_ui_dir(), ScreenKind::CharacterSelect);
        assert!(
            !addons.iter().any(|(name, _)| name == "Blizzard_DeclensionFrame"),
            "ruRU-only Blizzard_DeclensionFrame must not be selected for enUS"
        );
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_declension_consumer_registers_event() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let errors = env.state().borrow().lua_errors.clone();
        assert!(
            !errors.iter().any(|error| error.contains("DeclensionFrame:RegisterEvent") && error.contains("unknown event")),
            "DeclensionFrame event registration failed: {errors:#?}"
        );
        env.exec(r#"
            declensionProbe = CreateFrame('Frame')
            declensionProbe:RegisterEvent('FORCE_DECLINE_CHARACTER')
            declensionProbe:SetScript('OnEvent', function() declensionEventReceived = true end)
            assert(declensionProbe:IsEventRegistered('FORCE_DECLINE_CHARACTER'))
        "#).unwrap();
        run_extra_update_ticks(&env, 3);
        let emitted: bool = env.eval("return declensionEventReceived == true").unwrap();
        assert!(!emitted);
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_login_state_is_available_to_glue() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        env.exec(r#"
            local s = C_Login.GetState()
            assert(type(s) == 'table')
            assert(type(s.auroraState) == 'number')
            assert(type(s.connectedToWoW) == 'boolean')
            assert(type(s.wowConnectionState) == 'number')
            assert(type(s.hasRealmList) == 'boolean')
            assert(s.waitingForRealmList == false)
            assert(s.superDistrictChoicePending == false)
            assert(s.keepingCharacterListOnRealmJoin == false)
            assert(s.waitingForRuleSets == false)
            assert(s.hasSelectedExperiencePreset == true)
        "#).unwrap();
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_name_reservation_default_is_false() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let result: bool = env.eval("return IsNameReservationOnly() == false").unwrap();
        assert!(result);
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_name_reservation_reads_feature_status_byte() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.set_screen_mode(ScreenKind::CharacterSelect);

    wow_ui_sim::lua_api::globals::real::name_reservation::set_feature_status(&env, 0x80);

    let enabled: bool = env
        .eval("return IsNameReservationOnly()")
        .expect("Forever Glue name-reservation query should be callable");

    assert!(enabled);
}

#[cfg(feature = "client-wowforever")]
fn seed_name_reservation_consumer_inputs(env: &WowLuaEnv) {
    env.exec(
        r#"
        CharacterSelectUtil.IsAccountLocked = function() return false end
        GetNumCharacters = function() return 1 end
        CharacterSelect.undeleting = false
        CharacterSelect.hasPendingTrialBoost = false
        AccountReactivationInProgressDialog = { IsShown = function() return false end }
        GoldReactivateConfirmationDialog = { IsShown = function() return false end }
        TokenReactivateConfirmationDialog = { IsShown = function() return false end }
        CharSelectServicesFlowFrame = { ShouldDisableButtons = function() return false end }
        Kiosk = { IsEnabled = function() return false end }
        GetCharacterSelection = function() return 1 end
        GetCharacterGUID = function() return "Player-0000-0000-0000-000000000001" end
        GetServiceCharacterInfo = function()
            return { isExpansionTrialCharacter = false, isTrialBoost = false,
                boostInProgress = false, isRevokedCharacterUpgrade = false }
        end
        IsCharacterTimerunning = function() return false end
        "#,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_name_reservation_blocks_original_character_select_consumer() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let original_consumer: bool = env
            .eval(
                r#"local info = debug.getinfo(CharacterSelect_AllowedToEnterWorld, "S")
                return info and info.source:find("Mainline/CharacterSelect.lua", 1, true) ~= nil"#,
            )
            .unwrap();
        assert!(original_consumer, "name reservation must run through the selected Blizzard consumer");
        seed_name_reservation_consumer_inputs(&env);
        wow_ui_sim::lua_api::globals::real::glue_feature_status::deliver_status(
            &env,
            wow_ui_sim::lua_api::globals::real::glue_feature_status::GlueFeatureStatus {
                name_reservation_only: true,
            },
        )
        .unwrap();
        let can_enter_world: bool = env.eval("return CharacterSelect_AllowedToEnterWorld()").unwrap();
        assert!(!can_enter_world, "VERIFIED name-reservation state must block the original CharacterSelect consumer");
    }
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn the_trial_boost_status_exists_only_on_glue_screens() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    for (screen, expected) in [
        (ScreenKind::Game, "nil"),
        (ScreenKind::CharacterSelect, "false"),
        (ScreenKind::Game, "nil"),
    ] {
        env.set_screen_mode(screen);
        let status: String = env
            .eval(
                r#"
                local query = C_CharacterServices.IsTrialBoostEnabled
                return tostring(query and query())
                "#,
            )
            .expect("read the trial boost status");
        assert_eq!(status, expected);
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_trial_boost_status_defaults_false_on_glue() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.set_screen_mode(ScreenKind::CharacterSelect);

    let (return_count, is_boolean, enabled): (i32, bool, bool) = env
        .eval(
            r##"
            local return_count = select("#", C_CharacterServices.IsTrialBoostEnabled())
            local enabled = C_CharacterServices.IsTrialBoostEnabled()
            return return_count, type(enabled) == "boolean", enabled
            "##,
        )
        .expect("Forever Glue trial-boost status should be registered");

    assert_eq!(return_count, 1);
    assert!(is_boolean);
    assert!(!enabled);
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_name_reservation_default_is_false_on_glue() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.set_screen_mode(ScreenKind::CharacterSelect);

    let (return_count, result_type, result): (i32, String, bool) = env
        .eval(
            r##"
            local return_count = select("#", IsNameReservationOnly())
            local result = IsNameReservationOnly()
            return return_count, type(result), result
            "##,
        )
        .expect("Forever Glue name-reservation query should be registered");

    assert_eq!(return_count, 1);
    assert_eq!(result_type, "boolean");
    assert!(!result);
}

#[cfg(feature = "client-wowforever")]
const REINCARNATION_API_TEST: &str = r##"
local function assert_state(guid, name, class_name, level)
    assert(C_Reincarnation.IsReincarnating())
    assert(select("#", C_Reincarnation.GetReincarnatingCharacter()) == 4)
    local actual_guid, actual_name, actual_class, actual_level =
        C_Reincarnation.GetReincarnatingCharacter()
    assert(actual_guid == guid and actual_name == name)
    assert(actual_class == class_name and actual_level == level)
end

assert(not StaticPopupDialogs or not StaticPopupDialogs.HARDCORE_DEATH,
    "HARDCORE_DEATH is not registered without the hardcore game rule")
C_Reincarnation.StartReincarnation("Player-1", "Ari", "Paladin", 60)
assert_state("Player-1", "Ari", "Paladin", 60)

C_Reincarnation.StartReincarnation("Player-2", "Bee", "Mage", 42)
assert_state("Player-2", "Bee", "Mage", 42)
"##;

#[test]
#[cfg(feature = "client-wowforever")]
fn reincarnation_api_roundtrips_two_supplied_characters() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::Game);
        env.exec(REINCARNATION_API_TEST)
            .expect("reincarnation should return both supplied character records");
    }
}

fn blizzard_ui_dir() -> std::path::PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be synced")
}

/// The store is open or closed; `StoreFrame_EscapePressed` is the stock function in both cases.
#[cfg(feature = "client-wowforever")]
fn assert_forever_escape_closes_the_store(screen: ScreenKind) {
    let env = load_blizzard_screen(screen);
    let source: String = env
        .eval("return debug.getinfo(StoreFrame_EscapePressed, 'S').source")
        .unwrap();
    assert!(
        source.contains("Blizzard_Shared_StoreUIInbound.lua"),
        "{source}"
    );
    let press = |setup: &str| {
        env.exec(setup).unwrap();
        let errors_before = env.state().borrow().lua_errors.len();
        env.send_key_press("ESCAPE", None).unwrap();
        let errors = env.state().borrow().lua_errors[errors_before..].to_vec();
        assert!(errors.is_empty(), "{screen:?} Escape: {errors:#?}");
        assert!(!env.eval::<bool>("return StoreFrame:IsShown()").unwrap());
    };
    press("StoreFrame_SetShown(true) assert(StoreFrame:IsShown())");
    let closed: bool = env.eval("return StoreFrame_EscapePressed()").unwrap();
    assert!(!closed, "a closed store does not use Escape");
    env.exec("StoreFrame_SetShown(true)").unwrap();
    let used: bool = env.eval("return StoreFrame_EscapePressed()").unwrap();
    assert!(used, "an open store uses Escape");
    press("assert(not StoreFrame:IsShown())");
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_escape_closes_the_store_on_character_select() {
    test_timeout! { assert_forever_escape_closes_the_store(ScreenKind::CharacterSelect); }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_escape_closes_the_store_on_login() {
    test_timeout! { assert_forever_escape_closes_the_store(ScreenKind::Login); }
}

fn load_blizzard_screen(screen: ScreenKind) -> common::LockedEnv {
    load_blizzard_screen_before_workarounds(screen, |_| {})
}

fn load_blizzard_screen_before_workarounds(
    screen: ScreenKind,
    before_workarounds: impl FnOnce(&WowLuaEnv),
) -> common::LockedEnv {
    common::lock_env(move || {
        let env = WowLuaEnv::new().expect("Failed to create Lua environment");
        env.set_screen_size(1024.0, 768.0);
        env.set_screen_mode(screen);

        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons_for_screen(&ui, screen);
        for (name, toc_path) in &addons {
            if let Err(err) = load_addon(&env.loader_env(), toc_path) {
                panic!("[load {name}] FAILED: {err}");
            }
        }

        before_workarounds(&env);
        settle_headless_startup(&env);
        env
    })
}

/// Counts the visible character rows. A second pass with a lock on every character proves
/// that each row reads `IsCharacterVASLocked`.
#[cfg(modern_retail_api)]
const VAS_LOCK_ROWS: &str = r#"
    local rows, row = {}, EnumerateFrames()
    while row do
        if row.UpdateVASState and row.guid and row:IsVisible() then table.insert(rows, row) end
        row = EnumerateFrames(row)
    end
    local function shown_locks()
        local count = 0
        for _, row in ipairs(rows) do
            row:UpdateVASState()
            if row.InnerContent.NotificationButton.hasNotificationInProgress then count = count + 1 end
        end
        return count
    end
    local unlocked, native = shown_locks(), IsCharacterVASLocked
    IsCharacterVASLocked = function() return true end
    local locked = shown_locks()
    IsCharacterVASLocked = native
    return #rows, unlocked, locked
"#;

#[test]
#[cfg(modern_retail_api)]
fn mainline_character_rows_read_the_vas_lock() {
    // The photosensitivity screen hides the list until the player has seen it.
    let env = load_blizzard_screen_before_workarounds(ScreenKind::CharacterSelect, |env| {
        env.exec("SetCVar('showPhotosensitivityWarning', LE_EXPANSION_LEVEL_CURRENT)")
            .unwrap();
    });
    let (rows, unlocked, locked): (i32, i32, i32) = env.eval(VAS_LOCK_ROWS).unwrap();
    assert!(rows > 0, "the character list must be visible");
    assert_eq!((unlocked, locked), (0, rows));
    env.set_screen_mode(ScreenKind::Game);
    let in_game: String = env.eval("return type(IsCharacterVASLocked)").unwrap();
    assert_eq!(in_game, "nil");
}

/// Records the events of a list retrieval, with the pending state at each list event.
#[cfg(modern_retail_api)]
const LIST_RETRIEVAL_RECORDER: &str = r#"
    pendingAtStart = IsCharacterListUpdatePending()
    listTrace, pendingInListEvents, retrievingInEvents = {}, {}, {}
    local recorder = CreateFrame("Frame")
    for _, event in ipairs({
        "CHARACTER_LIST_RETRIEVING", "UPDATE_SELECTED_CHARACTER",
        "CHARACTER_LIST_UPDATE", "CHARACTER_LIST_RETRIEVAL_RESULT",
    }) do
        recorder:RegisterEvent(event)
    end
    recorder:SetScript("OnEvent", function(_, event, ...)
        local entry = event
        for i = 1, select('#', ...) do entry = entry .. ":" .. tostring((select(i, ...))) end
        table.insert(listTrace, entry)
        if event == "CHARACTER_LIST_UPDATE" then
            table.insert(pendingInListEvents, IsCharacterListUpdatePending())
        end
        if IsRetrievingCharacters then
            table.insert(retrievingInEvents, tostring(IsRetrievingCharacters()))
        end
    end)
"#;

#[cfg(modern_retail_api)]
fn character_select_with_recorded_list() -> common::LockedEnv {
    load_blizzard_screen_before_workarounds(ScreenKind::CharacterSelect, |env| {
        // The photosensitivity screen hides the list until the player has seen it.
        env.exec("SetCVar('showPhotosensitivityWarning', LE_EXPANSION_LEVEL_CURRENT)")
            .unwrap();
        env.exec(LIST_RETRIEVAL_RECORDER).unwrap();
    })
}

#[test]
#[cfg(modern_retail_api)]
fn mainline_direct_start_retrieves_the_character_list() {
    test_timeout! {
        let env = character_select_with_recorded_list();
        env.exec(r#"
            assert(pendingAtStart == true, 'the list is pending before the first request')
            assert(#pendingInListEvents > 0, 'the start requests the list')
            for _, pending in ipairs(pendingInListEvents) do assert(pending == false) end
            assert(IsCharacterListUpdatePending() == false)
            assert(not CharacterSelect.retrievingCharacters)
            assert(not StaticPopup_FindVisible('RETRIEVING_CHARACTER_LIST'))
            assert(GetCharacterSelection() == 1 and CharacterSelect.selectedIndex == 1)
            assert(not ChatFrame1EditBox:IsShown(), 'the character screen has no chat edit box')
        "#).unwrap();
        let (rows, _, _): (i32, i32, i32) = env.eval(VAS_LOCK_ROWS).unwrap();
        let characters: i32 = env.eval("return GetNumCharacters()").unwrap();
        assert!(characters > 0);
        assert_eq!(rows, characters, "each character has a visible row");
        assert_eq!(env.state().borrow().lua_errors, Vec::<String>::new());
    }
}

#[test]
#[cfg(modern_retail_api)]
fn mainline_list_request_is_pending_until_its_event() {
    test_timeout! {
        let env = character_select_with_recorded_list();
        env.exec(r#"
            wipe(listTrace) wipe(pendingInListEvents)
            assert(select('#', GetCharacterListUpdate()) == 0)
            assert(IsCharacterListUpdatePending() == true and #listTrace == 0)
        "#).unwrap();
        run_extra_update_ticks(&env, 1);
        env.exec(r#"
            assert(IsCharacterListUpdatePending() == false)
            assert(#pendingInListEvents == 1 and pendingInListEvents[1] == false)
            local expected = 'CHARACTER_LIST_RETRIEVING UPDATE_SELECTED_CHARACTER:1 CHARACTER_LIST_UPDATE:'
                .. GetNumCharacters(true) .. ' CHARACTER_LIST_RETRIEVAL_RESULT:true'
            assert(table.concat(listTrace, ' ') == expected, table.concat(listTrace, ' '))
            assert(not StaticPopup_FindVisible('RETRIEVING_CHARACTER_LIST'))
        "#).unwrap();
        env.set_screen_mode(ScreenKind::Game);
        env.exec("assert(GetCharacterListUpdate == nil and IsCharacterListUpdatePending == nil)")
            .unwrap();
    }
}

/// Answer 465: the request flag ends after `CHARACTER_LIST_UPDATE`. Retail does not have it.
#[test]
#[cfg(modern_retail_api)]
fn mainline_retrieving_flag_lasts_from_the_request_to_the_result() {
    test_timeout! {
        let env = character_select_with_recorded_list();
        if cfg!(feature = "client-retail") {
            env.exec("assert(IsRetrievingCharacters == nil)").unwrap();
            return;
        }
        env.exec(r#"
            assert(IsRetrievingCharacters() == false)
            wipe(retrievingInEvents)
            GetCharacterListUpdate()
            assert(IsRetrievingCharacters() == true and IsCharacterListUpdatePending() == true)
        "#).unwrap();
        run_extra_update_ticks(&env, 1);
        env.exec(r#"
            local seen = table.concat(retrievingInEvents, ' ')
            assert(seen == 'true true true false', seen)
            assert(IsRetrievingCharacters() == false)
        "#).unwrap();
        env.set_screen_mode(ScreenKind::Game);
        env.exec("assert(IsRetrievingCharacters == nil)").unwrap();
    }
}

#[test]
#[cfg(modern_retail_api)]
fn mainline_list_request_joins_the_retrieval_of_the_login() {
    test_timeout! {
        let env = character_select_with_recorded_list();
        env.exec("C_Login.Login('list-request', CreateFrame('EditBox'))").unwrap();
        run_extra_update_ticks(&env, 2);
        env.exec(r#"
            wipe(listTrace) wipe(pendingInListEvents)
            GetCharacterListUpdate()
            assert(IsCharacterListUpdatePending() == true and #listTrace == 0)
        "#).unwrap();
        run_extra_update_ticks(&env, 1);
        env.exec(r#"
            assert(#pendingInListEvents == 1 and pendingInListEvents[1] == false)
            assert(listTrace[#listTrace] == 'CHARACTER_LIST_RETRIEVAL_RESULT:true')
            assert(not tContains(listTrace, 'CHARACTER_LIST_RETRIEVING'))
            assert(IsCharacterListUpdatePending() == false)
            assert(not StaticPopup_FindVisible('RETRIEVING_CHARACTER_LIST'))
        "#).unwrap();
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_create_mode_is_glue_only_and_uses_lua_truthiness() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let game_surface_has_setter: bool = env
        .eval(
            "return C_CharacterCreation ~= nil and C_CharacterCreation.SetInCharacterCreate ~= nil",
        )
        .expect("Game surface member should be queryable");
    assert!(!game_surface_has_setter);

    env.set_screen_mode(ScreenKind::CharacterSelect);
    let glue_surface_has_setter: bool = env
        .eval("return type(C_CharacterCreation.SetInCharacterCreate) == 'function'")
        .expect("Glue surface member should be queryable");
    assert!(glue_surface_has_setter);

    env.exec(
        r##"
        characterCreateEventCount = 0
        local eventProbe = CreateFrame("Frame")
        eventProbe:RegisterEvent("PLAYER_LOGIN")
        eventProbe:SetScript("OnEvent", function()
            characterCreateEventCount = characterCreateEventCount + 1
        end)

        assert(select("#", C_CharacterCreation.SetInCharacterCreate(true)) == 0)
        assert(select("#", C_CharacterCreation.SetInCharacterCreate(0)) == 0)
        assert(select("#", C_CharacterCreation.SetInCharacterCreate("enter")) == 0)
        assert(select("#", C_CharacterCreation.SetInCharacterCreate({})) == 0)
        assert(not pcall(C_CharacterCreation.SetInCharacterCreate))
        assert(not pcall(C_CharacterCreation.SetInCharacterCreate, nil))
        assert(characterCreateEventCount == 0)
        "##,
    )
    .expect("Glue character-create input should accept Lua truthy values");
    assert!(env.state().borrow().in_character_create);

    env.exec(
        "C_CharacterCreation.SetInCharacterCreate(false); C_CharacterCreation.SetInCharacterCreate(false); assert(characterCreateEventCount == 0)",
    )
    .unwrap();
    assert!(!env.state().borrow().in_character_create);

    env.set_screen_mode(ScreenKind::Game);
    let game_surface_has_setter: bool = env
        .eval(
            "return C_CharacterCreation ~= nil and C_CharacterCreation.SetInCharacterCreate ~= nil",
        )
        .expect("Game surface member should remain queryable");
    assert!(!game_surface_has_setter);
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_create_default_facing_uses_host_race_sex_data_in_blizzard_consumer() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterCreate);
        let (return_count, missing_facing): (i32, f64) = env
            .eval(
                "return select('#', C_CharacterCreation.GetDefaultCharacterCreateFacing()), C_CharacterCreation.GetDefaultCharacterCreateFacing()",
            )
            .expect("GetDefaultCharacterCreateFacing should return one number");
        assert_eq!(return_count, 1);
        assert_eq!(missing_facing, 0.0);

        env.exec(
            r##"
            local getFacing = C_CharacterCreation.GetCharacterCreateFacing
            local setFacing = C_CharacterCreation.SetCharacterCreateFacing
            assert(type(getFacing) == "function" and type(setFacing) == "function")
            assert(select("#", getFacing()) == 1)
            assert(math.abs(getFacing()) < 0.001)
            assert(select("#", setFacing("370")) == 0)
            assert(math.abs(getFacing() - 10) < 0.001)
            setFacing(270)
            assert(math.abs(getFacing() + 90) < 0.001)

            local usage = "Usage: C_CharacterCreation.SetCharacterCreateFacing(degrees)"
            local function expect_exact_error(value, detail)
                local ok, message = pcall(setFacing, value)
                assert(not ok)
                assert(message == "bad argument #1 to 'SetCharacterCreateFacing' (" .. detail .. ")")
            end
            local missing_ok, missing_message = pcall(setFacing)
            assert(not missing_ok)
            assert(missing_message == "bad argument #1 to 'SetCharacterCreateFacing' (" .. usage .. ")")
            expect_exact_error(nil, usage)
            local finite_error = "must be a finite number - " .. usage
            expect_exact_error(0 / 0, finite_error)
            expect_exact_error(math.huge, finite_error)
            expect_exact_error(-math.huge, finite_error)

            local function expect_range_error(value)
                local ok, message = pcall(setFacing, value)
                assert(not ok)
                assert(message:find("outside of expected range", 1, true))
                assert(message:find(usage, 1, true))
            end
            expect_range_error("not a number")
            expect_range_error(false)
            expect_range_error(3.4028236e38)
            "##,
        )
        .expect("native facing conversion and argument errors should match");

        env.exec(
            "C_CharacterCreation.SetSelectedRace(2); C_CharacterCreation.SetSelectedSex(1)",
        )
        .expect("select a character-create race and sex");
        let selection: (i64, i64) = env
            .eval(
                "return C_CharacterCreation.GetSelectedRace(), C_CharacterCreation.GetSelectedSex()",
            )
            .expect("selected race and sex should be queryable");
        env.state()
            .borrow_mut()
            .character_create_default_facing_by_race_sex
            .insert(selection, 137.5);

        let facing: f64 = env
            .eval(
                r#"
                local source = debug.getinfo(CharacterCreateMixin.ResetSubjectRotation, "S").source
                assert(source:find("Blizzard_CharacterCreate/", 1, true))
                CharacterCreateFrame:ResetSubjectRotation(nil, true)
                return C_CharacterCreation.GetCharacterCreateFacing()
                "#,
            )
            .expect("the Blizzard reset consumer should load the supplied default facing");
        assert!((facing - 137.5).abs() < 0.001);

        env.set_screen_mode(ScreenKind::Game);
        let game_members: (bool, bool, bool) = env
            .eval(
                "return C_CharacterCreation.GetDefaultCharacterCreateFacing == nil, C_CharacterCreation.GetCharacterCreateFacing == nil, C_CharacterCreation.SetCharacterCreateFacing == nil",
            )
            .expect("Game surface visibility should be queryable");
        assert_eq!(game_members, (true, true, true), "facing APIs are Glue-only");
    }
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn queued_upgrade_presence_drives_blizzard_character_select_consumer() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let (is_queued, return_count): (bool, i32) = env
            .eval(
                "return C_CharacterServices.HasQueuedUpgrade(), select('#', C_CharacterServices.HasQueuedUpgrade())",
            )
            .expect("HasQueuedUpgrade should return one boolean");
        assert!(!is_queued);
        assert_eq!(return_count, 1);

        env.state()
            .borrow_mut()
            .character_services
            .queued_upgrade_guid_type_nonzero = true;
        let is_queued: bool = env
            .eval("return C_CharacterServices.HasQueuedUpgrade()")
            .expect("host-supplied queued-upgrade state should be visible");
        assert!(is_queued);

        let refreshed: bool = env
            .eval(
                r#"
                local oldRefresh = CharacterServicesMaster_OnCharacterListUpdate
                local oldWaiting = StoreFrame_WaitingForCharacterListUpdate
                local oldPopupCheck = StaticPopup_CheckQueuedDialogs
                local refreshCount = 0
                CharacterServicesMaster_OnCharacterListUpdate = function()
                    refreshCount = refreshCount + 1
                end
                StoreFrame_WaitingForCharacterListUpdate = function() return false end
                StaticPopup_CheckQueuedDialogs = function() end
                CharacterSelectFrameMixin.OnUpdate(CharacterSelect, 0)
                CharacterServicesMaster_OnCharacterListUpdate = oldRefresh
                StoreFrame_WaitingForCharacterListUpdate = oldWaiting
                StaticPopup_CheckQueuedDialogs = oldPopupCheck
                return refreshCount == 1
                "#,
            )
            .expect("the Blizzard character-select update should observe queued upgrades");
        assert!(refreshed);

        env.set_screen_mode(ScreenKind::Game);
        let game_member: bool = env
            .eval("return C_CharacterServices.HasQueuedUpgrade == nil")
            .expect("Game surface visibility should be queryable");
        assert!(game_member, "queued-upgrade presence is Glue-only");
    }
}

#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
fn free_promotional_upgrade_uses_shared_character_services() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let (registered, return_count, available, store_public_absent): (bool, i32, bool, bool) = env
        .eval(
            r##"
            local return_count = select("#", C_SharedCharacterServices.HasFreePromotionalUpgrade())
            local available = C_SharedCharacterServices.HasFreePromotionalUpgrade()
            return type(C_SharedCharacterServices.HasFreePromotionalUpgrade) == "function",
                return_count, available,
                C_StorePublic == nil or C_StorePublic.HasFreePromotionalUpgrade == nil
            "##,
        )
        .expect("shared promotional-upgrade query should be callable");
    assert!(registered);
    assert_eq!(return_count, 1);
    assert!(!available);
    assert!(store_public_absent);
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn seen_upgrade_popups_are_cvars_of_every_client() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r##"
        local services = C_SharedCharacterServices
        for name, cvar in pairs({
            CharacterUpgradePopup = "seenCharacterUpgradePopup",
            ExpansionTrialPopup = "seenExpansionTrialPopup",
        }) do
            local get, set = services["GetLastSeen" .. name], services["Set" .. name .. "Seen"]
            assert(get() == 6, name)
            assert(select("#", set(-3)) == 0)
            assert(get() == -3 and tonumber(GetCVar(cvar)) == -3)
            local ok, message = pcall(set, {})
            assert(not ok and message:find("Usage: C_SharedCharacterServices.Set", 1, true))
        end
        assert(services.HasSeenFreePromotionalUpgradePopup() == false)
        assert(select("#", services.SetPromotionalPopupSeen(true)) == 0)
        assert(services.HasSeenFreePromotionalUpgradePopup() == true)
        for _, value in ipairs({1, "true", {}}) do
            assert(not pcall(services.SetPromotionalPopupSeen, value))
        end
        assert(not pcall(services.SetPromotionalPopupSeen))
        assert(services.HasSeenFreePromotionalUpgradePopup() == true)
        "##,
    )
    .unwrap();
}

#[test]
#[cfg(not(feature = "client-wrath"))]
fn shop_and_trial_queries_have_no_result_without_a_purchase() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r##"
        local services = C_SharedCharacterServices
        assert(select("#", services.IsPurchaseIDPendingUpgrade(12)) == 0)
        assert(select("#", services.IsPurchaseIDPendingUpgrade()) == 0)
        assert(select("#", services.QueryClassTrialBoostResult()) == 0)
        "##,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_free_promotional_upgrade_is_available_on_glue() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.set_screen_mode(ScreenKind::CharacterSelect);
    let (return_count, available): (i32, bool) = env
        .eval(
            r##"
            local return_count = select("#", C_SharedCharacterServices.HasFreePromotionalUpgrade())
            return return_count, C_SharedCharacterServices.HasFreePromotionalUpgrade()
            "##,
        )
        .expect("Forever Glue should expose the shared promotional-upgrade query");
    assert_eq!(return_count, 1);
    assert!(!available);
}

#[test]
// The Camelot CharacterSelectList consumer is TOC-selected only by `AllowLoadGameType camelot`.
#[cfg(feature = "client-wowforever")]
fn super_district_title_uses_host_selection_and_info() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let (selected_id, return_count): (i32, i32) = env
            .eval(
                "return C_Login.GetSelectedSuperDistrictID(), select('#', C_Login.GetSelectedSuperDistrictID())",
            )
            .expect("selected superdistrict should be queryable");
        assert_eq!(selected_id, 0);
        assert_eq!(return_count, 1);

        let unknown_return_count: i32 = env
            .eval("return select('#', C_DistrictUtils.GetSuperDistrictInfo(0))")
            .expect("unknown superdistrict lookup should be queryable");
        assert_eq!(unknown_return_count, 0);

        let default_title: String = env
            .eval(
                r#"
                local list = CharacterSelectUI.VisibilityFramesContainer.CharacterList
                CharacterSelectListMixin.OnShow(list)
                return list.SuperdistrictText:GetText()
                "#,
            )
            .expect("the cached CharacterSelectList consumer should display its missing-info title");
        assert_eq!(default_title, "");

        let district_id = 73;
        env.state().borrow_mut().super_district_info_by_id.insert(
            district_id,
            wow_ui_sim::c_api::c_district_utils::SuperDistrictInfo {
                super_district_id: district_id,
                display_name: "Supplied region".to_string(),
                description: "Host district description".to_string(),
                icon_file_data_id: 9173,
                disallow_login: true,
                no_realms_available: false,
                override_bg_atlas: "district-background".to_string(),
                override_bg_glow_atlas: "district-glow".to_string(),
            },
        );

        let selection_result: bool = env
            .eval(
                r##"
                local returns = select("#", SelectSuperDistrict("73.9"))
                local selected = C_Login.GetSelectedSuperDistrictID()
                SelectSuperDistrict(999)
                return returns == 0 and selected == 73
                    and C_Login.GetSelectedSuperDistrictID() == 73
                "##,
            )
            .expect("valid selection should truncate and invalid IDs should preserve state");
        assert!(selection_result);

        let argument_errors: bool = env
            .eval(
                r#"
                local function error_contains(callback, expected)
                    local ok, message = pcall(callback)
                    local error_text = tostring(message)
                    return not ok
                        and string.find(error_text, "bad argument #1", 1, true) ~= nil
                        and string.find(error_text, expected, 1, true) ~= nil
                end
                return error_contains(function() SelectSuperDistrict() end,
                                      "Usage: SelectSuperDistrict(superDistrictID)")
                    and error_contains(function() SelectSuperDistrict(nil) end,
                                      "Usage: SelectSuperDistrict(superDistrictID)")
                    and error_contains(function() SelectSuperDistrict("not numeric") end,
                        "outside of expected range -2147483648 to 2147483647 - Usage: SelectSuperDistrict(superDistrictID)")
                    and error_contains(function() SelectSuperDistrict(2147483648) end,
                        "outside of expected range -2147483648 to 2147483647 - Usage: SelectSuperDistrict(superDistrictID)")
                    and error_contains(function() C_DistrictUtils.GetSuperDistrictInfo() end,
                        "Usage: local info = C_DistrictUtils.GetSuperDistrictInfo(superDistrictID)")
                    and error_contains(function() C_DistrictUtils.GetSuperDistrictInfo(nil) end,
                        "Usage: local info = C_DistrictUtils.GetSuperDistrictInfo(superDistrictID)")
                    and error_contains(function() C_DistrictUtils.GetSuperDistrictInfo(false) end,
                        "outside of expected range -2147483648 to 2147483647 - Usage: local info = C_DistrictUtils.GetSuperDistrictInfo(superDistrictID)")
                    and error_contains(function() C_DistrictUtils.GetSuperDistrictInfo(2147483648) end,
                        "outside of expected range -2147483648 to 2147483647 - Usage: local info = C_DistrictUtils.GetSuperDistrictInfo(superDistrictID)")
                "#,
            )
            .expect("superdistrict argument failures should retain native error details");
        assert!(argument_errors);

        let record_matches: bool = env
            .eval(
                r##"
                local info = C_DistrictUtils.GetSuperDistrictInfo("73.9")
                return select("#", C_DistrictUtils.GetSuperDistrictInfo("73.9")) == 1
                    and type(info) == "table"
                    and info.superDistrictID == 73
                    and info.displayName == "Supplied region"
                    and info.description == "Host district description"
                    and info.iconFileDataID == 9173
                    and info.disallowLogin == true
                    and info.noRealmsAvailable == false
                    and info.overrideBgAtlas == "district-background"
                    and info.overrideBgGlowAtlas == "district-glow"
                "##,
            )
            .expect("host-supplied district fields should be projected");
        assert!(record_matches);

        let supplied_title: String = env
            .eval(
                r#"
                local list = CharacterSelectUI.VisibilityFramesContainer.CharacterList
                CharacterSelectListMixin.OnShow(list)
                return list.SuperdistrictText:GetText()
                "#,
            )
            .expect("the cached CharacterSelectList consumer should use the host display name");
        assert_eq!(supplied_title, "Supplied region");

        env.set_screen_mode(ScreenKind::Login);
        let reset_id: i32 = env
            .eval("return C_Login.GetSelectedSuperDistrictID()")
            .expect("login start should reset the selected superdistrict");
        assert_eq!(reset_id, 0);

        env.set_screen_mode(ScreenKind::Game);
        let (glue_members_absent, district_info_available): (bool, bool) = env
            .eval(
                "return C_Login.GetSelectedSuperDistrictID == nil and SelectSuperDistrict == nil, C_DistrictUtils ~= nil and C_DistrictUtils.GetSuperDistrictInfo ~= nil",
            )
            .expect("Game surface visibility should be queryable");
        assert!(glue_members_absent);
        assert_eq!(district_info_available, cfg!(feature = "client-ptr"));
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn retail_does_not_register_forever_name_reservation_global() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.set_screen_mode(ScreenKind::CharacterSelect);

    let absent: bool = env
        .eval("return IsNameReservationOnly == nil")
        .expect("Retail Glue global visibility should be queryable");

    assert!(absent);
}

#[test]
#[cfg(feature = "client-retail")]
fn retail_does_not_register_super_district_glue_apis() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.set_screen_mode(ScreenKind::CharacterSelect);
    let members_absent: bool = env
        .eval(
            "return C_Login.GetSelectedSuperDistrictID == nil and SelectSuperDistrict == nil and (C_DistrictUtils == nil or C_DistrictUtils.GetSuperDistrictInfo == nil)",
        )
        .expect("Retail superdistrict API visibility should be queryable");
    assert!(members_absent);
}

// INFERRED (R88ak 5.5.4.70631 applied to the 5.5.4.70268 cache): the selected
// Classic GlueGameLogo consumer exercises the verified getter and event facts.
#[cfg(feature = "client-mists")]
#[test]
fn mists_glue_game_logo_reads_current_mode_host_input() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    assert_mists_game_logo_starts_without_current_mode(&env);
    assert_mists_game_logo_refreshes_from_current_mode(&env);
}

#[cfg(feature = "client-mists")]
fn assert_mists_game_logo_starts_without_current_mode(env: &common::LockedEnv) {
    let errors: Vec<String> = env
        .state()
        .borrow()
        .lua_errors
        .iter()
        .filter(|error| error.contains("GetCurrentGameModeRecordID"))
        .cloned()
        .collect();
    assert!(
        errors.is_empty(),
        "GlueGameLogo consumer errors: {errors:#?}"
    );

    let (returns, getter_is_nil, logo_is_nil): (i32, bool, bool) = env
        .eval(
            r#"
            return select('#', C_GameRules.GetCurrentGameModeRecordID()),
                C_GameRules.GetCurrentGameModeRecordID() == nil,
                CharacterSelectLogo.gameModeRecordID == nil
            "#,
        )
        .expect("Mists GlueGameLogo current-mode getter should be callable");
    assert_eq!(returns, 1);
    assert!(getter_is_nil && logo_is_nil);
}

#[cfg(feature = "client-mists")]
fn assert_mists_game_logo_refreshes_from_current_mode(env: &common::LockedEnv) {
    env.exec(
        r##"
        gameModeUpdates = 0
        gameModeUpdateArgs = -1
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("GAME_MODE_DISPLAY_INFO_UPDATED")
        listener:SetScript("OnEvent", function(_, _, ...)
            gameModeUpdates = gameModeUpdates + 1
            gameModeUpdateArgs = select("#", ...)
        end)
        SetCVar("currentGameMode", "17")
        assert(select("#", C_GameRules.GetCurrentGameModeRecordID()) == 1)
        assert(C_GameRules.GetCurrentGameModeRecordID() == 17)
        assert(CharacterSelectLogo.gameModeRecordID == 17)
        assert(gameModeUpdates == 1 and gameModeUpdateArgs == 0)
        SetCVar("currentGameMode", "-1")
        assert(C_GameRules.GetCurrentGameModeRecordID() == nil)
        assert(CharacterSelectLogo.gameModeRecordID == nil)
        assert(gameModeUpdates == 2 and gameModeUpdateArgs == 0)
        "##,
    )
    .expect("Mists GlueGameLogo should refresh from the current-mode host input");
}

post_wrath_ui_fixture! {
// UNKNOWN (Mists 5.5.4.70268 UI outcome): Classic CharacterSelect calls
// GetCurrentGameModeDisplayInfo at line 2845; R88ak does not establish its host data or screen effect.
#[cfg(not(feature = "client-mists"))]
#[test]
fn character_select_screen_shows_character_select_not_login() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);

        let init_errors: Vec<String> = env
            .state()
            .borrow()
            .lua_errors
            .iter()
            .filter(|msg| msg.contains("InitializeCharacterScreenData"))
            .cloned()
            .collect();
        assert!(
            init_errors.is_empty(),
            "character select boot should not error on InitializeCharacterScreenData: {init_errors:#?}"
        );

        let character_select_visible: bool = env
            .eval("return CharacterSelect ~= nil and CharacterSelect:IsShown()")
            .expect("CharacterSelect visibility should be queryable");
        assert!(
            character_select_visible,
            "character-select screen should show CharacterSelect"
        );

        let account_login_visible: bool = env
            .eval("return AccountLogin ~= nil and AccountLogin:IsShown()")
            .expect("AccountLogin visibility should be queryable");
        assert!(
            !account_login_visible,
            "character-select screen should not fall back to AccountLogin"
        );
    }
}
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn character_select_boot_skips_core_missing_stub_errors() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        env.exec("assert(CharacterSelect, 'no glue screen')").unwrap();

        let errors = env.state().borrow().lua_errors.clone();
        let unexpected: Vec<String> = errors
            .into_iter()
            .filter(|msg| {
                msg.contains("KIOSK_ENABLED")
                    || msg.contains("ACCOUNT_DATA_INITIALIZED")
                    || msg.contains("CHARACTER_LIST_UPDATE")
                    || msg.contains("ACCOUNT_CHARACTER_LIST_RECIEVED")
                    || msg.contains("SHOULD_RECONNECT_TO_REALM_LIST")
                    || msg.contains("UPDATE_REALM_NAME_FOR_GUID")
                    || msg.contains("UPDATE_SELECTED_CHARACTER")
                    || msg.contains("CHAR_RESTORE_COMPLETE")
                    || msg.contains("RACE_FACTION_CHANGE_STARTED")
                    || msg.contains("CHARACTER_LIST_GROUP_CREATED")
                    || msg.contains("CHARACTER_LIST_RESTRICTIONS_RECEIVED")
                    || msg.contains("MAP_SCENE_CHARACTER_ON_MOUSE_ENTER")
                    || msg.contains("FORCE_RENAME_CHARACTER")
                    || msg.contains("ACCOUNT_DATA_RESTORED")
                    || msg.contains("RACE_FACTION_CHANGE_RESULT")
                    || msg.contains("CHAR_RENAME_IN_PROGRESS")
                    || msg.contains("KEY_BINDINGS_COPY_COMPLETE")
                    || msg.contains("CUSTOMIZE_CHARACTER_STARTED")
                    || msg.contains("SetWorldFrameStrata")
                    || msg.contains("GetMaxWarbandGroupCount")
                    || msg.contains("SetCharSelectModelFrame")
                    || msg.contains("SetCharSelectMapSceneFrame")
                    || msg.contains("SetInCharacterSelect")
                    || msg.contains("HasQueuedUpgrade")
                    || msg.contains("GetNumCharacters")
                    || msg.contains("CheckCharacterUndeleteCooldown")
                    || msg.contains("GetServerName")
                    || msg.contains("IsTimerunningEnabled")
                    || msg.contains("IsTrialBoostEnabled")
                    || msg.contains("GetCharacterTimerunningSeasonID")
                    || msg.contains("GetLiveRegionCharacterCopySourceRegions")
                    || msg.contains("IsTimerunningSeasonActive")
                    || msg.contains("RequestAutoRealmJoin")
                    || msg.contains("RequestChangeRealmList")
                    || msg.contains("GetQueuedUpgradeGUID")
                    || msg.contains("ClearQueuedUpgrade")
                    || msg.contains("ApplyLevelUp")
                    || msg.contains("AssignUpgradeDistribution")
                    || msg.contains("DoesGUIDHavePendingFactionChange")
                    || msg.contains("GetSelectBackgroundModel")
                    || msg.contains("GetActiveClassTrialBoostType")
                    || msg.contains("GetAutomaticBoost")
                    || msg.contains("GetAutomaticBoostCharacter")
                    || msg.contains("GetCharacterServiceDisplayDataByVASType")
                    || msg.contains("CharacterCreateType")
                    || msg.contains("GetFactionGroupByIndex")
                    || msg.contains("RequestManualUnrevoke")
                    || msg.contains("SetAutomaticBoost")
                    || msg.contains("SetAutomaticBoostCharacter")
                    || msg.contains("TrialBoostCharacter")
                    || msg.contains("GetCharacterCreateType")
                    || msg.contains("GetRaceDataByID")
                    || msg.contains("GetRaceIDFromName")
            })
            .collect();

        assert!(
            unexpected.is_empty(),
            "character-select boot should not hit the current core stub/event gaps: {unexpected:#?}"
        );
    }
}

// The Wrath manifest has no glue UI, so nothing owns this screen and ChatFrame1
// is only the bootstrap placeholder.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn character_select_hides_chat_frames() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);

        let chat_frame_visible: bool = env
            .eval("return ChatFrame1 ~= nil and ChatFrame1:IsShown()")
            .expect("ChatFrame1 visibility should be queryable");
        assert!(
            !chat_frame_visible,
            "character-select screen should not show the front-end chat frame"
        );

        let chat_dock_visible: bool = env
            .eval("return GeneralDockManager ~= nil and GeneralDockManager:IsShown()")
            .expect("GeneralDockManager visibility should be queryable");
        assert!(
            !chat_dock_visible,
            "character-select screen should not show the chat dock"
        );
    }
}

post_wrath_ui_fixture! {
#[test]
fn character_select_populates_character_roster() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);

        let num_characters: i32 = env
            .eval("return GetNumCharacters()")
            .expect("GetNumCharacters should be queryable");
        assert!(
            num_characters >= 2,
            "character-select screen should expose two default characters"
        );

        let first_guid: Option<String> = env
            .eval("return GetCharacterGUID(1)")
            .expect("GetCharacterGUID(1) should be queryable");
        assert!(
            first_guid.is_some(),
            "character-select screen should expose a guid for the first character"
        );

        let name_field = if matches!(wow_ui_sim::client_profile::ACTIVE,
            wow_ui_sim::client_profile::ClientProfile::Ptr | wow_ui_sim::client_profile::ClientProfile::WowForever) {
            "characterName"
        } else {
            "name"
        };
        let first_name: Option<String> = env
            .eval(
                &format!("local info = CharacterSelectUtil and CharacterSelectUtil.GetCharacterInfoTable(1); return info and info.{name_field} or nil"),
            )
            .expect("CharacterSelectUtil.GetCharacterInfoTable(1) should be queryable");
        assert!(
            first_name.is_some(),
            "character-select screen should expose info for the first character"
        );

        let second_guid: Option<String> = env
            .eval("return GetCharacterGUID(2)")
            .expect("GetCharacterGUID(2) should be queryable");
        assert!(
            second_guid.is_some(),
            "character-select screen should expose a guid for the second character"
        );

        let second_name: Option<String> = env
            .eval(
                &format!("local info = CharacterSelectUtil and CharacterSelectUtil.GetCharacterInfoTable(2); return info and info.{name_field} or nil"),
            )
            .expect("CharacterSelectUtil.GetCharacterInfoTable(2) should be queryable");
        assert!(
            second_name.is_some(),
            "character-select screen should expose info for the second character"
        );
    }
}
}

// VERIFIED (Mists, Era and Anniversary caches): Classic CharacterSelect uses
// CharacterSelectCharacterFrame with a ScrollBar, not the Mainline ScrollBox. Its
// CharacterSelectListUtil (Classic/CharacterSelect.lua:703-704) has only SaveCharacterOrder,
// no data provider.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
)))]
#[test]
fn character_select_builds_scrollbox_entries() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);

        let provider_count: i32 = env
            .eval(
                r#"
                if CharacterSelectListUtil and CharacterSelectListUtil.BuildCharIndexToIDMapping then
                    CharacterSelectListUtil.BuildCharIndexToIDMapping()
                end
                local complete = CharacterSelectListUtil and CharacterSelectListUtil.CreateCompleteDataProvider
                    and CharacterSelectListUtil.CreateCompleteDataProvider()
                return complete and complete.GetSize and complete:GetSize() or -1
                "#,
            )
            .expect("character list data provider should be enumerable");
        let debug_state: String = env
            .eval(
                r#"
                local completeSize = -1
                if CharacterSelectListUtil
                    and CharacterSelectListUtil.CreateCompleteDataProvider
                    and CharacterSelectCharacterFrame
                then
                    local complete = CharacterSelectListUtil.CreateCompleteDataProvider()
                    completeSize = complete and complete.GetSize and complete:GetSize() or -1
                end
                local providerSize = completeSize
                local numCharacters = GetNumCharacters and GetNumCharacters(true) or -1
                local mappedFirst = CharacterSelectListUtil and CharacterSelectListUtil.GetCharIDFromIndex
                    and CharacterSelectListUtil.GetCharIDFromIndex(1) or -1
                local frameShown = CharacterSelectFrame and CharacterSelectFrame.IsShown and CharacterSelectFrame:IsShown() or false
                local selectedIndex = CharacterSelect and CharacterSelect.selectedIndex or -1
                local charSelectUIType = type(CharacterSelectUI)
                local visibilityType = type(VisibilityFramesContainer)
                local parentVisibilityType = CharacterSelectUI and type(CharacterSelectUI.VisibilityFramesContainer) or "nil"
                local characterListType = type(CharacterSelectCharacterFrame)
                local parentCharacterListType = CharacterSelectUI and CharacterSelectUI.VisibilityFramesContainer
                    and type(CharacterSelectUI.VisibilityFramesContainer.CharacterList) or "nil"
                return string.format(
                    "frameShown=%s selectedIndex=%d providerSize=%d completeSize=%d numCharacters=%d mappedFirst=%d CharacterSelectUI=%s VisibilityFramesContainer=%s ParentVisibility=%s CharacterSelectCharacterFrame=%s ParentCharacterList=%s",
                    tostring(frameShown),
                    selectedIndex,
                    providerSize,
                    completeSize,
                    numCharacters,
                    mappedFirst,
                    charSelectUIType,
                    visibilityType,
                    parentVisibilityType,
                    characterListType,
                    parentCharacterListType
                )
                "#,
            )
            .expect("character list debug state should be queryable");
        assert!(
            provider_count > 0,
            "character-select screen should populate the character list; {debug_state}"
        );
    }
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn character_select_configuration_warnings_returns_a_table() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        env.exec("assert(CharacterSelect, 'no glue screen')").unwrap();

        let warnings_type: String = env
            .eval("return type(C_ConfigurationWarnings.GetConfigurationWarnings(false))")
            .expect("configuration warnings should be queryable");
        assert_eq!(
            warnings_type, "table",
            "configuration warnings API should return a table even when there are no warnings"
        );
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_select_configuration_warning_popups_track_seen_records() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        exercise_configuration_warning_popups(&env);
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn exercise_configuration_warning_popups(env: &common::LockedEnv) {
    env.exec(
        r#"
        -- A queued dialog waits while the narrator question of the first login is open.
        StaticPopup_Hide("SCREEN_NARRATOR_CHOICE")
        A_Admin.SetConfigurationWarnings({
            { warning = 3, text = "Graphics driver is blocked" },
            { warning = 4, text = "Graphics driver is out of date" },
        })
        CheckSystemRequirements(false)
        StaticPopup_CheckQueuedDialogs()
        local first = StaticPopup_FindVisible("CONFIGURATION_WARNING")
        assert(first and first:IsShown(), "first configuration warning should show")
        assert(first:GetHtmlText() == "Graphics driver is blocked", "first popup text")
        assert(first.data.configurationWarning == 3, "first popup warning ID")
        first:GetButton1():Click()
        StaticPopup_CheckQueuedDialogs()
        local second = StaticPopup_FindVisible("CONFIGURATION_WARNING")
        assert(second and second:IsShown(), "second configuration warning should show")
        assert(second:GetHtmlText() == "Graphics driver is out of date", "second popup text")
        assert(second.data.configurationWarning == 4, "second popup warning ID")
        second:GetButton1():Click()
        StaticPopup_CheckQueuedDialogs()
        CheckSystemRequirements(false)
        StaticPopup_CheckQueuedDialogs()
        assert(StaticPopup_FindVisible("CONFIGURATION_WARNING") == nil, "seen warnings must not be queued again")
        CharacterSelect_CheckDialogStates()
        assert(CharacterSelectUI.VisibilityFramesContainer.ConfigurationWarnings:IsShown(), "seen warnings remain visible in the character-select container")
        "#,
    )
    .expect("original warning popup consumers should preserve and consume warning state");
}

character_select_tooltip_fixture! {
#[test]
fn character_select_tooltip_tolerates_missing_spec_id() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);

        let tooltip_result: bool = env
            .eval(
                r#"
                local info = CharacterSelectUtil and CharacterSelectUtil.GetCharacterInfoTable(1)
                assert(info, "character info should exist")
                info.specID = nil
                return CharacterSelectUtil.SetTooltipForCharacterInfo(info, 1)
                "#,
            )
            .expect("character tooltip should tolerate a missing specID");

        assert!(
            tooltip_result,
            "character tooltip should still render when specID is missing"
        );

        let errors = env.state().borrow().lua_errors.clone();
        let unexpected: Vec<String> = errors
            .into_iter()
            .filter(|msg| msg.contains("GetSpecializationInfoForSpecID"))
            .collect();

        assert!(
            unexpected.is_empty(),
            "missing specID should not trigger specialization lookup Lua errors: {unexpected:#?}"
        );
    }
}
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_character_tooltip_projects_two_supplied_character_names() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for name in ["Aldren", "Mirelle"] {
        env.state()
            .borrow_mut()
            .bnet_friends
            .iter_mut()
            .flat_map(|friend| friend.game_accounts.iter_mut())
            .find(|account| account.client_program == "WoW")
            .expect("supplied character account")
            .character_name = name.into();
        env.exec(&format!(
            r#"
            local info = CharacterSelectUtil.GetCharacterInfoTable(1)
            assert(info and info.characterName == {name:?})
            assert(info.fullName == {name:?})
            info.specID = nil
            GlueTooltip:ClearLines()
            assert(CharacterSelectUtil.SetTooltipForCharacterInfo(info, 1))
            assert(GlueTooltip:GetLeftLine(1):GetText() == {name:?})
            "#,
        ))
        .expect("original Camelot tooltip uses supplied character display name");
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_character_tooltip_composes_supplied_surname_and_separator() {
    use wow_ui_sim::lua_api::state::CharacterNameSeparator;
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for (surname, separator, expected) in [
        ("Dawn", CharacterNameSeparator::Space, "Aldren Dawn"),
        ("Vale", CharacterNameSeparator::Hyphen, "Aldren-Vale"),
        ("", CharacterNameSeparator::Space, "Aldren"),
    ] {
        {
            let state = env.state();
            let mut sim = state.borrow_mut();
            let account = sim
                .bnet_friends
                .iter_mut()
                .flat_map(|friend| friend.game_accounts.iter_mut())
                .find(|account| account.client_program == "WoW")
                .unwrap();
            account.character_name = "Aldren".into();
            account.surname = surname.into();
            account.name_separator = separator;
        }
        env.exec(&format!(
            r#"
            local info = CharacterSelectUtil.GetCharacterInfoTable(1)
            assert(info.characterName == 'Aldren' and info.surname == {surname:?})
            assert(info.fullName == {expected:?})
            GlueTooltip:ClearLines()
            assert(CharacterSelectUtil.SetTooltipForCharacterInfo(info, 1))
            assert(GlueTooltip:GetLeftLine(1):GetText() == {expected:?})
        "#
        ))
        .expect("original Camelot tooltip uses composed name and surname");
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_basic_character_info_requires_guid_and_unknown_returns_no_values() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for call in ["GetBasicCharacterInfo()", "GetBasicCharacterInfo(nil)"] {
        let error = env.exec(call).expect_err("required GUID").to_string();
        assert!(
            error.contains("Usage: local basicInfo = GetBasicCharacterInfo(guid)"),
            "{error}"
        );
    }
    let arity: i32 = env
        .eval("return select('#', GetBasicCharacterInfo('Player-unknown'))")
        .unwrap();
    assert_eq!(arity, 0);
}

post_wrath_ui_fixture! {
#[test]
fn character_select_can_transition_to_character_create_without_lua_errors() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);

        env.exec(r#"GlueParent_SetScreen("charcreate")"#)
            .expect("character-create screen transition should execute");
        run_extra_update_ticks(&env, 3);

        let errors = env.state().borrow().lua_errors.clone();
        let unexpected: Vec<String> = errors
            .into_iter()
            .filter(|msg| msg.contains("Blizzard_CharacterCreate"))
            .collect();

        assert!(
            unexpected.is_empty(),
            "character-create screen transition should not hit CharacterCreate Lua errors: {unexpected:#?}"
        );

        let character_create_visible: bool = env
            .eval("return CharacterCreateFrame ~= nil and CharacterCreateFrame:IsShown()")
            .expect("CharacterCreateFrame visibility should be queryable");
        assert!(
            character_create_visible,
            "character-select screen should be able to show CharacterCreateFrame"
        );
    }
}
}

const RETAIL_CHARACTER_CREATE_PRESERVATION_LUA: &str = r#"
local source = "Blizzard_CharacterCreate/"
assert(debug.getinfo(CharacterCreateMixin.OnLoad, "S").source:find(source, 1, true), "OnLoad source")
assert(debug.getinfo(CharacterCreateMixin.UpdateForwardButton, "S").source:find(source, 1, true), "forward source")
assert(debug.getinfo(CharacterCreateRaceAndClassMixin.SetCharacterRace, "S").source:find(source, 1, true), "race source")
local frame = CharacterCreateFrame
local race = frame.RaceAndClassFrame
local overlayKeys = { "TopBackgroundOverlay", "LeftBackgroundOverlay", "RightBackgroundOverlay", "BottomBackgroundOverlay" }
assert(#frame.BGTex == #overlayKeys, "XML BGTex array count: " .. tostring(#frame.BGTex))
for index, key in ipairs(overlayKeys) do
    local overlay = frame[key]
    assert(overlay ~= nil, "missing XML overlay " .. key)
    assert(rawequal(frame.BGTex[index], overlay), "BGTex order/identity at " .. index)
    assert(overlay:GetObjectType() == "Texture", "XML BGTex element type at " .. index)
    for previous = 1, index - 1 do
        assert(not rawequal(frame.BGTex[index], frame.BGTex[previous]), "duplicate BGTex member at " .. index)
    end
end
local function assertOverlayAlpha(expected, state)
    for index = 1, #overlayKeys do
        -- Texture alpha is stored as one byte (docs/specs/texture-scalar-alpha.md).
        assert(math.abs(frame.BGTex[index]:GetAlpha() - expected) <= 0.5 / 255 + 1e-6, state .. " overlay alpha at " .. index)
    end
end
race:SetCharacterClass(1)
race:SetCharacterRace(1)
assert(race.selectedRaceData.fileName == "Human", "selected Human record")
assert(race.selectedFaction == "Alliance", "Human must select Alliance")
race:SetCharacterRace(2)
assert(race.selectedRaceData.fileName == "Orc", "selected Orc record")
assert(race.selectedFaction == "Horde", "Orc must select Horde")
race:SetCharacterRace(24)
assert(race.selectedRaceData.fileName == "Pandaren", "selected Pandaren record")
assertOverlayAlpha(0.75, "Pandaren")
race:SetCharacterRace(2)
assertOverlayAlpha(0.6, "Horde Orc")
race:SetCharacterClass(12)
assert(race.selectedClassData.fileName == "DEMONHUNTER", "selected Demon Hunter record")
assertOverlayAlpha(0.7, "Demon Hunter")
race:SetCharacterClass(6)
assert(race.selectedClassData.fileName == "DEATHKNIGHT", "selected Death Knight record")
assertOverlayAlpha(0.8, "Death Knight")
local backSuffix = "  " .. BACK
local backText = frame.BackButton:GetText()
assert(backText:sub(-#backSuffix) == backSuffix, "Back must retain the original BACK string")
assert(backText:find("common-icon-backarrow", 1, true), "Back must use the original back arrow")
local classRaceMode = frame.currentMode
assert(classRaceMode == 1, "original OnLoad must select class/race mode")
local classRaceForward = frame.ForwardButton:GetText()
assert(classRaceForward:sub(1, #CUSTOMIZE) == CUSTOMIZE, "class/race mode must use original CUSTOMIZE string")
assert(classRaceForward:find("common-icon-forwardarrow", 1, true), "class/race mode must use the original forward arrow")
-- CharacterCreate.lua defines class/race as 1 and customization as 2; exercise the original label updater without its camera transition.
local customizeMode = classRaceMode + 1
assert(customizeMode == 2, "source-defined mode order")
frame.currentMode = customizeMode
frame:UpdateForwardButton()
local customizeForward = frame.ForwardButton:GetText()
local customizeLabel = frame.ZoneChoiceFrame:ShouldShow() and NEXT or FINISH
assert(customizeForward:sub(1, #customizeLabel) == customizeLabel, "customization mode must use its original forward string")
assert(customizeLabel ~= CUSTOMIZE and customizeForward ~= classRaceForward, "forward label must change with the original mode")
local customizeBack = frame.BackButton:GetText()
assert(customizeBack:sub(-#backSuffix) == backSuffix, "Back label remains the original BACK string")
assert(customizeBack:find("common-icon-backarrow", 1, true), "customization mode must retain the original back arrow")
frame.currentMode = classRaceMode
frame:UpdateForwardButton()
assert(frame.currentMode == classRaceMode, "restore original class/race mode input")
assert(frame.ForwardButton:GetText():sub(1, #CUSTOMIZE) == CUSTOMIZE, "class/race forward string must be restored")
"#;

#[test]
#[cfg(feature = "client-retail")]
fn retail_character_create_transition_preserves_original_surfaces() {
    test_timeout! {
        let ui = blizzard_ui_dir();
        let addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::CharacterSelect);
        let toc_path = addons.iter().find(|(name, _)| name == "Blizzard_CharacterCreate")
            .map(|(_, path)| path).expect("Glue should select CharacterCreate");
        let toc = wow_ui_sim::toc::TocFile::from_file(toc_path).expect("Glue TOC should parse");
        assert!(toc.allows_screen(ScreenKind::CharacterSelect));
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        env.exec("GlueParent_SetScreen('charcreate')").expect("original screen transition should run");
        run_extra_update_ticks(&env, 3);
        env.exec(RETAIL_CHARACTER_CREATE_PRESERVATION_LUA).expect("original consumer state should be preserved");
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_creation_interaction_records_native_byte_without_arguments() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    for arguments in ["", "nil", "false, {}, 17, 'unused'"] {
        env.state()
            .borrow_mut()
            .character_creation
            .interaction_state = 9;
        let count: i32 = env
            .eval(&format!(
                "return select('#', C_CharacterCreation.OnPlayerInteraction({arguments}))"
            ))
            .unwrap();
        assert_eq!(count, 0, "R78 Q8: no arguments read and zero returns");
        assert_eq!(env.state().borrow().character_creation.interaction_state, 1);
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_creation_visual_kits_clear_without_a_model() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    for arguments in ["", "nil", "false, {}, 17, 'unused'"] {
        {
            let mut sim = env.state().borrow_mut();
            sim.character_creation.visual_kit_active = true;
            sim.character_creation.visual_kit_value = u64::MAX;
        }
        let count: i32 = env
            .eval(&format!(
                "return select('#', C_CharacterCreation.StopAllSpellVisualKitsOnCharacter({arguments}))"
            ))
            .unwrap();
        assert_eq!(count, 0);
        let sim = env.state().borrow();
        assert!(!sim.character_creation.visual_kit_active);
        assert_eq!(sim.character_creation.visual_kit_value, 0);
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn character_creation_hidden_state_validates_and_has_no_model_effect() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    {
        let mut sim = env.state().borrow_mut();
        sim.events.drain();
        sim.character_creation.interaction_state = 23;
        sim.character_creation.visual_kit_active = true;
        sim.character_creation.visual_kit_value = 55;
    }
    env.exec(r#"
        __hiddenStateEvents = 0
        local listener = CreateFrame("Frame")
        listener:RegisterAllEvents()
        listener:SetScript("OnEvent", function() __hiddenStateEvents = __hiddenStateEvents + 1 end)
        local api = C_CharacterCreation.SetPlayerModelHiddenState
        for _, invoke in ipairs({ function() api() end, function() api(nil) end }) do
            local ok, err = pcall(invoke)
            assert(not ok)
            assert(string.find(err, "Usage: C_CharacterCreation.SetPlayerModelHiddenState(hiddenState)", 1, true))
        end
        for _, value in ipairs({false, true, 1, 0, "", {}, function() end}) do
            assert(select('#', api(value)) == 0)
        end
        assert(__hiddenStateEvents == 0)
    "#).unwrap();
    let sim = env.state().borrow();
    assert!(sim.events.is_empty());
    assert!(sim.character_creation.last_call.is_none());
    assert_eq!(sim.character_creation.interaction_state, 23);
    assert!(sim.character_creation.visual_kit_active);
    assert_eq!(sim.character_creation.visual_kit_value, 55);
}

#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn submit_real_character_creation(env: &WowLuaEnv) {
    let errors_before = env.state().borrow().lua_errors.len();
    // Drive the same screen transition as the existing Glue tests, then the
    // real edit box and inherited button script. Do not patch the mixin or
    // invoke CreateCharacter directly. No server outcome is supplied here.
    let submission = env.exec(
        r#"
        local original = C_CharacterCreation.CreateCharacter
        assert(type(original) == "function")
        __creationSubmitCalls = {}
        C_CharacterCreation.CreateCharacter = function(...)
            __creationSubmitCalls[#__creationSubmitCalls + 1] = { n = select('#', ...), ... }
            return original(...)
        end
        GlueParent_SetScreen("charcreate")
        assert(CharacterCreateFrame:IsShown())
        local button = CharacterCreateFrame.ForwardButton
        local click = button:GetScript("OnClick")
        assert(type(click) == "function", "real ForwardButton must have OnClick")
        assert(button:IsEnabled(), "initial customization navigation must be enabled")
        click(button, "LeftButton")
        CharacterCreateFrame.NameChoiceFrame.EditBox:SetText("Newhero")
        assert(CharacterCreateFrame.NameChoiceFrame.EditBox:GetText() == "Newhero")
    "#,
    );
    // The name reaches the button in OnTextChanged, which the next frame update sends.
    let submission = submission.and_then(|_| {
        env.fire_on_update(0.016)?;
        env.exec(
            r#"
        local button = CharacterCreateFrame.ForwardButton
        local click = button:GetScript("OnClick")
        for step = 1, 3 do
            if CharacterCreateFrame.creatingCharacter then break end
            assert(button:IsEnabled(), "real Create navigation must be enabled")
            click(button, "LeftButton")
        end
        assert(CharacterCreateFrame.creatingCharacter == true,
            "the real Create button must reach the submission consumer")
    "#,
        )
    });
    let first_error = env.state().borrow().lua_errors[errors_before..]
        .first()
        .map(|error| error.lines().next().unwrap_or_default().to_owned());
    if let Some(first_error) = first_error {
        panic!("the real creation controls must raise no Lua error: {first_error}");
    }
    submission.expect("real character creation controls should submit");
    let observed: (i32, i32, String) = env
        .eval(
            r#"
        local args = __creationSubmitCalls[1]
        assert(args, "the pass-through spy must observe the real native call")
        return #__creationSubmitCalls, args.n, args[1]
    "#,
        )
        .unwrap();
    assert_eq!(observed.0, 1);
    assert_eq!(
        observed.1,
        if cfg!(feature = "client-wowforever") {
            4
        } else {
            3
        }
    );
    assert_eq!(observed.2, "Newhero");
    env.exec(if cfg!(feature = "client-wowforever") {
        r#"
            local args = __creationSubmitCalls[1]
            assert(args[2] == CharacterCreateFrame:GetSelectedSurname())
            assert(args[3] == CharacterCreateFrame.ZoneChoiceFrame.useNPE)
            assert(args[4] == CharacterCreateFrame.RaceAndClassFrame:GetCreateCharacterFaction())
        "#
    } else {
        r#"
            local args = __creationSubmitCalls[1]
            assert(args[2] == CharacterCreateFrame.ZoneChoiceFrame.useNPE)
            assert(args[3] == CharacterCreateFrame.RaceAndClassFrame:GetCreateCharacterFaction())
        "#
    })
    .unwrap();
    let sim = env.state().borrow();
    let call = sim
        .character_creation
        .last_call
        .as_ref()
        .expect("host-only call record must observe the real submission");
    assert_eq!(call.name, b"Newhero");
    assert_eq!(call.surname.is_some(), cfg!(feature = "client-wowforever"));
    assert!(
        sim.lua_errors[errors_before..].is_empty(),
        "new submit Lua errors: {:?}",
        &sim.lua_errors[errors_before..]
    );
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_creation_submit_argument_contract_and_usage() {
    use wow_ui_sim::c_api::c_character_creation_submit::FactionArgument;
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    let forever = cfg!(feature = "client-wowforever");
    let usage = if forever {
        "Usage: C_CharacterCreation.CreateCharacter(name, surname, useNPE [, raceFaction])"
    } else {
        "Usage: C_CharacterCreation.CreateCharacter(name, useNPE [, raceFaction])"
    };
    for bad in ["nil", "false", "{}", "function() end"] {
        let args = if forever {
            format!("{bad}, 'Surname', false")
        } else {
            format!("{bad}, false")
        };
        assert_creation_usage(&env, &args, usage);
        if forever {
            assert_creation_usage(&env, &format!("'Name', {bad}, false"), usage);
        }
    }
    for bad in ["false", "{}", "function() end"] {
        let args = if forever {
            format!("'Name', 'Surname', false, {bad}")
        } else {
            format!("'Name', false, {bad}")
        };
        assert_creation_usage(&env, &args, usage);
    }
    for suffix in ["", ", nil"] {
        let arguments = if forever {
            format!("'Name', 'Surname'{suffix}")
        } else {
            format!("'Name'{suffix}")
        };
        assert_creation_usage(&env, &arguments, usage);
    }
    for (truthy, expected) in [("false", false), ("0", true), ("''", true), ("{}", true)] {
        let args = if forever {
            format!("123, 456, {truthy}, 7, 'extra'")
        } else {
            format!("123, {truthy}, 7, 'extra'")
        };
        env.exec(&format!("C_CharacterCreation.CreateCharacter({args})"))
            .unwrap();
        let call = env
            .state()
            .borrow()
            .character_creation
            .last_call
            .clone()
            .unwrap();
        assert_eq!(call.name, b"123");
        assert_eq!(call.surname, forever.then(|| b"456".to_vec()));
        assert_eq!(call.use_npe, expected);
        assert_eq!(call.race_faction, Some(FactionArgument::Number(7.0)));
    }
    for faction in ["", ", nil", ", 'Alliance'"] {
        let args = if forever {
            format!("'Name', '', false{faction}")
        } else {
            format!("'Name', false{faction}")
        };
        env.exec(&format!("C_CharacterCreation.CreateCharacter({args})"))
            .unwrap();
        let call = env
            .state()
            .borrow()
            .character_creation
            .last_call
            .clone()
            .unwrap();
        let expected =
            (faction == ", 'Alliance'").then(|| FactionArgument::String(b"Alliance".to_vec()));
        assert_eq!(call.race_faction, expected);
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_creation_usage(env: &WowLuaEnv, arguments: &str, usage: &str) {
    let error = env
        .exec(&format!("C_CharacterCreation.CreateCharacter({arguments})"))
        .expect_err("wrong argument type must raise Usage");
    assert!(error.to_string().contains(usage), "{error}");
}

// The step Customize sends the camera zoom of the selected DB2 category to
// `SetCameraZoomLevel`, which rejects nil.
#[test]
#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn character_creation_submit_real_controls_wait_for_host_result() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let original_name: String = env.eval("return UnitName('player')").unwrap();
        let original_count: i32 = env.eval("return GetNumCharacters()").unwrap();

        submit_real_character_creation(&env);
        run_extra_update_ticks(&env, 3);
        let pending_ui: (String, bool, String) = env.eval(r#"
            return GlueParent.currentScreen, CharacterCreateFrame:IsShown(),
                CharacterCreateFrame.NameChoiceFrame.EditBox:GetText()
        "#).unwrap();
        assert_eq!(pending_ui, ("charcreate".to_string(), true, "Newhero".to_string()),
            "without a host result the real UI must remain on the submitted creation screen");

        // lt-a912 requires server outcomes to be host-supplied, never invented.
        // The old workaround instead renames the existing player immediately.
        let current_name: String = env.eval("return UnitName('player')").unwrap();
        assert_eq!(current_name, original_name,
            "submission must not rename the existing player while awaiting a host result");
        let current_count: i32 = env.eval("return GetNumCharacters()").unwrap();
        assert_eq!(current_count, original_count,
            "submission without a host result must not manufacture a roster entry");
    }
}

#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn enter_character_create_for_starting_zone_test(env: &WowLuaEnv) -> usize {
    use wow_ui_sim::c_api::c_character_creation_customizations::Category;

    // This host fixture is not native customization data; its explicit zoom
    // lets the original Forward path reach the starting-zone consumer.
    env.state().borrow_mut().character_customizations = Some(vec![Category::new(0)]);
    env.exec(
        r#"
        GlueParent_SetScreen("charcreate")
        assert(CharacterCreateFrame:IsShown())
    "#,
    )
    .expect("the original CharacterCreate screen should open");
    env.state().borrow().lua_errors.len()
}

#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn click_character_create_forward(env: &WowLuaEnv) {
    env.exec(
        r#"
        local button = CharacterCreateFrame.ForwardButton
        local click = button:GetScript("OnClick")
        assert(type(click) == "function" and button:IsEnabled())
        click(button, "LeftButton")
    "#,
    )
    .expect("the real Forward button should run");
}

#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn assert_no_new_character_create_lua_errors(env: &WowLuaEnv, errors_before: usize) {
    let errors = env.state().borrow().lua_errors[errors_before..].to_vec();
    assert!(
        errors.is_empty(),
        "unexpected character-create Lua errors: {errors:#?}"
    );
}

/// The stock Customize step with the client catalog. Face 20 permits the Death Knight skins.
#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn open_customize_step_as(class: i64) -> common::LockedEnv {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    let errors_before = enter_character_create_for_starting_zone_test(&env);
    {
        let mut sim = env.state().borrow_mut();
        sim.character_customizations = None;
        let face = std::collections::BTreeMap::from([(10, 20)]);
        sim.customization_selections.insert((1, 0), face);
    }
    env.exec(&format!(
        r#"
        CharacterCreateFrame.RaceAndClassFrame:SetCharacterRace(1)
        CharacterCreateFrame.RaceAndClassFrame:SetCharacterSex(0)
        CharacterCreateFrame.RaceAndClassFrame:SetCharacterClass({class})
        assert(C_CharacterCreation.GetSelectedClass().classID == {class})
        "#
    ))
    .unwrap();
    click_character_create_forward(&env);
    assert_no_new_character_create_lua_errors(&env, errors_before);
    env.exec(
        r#"
        assert(CharCustomizeFrame:IsShown() and not CharCustomizeFrame:HasMissingOptions())
        OfferedChoices = {}
        for _, category in ipairs(CharCustomizeFrame:GetCategories()) do
            for _, option in ipairs(category.options) do
                for _, choice in ipairs(option.choices) do OfferedChoices[choice.id] = true end
            end
        end
        assert(OfferedChoices[1], "the first skin color is for all classes")
        "#,
    )
    .unwrap();
    env
}

#[test]
#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn customize_step_of_a_warrior_has_no_death_knight_choices() {
    test_timeout! {
        let env = open_customize_step_as(1);
        env.exec("assert(OfferedChoices[4134] and not OfferedChoices[4534] and not OfferedChoices[13])")
            .unwrap();
    }
}

// Forever has no Death Knight.
#[test]
#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
fn customize_step_of_a_death_knight_has_the_death_knight_skins() {
    test_timeout! {
        let env = open_customize_step_as(6);
        env.exec("assert(OfferedChoices[13] and not OfferedChoices[4134])").unwrap();
    }
}

#[test]
#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn customize_step_buttons_change_the_look_and_the_zoom() {
    test_timeout! {
        let env = open_customize_step_as(1);
        let errors_before = env.state().borrow().lua_errors.len();
        env.exec(r#"
            function FaceOption()
                for option in CharCustomizeFrame.dropdownPool:EnumerateActive() do
                    if option.optionData.id == 10 then return option end
                end
            end
            function Face()
                local data = FaceOption().optionData
                return data.choices[data.currentChoiceIndex].id
            end
            assert(Face() == 20)
            FaceOption().IncrementButton:Click()
        "#).unwrap();
        env.process_timers().unwrap();
        env.exec(r#"
            assert(Face() == 21, Face())
            local faces, count = {}, 0
            for _ = 1, 30 do
                CharCustomizeFrame.RandomizeAppearanceButton:Click()
                if not faces[Face()] then faces[Face()] = true; count = count + 1 end
            end
            assert(count > 1, "30 clicks gave one face")

            C_CharacterCreation.SetCameraZoomLevel(50)
            local buttons = CharCustomizeFrame.SmallButtons
            buttons.ZoomOutButton:DoClickAction()
            assert(CharacterCreateFrame:GetCurrentCameraZoom() == 30)
            buttons.ZoomInButton:DoClickAction()
            assert(CharacterCreateFrame:GetCurrentCameraZoom() == 50)

            CharacterCreateFrame.BackButton:Click()
            assert(CharacterCreateFrame.RaceAndClassFrame:IsShown())
            assert(not CharCustomizeFrame:IsShown())
        "#).unwrap();
        assert_no_new_character_create_lua_errors(&env, errors_before);
    }
}

#[test]
#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn random_name_button_fills_the_name_box_after_the_event() {
    test_timeout! {
        let env = open_customize_step_as(1);
        let errors_before = env.state().borrow().lua_errors.len();
        env.exec(r#"
            local choice = CharacterCreateFrame.NameChoiceFrame
            choice.RandomNameButton:Click()
            assert(choice.EditBox:GetText() == "...", choice.EditBox:GetText())
            assert(choice.RandomNameButton.pendingRequest == true)
        "#).unwrap();
        env.process_timers().unwrap();
        env.exec(r#"
            local choice = CharacterCreateFrame.NameChoiceFrame
            local name = choice.EditBox:GetText()
            assert(#name >= 4 and name ~= "...", name)
            assert(choice.RandomNameButton.pendingRequest == false)
        "#).unwrap();
        assert_no_new_character_create_lua_errors(&env, errors_before);
    }
}

/// The intro event runs the stock class animation of each class.
#[test]
#[cfg(all(
    feature = "optional-tests",
    any(feature = "client-retail", feature = "client-wowforever")
))]
fn each_class_plays_its_intro_without_an_error() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let errors_before = enter_character_create_for_starting_zone_test(&env);
        env.exec(r#"
            A_Admin.SetManualClock(GetTime())
            A_Admin.AdvanceTime(0.1)
            local frame = CharacterCreateFrame.RaceAndClassFrame
            local classes = C_CharacterCreation.GetAvailableClasses()
            assert(#classes > 1)
            for _, class in ipairs(classes) do
                frame:SetCharacterClass(class.classID)
                A_Admin.AdvanceTime(0.1)
                local data = frame.selectedClassData
                assert(frame.currentSpellVisualKitID == data.spellVisualKitID, class.name)
                assert(frame.currentGroundSpellVisualKitID == data.groundSpellVisualKitID, class.name)
            end
        "#).unwrap();
        assert_no_new_character_create_lua_errors(&env, errors_before);
    }
}

/// The class animation of a Night Elf druid creates the cat model.
#[test]
#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
fn retail_druid_animation_creates_and_destroys_its_auxiliary_model() {
    use wow_ui_sim::c_api::c_character_creation_submit::AuxSlot;

    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let errors_before = enter_character_create_for_starting_zone_test(&env);
        let used = || {
            let sim = env.state().borrow();
            let slots = sim.character_creation.aux_models.iter();
            slots.filter(|slot| **slot == AuxSlot::Used).count()
        };
        env.exec(r#"
            A_Admin.SetManualClock(GetTime())
            local frame = CharacterCreateFrame.RaceAndClassFrame
            frame:SetCharacterRace(4)
            frame:SetCharacterClass(11)
            frame:SetCharacterSex(1)
            assert(frame.selectedRaceData.fileName == "NightElf")
            -- The intro event starts the wait of the stock screen (3 seconds).
            A_Admin.AdvanceTime(0.1)
            assert(next(frame.createdModelIndices) == nil)
            A_Admin.AdvanceTime(4)
            assert(type(frame.createdModelIndices[29405]) == "number")
        "#).unwrap();
        assert!(used() >= 1);
        click_character_create_forward(&env);
        env.exec(r#"
            A_Admin.AdvanceTime(0.1)
            assert(next(CharacterCreateFrame.RaceAndClassFrame.createdModelIndices) == nil)
        "#).unwrap();
        assert_eq!(used(), 0);
        assert_no_new_character_create_lua_errors(&env, errors_before);
    }
}

#[test]
#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
fn retail_character_creation_default_starting_zone_reaches_customize_screen() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let errors_before = enter_character_create_for_starting_zone_test(&env);
        click_character_create_forward(&env);
        assert_no_new_character_create_lua_errors(&env, errors_before);

        let next_step: (bool, bool, bool) = env.eval(r#"
            local zone = CharacterCreateFrame.ZoneChoiceFrame
            return CharCustomizeFrame:IsShown(), zone.useNPE, zone:ShouldShow()
        "#).unwrap();
        assert_eq!(next_step, (true, false, false));
        env.exec(r##"
            local function pack(...) return { n = select("#", ...), ... } end
            local choices = pack(C_CharacterCreation.GetStartingZoneChoices())
            assert(choices.n == 2)
            local first, second = choices[1], choices[2]
            assert(type(first) == "table" and second == nil)
            assert(first.zoneName == "" and first.zoneImageAtlas == nil)
            assert(first.isNPE == false)
        "##).unwrap();
    }
}

#[test]
#[cfg(all(feature = "optional-tests", feature = "client-wowforever"))]
fn forever_character_creation_default_starting_zone_reaches_customize_screen() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let errors_before = enter_character_create_for_starting_zone_test(&env);
        click_character_create_forward(&env);
        assert_no_new_character_create_lua_errors(&env, errors_before);

        let next_step: (bool, bool, bool) = env.eval(r#"
            local zone = CharacterCreateFrame.ZoneChoiceFrame
            return CharCustomizeFrame:IsShown(), zone.useNPE, zone:ShouldShow()
        "#).unwrap();
        assert_eq!(next_step, (true, false, false));
        let (self_found_allowed, return_count): (bool, i64) = env
            .eval(r##"
                local function pack(...) return { n = select("#", ...), ... } end
                local result = pack(C_GameRules.IsSelfFoundAllowed())
                return result[1], result.n
            "##)
            .unwrap();
        assert_eq!((self_found_allowed, return_count), (false, 1));
        env.exec(r##"
            local function pack(...) return { n = select("#", ...), ... } end
            local choices = pack(C_CharacterCreation.GetStartingZoneChoices())
            assert(choices.n == 2)
            local first, second = choices[1], choices[2]
            assert(type(first) == "table" and second == nil)
            assert(first.zoneName == "" and first.zoneImageAtlas == nil)
            assert(first.isNPE == false)
        "##).unwrap();
    }
}

#[test]
#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
fn retail_character_creation_two_starting_zone_choices_reach_forward_consumer() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let errors_before = enter_character_create_for_starting_zone_test(&env);
        env.state().borrow_mut().character_create_starting_zone_choices = StartingZoneChoicesInput {
            normal_choice: Some(StartingZoneChoiceInput {
                zone_name: "Fixture Zone".to_string(),
                zone_image_atlas: Some("charactercreate-startingzone-exilesreach".to_string()),
            }),
            restricted_to_npe: None,
        };

        click_character_create_forward(&env);
        assert_no_new_character_create_lua_errors(&env, errors_before);
        env.exec(r##"
            local function pack(...) return { n = select("#", ...), ... } end
            local choices = pack(C_CharacterCreation.GetStartingZoneChoices())
            assert(choices.n == 2)
            local first, second = choices[1], choices[2]
            assert(type(first) == "table" and type(second) == "table")
            assert(first.zoneName == "Fixture Zone")
            assert(first.zoneImageAtlas == "charactercreate-startingzone-exilesreach")
            assert(first.isNPE == false)
            assert(second.zoneName == "" and second.zoneImageAtlas == nil)
            assert(second.isNPE == true)
            local zone = CharacterCreateFrame.ZoneChoiceFrame
            assert(zone:ShouldShow() and zone.useNPE == true)
            assert(zone.NormalStartingZone.ZoneNameButton.Label:GetText() == "Fixture Zone")
        "##).unwrap();
    }
}

#[test]
#[cfg(all(feature = "optional-tests", feature = "client-retail"))]
fn retail_character_creation_npe_restriction_skips_zone_choice() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let errors_before = enter_character_create_for_starting_zone_test(&env);
        env.state().borrow_mut().character_create_starting_zone_choices = StartingZoneChoicesInput {
            normal_choice: Some(StartingZoneChoiceInput {
                zone_name: "Restricted Fixture Zone".to_string(),
                zone_image_atlas: Some("charactercreate-startingzone-exilesreach".to_string()),
            }),
            restricted_to_npe: Some(true),
        };

        click_character_create_forward(&env);
        assert_no_new_character_create_lua_errors(&env, errors_before);
        env.exec(r##"
            local function pack(...) return { n = select("#", ...), ... } end
            local choices = pack(C_CharacterCreation.GetStartingZoneChoices())
            assert(choices.n == 2)
            local first, second = choices[1], choices[2]
            assert(type(first) == "table" and second == nil)
            assert(first.zoneName == "" and first.zoneImageAtlas == nil)
            assert(first.isNPE == true)
            local zone = CharacterCreateFrame.ZoneChoiceFrame
            assert(zone.useNPE == true and not zone:ShouldShow())
        "##).unwrap();
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn record_creation_results(env: &WowLuaEnv) {
    env.exec(
        r#"
        __creationResults = {}
        local listener = CreateFrame("Frame")
        listener:RegisterEvent("CHARACTER_CREATION_RESULT")
        listener:SetScript("OnEvent", function(_, _, ...)
            __creationResults[#__creationResults + 1] = { n = select('#', ...), ... }
        end)
    "#,
    )
    .unwrap();
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_creation_host_result_handler_preservation_without_submit() {
    test_timeout! {
        use wow_ui_sim::c_api::c_character_creation_submit::deliver_result;
        // Isolate the already-loaded real handler while submit is blocked by
        // R78b. This is handler preservation, not an end-to-end Create GREEN.
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        record_creation_results(&env);
        env.exec(r#"
            assert(CharacterCreateFrame:IsEventRegistered("CHARACTER_CREATION_RESULT"))
            SetCVar("showCreateCharacterRealmConfirmDialog", 1)
        "#).unwrap();
        let errors_before = env.state().borrow().lua_errors.len();
        deliver_result(&env, Some("CHAR_CREATE_NAME_IN_USE"), Some("discarded-guid")).unwrap();
        env.exec(r#"
            local args = __creationResults[1]
            assert(args.n == 3 and args[1] == false)
            assert(args[2] == "CHAR_CREATE_NAME_IN_USE" and args[3] == nil)
            local popup = StaticPopup_FindVisible("CHARACTER_CREATE_FAILURE")
            assert(popup and popup:IsShown())
            assert(type(CHAR_CREATE_NAME_IN_USE) == "string" and #CHAR_CREATE_NAME_IN_USE > 0)
            assert(popup:GetTextFontString():GetText() == CHAR_CREATE_NAME_IN_USE)
            StaticPopup_Hide("CHARACTER_CREATE_FAILURE")
        "#).unwrap();
        deliver_result(&env, None, Some("Player-1-00000042")).unwrap();
        env.exec(r#"
            local args = __creationResults[2]
            assert(args.n == 3 and args[1] == true and args[2] == nil)
            assert(args[3] == "Player-1-00000042")
            assert(GetCVar("showCreateCharacterRealmConfirmDialog") == "0")
            assert(GlueParent.currentScreen == "charselect")
        "#).unwrap();
        deliver_result(&env, Some(""), None).unwrap();
        env.exec(r#"
            assert(#__creationResults == 3)
            local args = __creationResults[3]
            assert(args.n == 3 and args[1] == true and args[2] == nil and args[3] == nil)
        "#).unwrap();
        let sim = env.state().borrow();
        assert!(sim.lua_errors[errors_before..].is_empty(), "new result-handler errors: {:?}", &sim.lua_errors[errors_before..]);
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_creation_verified_members_are_glue_only() {
    let env = WowLuaEnv::new().unwrap();
    for screen in [
        ScreenKind::CharacterCreate,
        ScreenKind::Game,
        ScreenKind::Login,
    ] {
        env.set_screen_mode(screen);
        let expected = if screen.is_glue() { "function" } else { "nil" };
        let types: (String, String) = env
            .eval(
                r#"
            return type(C_CharacterCreation.CreateCharacter),
                type(C_CharacterCreation.StopAllSpellVisualKitsOnCharacter)
        "#,
            )
            .unwrap();
        assert_eq!(types, (expected.to_owned(), expected.to_owned()));
        if screen.is_glue() {
            // VERIFIED no-model/no-pending-error call, without a return-count claim.
            env.exec("C_CharacterCreation.StopAllSpellVisualKitsOnCharacter()")
                .unwrap();
        }
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_creation_camera_zoom_getter_is_glue_only_and_reads_no_arguments() {
    let env = WowLuaEnv::new().unwrap();
    for screen in [
        ScreenKind::CharacterCreate,
        ScreenKind::Game,
        ScreenKind::Login,
    ] {
        env.set_screen_mode(screen);
        let expected = if screen.is_glue() { "function" } else { "nil" };
        assert_eq!(
            env.eval::<String>("return type(C_CharacterCreation.GetCurrentCameraZoom)")
                .unwrap(),
            expected
        );
        if screen.is_glue() {
            env.exec("C_CharacterCreation.GetCurrentCameraZoom(); C_CharacterCreation.GetCurrentCameraZoom(nil, {}, 'unused')").unwrap();
        }
    }
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_creation_camera_zoom_getter_reads_host_stored_value() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    for zoom in [17, 83] {
        env.state().borrow_mut().character_create_camera_zoom = zoom;
        let read: i32 = env
            .eval("return C_CharacterCreation.GetCurrentCameraZoom()")
            .unwrap();
        assert_eq!(read, zoom);
    }
    // Stored-value identity is VERIFIED; no default or exact return-count assertion.
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_creation_interaction_write_and_no_model_visibility() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    // Calling the inferred catalog entries is fixture setup, not catalog proof.
    for arguments in ["", "nil"] {
        let error = env
            .exec(&format!(
                "C_CharacterCreation.SetPlayerModelHiddenState({arguments})"
            ))
            .expect_err("PTR hidden state requires a non-nil first argument");
        assert!(
            error
                .to_string()
                .contains("Usage: C_CharacterCreation.SetPlayerModelHiddenState(hiddenState)"),
            "{error}"
        );
    }
    env.state()
        .borrow_mut()
        .ptr_character_creation
        .interaction_state = 42;
    env.exec(
        r#"
        local events = 0
        local listener = CreateFrame("Frame")
        listener:RegisterAllEvents()
        listener:SetScript("OnEvent", function() events = events + 1 end)
        C_CharacterCreation.SetPlayerModelHiddenState(false)
        C_CharacterCreation.SetPlayerModelHiddenState(true)
        C_CharacterCreation.SetPlayerModelHiddenState(0)
        C_CharacterCreation.SetPlayerModelHiddenState("")
        C_CharacterCreation.SetPlayerModelHiddenState({})
        assert(events == 0)
        listener:UnregisterAllEvents()
    "#,
    )
    .unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .ptr_character_creation
            .interaction_state,
        42
    );
    env.exec("C_CharacterCreation.OnPlayerInteraction()")
        .unwrap();
    assert_eq!(
        env.state()
            .borrow()
            .ptr_character_creation
            .interaction_state,
        1
    );
    // No Lua return count, inferred catalog, or nonexistent model-alpha claim.
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_creation_submit_requires_three_non_nil_arguments() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    const USAGE: &str =
        "Usage: C_CharacterCreation.CreateCharacter(name, surname, useNPE [, raceFaction])";
    for arguments in [
        "",
        "nil, 'Surname', false",
        "'Name'",
        "'Name', nil, false",
        "'Name', 'Surname'",
        "'Name', 'Surname', nil",
    ] {
        let error = env
            .exec(&format!("C_CharacterCreation.CreateCharacter({arguments})"))
            .expect_err("PTR requires present, non-nil name, surname, and useNPE");
        assert!(error.to_string().contains(USAGE), "{error}");
    }
    // R78 PTR verifies that missing/nil optional faction advances. Do not assert
    // types, conversions, Lua return count, or native request fields here.
    for arguments in ["'Name', 'Surname', false", "'Name', 'Surname', false, nil"] {
        env.exec(&format!("C_CharacterCreation.CreateCharacter({arguments})"))
            .unwrap();
    }
}

#[test]
#[cfg(all(feature = "client-ptr", feature = "optional-tests"))]
fn ptr_character_creation_submit_real_controls_do_not_invent_outcome() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        let original_name: String = env.eval("return UnitName('player')").unwrap();
        let original_count: i32 = env.eval("return GetNumCharacters()").unwrap();
        let errors_before = env.state().borrow().lua_errors.len();
        env.exec(r#"
            GlueParent_SetScreen("charcreate")
            assert(CharacterCreateFrame:IsShown())
            local original = C_CharacterCreation.CreateCharacter
            __ptrCreateCalls = {}
            C_CharacterCreation.CreateCharacter = function(...)
                __ptrCreateCalls[#__ptrCreateCalls + 1] = { n = select('#', ...), ... }
                return original(...)
            end
            __ptrCreateEvents = {}
            local listener = CreateFrame("Frame")
            listener:RegisterEvent("CHARACTER_CREATION_RESULT")
            listener:RegisterEvent("CHARACTER_LIST_UPDATE")
            listener:SetScript("OnEvent", function(_, event)
                __ptrCreateEvents[#__ptrCreateEvents + 1] = event
            end)
            local button = CharacterCreateFrame.ForwardButton
            local click = button:GetScript("OnClick")
            assert(type(click) == "function" and button:IsEnabled())
            click(button, "LeftButton")
            CharacterCreateFrame.NameChoiceFrame.EditBox:SetText("Newhero")
            CharacterCreateFrame.NameChoiceFrame.EditBoxSurname:SetText("Example")
        "#).expect("PTR name fields must take text");
        // Forward stays disabled until the queued OnTextChanged runs.
        run_extra_update_ticks(&env, 1);
        let submission = env.exec(r#"
            local button = CharacterCreateFrame.ForwardButton
            local click = button:GetScript("OnClick")
            for step = 1, 3 do
                if CharacterCreateFrame.creatingCharacter then break end
                assert(button:IsEnabled())
                click(button, "LeftButton")
            end
            assert(CharacterCreateFrame.creatingCharacter == true,
                "PTR real Create button must reach the submission consumer")
            assert(#__ptrCreateCalls == 1)
            local args = __ptrCreateCalls[1]
            assert(args.n == 4 and args[1] == "Newhero")
            assert(args[2] == CharacterCreateFrame:GetSelectedSurname())
            assert(args[3] == CharacterCreateFrame.ZoneChoiceFrame.useNPE)
            assert(args[4] == CharacterCreateFrame.RaceAndClassFrame:GetCreateCharacterFaction())
            assert(#__ptrCreateEvents == 0, "submit must not invent result/list events")
        "#);
        let first_error = env.state().borrow().lua_errors[errors_before..]
            .first().map(|error| error.lines().next().unwrap_or_default().to_owned());
        if let Some(first_error) = first_error {
            panic!("the PTR creation controls must raise no Lua error: {first_error}");
        }
        submission.expect("PTR real controls must submit");
        assert_eq!(env.eval::<String>("return UnitName('player')").unwrap(), original_name);
        assert_eq!(env.eval::<i32>("return GetNumCharacters()").unwrap(), original_count);
    }
}

// The Classic `CharacterCreate` has no `NameChoiceFrame`.
#[cfg(not(any(classic_client_api, feature = "client-wrath")))]
#[test]
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
)))]
fn character_create_action_updates_player_name_without_lua_errors() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);

        env.exec(
            r#"
            GlueParent_SetScreen("charcreate")
            CharacterCreateFrame.NameChoiceFrame.EditBox:SetText("Newhero")
            CharacterCreateFrame:CreateCharacter()
            "#,
        )
        .expect("character creation should execute");
        run_extra_update_ticks(&env, 3);

        let errors = env.state().borrow().lua_errors.clone();
        let unexpected: Vec<String> = errors
            .into_iter()
            .filter(|msg| msg.contains("Blizzard_CharacterCreate"))
            .collect();
        assert!(
            unexpected.is_empty(),
            "character creation should not hit CharacterCreate Lua errors: {unexpected:#?}"
        );

        let player_name: String = env
            .eval("return UnitName('player')")
            .expect("player name should be queryable");
        assert_eq!(player_name, "Newhero");
    }
}

post_wrath_ui_fixture! {
#[test]
fn character_create_records_screen_state() {
    // `CharacterCreate_Shared.lua:218` of the Classic clients calls the global.
    let setter = if cfg!(classic_client_api) {
        "SetInCharacterCreate"
    } else {
        "C_CharacterCreation.SetInCharacterCreate"
    };
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    env.exec(&format!("{setter}(true)")).unwrap();
    assert!(env.state().borrow().in_character_create);
    env.exec(&format!("{setter}(false)")).unwrap();
    assert!(!env.state().borrow().in_character_create);
}
}

post_wrath_ui_fixture! {
#[test]
fn character_create_screen_can_boot_directly() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterCreate);

        let errors = env.state().borrow().lua_errors.clone();
        let unexpected: Vec<String> = errors
            .into_iter()
            .filter(|msg| msg.contains("Blizzard_CharacterCreate"))
            .collect();
        assert!(
            unexpected.is_empty(),
            "direct character-create boot should not hit CharacterCreate Lua errors: {unexpected:#?}"
        );

        let character_create_visible: bool = env
            .eval("return CharacterCreateFrame ~= nil and CharacterCreateFrame:IsShown()")
            .expect("CharacterCreateFrame visibility should be queryable");
        assert!(character_create_visible, "direct boot should show CharacterCreateFrame");
    }
}
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_race_data_publishes_empty_racial_abilities() {
    let env = WowLuaEnv::new().expect("create Lua environment");

    let abilities_are_empty_tables: bool = env
        .eval(
            r#"
            local race = C_CharacterCreation.GetRaceDataByID(9)
            return type(race.racialAbilities) == "table"
                and next(race.racialAbilities) == nil
            "#,
        )
        .expect("race data should publish empty racial-ability tables");

    assert!(abilities_are_empty_tables);
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_race_data_publishes_supplied_racial_ability_fields() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.state()
        .borrow_mut()
        .character_create_racial_abilities
        .insert(
            1,
            supplied_primary([wow_ui_sim::lua_api::state::AlliedRaceRacialAbility {
                description: "Supplied description".into(),
                name: "Supplied ability".into(),
                icon: 0,
            }]),
        );

    let (row_count, description, name, icon_is_nil): (i32, String, String, bool) = env
        .eval(
            r#"
            local ability = C_CharacterCreation.GetRaceDataByID(1).racialAbilities[1]
            return #C_CharacterCreation.GetRaceDataByID(1).racialAbilities,
                ability.description, ability.name, ability.icon == nil
            "#,
        )
        .expect("race data should publish supplied racial abilities");

    assert_eq!(row_count, 1);
    assert_eq!(description, "Supplied description");
    assert_eq!(name, "Supplied ability");
    assert!(icon_is_nil);
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_create_original_on_show_resets_race_and_class() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let mut observed = Vec::new();
    for draw in [0, u32::MAX] {
        supply_creation_reset(&env, draw);
        observed.push(
            env.eval::<(i64, i64)>(READ_ORIGINAL_RESET_SELECTION)
                .unwrap(),
        );
    }
    assert_eq!(observed, [(3, 3), (4, 11)]);
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const READ_ORIGINAL_RESET_SELECTION: &str = r#"
    local frame = CharacterCreateFrame
    frame:OnShow()
    return frame.RaceAndClassFrame.selectedRaceID, frame.RaceAndClassFrame.selectedClassID
"#;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn supply_creation_reset(env: &WowLuaEnv, draw: u32) {
    use wow_ui_sim::c_api::c_character_creation::{CreationResetClasses, CreationResetInput};
    let state = env.state();
    let mut sim = state.borrow_mut();
    sim.character_create_selected_race_id = 2;
    sim.character_create_selected_class_id = 1;
    sim.character_create_reset = CreationResetInput {
        races: vec![3, 4],
        race_draw: draw,
        classes_by_race: [
            (
                3,
                CreationResetClasses {
                    accepted_default: Some(3),
                    candidates: vec![2],
                },
            ),
            (
                4,
                CreationResetClasses {
                    accepted_default: None,
                    candidates: vec![5, 11],
                },
            ),
        ]
        .into(),
        class_draw: draw,
    };
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_create_original_race_selection_reads_host_state() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let mut selections = Vec::new();
    for (id, _) in [(2, "Horde"), (3, "Alliance")] {
        env.state().borrow_mut().character_create_selected_race_id = id;
        let view: (i64, String) = env
            .eval(
                r#"
            local frame = CharacterCreateFrame.RaceAndClassFrame
            frame:UpdateState()
            return frame.selectedRaceID, frame.selectedFaction
        "#,
            )
            .unwrap();
        selections.push(view);
    }
    assert_eq!(
        selections,
        vec![(2, "Horde".into()), (3, "Alliance".into())]
    );
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_create_original_class_selection_reads_host_state() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let mut selections = Vec::new();
    for id in [2, 3] {
        env.state().borrow_mut().character_create_selected_class_id = id;
        let view: (i64, String) = env
            .eval(
                r#"
            local frame = CharacterCreateFrame.RaceAndClassFrame
            frame:UpdateState()
            return frame.selectedClassID, frame.selectedClassData.name
        "#,
            )
            .unwrap();
        selections.push(view);
    }
    assert_eq!(
        selections,
        vec![(2, "Paladin".into()), (3, "Hunter".into())]
    );
}

#[test]
#[cfg(feature = "client-wowforever")]
fn character_create_original_racial_traits_narration_reads_host_records() {
    use wow_ui_sim::lua_api::state::AlliedRaceRacialAbility;
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let mut narration = Vec::new();
    for (race, name, description) in [
        (1, "First", "First supplied trait"),
        (2, "Second", "Second supplied trait"),
    ] {
        env.state()
            .borrow_mut()
            .character_create_racial_abilities
            .insert(
                race,
                supplied_primary([AlliedRaceRacialAbility {
                    name: name.into(),
                    description: description.into(),
                    icon: 0,
                }]),
            );
        let text: Option<String> = env.eval(&format!("return CharacterCreateNarrationUtil.GetRacialTraitsNarration(C_CharacterCreation.GetRaceDataByID({race}))")).unwrap();
        narration.push(text.unwrap_or_default());
    }
    assert!(
        narration[0].contains("First supplied trait"),
        "{narration:?}"
    );
    assert!(
        narration[1].contains("Second supplied trait"),
        "{narration:?}"
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
const CLICK_ORIGINAL_RACE_BUTTONS: &str = r#"
    local frame = CharacterCreateFrame.RaceAndClassFrame
    for _, selection in ipairs({{2, 'Horde'}, {3, 'Alliance'}}) do
        local raceID, faction = unpack(selection)
        local template = 'CharacterCreate' .. faction .. 'ButtonTemplate'
        local raceButton
        for button in frame.buttonPool:EnumerateActiveByTemplate(template) do
            if button.raceData.raceID == raceID then
                raceButton = button
                break
            end
        end
        assert(raceButton, 'missing race button: ' .. raceID)
        raceButton:Click()
        assert(frame.selectedRaceID == raceID and frame.selectedFaction == faction,
            'original race button did not select ' .. raceID)
    end
"#;

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_create_original_race_buttons_update_rust_selection() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    env.state().borrow_mut().character_create_selected_race_id = 1;
    env.exec(CLICK_ORIGINAL_RACE_BUTTONS).unwrap();
    assert_eq!(env.state().borrow().character_create_selected_race_id, 3);
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_create_catalog_calls_publish_independent_rows() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, query in ipairs({C_CharacterCreation.GetAvailableRaces,
                               C_CharacterCreation.GetAvailableClasses}) do
            local first, second = query(), query()
            assert(first ~= second and #first > 1 and #first == #second)
            for index, row in ipairs(first) do
                assert(row ~= second[index])
                local name = second[index].name
                row.name = 'changed'
                assert(second[index].name == name)
            end
        end
    "#,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_racial_traits_publish_fresh_tables_and_signed_icons() {
    use wow_ui_sim::lua_api::state::AlliedRaceRacialAbility;
    let env = WowLuaEnv::new().unwrap();
    let abilities = [0, i64::from(i32::MIN)].map(|icon| AlliedRaceRacialAbility {
        name: "Supplied trait".into(),
        description: "Supplied description".into(),
        icon,
    });
    env.state()
        .borrow_mut()
        .character_create_racial_abilities
        .insert(1, supplied_primary(abilities));
    env.exec(
        r#"
        local lookup = C_CharacterCreation.GetRaceDataByID(1)
        local list = C_CharacterCreation.GetAvailableRaces()[1]
        assert(lookup ~= list and lookup.racialAbilities ~= list.racialAbilities)
        for index, row in ipairs(lookup.racialAbilities) do
            assert(row ~= list.racialAbilities[index])
        end
        assert(lookup.racialAbilities[1].icon == nil)
        assert(lookup.racialAbilities[2].icon == -2147483648)
    "#,
    )
    .unwrap();
}

// The Classic `CharacterCreate` names this control `CharCreateBackButton`,
// not `CharacterCreateFrame.BackButton`.
#[cfg(not(any(classic_client_api, feature = "client-wrath")))]
#[test]
fn character_create_screen_populates_races_classes_and_customizations() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterCreate);

        let (race_count, class_count, category_count, option_count, selected_sex, back_text, forward_text): (
            i32,
            i32,
            i32,
            i32,
            i32,
            String,
            String,
        ) = env
            .eval(
                r#"
                local races = C_CharacterCreation.GetAvailableRaces()
                local classes = C_CharacterCreation.GetAvailableClasses()
                local categories = C_CharacterCreation.GetAvailableCustomizations()
                local optionCount = 0
                for _, category in ipairs(categories) do
                    optionCount = optionCount + #category.options
                end
                return #races, #classes, #categories, optionCount, C_CharacterCreation.GetSelectedSex(), CharacterCreateFrame.BackButton:GetText() or "", CharacterCreateFrame.ForwardButton:GetText() or ""
                "#,
            )
            .expect("character create data should be queryable");

        // Forever offers ten races: the eight old ones and the two Skyborne.
        let expected_races = if cfg!(feature = "client-wowforever") { 10 } else { 20 };
        assert!(race_count >= expected_races, "expected a full race list, got {race_count}");
        // Forever 1.60.1.70707 ChrClasses has nine rows.
        let expected_classes = if cfg!(feature = "client-wowforever") { 9 } else { 13 };
        assert!(class_count >= expected_classes, "expected a full class list, got {class_count}");
        // Forever 1.60.1.70707: the Human options are in "Main" and "Appearance".
        let expected_categories = if cfg!(feature = "client-wowforever") { 2 } else { 3 };
        assert!(
            category_count >= expected_categories && option_count >= 6,
            "expected populated customization categories/options, got {category_count} categories and {option_count} options"
        );
        assert!(
            selected_sex == 0 || selected_sex == 1,
            "selected sex should use Enum.UnitSex male/female values, got {selected_sex}"
        );
        assert!(!back_text.is_empty(), "back button text should be populated");
        assert!(!forward_text.is_empty(), "forward button text should be populated");
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn trial_boost_starting_level_is_registered_only_on_glue_screens() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let absent_on_game: bool = env
        .eval(
            "local api = rawget(_G, 'C_CharacterCreation'); return api == nil or rawget(api, 'GetTrialBoostStartingLevel') == nil",
        )
        .expect("Game-screen API availability should be queryable");
    assert!(
        absent_on_game,
        "trial boost API must be absent on Game screens"
    );

    env.set_screen_mode(ScreenKind::CharacterCreate);
    let available_on_glue: bool = env
        .eval(
            "local api = rawget(_G, 'C_CharacterCreation'); return api ~= nil and type(rawget(api, 'GetTrialBoostStartingLevel')) == 'function'",
        )
        .expect("Glue-screen API availability should be queryable");
    assert!(
        available_on_glue,
        "trial boost API must be available on Glue screens"
    );

    env.set_screen_mode(ScreenKind::Game);
    let absent_after_return_to_game: bool = env
        .eval(
            "local api = rawget(_G, 'C_CharacterCreation'); return api == nil or rawget(api, 'GetTrialBoostStartingLevel') == nil",
        )
        .expect("Game-screen API availability should be queryable after transition");
    assert!(
        absent_after_return_to_game,
        "trial boost API must be removed when returning to Game screens"
    );
}

#[test]
#[cfg(feature = "client-retail")]
fn retail_class_trial_tooltip_uses_exported_character_service_level() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterCreate);
        env.exec(
            "CharacterCreateRaceAndClassMixin.OnShow(CharacterCreateFrame.RaceAndClassFrame)",
        )
        .expect("original class-trial tooltip consumer should execute");

        let (level, tooltip_text): (i32, String) = env
            .eval(
                "local button = CharacterCreateFrame.RaceAndClassFrame.ClassTrialCheckButton; return C_CharacterCreation.GetTrialBoostStartingLevel(), button.tooltipLines[1].text",
            )
            .expect("class-trial level and tooltip should be queryable");
        let expected_tooltip: String = env
            .eval("return CHARACTER_TYPE_FRAME_TRIAL_BOOST_CHARACTER_TOOLTIP:format(100)")
            .expect("class-trial tooltip template should be queryable");

        assert_eq!(level, 100, "Retail 12.1.5.70783 exports level 100 for selector 2");
        assert_eq!(tooltip_text, expected_tooltip);
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_class_trial_tooltip_uses_empty_host_table_default() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterCreate);
        env.exec(
            "CharacterCreateRaceAndClassMixin.OnShow(CharacterCreateFrame.RaceAndClassFrame)",
        )
        .expect("original Camelot class-trial tooltip consumer should execute");

        let (level, tooltip_text): (i32, String) = env
            .eval(
                "local button = CharacterCreateFrame.RaceAndClassFrame.ClassTrialCheckButton; return C_CharacterCreation.GetTrialBoostStartingLevel(), button.tooltipLines[1].text",
            )
            .expect("empty host-table level and original tooltip should be queryable");
        let expected_tooltip: String = env
            .eval("return CHARACTER_TYPE_FRAME_TRIAL_BOOST_CHARACTER_TOOLTIP:format(0)")
            .expect("Camelot class-trial tooltip template should be queryable");

        assert_eq!(level, 0, "the simulator's empty Forever table yields zero");
        assert_eq!(tooltip_text, expected_tooltip);
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn retail_trial_boost_query_returns_exported_level_and_one_value() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let (level, result_count): (i32, i32) = env
        .eval(
            "return C_CharacterCreation.GetTrialBoostStartingLevel(), select('#', C_CharacterCreation.GetTrialBoostStartingLevel())",
        )
        .expect("trial boost query should return its exported level");

    assert_eq!(level, 100, "Retail selector 2 exports level 100");
    assert_eq!(result_count, 1, "the getter publishes exactly one value");
}

#[test]
#[cfg(feature = "client-retail")]
fn retail_trial_boost_host_selector_selects_first_matching_row() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.trial_boost_level.replace_rows(vec![
            wow_ui_sim::c_api::c_character_creation_trial_boost::CharacterServiceInfoRow {
                service_type: 1,
                boost_type: 4,
                boost_level: 71,
            },
            wow_ui_sim::c_api::c_character_creation_trial_boost::CharacterServiceInfoRow {
                service_type: 1,
                boost_type: 4,
                boost_level: 72,
            },
            wow_ui_sim::c_api::c_character_creation_trial_boost::CharacterServiceInfoRow {
                service_type: 1,
                boost_type: 8,
                boost_level: 90,
            },
        ]);
        sim.trial_boost_level.set_selector(4);
    }
    let selected_level: i32 = env
        .eval("return C_CharacterCreation.GetTrialBoostStartingLevel()")
        .expect("host-selected row level should be queryable");
    assert_eq!(selected_level, 71, "the first row for selector 4 wins");

    env.state().borrow_mut().trial_boost_level.set_selector(99);
    let unmatched_level: i32 = env
        .eval("return C_CharacterCreation.GetTrialBoostStartingLevel()")
        .expect("unmatched selector should return a level");
    assert_eq!(unmatched_level, 0, "an unmatched selector returns zero");
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_trial_boost_level_uses_the_retail_rows_on_glue() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    let is_absent_in_game: bool = env
        .eval("return C_CharacterCreation.GetTrialBoostStartingLevel == nil")
        .expect("read the namespace in the game");
    env.set_screen_mode(ScreenKind::CharacterCreate);
    let glue_level: i32 = env
        .eval("return C_CharacterCreation.GetTrialBoostStartingLevel()")
        .expect("the native PTR query should be callable on Glue");

    assert!(is_absent_in_game, "the client registers it on Glue only");
    // INFERRED: PTR uses the CharacterServiceInfo rows of Retail.
    assert_eq!(glue_level, 100);
}
#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_creation_camera_zoom_setter_verified_inputs_and_clamp() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    for arguments in ["", "nil"] {
        let error = env
            .exec(&format!(
                "C_CharacterCreation.SetCameraZoomLevel({arguments})"
            ))
            .expect_err("zoomLevel is required");
        assert!(
            error.to_string().contains(
                "Usage: C_CharacterCreation.SetCameraZoomLevel(zoomLevel [, keepCustomZoom])"
            ),
            "{error}"
        );
    }
    for zoom in ["2147483648", "-2147483649"] {
        let error = env
            .exec(&format!("C_CharacterCreation.SetCameraZoomLevel({zoom})"))
            .expect_err("zoomLevel must fit signed int32");
        assert!(
            error
                .to_string()
                .contains("outside of expected range -2147483648 to 2147483647"),
            "{error}"
        );
    }
    for (input, expected) in [(17.9, 17), (-17.9, 0), (150.0, 100), (51.7, 51)] {
        env.exec(&format!("C_CharacterCreation.SetCameraZoomLevel({input})"))
            .unwrap();
        assert_eq!(env.state().borrow().character_create_camera_zoom, expected);
    }
    for keep in ["", ", nil", ", false", ", true"] {
        {
            let mut sim = env.state().borrow_mut();
            sim.character_create_camera_zoom = 63;
            sim.character_create_camera_zoom_is_custom = true;
        }
        env.exec(&format!("C_CharacterCreation.SetCameraZoomLevel(24{keep})"))
            .unwrap();
        assert_eq!(
            env.state().borrow().character_create_camera_zoom,
            if keep == ", true" { 63 } else { 24 }
        );
    }
    // No catalog, numeric-string/secret, truthy non-boolean, or return-count claim.
}

#[test]
#[cfg(feature = "client-ptr")]
fn ptr_character_creation_camera_zoom_marker_changes_only_with_zoom() {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    // R83c #320: equal, changed, and explicitly preserved custom zoom.
    for (requested, keep, expected_zoom, expected_custom) in [
        (63, false, 63, true),
        (24, false, 24, false),
        (24, true, 63, true),
    ] {
        {
            let mut sim = env.state().borrow_mut();
            sim.character_create_camera_zoom = 63;
            sim.character_create_camera_zoom_is_custom = true;
        }
        env.exec(&format!(
            "C_CharacterCreation.SetCameraZoomLevel({requested}, {keep})"
        ))
        .unwrap();
        let sim = env.state().borrow();
        assert_eq!(sim.character_create_camera_zoom, expected_zoom);
        assert_eq!(sim.character_create_camera_zoom_is_custom, expected_custom);
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn character_creation_category_zoom_through_original_consumer() {
    test_timeout! {
        use wow_ui_sim::c_api::c_character_creation_customizations::{Category, PublishedValue as V};
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        // Explicit host scenario, not a collector or native category-ID claim.
        // R83d requires every host record to supply signed32 zoom explicitly.
        env.state().borrow_mut().character_customizations = Some(
            [-1, 0, 37, 101, 73]
                .into_iter().enumerate().map(|(index, zoom)| Category {
                    stored_order_key: index as i64,
                    fields: vec![
                        ("id".into(), V::Number(100.0 + index as f64)),
                        ("name".into(), V::Text(format!("Host category {index}").into_bytes())),
                        ("subcategory".into(), V::Boolean(false)),
                        ("undressModel".into(), V::Boolean(false)),
                        ("needsNativeFormCategory".into(), V::Boolean(false)),
                    ],
                    camera_zoom_level: zoom,
                    camera_distance_offset: Some(0.0),
                    ..Category::new(zoom)
                }).collect()
        );
        let errors_before = env.state().borrow().lua_errors.len();
        env.exec(r#"
            GlueParent_SetScreen("charcreate")
            -- Original customize-entry setup: Retail CharacterCreate.lua:540-544,
            -- Forever Camelot CharacterCreate.lua:637-641; bounded scope approved #712.
            local RaceAndClassFrame = CharacterCreateFrame.RaceAndClassFrame
            assert(RaceAndClassFrame.selectedRaceData)
            CharCustomizeFrame:SetSelectedData(RaceAndClassFrame.selectedRaceData,
                RaceAndClassFrame.selectedSexID, C_CharacterCreation.IsViewingAlteredForm())
            CharacterCreateFrame:UpdateCharCustomizationFrame(true)
            local categories = CharCustomizeFrame:GetCategories()
            assert(#categories == 5, "original consumer must receive seeded categories")
            local inputs = {-1, 0, 37, 101, 73}
            local expected = {0, 0, 37, 100, 73}
            for index, category in ipairs(categories) do
                assert(type(category.cameraZoomLevel) == "number",
                    "R83d: every published category must have numeric cameraZoomLevel")
                assert(category.cameraZoomLevel == inputs[index])
                CharCustomizeFrame:SetSelectedSubcategory(nil)
                CharCustomizeFrame:SetSelectedCategory(category, false)
                local zoom = CharacterCreateFrame:GetCurrentCameraZoom()
                assert(zoom == expected[index], "consumer must apply the 0-100 clamp")
                assert(CharCustomizeFrame.SmallButtons.ZoomInButton:IsEnabled() == (zoom < 100))
                assert(CharCustomizeFrame.SmallButtons.ZoomOutButton:IsEnabled() == (zoom > 0))
            end
        "#).expect("R83d original category consumer must publish numeric zoom and clamp it");
        assert_eq!(env.state().borrow().lua_errors.len(), errors_before,
            "original category consumer must not introduce Lua errors");
    }
}

#[test]
#[cfg(all(feature = "client-retail", feature = "optional-tests"))]
fn retail_glue_tooltip_preserves_shared_nineslice() {
    test_timeout! {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        env.exec(r#"
            -- Mainline/GlueTooltip.xml:3,18 inherits SharedTooltipTemplate
            -- and SharedTooltipTemplates.xml:19 supplies the NineSlice.
            local source = debug.getinfo(SharedTooltip_SetBackdropStyle, 'S')
            assert(source.source:gsub('\\', '/'):find('Blizzard_SharedXML/SharedTooltipTemplates.lua', 1, true))
            assert(source.linedefined == 47)
            local child = assert(GlueTooltip.NineSlice)
            assert(child:GetParent() == GlueTooltip)
            assert(child:IsUsingParentLevel() and child:GetFrameLevel() == GlueTooltip:GetFrameLevel())
            SharedTooltip_SetBackdropStyle(GlueTooltip, nil, true)
            assert(not child:IsShown())
            SharedTooltip_SetBackdropStyle(GlueTooltip, nil, false)
            assert(child:IsShown() and GlueTooltip.NineSlice == child)
        "#).expect("original GlueTooltip backdrop should use its inherited NineSlice");
        assert!(!env.state().borrow().lua_errors.iter().any(|error| error.contains("SharedTooltipTemplates.lua")));
    }
}

// Each store glue module below needs the glue screen of Retail, PTR or Forever.
// VERIFIED on Retail; INFERRED on PTR and Forever (#1283, #1306).
// R88q original-consumer regression; inputs are explicit host fixtures.
#[cfg(all(
    feature = "optional-tests",
    any(
        feature = "profile-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    )
))]
mod storeglue_r88q_tuple {
    use super::*;

    fn env_with_records() -> common::LockedEnv {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        seed_purchase_records(&env);
        seed_r88q_product_inputs(&env);
        env
    }

    // INFERRED host input supplies two distinct states to the selected consumer.
    fn seed_purchase_records(env: &WowLuaEnv) {
        env.exec(
            r#"
            A_Admin.SetStoreGluePurchaseState('Player-1-a1', 2003, 3, {17, 0, -4})
            A_Admin.SetStoreGluePurchaseState('Player-2-b2', 189, 4, {0, 29})
        "#,
        )
        .unwrap();
    }

    #[test]
    fn purchase_tuple_and_error_sentinel_reach_original_glue_consumer() {
        test_timeout! {
            let env = env_with_records();
            env.exec(r#"
                local function check(guid, productID, expectedState, expectedErrors)
                    local consumerState, consumerErrors, consumerProduct =
                        CharacterSelectListUtil.GetVASInfoForGUID(guid)
                    local product, state, errors = C_StoreGlue.GetVASPurchaseStateInfo(guid)
                    assert(select('#', C_StoreGlue.GetVASPurchaseStateInfo(guid)) == 3)
                    assert(product == productID and state == expectedState)
                    assert(type(errors) == 'table' and #errors == #expectedErrors)
                    for i, value in ipairs(expectedErrors) do assert(errors[i] == value) end
                    assert(consumerState == expectedState and #consumerErrors == #expectedErrors)
                    for i, value in ipairs(expectedErrors) do assert(consumerErrors[i] == value) end
                    if productID ~= 0 then assert(consumerProduct.productID == productID) end
                end
                check('Player-1-a1', 2003, 3, {17,0,-4})
                check('Player-2-b2', 189, 4, {})
                check('Player-3-c3', 0, 0, {})
            "#).expect("R88q.q1 stored tuple/errors must reach original consumer");
        }
    }
}

// Host input structs are simulator seams, not claims about native packet names
// or record acquisition. Tests invoke the original selected Glue consumers.
#[cfg(all(feature = "optional-tests", modern_retail_api))]
mod storeglue_r88q_host {
    use super::r88q_routes::{
        self as c_store_glue, CompletionInput, VasPurchaseRecord, VasQueueCharacter,
    };
    use super::*;

    const A: &str = "Player-1-a1";
    const B: &str = "Player-2-b2";
    const ABSENT: &str = "Player-3-c3";

    fn record(product_id: i32, state: i32, errors: &[i32]) -> VasPurchaseRecord {
        VasPurchaseRecord {
            product_id,
            state,
            errors: errors.to_vec(),
        }
    }

    fn fixture() -> common::LockedEnv {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        seed_r88q_product_inputs(&env);
        c_store_glue::seed(
            &env,
            vec![
                (A.into(), record(2003, 3, &[17, 0, -4])),
                (B.into(), record(189, 4, &[0, 29])),
            ],
            vec![
                VasQueueCharacter {
                    guid: A.into(),
                    correlation: vec![21],
                },
                VasQueueCharacter {
                    guid: B.into(),
                    correlation: vec![43],
                },
            ],
            &[A, B, ABSENT],
        );
        assert_original_owners(&env);
        env
    }

    fn assert_records(env: &WowLuaEnv) {
        env.exec(R88Q_LUA_03).unwrap();
    }

    fn install_listener(env: &WowLuaEnv) {
        c_store_glue::install_callbacks(env);
        env.exec(R88Q_LUA_04).unwrap();
    }

    fn assert_original_owners(env: &WowLuaEnv) {
        env.exec(R88Q_LUA_05).unwrap();
    }

    #[test]
    fn shared_boolean_writers_drive_original_glue_update() {
        test_timeout! {
            let env = fixture();
            assert_records(&env);
            assert_original_owners(&env);
            env.exec(R88Q_LUA_06).unwrap();
            assert_records(&env);
            refresh_request_controls(&env);
        }
    }

    // q5 request-side assertions are separate from response-event expectations.
    fn refresh_request_controls(env: &WowLuaEnv) {
        let before = c_store_glue::submission_count(env);
        env.exec("assert(select('#', C_StoreGlue.UpdateVASPurchaseStates(nil, false, {})) == 0)")
            .unwrap();
        assert_eq!(c_store_glue::submission_count(env), before + 1);
        c_store_glue::set_connection(env, false);
        env.exec("C_StoreGlue.UpdateVASPurchaseStates()").unwrap();
        assert_eq!(c_store_glue::submission_count(env), before + 1);
        assert_records(env); // Request did not synchronously mutate either record or fabricate absence.
    }

    fn make_queue_rows(env: &WowLuaEnv) {
        env.exec(R88Q_LUA_07).unwrap();
    }

    #[test]
    fn queue_requests_and_responses_drive_original_rows_and_event_owner() {
        test_timeout! {
            let env = fixture();
            assert_records(&env);
            install_listener(&env);
            make_queue_rows(&env);
            let request_counts = queue_requests(&env);
            c_store_glue::receive_queue_response(&env, &[99], 91).unwrap();
            c_store_glue::receive_queue_response(&env, &[21], -17).unwrap();
            c_store_glue::receive_queue_response(&env, &[43], 29).unwrap();
            env.exec(R88Q_LUA_08).unwrap();
            assert_eq!(request_counts, [2, 2, 3, 3, 3]);
        }
    }

    fn queue_requests(env: &WowLuaEnv) -> [u64; 5] {
        env.exec(R88Q_LUA_09).unwrap();
        let before = [
            c_store_glue::request_sequence(env),
            c_store_glue::submission_count(env) as u64,
        ];
        c_store_glue::set_record_state(env, A, 4);
        env.exec("R88qRows['Player-1-a1']:UpdateCharacterDisplayInfo()")
            .unwrap();
        let after = [
            c_store_glue::request_sequence(env),
            c_store_glue::submission_count(env) as u64,
        ];
        env.exec("C_StoreGlue.RequestCharacterQueueTime('Player-3-c3')")
            .unwrap();
        [
            before[0],
            before[1],
            after[0],
            after[1],
            c_store_glue::request_sequence(env),
        ]
    }

    #[test]
    fn bulk_receive_replaces_before_original_glue_event_observation() {
        test_timeout! {
            let env = fixture();
            assert_records(&env);
            install_listener(&env);
            c_store_glue::receive_bulk(&env, vec![
                (A.into(), record(189, 6, &[31, 0])),
                (B.into(), record(2003, 2, &[-23])),
            ]).unwrap();
            env.exec(R88Q_LUA_10).unwrap();
            c_store_glue::receive_bulk(&env, vec![]).unwrap();
            env.exec(R88Q_LUA_11).unwrap();
        }
    }

    #[test]
    fn removal_copies_separate_errors_before_post_removal_state_notification() {
        test_timeout! {
            let env = fixture();
            assert_records(&env);
            install_listener(&env);
            env.exec(R88Q_REMOVAL_BEFORE).unwrap();
            c_store_glue::receive_removal(&env, A, vec![51, 0]).unwrap();
            assert_eq!(c_store_glue::purchase_errors(&env), vec![51, 0]);
            env.exec(R88Q_LUA_12).unwrap();
            c_store_glue::receive_removal(&env, B, vec![-37]).unwrap();
            assert_eq!(c_store_glue::purchase_errors(&env), vec![-37]);
            env.exec(R88Q_LUA_13).unwrap();
            c_store_glue::receive_removal(&env, ABSENT, vec![88]).unwrap();
            // VERIFIED R88w.w4 supersedes the old neutral copy-eligibility input.
            assert_eq!(c_store_glue::purchase_errors(&env), vec![88]);
            env.exec("assert(#R88qEvents == 2)").unwrap();
        }
    }

    fn completion(first: i32, second: i32, first_flag: bool, second_flag: bool) -> CompletionInput {
        CompletionInput {
            first,
            second,
            first_flag,
            second_flag,
            data: vec![],
        }
    }

    fn completion_gate_cases(env: &WowLuaEnv) {
        for input in [
            completion(0, 0, true, false),
            completion(1, 9, true, false),
            completion(1, 0, false, false),
            completion(1, 0, true, true),
        ] {
            env.exec("C_StoreSecure.SetVASProductReady(false)").unwrap();
            c_store_glue::receive_completion(env, input).unwrap();
        }
        c_store_glue::receive_completion(env, completion(7, 0, true, false)).unwrap();
        c_store_glue::receive_completion(env, completion(0, 0, true, false)).unwrap();
    }

    // Insert immediately after fixture()/assert_records, before listener/receive helpers.
    // Initial readiness is captured, then the ORIGINAL consumer runs before assertions.
    // This does not call ClearVASProductReady or replace any API/consumer function.
    fn exercise_initial_completion_consumer(env: &WowLuaEnv) {
        env.exec(
            r#"
            local initialReady = C_StoreGlue.GetVASProductReady()
            CharacterServicesMaster.pendingGuid = 'initial-not-ready'
            CharacterSelectFrameMixin.OnUpdate(CharacterSelect, 0)
            assert(not initialReady)
            assert(CharacterServicesMaster.pendingGuid == 'initial-not-ready')
        "#,
        )
        .unwrap();
    }

    #[test]
    fn completion_notification_is_zero_payload_and_not_proof_of_ready() {
        test_timeout! {
            let env = fixture();
            assert_records(&env);
            exercise_initial_completion_consumer(&env);
            install_listener(&env);
            assert_records(&env);
            completion_gate_cases(&env);
            env.exec(R88Q_LUA_14).unwrap();
            assert_records(&env);
        }
    }
}

// Original consumer calls and assertions, unchanged while extracting constants.

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_03: &str = r#"
            local stateA, errorsA, productA = CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')
            local stateB, errorsB, productB = CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')
            local stateNone, errorsNone = CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')
            assert(stateA == 3 and productA.productID == 2003 and #errorsA == 3)
            assert(errorsA[1] == 17 and errorsA[2] == 0 and errorsA[3] == -4)
            assert(stateB == 4 and productB.productID == 189 and #errorsB == 0)
            assert(stateNone == 0 and type(errorsNone) == 'table' and #errorsNone == 0)
        "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_04: &str = r#"
            R88qEvents = {}
            R88qListener = CreateFrame('Frame')
            for _, event in ipairs({'STORE_VAS_PURCHASE_COMPLETE', 'VAS_CHARACTER_QUEUE_STATUS_UPDATE',
                    'VAS_CHARACTER_STATE_CHANGED'}) do
                R88qListener:RegisterEvent(event)
            end
            R88qListener:SetScript('OnEvent', function(self, event, ...)
                local pa, sa, ea = C_StoreGlue.GetVASPurchaseStateInfo('Player-1-a1')
                local pb, sb, eb = C_StoreGlue.GetVASPurchaseStateInfo('Player-2-b2')
                local pn, sn, en = C_StoreGlue.GetVASPurchaseStateInfo('Player-3-c3')
                table.insert(R88qEvents, {event=event, argc=select('#',...), args={...},
                    pa=pa, sa=sa, ea=ea, pb=pb, sb=sb, eb=eb, pn=pn, sn=sn, en=en,
                    ready=C_StoreGlue.GetVASProductReady()})
            end)
        "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_05: &str = r#"
            for _, callback in ipairs({CharacterSelectFrameMixin.OnShow,
                    CharacterSelectFrameMixin.OnUpdate, CharacterSelectFrameMixin.OnEvent}) do
                assert(debug.getinfo(callback, 'S').source:find('CharacterSelect.lua', 1, true))
            end
            assert(debug.getinfo(CharacterSelectListUtil.GetVASInfoForGUID, 'S').source:
                find('CharacterSelectListUtil.lua', 1, true))
        "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_06: &str = r#"
                C_StoreSecure.SetDisconnectOnLogout(false)
                assert(not C_StoreGlue.GetDisconnectOnLogout())
                C_StoreSecure.SetDisconnectOnLogout(0, 'ignored')
                assert(C_StoreGlue.GetDisconnectOnLogout())
                C_StoreSecure.SetDisconnectOnLogout(false)
                assert(not C_StoreGlue.GetDisconnectOnLogout())
                C_StoreSecure.SetVASProductReady(false)
                CharacterServicesMaster.pendingGuid = 'untouched-when-not-ready'
                CharacterSelectFrameMixin.OnUpdate(CharacterSelect, 0)
                assert(CharacterServicesMaster.pendingGuid == 'untouched-when-not-ready')
                C_StoreSecure.SetVASProductReady('')
                local readyBeforeUpdate = C_StoreGlue.GetVASProductReady()
                CharacterSelectFrameMixin.OnUpdate(CharacterSelect, 0)
                assert(readyBeforeUpdate)
                assert(CharacterServicesMaster.pendingGuid == nil)
                assert(select('#', C_StoreGlue.ClearVASProductReady(false)) == 0)
                assert(not C_StoreGlue.GetVASProductReady())
            "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_07: &str = r#"
            R88qRows = {}
            for index, guid in ipairs({'Player-1-a1','Player-2-b2','Player-3-c3'}) do
                local row = CreateFrame('Button', nil, UIParent, 'CharacterSelectListCharacterTemplate')
                row.characterID = index -- Explicit UI fixture row identity, not GUID acquisition.
                local inner = row.InnerContent
                inner.characterInfo = {guid=guid, name='Fixture', className='Warrior', classFilename='WARRIOR',
                    experienceLevel=80, areaName='Fixture Zone'}
                inner.isAccountLocked = false
                R88qRows[guid] = inner
                assert(debug.getinfo(inner.UpdateCharacterDisplayInfo, 'S').source:
                    find('CharacterSelectListElements.lua', 1, true))
            end
        "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_08: &str = r#"
                assert(#R88qEvents == 2)
                for i, expected in ipairs({{'Player-1-a1',-17},{'Player-2-b2',29}}) do
                    local event = R88qEvents[i]
                    assert(event.event == 'VAS_CHARACTER_QUEUE_STATUS_UPDATE' and event.argc == 2)
                    assert(event.args[1] == expected[1] and event.args[2] == expected[2])
                    assert(CharacterSelectUtil.GetVASQueueTime(expected[1]) == expected[2])
                end
                assert(CharacterSelectUtil.GetVASQueueTime('Player-3-c3') == nil)
                local sa, ea, pa = CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')
                local sb, eb, pb = CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')
                local sn, en = CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')
                assert(sa == 4 and pa.productID == 2003 and ea[1] == 17 and ea[2] == 0 and ea[3] == -4)
                assert(sb == 4 and pb.productID == 189 and #eb == 0)
                assert(sn == 0 and type(en) == 'table' and #en == 0)
            "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_09: &str = r#"
            R88qRows['Player-1-a1']:UpdateCharacterDisplayInfo()
            R88qRows['Player-2-b2']:UpdateCharacterDisplayInfo()
            R88qRows['Player-3-c3']:UpdateCharacterDisplayInfo()
            R88qRows['Player-2-b2']:UpdateCharacterDisplayInfo()
            assert(#R88qEvents == 0)
        "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_10: &str = r#"
                local stateA = CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')
                local stateB = CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')
                local stateAbsent = CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')
                assert(#R88qEvents == 1 and R88qEvents[1].event == 'VAS_CHARACTER_STATE_CHANGED')
                local event = R88qEvents[1]
                assert(event.pa == 189 and event.sa == 6 and event.ea[1] == 31 and event.ea[2] == 0)
                assert(event.pb == 2003 and event.sb == 2 and event.eb[1] == -23)
                assert(event.pn == 0 and event.sn == 0 and #event.en == 0)
                assert(stateA == 6)
                assert(stateB == 2 and stateAbsent == 0)
            "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_11: &str = r#"
                assert(#R88qEvents == 2 and R88qEvents[2].event == 'VAS_CHARACTER_STATE_CHANGED')
                assert(R88qEvents[2].pa == 0 and R88qEvents[2].sa == 0 and #R88qEvents[2].ea == 0)
                assert(R88qEvents[2].pb == 0 and R88qEvents[2].sb == 0 and #R88qEvents[2].eb == 0)
            "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_12: &str = r#"
                assert(#R88qEvents == 1 and R88qEvents[1].event == 'VAS_CHARACTER_STATE_CHANGED')
                assert(R88qBeforeA[1] == 3 and R88qBeforeA[3].productID == 2003)
                assert(R88qBeforeA[2][1] == 17 and R88qBeforeA[2][2] == 0 and R88qBeforeA[2][3] == -4)
                assert(R88qBeforeB[1] == 4 and R88qBeforeB[3].productID == 189 and #R88qBeforeB[2] == 0)
                assert(R88qBeforeAbsent[1] == 0 and #R88qBeforeAbsent[2] == 0)
                local event = R88qEvents[1]
                assert(event.pa == 0 and event.sa == 0 and #event.ea == 0)
                assert(event.pb == 189 and event.sb == 4 and #event.eb == 0)
                assert(event.pn == 0 and event.sn == 0 and #event.en == 0)
            "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_13: &str = r#"
                assert(#R88qEvents == 2 and R88qEvents[2].event == 'VAS_CHARACTER_STATE_CHANGED')
                assert(R88qEvents[2].pa == 0 and R88qEvents[2].pb == 0)
            "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_LUA_14: &str = r#"
                CharacterServicesMaster.pendingGuid = 'completion-consumer-probe'
                CharacterSelectFrameMixin.OnUpdate(CharacterSelect, 0)
                assert(#R88qEvents == 6)
                for _, event in ipairs(R88qEvents) do
                    assert(event.event == 'STORE_VAS_PURCHASE_COMPLETE' and event.argc == 0)
                end
                for i=1,4 do assert(not R88qEvents[i].ready) end
                assert(R88qEvents[5].ready and R88qEvents[6].ready)
                assert(CharacterServicesMaster.pendingGuid == nil)
            "#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_REMOVAL_BEFORE: &str = r#"
    R88qBeforeA = {CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')}
    R88qBeforeB = {CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')}
    R88qBeforeAbsent = {CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')}
"#;

// INFERRED (simulator mapping): fixture product rows supply details to the
// original Glue consumer through C_StoreSecure.GetProductInfo. R88q.q1 proves
// that the consumer passes the product ID; it does not prove native acquisition.
#[cfg(all(feature = "optional-tests", feature = "retail-12-1-5"))]
fn seed_r88q_product_inputs(env: &WowLuaEnv) {
    let products = [2003, 189].map(|product_id| StoreProductInput {
        product_id,
        supported: true,
        session_eligible: true,
        display_eligible: true,
        dynamic_bundle: false,
        product_type: None,
        shared_data: StoreProductSharedData::default(),
    });
    env.state()
        .borrow_mut()
        .store_glue
        .store_secure
        .catalog
        .products
        .extend(products);
}

// Other profiles still expose the compatibility bootstrap's Lua product table.
#[cfg(all(
    feature = "optional-tests",
    modern_retail_api,
    not(feature = "retail-12-1-5")
))]
fn seed_r88q_product_inputs(env: &WowLuaEnv) {
    env.exec(
        "__wow_store_state.productsByID[189] = {productID=189, sharedData={name='Fixture B'}}",
    )
    .expect("seed explicit host product input for original Glue consumers");
}
#[cfg(all(feature = "optional-tests", modern_retail_api))]
mod r88q_routes {
    pub use super::r88q_receive::{
        receive_bulk, receive_completion, receive_queue_response, receive_removal,
    };
    use super::*;
    pub use wow_ui_sim::c_api::store_glue_model::{
        CompletionInput, VasPurchaseRecord, VasQueueCharacter,
    };
    pub fn seed(
        env: &WowLuaEnv,
        rows: Vec<(String, VasPurchaseRecord)>,
        queues: Vec<VasQueueCharacter>,
        _aliases: &[&str],
    ) {
        let mut sim = env.state().borrow_mut();
        let s = &mut sim.store_glue;
        s.purchase_states = rows.into_iter().collect();
        s.queue_characters = queues;
        s.opaque_guid_aliases.clear();
        s.connection_present = true;
        s.request_sequence = 0;
        s.submissions.clear();
    }
    pub fn install_callbacks(env: &WowLuaEnv) {
        let mut sim = env.state().borrow_mut();
        let c = &mut sim.store_glue.callbacks;
        c.purchase_complete = true;
        c.queue_status = true;
        c.state_changed = true;
    }
    pub fn request_sequence(env: &WowLuaEnv) -> u64 {
        env.state().borrow().store_glue.request_sequence
    }
    pub fn submission_count(env: &WowLuaEnv) -> usize {
        env.state().borrow().store_glue.submissions.len()
    }
    pub fn set_connection(env: &WowLuaEnv, present: bool) {
        env.state().borrow_mut().store_glue.connection_present = present;
    }
    pub fn set_record_state(env: &WowLuaEnv, guid: &str, state: i32) {
        env.state()
            .borrow_mut()
            .store_glue
            .purchase_states
            .get_mut(guid)
            .unwrap()
            .state = state;
    }
    pub fn purchase_errors(env: &WowLuaEnv) -> Vec<i32> {
        env.state().borrow().store_glue.purchase_errors.clone()
    }
}

#[cfg(all(feature = "optional-tests", modern_retail_api))]
mod r88q_receive {
    pub use wow_ui_sim::c_api::c_store_glue::{
        receive_bulk, receive_completion, receive_queue_response, receive_removal,
    };
}
// Supplemental direct API contract, not the frozen original-consumer RED selector.
// Each independent fixture proves two distinct original consumer records plus
// absence before exercising the supplementary contract.
#[cfg(all(feature = "optional-tests", modern_retail_api))]
mod storeglue_r88q_supplemental {
    use super::*;
    use rilua::LuaApiMut;
    use wow_ui_sim::c_api::store_glue_model::{RestrictedExecution, VasPurchaseRecord};

    fn fixture() -> common::LockedEnv {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        seed_r88q_product_inputs(&env);
        seed(&env);
        env.exec(R88Q_CONTRACT_RECORDS).unwrap();
        env
    }
    fn seed(env: &WowLuaEnv) {
        let mut sim = env.state().borrow_mut();
        let s = &mut sim.store_glue;
        s.purchase_states.clear();
        for (guid, product_id, state, errors) in [
            ("Player-1-a1", 2003, 3, vec![17, 0, -4]),
            ("Player-2-b2", 189, 4, vec![0, 29]),
            ("Player-4-d4", -27, -9, vec![-8, 0, 9]),
        ] {
            s.purchase_states.insert(
                guid.into(),
                VasPurchaseRecord {
                    product_id,
                    state,
                    errors,
                },
            );
        }
        seed_aliases(s);
    }
    fn seed_aliases(s: &mut wow_ui_sim::c_api::store_glue_model::StoreGlueState) {
        // R88w: bare numeric text is not an opaque alias. No raw-text aliases.
        s.opaque_guid_aliases.clear();
        s.pending_error = None;
        s.restricted_execution = None;
        s.secret_access_mode = None;
    }
    #[test]
    fn supplemental_guid_arguments_signed_errors_and_dual_publication() {
        test_timeout! {
            let env=fixture();
            env.exec(R88Q_CONTRACT_ARGUMENTS).unwrap();
            env.exec(R88Q_CONTRACT_SIGNED_PUBLICATION).unwrap();
        }
    }
    #[test]
    fn supplemental_execution_metadata_precedes_parser_and_store() {
        test_timeout! {
            let env=fixture();
            restrict(&env);
            env.exec(R88Q_CONTRACT_RESTRICTED).unwrap();
            let sim=env.state().borrow();
            assert!(!sim.store_glue.vas_product_ready && sim.store_glue.disconnect_on_logout);
        }
    }
    fn restrict(env: &WowLuaEnv) {
        let mut sim = env.state().borrow_mut();
        sim.store_glue.vas_product_ready = false;
        sim.store_glue.disconnect_on_logout = true;
        sim.store_glue.restricted_execution = Some(RestrictedExecution::Macro {
            function: "host-restricted-call".into(),
            callback_present: false,
        });
    }
    #[test]
    fn supplemental_pending_error_does_not_rollback_successful_store() {
        test_timeout! {
            let env=fixture();
            pending_ready(&env);
            pending_disconnect(&env);
            pending_clear(&env);
            env.state().borrow_mut().store_glue.pending_error=None;
            env.exec(R88Q_CONTRACT_RECORDS).unwrap();
        }
    }
    fn set_pending(env: &WowLuaEnv) {
        env.state().borrow_mut().store_glue.pending_error = Some("host-pending-message".into());
    }
    fn pending_ready(env: &WowLuaEnv) {
        env.state().borrow_mut().store_glue.vas_product_ready = false;
        set_pending(env);
        env.exec("local ok,e=pcall(C_StoreSecure.SetVASProductReady,true); assert(not ok and e:find('SetVASProductReady(): host-pending-message',1,true))").unwrap();
        assert!(env.state().borrow().store_glue.vas_product_ready);
        assert!(env.state().borrow().store_glue.pending_error.is_some());
    }
    fn pending_disconnect(env: &WowLuaEnv) {
        env.state().borrow_mut().store_glue.disconnect_on_logout = false;
        set_pending(env);
        env.exec("local ok,e=pcall(C_StoreSecure.SetDisconnectOnLogout,true); assert(not ok and e:find('SetDisconnectOnLogout(): host-pending-message',1,true))").unwrap();
        assert!(env.state().borrow().store_glue.disconnect_on_logout);
    }
    fn pending_clear(env: &WowLuaEnv) {
        env.state().borrow_mut().store_glue.vas_product_ready = true;
        set_pending(env);
        env.exec("local ok,e=pcall(C_StoreGlue.ClearVASProductReady); assert(not ok and e:find('ClearVASProductReady(): host-pending-message',1,true))").unwrap();
        assert!(!env.state().borrow().store_glue.vas_product_ready);
    }
    #[test]
    fn supplemental_secret_denials_use_only_explicit_access_metadata() {
        test_timeout! {
            let env=fixture();
            // None is a neutral host seam. No native behavior is asserted for it.
            assert!(env.state().borrow().store_glue.secret_access_mode.is_none());
            publish_secret(&env);
            for (mode,reason) in [(0,"Secret values are not allowed"),(73,"Unknown secret access mode")] {
                env.state().borrow_mut().store_glue.secret_access_mode=Some(mode);
                env.exec(&format!("local ok,e=pcall(C_StoreGlue.GetVASPurchaseStateInfo,R88qSecret); assert(not ok and e:find({reason:?},1,true))")).unwrap();
            }
            env.state().borrow_mut().store_glue.secret_access_mode=Some(1);
            env.exec(R88Q_CONTRACT_SECRET_MODE_ONE).unwrap();
            env.state().borrow_mut().store_glue.secret_access_mode=None;
            env.exec(R88Q_CONTRACT_RECORDS).unwrap();
        }
    }
    fn seed_queue_inputs(env: &WowLuaEnv) {
        use wow_ui_sim::c_api::store_glue_model::VasQueueCharacter;
        let mut sim = env.state().borrow_mut();
        let store = &mut sim.store_glue;
        store.queue_characters = [("Player-1-a1", 21), ("Player-2-b2", 43), ("", 65)]
            .into_iter()
            .map(|(guid, byte)| VasQueueCharacter {
                guid: guid.into(),
                correlation: vec![byte],
            })
            .collect();
        store.connection_present = false;
        store.request_sequence = 0;
        store.submissions.clear();
        store.callbacks.queue_status = true;
    }
    fn assert_queue_counters(env: &WowLuaEnv, sequence: u64, submissions: usize) {
        let sim = env.state().borrow();
        assert_eq!(sim.store_glue.request_sequence, sequence);
        assert_eq!(sim.store_glue.submissions.len(), submissions);
    }
    #[test]
    fn supplemental_queue_matches_advance_while_disconnected_and_submit_on_reconnect() {
        test_timeout! {
            let env = fixture();
            seed_queue_inputs(&env);
            env.exec("C_StoreGlue.RequestCharacterQueueTime('Player-1-a1'); C_StoreGlue.RequestCharacterQueueTime('Player-1-a1'); C_StoreGlue.RequestCharacterQueueTime('Player-2-b2')").unwrap();
            assert_queue_counters(&env, 3, 0);
            env.exec("C_StoreGlue.RequestCharacterQueueTime('Player-3-c3')").unwrap();
            assert_queue_counters(&env, 3, 0);
            env.state().borrow_mut().store_glue.connection_present = true;
            env.exec("C_StoreGlue.RequestCharacterQueueTime('Player-2-b2'); C_StoreGlue.RequestCharacterQueueTime('Player-1-a1'); C_StoreGlue.RequestCharacterQueueTime('Player-3-c3')").unwrap();
            assert_queue_counters(&env, 5, 2);
            assert_queue_submissions(&env);
            env.exec(R88Q_CONTRACT_RECORDS).unwrap();
        }
    }
    fn assert_queue_submissions(env: &WowLuaEnv) {
        use wow_ui_sim::c_api::store_glue_model::StoreRequest;
        let sim = env.state().borrow();
        for (request, (expected, counter)) in
            sim.store_glue.submissions.iter().zip([(43, 4), (21, 5)])
        {
            match request {
                StoreRequest::Queue {
                    correlation,
                    sequence,
                } => {
                    assert_eq!(correlation, &vec![expected]);
                    assert_eq!(*sequence, counter);
                }
                other => panic!("expected queue submission, got {other:?}"),
            }
        }
    }
    #[test]
    fn supplemental_queue_response_empty_identity_is_nil_and_unmatched_is_silent() {
        test_timeout! {
            let env = fixture();
            seed_queue_inputs(&env);
            env.exec(R88Q_CONTRACT_QUEUE_LISTENER).unwrap();
            use wow_ui_sim::c_api::store_glue_model::receive_queue_response;
            receive_queue_response(&env, &[99], 12).unwrap();
            env.exec("assert(#R88qSupplementQueue == 0)").unwrap();
            receive_queue_response(&env, &[21], -17).unwrap();
            receive_queue_response(&env, &[43], 29).unwrap();
            receive_queue_response(&env, &[65], -31).unwrap();
            env.exec(R88Q_CONTRACT_QUEUE_RESULTS).unwrap();
            env.exec(R88Q_CONTRACT_RECORDS).unwrap();
        }
    }
    fn service_update(env: &WowLuaEnv, guid: &str, permitted: Option<bool>) {
        use wow_ui_sim::c_api::store_glue_model::receive_service_update;
        let record = VasPurchaseRecord {
            product_id: 189,
            state: 6,
            errors: vec![-37, 0],
        };
        receive_service_update(env, guid.into(), record, permitted).unwrap();
    }
    #[test]
    fn supplemental_service_update_requires_explicit_host_permission() {
        test_timeout! {
            let env = fixture();
            env.state().borrow_mut().store_glue.callbacks.state_changed = true;
            env.exec(R88Q_CONTRACT_SERVICE_LISTENER).unwrap();
            for permitted in [None, Some(false)] {
                service_update(&env, "Player-1-a1", permitted);
                service_update(&env, "Player-2-b2", permitted);
                service_update(&env, "Player-3-c3", permitted);
                env.exec(R88Q_CONTRACT_RECORDS).unwrap();
                env.exec("assert(#R88qSupplementService == 0)").unwrap();
            }
            service_update(&env, "Player-1-a1", Some(true));
            service_update(&env, "Player-2-b2", Some(true));
            env.exec(R88Q_CONTRACT_SERVICE_RESULTS).unwrap();
        }
    }
    fn publish_secret(env: &WowLuaEnv) {
        let loader = env.loader_env();
        let mut lua = loader.rilua_mut();
        let value = rilua::table_security::wrap_host_secret_string(lua.state_mut(), "Player-1-a1");
        lua.state_mut().push(value);
        lua.set_global_val("R88qSecret", value).unwrap();
        lua.state_mut().pop();
    }
}
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_RECORDS: &str = r#"
    local a, ae, ap = CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')
    local b, be, bp = CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')
    local n, ne = CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')
    assert(a==3 and ap.productID==2003 and ae[1]==17 and ae[2]==0 and ae[3]==-4)
    assert(b==4 and bp.productID==189 and type(be)=='table' and #be==0)
    assert(n==0 and type(ne)=='table' and #ne==0)
"#;
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_ARGUMENTS: &str = r#"
    local function reject(...)
        for _, api in ipairs({
            {C_StoreGlue.GetVASPurchaseStateInfo,'Usage: local productID, state, errors = C_StoreGlue.GetVASPurchaseStateInfo(guid)'},
            {C_StoreGlue.RequestCharacterQueueTime,'Usage: C_StoreGlue.RequestCharacterQueueTime(guid)'},
        }) do
            local ok,err=pcall(api[1],...)
            assert(not ok and type(err)=='string' and err:find(api[2],1,true))
        end
    end
    reject();reject(nil);reject(false);reject({});reject(function()end)
    reject(coroutine.create(function()end))
    if newproxy then reject(newproxy()) end -- Actual userdata only where the VM exposes it.
    for _, args in ipairs({{17,0,0},{29,0,0}}) do
        local product,state,errors=C_StoreGlue.GetVASPurchaseStateInfo(args[1],false,{})
        assert(product==args[2] and state==args[3] and type(errors)=='table' and #errors==0)
        assert(select('#',C_StoreGlue.RequestCharacterQueueTime(args[1],false,{}))==0)
    end
    for _, setter in ipairs({C_StoreSecure.SetDisconnectOnLogout,C_StoreSecure.SetVASProductReady}) do
        assert(not pcall(setter));assert(not pcall(setter,nil))
        for _, truthy in ipairs({0,'',{},true}) do assert(select('#',setter(truthy,'ignored'))==0) end
        assert(select('#',setter(false))==0)
    end
"#;
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_SIGNED_PUBLICATION: &str = r#"
    assert(type(__secureenv)=='table')
    assert(type(rawget(__secureenv,'C_StoreGlue'))=='table')
    assert(type(rawget(__secureenv,'C_StoreSecure'))=='table')
    for _, ns in ipairs({C_StoreGlue,__secureenv.C_StoreGlue}) do
        local p,s,e=ns.GetVASPurchaseStateInfo('Player-4-d4')
        assert(p==-27 and s==-9 and #e==3 and e[1]==-8 and e[2]==0 and e[3]==9)
        local pa,sa=ns.GetVASPurchaseStateInfo('Player-1-a1')
        local pb,sb=ns.GetVASPurchaseStateInfo('Player-2-b2')
        local pn,sn,en=ns.GetVASPurchaseStateInfo('Player-3-c3')
        assert(pa==2003 and sa==3 and pb==189 and sb==4 and pn==0 and sn==0 and #en==0)
        assert(type(ns.GetDisconnectOnLogout)=='function' and type(ns.GetVASProductReady)=='function')
        assert(type(ns.ClearVASProductReady)=='function' and type(ns.RequestCharacterQueueTime)=='function')
        assert(type(ns.UpdateVASPurchaseStates)=='function')
        for _, name in ipairs({'GetVASPurchaseStateInfo','GetDisconnectOnLogout','GetVASProductReady',
                'ClearVASProductReady','RequestCharacterQueueTime','UpdateVASPurchaseStates'}) do
            assert(type(rawget(ns,name))=='function')
        end
    end
    __secureenv.C_StoreSecure.SetVASProductReady(true)
    assert(C_StoreGlue.GetVASProductReady(nil,{},false))
    C_StoreGlue.ClearVASProductReady()
    assert(not __secureenv.C_StoreGlue.GetVASProductReady())
    __secureenv.C_StoreSecure.SetDisconnectOnLogout(true)
    assert(C_StoreGlue.GetDisconnectOnLogout(false))
    C_StoreSecure.SetDisconnectOnLogout(false)
    assert(not __secureenv.C_StoreGlue.GetDisconnectOnLogout())
"#;
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_RESTRICTED: &str = r#"
    -- Explicit restriction metadata, not Lua taint, must precede missing-argument errors.
    assert(select('#',C_StoreSecure.SetVASProductReady())==0)
    assert(select('#',C_StoreSecure.SetVASProductReady(true))==0)
    assert(select('#',C_StoreSecure.SetDisconnectOnLogout(nil))==0)
    assert(select('#',C_StoreSecure.SetDisconnectOnLogout(false))==0)
"#;
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_SECRET_MODE_ONE: &str = r#"
    local p,s,e=C_StoreGlue.GetVASPurchaseStateInfo(R88qSecret)
    assert(p==2003 and s==3 and e[1]==17)
    local function denied()
        local ok,err=pcall(C_StoreGlue.GetVASPurchaseStateInfo,R88qSecret)
        assert(not ok and err:find('Secret values are only allowed during untainted execution',1,true))
    end
    debug.setobjecttaint(denied,'R88qContractFixture');denied()
"#;

#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_QUEUE_LISTENER: &str = r#"
    R88qSupplementQueue = {}
    local frame = CreateFrame('Frame')
    frame:RegisterEvent('VAS_CHARACTER_QUEUE_STATUS_UPDATE')
    frame:SetScript('OnEvent', function(self, event, ...)
        local guid, value = ...
        table.insert(R88qSupplementQueue, {argc=select('#',...), guid=guid, value=value})
    end)
    R88qSupplementQueueFrame = frame
"#;
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_QUEUE_RESULTS: &str = r#"
    assert(#R88qSupplementQueue == 3)
    local a,b,empty = unpack(R88qSupplementQueue)
    assert(a.argc==2 and a.guid=='Player-1-a1' and a.value==-17)
    assert(b.argc==2 and b.guid=='Player-2-b2' and b.value==29)
    assert(empty.argc==2 and empty.guid==nil and empty.value==-31)
"#;
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_SERVICE_LISTENER: &str = r#"
    R88qSupplementService = {}
    local frame = CreateFrame('Frame')
    frame:RegisterEvent('VAS_CHARACTER_STATE_CHANGED')
    frame:SetScript('OnEvent', function(self, event)
        local a = CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')
        local b = CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')
        local absent = CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')
        table.insert(R88qSupplementService, {event=event, a=a, b=b, absent=absent})
    end)
    R88qSupplementServiceFrame = frame
"#;
#[cfg(all(feature = "optional-tests", modern_retail_api))]
const R88Q_CONTRACT_SERVICE_RESULTS: &str = r#"
    assert(#R88qSupplementService==2)
    local first,second = unpack(R88qSupplementService)
    assert(first.event=='VAS_CHARACTER_STATE_CHANGED' and first.a==6 and first.b==4 and first.absent==0)
    assert(second.event=='VAS_CHARACTER_STATE_CHANGED' and second.a==6 and second.b==6 and second.absent==0)
    for _,guid in ipairs({'Player-1-a1','Player-2-b2'}) do
        local state,errors,product = CharacterSelectListUtil.GetVASInfoForGUID(guid)
        assert(state==6 and product.productID==189 and #errors==2 and errors[1]==-37 and errors[2]==0)
    end
"#;

// R88w native contracts exercised through selected original Glue consumers.
// R88w consumer/assertion bodies stay identical across the thin host-route adapters.
#[cfg(all(feature = "optional-tests", modern_retail_api))]
mod storeglue_r88w {
    use super::*;
    use wow_ui_sim::c_api::store_glue_model::VasPurchaseRecord;
    const A: &str = "Player-1-a1";
    const B: &str = "Player-2-b2";
    const N: &str = "Player-3-c3";
    fn record(product_id: i32, state: i32, errors: &[i32]) -> VasPurchaseRecord {
        VasPurchaseRecord {
            product_id,
            state,
            errors: errors.to_vec(),
        }
    }
    fn fixture() -> common::LockedEnv {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        seed_r88q_product_inputs(&env);
        {
            let mut sim = env.state().borrow_mut();
            let s = &mut sim.store_glue;
            s.purchase_states = [
                (A.into(), record(2003, 3, &[17, 0, -4])),
                (B.into(), record(189, 4, &[0, 29])),
            ]
            .into_iter()
            .collect();
            s.purchase_errors = vec![91];
        }
        r88w_input::seed_guid_aliases(&env);
        r88w_input::install_callbacks(&env);
        env.exec(R88W_RECORDS).unwrap(); // Original consumer before assertions/routes.
        env.exec(R88W_LISTENER).unwrap();
        env
    }
    fn copied(env: &WowLuaEnv) -> Vec<i32> {
        env.state().borrow().store_glue.purchase_errors.clone()
    }
    #[test]
    fn error_notification_is_zero_payload_before_record_removal_including_lookup_miss() {
        test_timeout! {
            let env=fixture();
            r88w_input::remove(&env,A,0,vec![51,0,-4]);
            env.exec("R88wCountAfterA=#R88wEvents").unwrap();
            r88w_input::remove(&env,B,1,vec![-37,0]);
            env.exec("R88wCountAfterB=#R88wEvents").unwrap();
            r88w_input::remove(&env,N,0,vec![81]);
            env.exec("assert(R88wCountAfterA==2); assert(R88wEvents[1].event=='STORE_VAS_PURCHASE_ERROR' and R88wEvents[1].argc==0 and R88wEvents[1].a==3 and R88wEvents[1].b==4); assert(R88wEvents[2].event=='VAS_CHARACTER_STATE_CHANGED' and R88wEvents[2].a==0 and R88wEvents[2].b==4)").unwrap();
            env.exec("assert(R88wCountAfterB==4); assert(R88wEvents[3].event=='STORE_VAS_PURCHASE_ERROR' and R88wEvents[3].argc==0 and R88wEvents[3].b==4); assert(R88wEvents[4].event=='VAS_CHARACTER_STATE_CHANGED' and R88wEvents[4].b==0)").unwrap();
            env.exec("assert(#R88wEvents==5); assert(R88wEvents[5].event=='STORE_VAS_PURCHASE_ERROR' and R88wEvents[5].argc==0 and R88wEvents[5].n==0)").unwrap();
        }
    }
    #[test]
    fn native_shared_error_copy_gate_replaces_and_clears_independently_of_record_match() {
        test_timeout! {
            let env=fixture();
            let mut snapshots=Vec::new();
            for (state,errors) in [(0,vec![0,29]),(1,vec![51,0,-4]),(0,vec![-37]),(1,vec![]),(0,vec![19])] {
                r88w_input::remove(&env,N,state,errors);
                snapshots.push(copied(&env));
                env.exec("R88wGateCounts=R88wGateCounts or {}; table.insert(R88wGateCounts,#R88wEvents)").unwrap();
            }
            r88w_input::service(&env,N,record(189,4,&[23]),None);
            let cleared=copied(&env);
            env.exec("table.insert(R88wGateCounts,#R88wEvents)").unwrap();
            assert!(snapshots[0].is_empty());
            env.exec("assert(R88wGateCounts[1]==0)").unwrap();
            assert_eq!(snapshots[1],vec![51,0,-4]);
            assert_eq!(snapshots[2],vec![-37]);
            assert!(snapshots[3].is_empty());
            assert!(cleared.is_empty());
            env.exec(R88W_RECORDS).unwrap();
        }
    }
    #[test]
    fn bulk_state_changed_is_single_zero_payload_after_full_replacement_and_empty_list() {
        test_timeout! {
            let env=fixture();
            r88w_input::bulk(&env,vec![(A.into(),record(189,6,&[31])),(B.into(),record(2003,2,&[-23]))]);
            env.exec("R88wBulkA=CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1'); R88wBulkB=CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2'); R88wBulkCount=#R88wEvents").unwrap();
            r88w_input::bulk(&env,vec![]);
            env.exec("assert(R88wBulkA==6 and R88wBulkB==2); assert(R88wBulkCount==1 and R88wEvents[1].argc==0 and R88wEvents[1].a==6 and R88wEvents[1].b==2 and R88wEvents[1].n==0)").unwrap();
            env.exec("assert(#R88wEvents==2 and R88wEvents[2].argc==0 and R88wEvents[2].a==0 and R88wEvents[2].b==0)").unwrap();
        }
    }
    #[test]
    fn removal_state_changed_is_zero_payload_only_after_matching_removal() {
        test_timeout! {
            let env=fixture();
            r88w_input::remove(&env,N,0,vec![]);
            r88w_input::remove(&env,A,0,vec![]);
            r88w_input::remove(&env,B,1,vec![]);
            env.exec("assert(#R88wEvents==2); for _,event in ipairs(R88wEvents) do assert(event.event=='VAS_CHARACTER_STATE_CHANGED' and event.argc==0 and event.n==0) end; assert(R88wEvents[1].a==0 and R88wEvents[1].b==4); assert(R88wEvents[2].a==0 and R88wEvents[2].b==0)").unwrap();
        }
    }
    #[test]
    fn service_state_changed_is_zero_payload_after_permitted_update_only() {
        test_timeout! {
            let env=fixture();
            r88w_input::service(&env,N,record(189,6,&[31]),None);
            r88w_input::service(&env,A,record(189,6,&[31]),Some(true));
            r88w_input::service(&env,B,record(2003,2,&[-23]),Some(true));
            env.exec("assert(#R88wEvents==2); for _,event in ipairs(R88wEvents) do assert(event.event=='VAS_CHARACTER_STATE_CHANGED' and event.argc==0 and event.n==0) end; assert(R88wEvents[1].a==6 and R88wEvents[1].b==4); assert(R88wEvents[2].a==6 and R88wEvents[2].b==2)").unwrap();
        }
    }
    fn probe_reader(env: &WowLuaEnv, label: &str, guid: &str, input: Vec<i32>) -> Vec<i32> {
        env.state().borrow_mut().store_glue.purchase_errors = input;
        env.exec(&format!("R88wProbeReader({label:?},{guid:?})"))
            .unwrap();
        copied(env)
    }
    #[test]
    fn shared_error_reader_original_message_consumer_sees_sorted_unique_snapshots() {
        test_timeout! {
            let env=fixture();
            env.exec(R88W_READER_CAPTURE).unwrap();
            let a=probe_reader(&env,"a",A,vec![-3,-7,-3]);
            let b=probe_reader(&env,"b",B,vec![-2,-11,-2,-11]);
            let absent=probe_reader(&env,"n",N,vec![]);
            // Every original-consumer invocation and both direct reads ran before assertions.
            env.exec(R88W_READER_ASSERT).unwrap();
            assert_eq!(a.len(),3); assert_eq!(&a[..2],&[-7,-3]);
            assert_eq!(b.len(),4); assert_eq!(&b[..2],&[-11,-2]);
            assert!(absent.is_empty()); // Compacted tail values deliberately unspecified.
            env.exec(R88W_RECORDS).unwrap();
        }
    }
    #[test]
    fn shared_error_reader_entry_rejection_returns_no_values_without_reading_source() {
        test_timeout! {
            let env=fixture();
            r88w_input::set_entry_rejected(&env,true);
            let a=denied_probe(&env,A,vec![-3,-7,-3]);
            let b=denied_probe(&env,B,vec![-2,-11,-2,-11]);
            let n=denied_probe(&env,N,vec![]);
            r88w_input::set_entry_rejected(&env,false);
            env.exec("assert(#R88wDeniedResults==3); for _,r in ipairs(R88wDeniedResults) do assert(not r.original[1] and r.count[1] and r.count[2]==0) end").unwrap();
            assert_eq!(a,vec![-3,-7,-3]);
            assert_eq!(b,vec![-2,-11,-2,-11]);
            assert!(n.is_empty());
            env.exec(R88W_RECORDS).unwrap();
        }
    }
    fn denied_probe(env: &WowLuaEnv, guid: &str, input: Vec<i32>) -> Vec<i32> {
        env.state().borrow_mut().store_glue.purchase_errors = input;
        env.exec(&format!("R88wDeniedResults=R88wDeniedResults or {{}}; table.insert(R88wDeniedResults,{{original={{pcall(VASErrorData_GetCombinedMessage,{guid:?})}},count={{pcall(function() return select('#',C_StoreSecure.GetVASErrors()) end)}}}})")).unwrap();
        copied(env)
    }
    #[test]
    fn shared_error_reader_sorts_source_before_pending_error_without_reducing_count() {
        test_timeout! {
            let env=fixture();
            let a=pending_probe(&env,A,vec![-3,-7,-3]);
            let b=pending_probe(&env,B,vec![-2,-11,-2,-11]);
            let n=pending_probe(&env,N,vec![]);
            env.state().borrow_mut().store_glue.pending_error=None;
            env.exec("for _,v in ipairs(R88wPendingResults) do assert(not v[1] and tostring(v[2]):find('host-reader-pending',1,true)) end; assert(#R88wPendingResults==3)").unwrap();
            assert_eq!(a.len(),3); assert_eq!(&a[..2],&[-7,-3]);
            assert_eq!(b.len(),4); assert_eq!(&b[..2],&[-11,-2]);
            assert!(n.is_empty());
            env.exec(R88W_RECORDS).unwrap();
        }
    }
    fn pending_probe(env: &WowLuaEnv, guid: &str, input: Vec<i32>) -> Vec<i32> {
        {
            let mut sim = env.state().borrow_mut();
            sim.store_glue.purchase_errors = input;
            sim.store_glue.pending_error = Some("host-reader-pending".into());
        }
        env.exec(&format!("R88wPendingResults=R88wPendingResults or {{}}; table.insert(R88wPendingResults,{{pcall(VASErrorData_GetCombinedMessage,{guid:?})}})")).unwrap();
        copied(env)
    }

    const R88W_LISTENER: &str = r#"
    R88wEvents={}
    local frame=CreateFrame('Frame')
    frame:RegisterEvent('STORE_VAS_PURCHASE_ERROR')
    frame:RegisterEvent('VAS_CHARACTER_STATE_CHANGED')
    frame:SetScript('OnEvent',function(self,event,...)
        local a=CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')
        local b=CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')
        local n=CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')
        table.insert(R88wEvents,{event=event,argc=select('#',...),a=a,b=b,n=n})
    end)
    R88wFrame=frame
"#;
    const R88W_READER_CAPTURE: &str = r#"
    R88wReaderResults={}
    function R88wProbeReader(label,guid)
        local result={original={pcall(VASErrorData_GetCombinedMessage,guid)}}
        local function read() return select('#',C_StoreSecure.GetVASErrors()), C_StoreSecure.GetVASErrors() end
        result.first={pcall(read)}
        result.second={pcall(read)}
        if result.first[1] and type(result.first[3])=='table' then result.first[3][1]=999 end
        result.independent={pcall(read)}
        R88wReaderResults[label]=result
    end
"#;
    const R88W_READER_ASSERT: &str = r#"
    local source=debug.getinfo(VASErrorData_GetCombinedMessage,'S')
    assert(source.source:find('VASErrorLookup.lua',1,true) and source.linedefined==365)
    for _,case in ipairs({{'a',{-7,-3}},{'b',{-11,-2}},{'n',{}}}) do
        local result=R88wReaderResults[case[1]]
        local expected=case[2]
        local messages={}
        for _,value in ipairs(expected) do table.insert(messages,VASErrorData_GetMessage(value,nil)) end
        local message=table.concat(messages,'\n')
        if message=='' then message=BLIZZARD_STORE_VAS_ERROR_OTHER end
        assert(result.original[1] and result.original[2]==message)
        for _,snapshot in ipairs({result.second,result.independent}) do
            assert(snapshot[1] and snapshot[2]==1 and type(snapshot[3])=='table')
            assert(#snapshot[3]==#expected)
            for i,value in ipairs(expected) do assert(snapshot[3][i]==value) end
        end
        assert(result.first[1] and result.first[2]==1 and type(result.first[3])=='table')
    end
"#;

    const R88W_RECORDS: &str = r#"
    local a, ae, ap = CharacterSelectListUtil.GetVASInfoForGUID('Player-1-a1')
    local b, be, bp = CharacterSelectListUtil.GetVASInfoForGUID('Player-2-b2')
    local n, ne = CharacterSelectListUtil.GetVASInfoForGUID('Player-3-c3')
    assert(a==3 and ap.productID==2003 and ae[1]==17 and ae[2]==0 and ae[3]==-4)
    assert(b==4 and bp.productID==189 and type(be)=='table' and #be==0)
    assert(n==0 and type(ne)=='table' and #ne==0)
"#;

    mod r88w_input {
        use super::*;
        use wow_ui_sim::c_api::store_glue_model::{self as model, VasPurchaseRecord};
        pub fn install_callbacks(env: &WowLuaEnv) {
            env.state().borrow_mut().store_glue.callbacks.state_changed = true;
            // #1310: actual callback-present seam, not a replacement event producer.
            env.state().borrow_mut().store_glue.callbacks.purchase_error = true;
        }
        pub fn set_entry_rejected(env: &WowLuaEnv, rejected: bool) {
            // #1310: actual neutral entry-check result, not a replacement getter.
            env.state()
                .borrow_mut()
                .store_glue
                .vas_errors_entry_rejected = rejected;
        }
        pub fn seed_guid_aliases(env: &WowLuaEnv) {
            // Ordinary host keys are parsed by production; no fixture aliases.
            env.state()
                .borrow_mut()
                .store_glue
                .opaque_guid_aliases
                .clear();
        }
        pub fn remove(env: &WowLuaEnv, guid: &str, state: i32, errors: Vec<i32>) {
            assert!(matches!(state, 0 | 1));
            model::receive_removal(env, guid, errors).unwrap();
        }
        pub fn bulk(env: &WowLuaEnv, records: Vec<(String, VasPurchaseRecord)>) {
            model::receive_bulk(env, records).unwrap();
        }
        pub fn service(
            env: &WowLuaEnv,
            guid: &str,
            record: VasPurchaseRecord,
            permitted: Option<bool>,
        ) {
            model::receive_service_update(env, guid.into(), record, permitted).unwrap();
        }
    }
}

// Original-consumer integration, R88w.w2 / disposition #1310. Draft, uncompiled.
#[cfg(all(feature = "optional-tests", modern_retail_api))]
mod storeglue_r88w_guid {
    use super::*;
    fn fixture(a: &str, b: &str) -> common::LockedEnv {
        let env = load_blizzard_screen(ScreenKind::CharacterSelect);
        seed_r88q_product_inputs(&env);
        input::seed(&env, a, b);
        env.exec(CAPTURE).unwrap();
        env
    }
    fn capture(env: &WowLuaEnv, text: &str, expected: i32) {
        env.exec(&format!("R88wGUIDCapture({text:?},{expected})"))
            .unwrap();
    }
    fn check(env: &WowLuaEnv) {
        env.exec(ASSERT).unwrap();
    }
    #[test]
    fn ordinary_ascii_case_and_numeric_spelling_reach_two_original_records() {
        test_timeout! {
            let env=fixture("Player-1-a1","Player-2-b2");
            capture(&env,"pLaYeR-0001-00A1",1);
            capture(&env,"PLAYER-0002-0xB2",2);
            capture(&env,"Player-3-c3",0);
            check(&env);
        }
    }
    #[test]
    fn player_native_trailing_and_hex_prefix_advance_examples_reach_original_records() {
        test_timeout! {
            let env=fixture("Player-1-12","Player-2-0");
            capture(&env,"Player-1-12-FF",1);
            capture(&env,"Player-2-0xZ",2);
            capture(&env,"Player-3-c3",0);
            check(&env);
        }
    }
    #[test]
    fn party_zero_hex_and_verified_lmmparty_kind_alias_reach_original_records() {
        test_timeout! {
            let env=fixture("Party-1-2-0","Party-3-4-a1");
            capture(&env,"Party-1-2-Z",1);
            capture(&env,"LMMParty-3-4-A1",2);
            capture(&env,"Party-5-6-c3",0);
            check(&env);
        }
    }
    #[test]
    fn opaque_exact_case_wrapping_and_empty_alias_fallback_reach_original_records() {
        test_timeout! {
            let env=fixture("Player-1-a1","Player-2-b2");
            input::opaque_aliases(&env,"Player-1-a1","Player-2-b2");
            capture(&env,"Opaque-4294967297",1);
            capture(&env,"Opaque-4294967298",2);
            capture(&env,"Opaque-1",1);
            capture(&env,"Opaque-2",2);
            for absent in ["Opaque-3","Opaque-4","opaque-1","Opaque-1Z","Opaque-"] {
                capture(&env,absent,0);
            }
            check(&env);
        }
    }
    #[test]
    fn bounded_player_and_party_decimal_limits_do_not_fabricate_matching_records() {
        test_timeout! {
            let env=fixture("Player-65535-a1","Party-65535-4294967295-b2");
            capture(&env,"PLAYER-65535-A1",1);
            capture(&env,"party-65535-4294967295-B2",2);
            for absent in ["Player-65536-a1","Party-65536-4294967295-b2",
                    "Party-65535-4294967296-b2","Player-3-c3"] {
                capture(&env,absent,0);
            }
            check(&env);
        }
    }
    const CAPTURE: &str = r#"
        R88wGUIDResults={}
        function R88wGUIDCapture(text,expected)
            local original={pcall(CharacterSelectListUtil.GetVASInfoForGUID,text)}
            local direct={pcall(C_StoreGlue.GetVASPurchaseStateInfo,text)}
            table.insert(R88wGUIDResults,{original=original,direct=direct,expected=expected})
        end
    "#;
    const ASSERT: &str = r#"
        local source=debug.getinfo(CharacterSelectListUtil.GetVASInfoForGUID,'S')
        assert(source.source:find('CharacterSelectListUtil.lua',1,true))
        local observedA,observedB,observedAbsent=false,false,false
        for _,row in ipairs(R88wGUIDResults) do
            local o,d=row.original,row.direct
            assert(o[1] and d[1])
            local product,state,errors=d[2],d[3],d[4]
            assert(type(errors)=='table' and o[2]==state and type(o[3])=='table')
            if row.expected==1 then
                observedA=true
                assert(product==2003 and state==3 and o[4].productID==2003)
                assert(#errors==3 and errors[1]==17 and errors[2]==0 and errors[3]==-4)
                assert(#o[3]==3 and o[3][1]==17 and o[3][2]==0 and o[3][3]==-4)
            elseif row.expected==2 then
                observedB=true
                assert(product==189 and state==4 and o[4].productID==189 and #errors==0 and #o[3]==0)
            else
                observedAbsent=true
                assert(product==0 and state==0 and #errors==0 and #o[3]==0)
            end
        end
        assert(observedA and observedB and observedAbsent)
    "#;
    // RED: exact canonical aliases only. Never seed the alternate spellings being tested.
    // GREEN: replace only this input representation with typed identity/opaque-key setup.
    mod input {
        use super::*;
        use wow_ui_sim::c_api::store_glue_model::VasPurchaseRecord;
        pub fn seed(env: &WowLuaEnv, a: &str, b: &str) {
            let mut sim = env.state().borrow_mut();
            let store = &mut sim.store_glue;
            store.purchase_states.clear();
            store.opaque_guid_aliases.clear();
            for (guid, product_id, state, errors) in
                [(a, 2003, 3, vec![17, 0, -4]), (b, 189, 4, vec![0, 29])]
            {
                store.purchase_states.insert(
                    guid.into(),
                    VasPurchaseRecord {
                        product_id,
                        state,
                        errors,
                    },
                );
            }
        }
        pub fn opaque_aliases(env: &WowLuaEnv, a: &str, b: &str) {
            use wow_ui_sim::c_api::store_guid::{Outcome, parse};
            let mut sim = env.state().borrow_mut();
            for (key, text) in [(1, a), (2, b)] {
                let Outcome::Known(identity) = parse(text.as_bytes()) else {
                    panic!("fixture requires a known ordinary GUID");
                };
                sim.store_glue
                    .opaque_guid_aliases
                    .insert(key, Some(identity));
            }
            sim.store_glue.opaque_guid_aliases.insert(3, None);
        }
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn original_character_undelete_button_tracks_supplied_status() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.exec(
        r#"
        assert(C_AddOns.IsAddOnLoaded("Blizzard_GlueXML"))
        assert(CharacterSelect:IsEventRegistered("CHARACTER_UNDELETE_STATUS_CHANGED"))
        local button = CharSelectUndeleteCharacterButton
        A_Admin.SetCharacterUndeleteStatus(true, false, 900, 0)
        assert(button:IsEnabled())
        assert(CHARACTER_UNDELETE_COOLDOWN == 900)
        assert(CHARACTER_UNDELETE_COOLDOWN_REMAINING == 0)
        A_Admin.SetCharacterUndeleteStatus(true, true, 1800, 450)
        assert(not button:IsEnabled())
        assert(CHARACTER_UNDELETE_COOLDOWN == 1800)
        assert(CHARACTER_UNDELETE_COOLDOWN_REMAINING == 450)
        A_Admin.SetCharacterUndeleteStatus(true, false, 600, 0)
        assert(button:IsEnabled())
    "#,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-retail")]
fn original_character_header_shows_requested_timerunning_season() {
    use wow_ui_sim::c_api::c_login::character_roster::CharacterSlot;
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.set_screen_mode(ScreenKind::Login);
    let account = env
        .state()
        .borrow()
        .bnet_friends
        .iter()
        .flat_map(|friend| &friend.game_accounts)
        .find(|account| account.client_program == "WoW")
        .unwrap()
        .clone();
    env.state().borrow_mut().glue_login.characters = vec![CharacterSlot::from(account)];
    for season in [None, Some(37), Some(0)] {
        env.state().borrow_mut().glue_login.characters[0]
            .record
            .as_mut()
            .unwrap()
            .timerunning_season_id = season;
        env.exec(r#"
            local header = CreateFrame('Button', nil, UIParent, 'CharacterHeaderFrameTemplate')
            CharacterSelect.selectedIndex = 1
            header:Initialize(1)
            assert(header.basicCharacterInfo and header.basicCharacterInfo.guid == GetCharacterGUID(1))
            HeaderTimerunningShown = header.TimerunningIcon:IsShown()
        "#).unwrap();
        assert_eq!(
            env.eval::<bool>("return HeaderTimerunningShown").unwrap(),
            season.is_some_and(|id| id != 0)
        );
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn original_upgrade_banner_follows_supplied_account_offer() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.exec(
        r#"
        assert(not IsTrialAccount() and not IsVeteranTrialAccount())
        A_Admin.SetGlobalObservations('{"showExpansionUpgradeBanner":false}')
        local _, show, title = AccountUpgradePanel_GetBannerInfo()
        assert(not show and title == nil)
        A_Admin.SetGlobalObservations('{"showExpansionUpgradeBanner":true,"upgradeExpansionLevel":11}')
        local _, show, title, features = AccountUpgradePanel_GetBannerInfo()
        assert(show and title == UPGRADE_ACCOUNT_SHORT and type(features) == 'table')
        A_Admin.SetGlobalObservations('{"showExpansionUpgradeBanner":false}')
        assert(not select(2, AccountUpgradePanel_GetBannerInfo()))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_upgrade_panel_uses_supplied_upgrade_expansion_cap() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.exec(
        r#"
        assert(not IsTrialAccount())
        assert(GetMinimumExpansionLevel() < 3)
        assert(GetClampedCurrentExpansionLevel() >= 4)
        A_Admin.SetGlobalObservations('{"upgradeExpansionLevel":3}')
        assert(select(2, AccountUpgradePanel_GetDisplayExpansionLevel()) == 3)
        A_Admin.SetGlobalObservations('{"upgradeExpansionLevel":4}')
        assert(select(2, AccountUpgradePanel_GetDisplayExpansionLevel()) == 4)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_upgrade_banner_projects_supplied_expansion_display() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.exec(r#"
        local function check(kit, text, icon)
            local data = ('{"showExpansionUpgradeBanner":true,"upgradeExpansionLevel":4,"expansionDisplayRecords":[{"expansionLevel":4,"info":{"logo":0,"banner":"","features":[{"icon":%d,"text":"%s"}],"highResBackgroundID":0,"lowResBackgroundID":0,"textureKit":"%s"}}]}'):format(icon, text, kit)
            A_Admin.SetGlobalObservations(data)
            local _, show, title, features, textureKit, level = AccountUpgradePanel_GetBannerInfo()
            assert(show and title == UPGRADE_ACCOUNT_SHORT and level == 4)
            assert(textureKit == kit and #features == 1)
            assert(features[1].text == text and features[1].icon == icon)
        end
        check('TestKitOne', 'First feature', 12345)
        check('TestKitTwo', 'Second feature', 67890)
        A_Admin.SetGlobalObservations('{"showExpansionUpgradeBanner":true,"expansionDisplayRecords":[]}')
        assert(not select(2, AccountUpgradePanel_GetBannerInfo()))
    "#).unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn original_character_list_tooltip_uses_supplied_warband_group_cap() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.exec(r#"
        local parent = CreateFrame('Frame', nil, UIParent)
        parent:Hide()
        for _, cap in ipairs({3, 6}) do
            A_Admin.SetGlobalObservations(('{"maxWarbandGroupCount":%d}'):format(cap))
            local list = CreateFrame('Frame', nil, parent, 'CharacterSelectListTemplate')
            assert(list.AddGroupButton.disabledTooltip == ADD_CHARACTER_GROUP_TOOLTIP_DISABLED:format(cap))
        end
    "#).unwrap();
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_character_create_mode_shows_supplied_beginner_tutorial() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    for enabled in [false, true] {
        env.state().borrow_mut().character_create_beginner_mode = enabled;
        let shown: bool = env.eval(r#"
            assert(debug.getinfo(CharacterCreateMixin.SetMode, 'S').source:find('Blizzard_CharacterCreate.lua', 1, true))
            local function noop() end
            local consumer = { ResetSubjectRotation = noop, IsMode = function() return false end,
                EnableZoneChoiceMode = noop, UpdateForwardButton = noop, UpdateBackButton = noop }
            -- Both selected source files define the private customization mode as 2.
            CharacterCreateMixin.SetMode(consumer, 2)
            return CharacterCreateFrame.NewPlayerTutorial:IsShown()
        "#).unwrap();
        assert_eq!(shown, enabled);
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_character_create_faction_tracks_supplied_template_selection() {
    let env = load_blizzard_screen_before_workarounds(ScreenKind::CharacterCreate, |env| {
        env.exec(
            "OriginalCreateFaction = CharacterCreateRaceAndClassMixin.GetCreateCharacterFaction",
        )
        .unwrap();
    });
    env.exec(r#"
        CharacterCreateFrame.ZoneChoiceFrame.useNPE = false
        assert(not CharacterCreateFrame:HasService() and not C_CharacterCreation.IsTimerunningEnabled())
    "#).unwrap();
    for (using, forcing, expected) in [
        (false, false, None),
        (true, false, Some(2)),
        (false, true, Some(2)),
    ] {
        {
            let mut state = env.state().borrow_mut();
            state.character_create_using_template = using;
            state.character_create_forcing_template = forcing;
        }
        let faction: Option<i32> = env.eval(r#"
            assert(debug.getinfo(OriginalCreateFaction, 'S').source:find('Blizzard_CharacterCreate.lua', 1, true))
            local consumer = { selectedRaceData = { isNeutralRace = true }, selectedClassData = {},
                selectedFaction = 2, ClassTrialCheckButton = { Button = CreateFrame('CheckButton') } }
            return OriginalCreateFaction(consumer)
        "#).unwrap();
        assert_eq!(faction, expected);
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_trial_boost_eligibility_tracks_supplied_creation_restrictions() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    // Supply the independent native service decision: the nonzero native service
    // feature-table path remains unmodeled. Do not replace the consumer or its restriction queries.
    env.exec(r#"
        assert(debug.getinfo(CharacterServices_CanTrialBoostCharacter, 'S').source:find('CharacterServices.lua', 1, true))
        C_CharacterServices.IsTrialBoostEnabled = function() return true end
        assert(not IsKioskGlueEnabled())
        assert(not C_GameRules.IsGameRuleActive(Enum.GameRule.FullCharacterCreateDisabled))
    "#).unwrap();
    for (new_player, trial, allowed) in [
        (false, false, true),
        (true, false, false),
        (false, true, false),
    ] {
        {
            let mut state = env.state().borrow_mut();
            state.character_create_new_player_restricted = new_player;
            state.character_create_trial_account_restricted = trial;
        }
        let actual: bool = env
            .eval("return CharacterServices_CanTrialBoostCharacter()")
            .unwrap();
        assert_eq!(actual, allowed);
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_creation_race_validation_tracks_supplied_blocks() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    for blocked in [1, 2] {
        env.state().borrow_mut().character_create_blocked_races =
            [(blocked, "Scenario race unavailable".into())].into();
        let valid: (bool, bool) = env
            .eval(
                r#"
            local frame = CharacterCreateFrame.RaceAndClassFrame
            frame:InitBlockedRaces()
            return frame:IsRaceValid(C_CharacterCreation.GetRaceDataByID(1), 'Alliance'),
                   frame:IsRaceValid(C_CharacterCreation.GetRaceDataByID(2), 'Horde')
        "#,
            )
            .unwrap();
        assert_eq!(valid, (blocked != 1, blocked != 2));
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_creation_class_tooltip_tracks_supplied_achievement_text() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    for (race, requirement) in [(1, "Scenario expedition"), (2, "Scenario campaign")] {
        env.state()
            .borrow_mut()
            .character_create_class_requirements
            .insert((race, 1), vec![requirement.into()]);
        let text: String = env.eval(&format!(r#"
            C_CharacterCreation.SetSelectedRace({race})
            local button = CreateFrame('CheckButton', nil, CharacterCreateFrame.RaceAndClassFrame, 'CharacterCreateClassButtonTemplate')
            local data = CopyTable(C_CharacterCreation.GetAvailableClasses()[1])
            data.enabled = false
            data.disabledReason = Enum.CreationClassDisabledReason.LockedByAchievement
            button:SetClass(data, 2)
            return button.tooltipLines[#button.tooltipLines].text
        "#)).unwrap();
        assert!(text.contains(requirement), "{text}");
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_creation_class_tooltip_tracks_supplied_valid_races() {
    use wow_ui_sim::c_api::c_character_creation::ClassRaceInput;
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    for (race, name, faction, excluded) in [
        (1, "Human", "Alliance", "Orc"),
        (2, "Orc", "Horde", "Human"),
    ] {
        env.state()
            .borrow_mut()
            .character_create_valid_races
            .insert(
                1,
                vec![ClassRaceInput {
                    race_id: race,
                    name: name.into(),
                    faction: faction.into(),
                    is_allied: false,
                    is_neutral: false,
                }],
            );
        let text: String = env.eval(r#"
            local button = CreateFrame('CheckButton', nil, CharacterCreateFrame.RaceAndClassFrame, 'CharacterCreateClassButtonTemplate')
            local data = CopyTable(C_CharacterCreation.GetAvailableClasses()[1])
            data.enabled = false
            data.disabledReason = Enum.CreationClassDisabledReason.InvalidForSelectedRace
            button:SetClass(data, 2)
            return button.tooltipLines[#button.tooltipLines].text
        "#).unwrap();
        assert!(text.contains(name) && !text.contains(excluded), "{text}");
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_warband_group_scene_tracks_supplied_records() {
    use wow_ui_sim::lua_api::globals::real::glue_state::CharacterGroupInput;
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for (id, name, scene, slots) in [(7, "Expedition", 12, 2), (9, "Campaign", 18, 3)] {
        env.state().borrow_mut().glue_state.character_groups = vec![CharacterGroupInput {
            group_id: id,
            name: name.into(),
            warband_scene_id: scene,
            random_warband_scene_id: scene,
            num_char_slots: slots,
            char_start_index: 1,
            is_collapsed: false,
        }];
        let actual: (i64, String, i64, i64) = env.eval(r#"
            local util = CharacterSelectListUtil
            assert(debug.getinfo(util.GetGroupWarbandSceneInfo, 'S').source:find('CharacterSelectListUtil.lua', 1, true))
            local groups = util.GetGroupWarbandSceneInfo()
            local group = groups[1] or {}
            return group.groupID or 0, group.name or '', group.warbandSceneID or 0, util.GetTotalGroupSlotCount()
        "#).unwrap();
        assert_eq!(
            actual,
            (
                i64::from(id),
                name.into(),
                i64::from(scene),
                i64::from(slots)
            )
        );
    }
}

/// Clicks the header of the first group row and returns the stored state, the shown state
/// of the row and the state in a new list.
#[cfg(modern_retail_api)]
const CLICK_GROUP_HEADER: &str = r#"
    local row
    CharacterSelectCharacterFrame.ScrollBox:ForEachFrame(function(frame)
        if frame.groupButtons then row = row or frame end
    end)
    assert(row, 'no group row')
    assert(row.Header:IsEnabled(), 'the header is disabled')
    row.Header:Click()
    local stored = GetCharacterListGroupsInfo()[1].isCollapsed
    local contents = row.Contents:IsShown()
    CharacterSelectCharacterFrame:UpdateCharacterSelection()
    local first
    CharacterSelectCharacterFrame.ScrollBox:ForEachElementData(function(data)
        first = first or data
    end)
    return stored, contents, first.isGroup and first.collapsed
"#;

#[test]
#[cfg(modern_retail_api)]
fn click_on_a_group_header_stores_the_collapsed_state() {
    use wow_ui_sim::lua_api::globals::real::glue_state::CharacterGroupInput;
    // The photosensitivity screen hides the list until the player has seen it.
    let env = load_blizzard_screen_before_workarounds(ScreenKind::CharacterSelect, |env| {
        env.exec("SetCVar('showPhotosensitivityWarning', LE_EXPANSION_LEVEL_CURRENT)")
            .unwrap();
        env.state().borrow_mut().glue_state.character_groups = vec![CharacterGroupInput {
            group_id: 7,
            name: "Expedition".into(),
            warband_scene_id: 0,
            random_warband_scene_id: 0,
            num_char_slots: 2,
            char_start_index: 1,
            is_collapsed: false,
        }];
    });
    let click = || -> (bool, bool, bool) { env.eval(CLICK_GROUP_HEADER).unwrap() };
    assert_eq!(click(), (true, false, true), "first click collapses");
    assert_eq!(click(), (false, true, false), "second click expands");
}

#[cfg(modern_retail_api)]
fn env_with_character_groups() -> WowLuaEnv {
    use wow_ui_sim::lua_api::globals::real::glue_state::CharacterGroupInput;
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::Login);
    env.state().borrow_mut().glue_state.character_groups = [7, 9]
        .map(|group_id| CharacterGroupInput {
            group_id,
            name: format!("Group {group_id}"),
            warband_scene_id: 0,
            random_warband_scene_id: 0,
            num_char_slots: 2,
            char_start_index: 1,
            is_collapsed: false,
        })
        .into();
    env
}

#[test]
#[cfg(modern_retail_api)]
fn collapsed_state_changes_only_the_named_group() {
    let env = env_with_character_groups();
    env.exec(
        r#"
        local function check(first, second)
            local groups = GetCharacterListGroupsInfo()
            assert(groups[1].isCollapsed == first and groups[2].isCollapsed == second)
        end
        assert(select('#', SetWarbandGroupCollapsedState(9, true)) == 0)
        SetWarbandGroupCollapsedState(11, true)
        SetWarbandGroupCollapsedState(-9, false)
        check(false, true)
        SetWarbandGroupCollapsedState('9', false)
        SetWarbandGroupCollapsedState(7, 0)
        check(true, false)
        "#,
    )
    .unwrap();
    env.set_screen_mode(ScreenKind::Game);
    env.exec("assert(SetWarbandGroupCollapsedState == nil)")
        .unwrap();
}

#[test]
#[cfg(modern_retail_api)]
fn collapsed_state_needs_both_arguments() {
    env_with_character_groups()
        .exec(
            r#"
            local function fails(...)
                local ok, message = pcall(SetWarbandGroupCollapsedState, ...)
                local usage = 'Usage: SetWarbandGroupCollapsedState(groupID, isCollapsed)'
                assert(not ok and message:find(usage, 1, true), tostring(message))
            end
            fails()
            fails(nil, true)
            fails('group', true)
            fails(2147483648, true)
            fails(7, nil)
            "#,
        )
        .unwrap();
}

/// VERIFIED (Retail and Forever, answer 285 part 2); UNKNOWN for PTR.
#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn a_missing_collapsed_state_expands_the_group_before_the_error() {
    let is_collapsed: bool = env_with_character_groups()
        .eval(
            r#"
            SetWarbandGroupCollapsedState(7, true)
            assert(not pcall(SetWarbandGroupCollapsedState, 7))
            return GetCharacterListGroupsInfo()[1].isCollapsed
            "#,
        )
        .unwrap();
    assert!(!is_collapsed);
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_creation_background_tracks_supplied_model() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    for id in [12345, 67890] {
        env.state().borrow_mut().character_create_background_model = id;
        let actual: (bool, i64, bool) = env.eval(r#"
            assert(debug.getinfo(CharacterCreateFrame.UpdateBackgroundModel, 'S').source:find('Blizzard_CharacterCreate.lua', 1, true))
            assert(C_GameRules.GetGameRuleAsFloat(Enum.GameRule.CharacterCreateUseFixedBackgroundModel) <= 0)
            local changed = CharacterCreateFrame:UpdateBackgroundModel()
            return changed, CharacterCreateFrame.bgModelID, CharacterCreateFrame:UpdateBackgroundModel()
        "#).unwrap();
        assert_eq!(actual, (true, i64::from(id), false));
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_character_template_tray_tracks_supplied_catalog() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.state().borrow_mut().glue_state.server.available = true;
    for available in [true, false] {
        env.state().borrow_mut().character_create_templates = if available {
            vec![("Expedition".into(), "Scenario template".into())]
        } else {
            Vec::new()
        };
        let actual: bool = env.eval(r#"
            assert(debug.getinfo(CharacterTemplatesFrame_Update, 'S').source:find('CharacterSelect.lua', 1, true))
            assert(IsConnectedToServer())
            CharacterTemplatesFrame_Update()
            return CharacterTemplatesFrame:IsShown()
        "#).unwrap();
        assert_eq!(actual, available);
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_character_sex_selection_updates_host_state() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    for sex in [1, 0] {
        env.exec(&format!(
            r#"
            local consumer = CharacterCreateFrame.RaceAndClassFrame
            consumer:SetCharacterSex({sex})
            assert(consumer.selectedSexID == {sex})
        "#
        ))
        .unwrap();
        assert_eq!(env.state().borrow().character_create_selected_sex, sex);
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_character_upgrade_checks_track_creation_type() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for (kind, expected) in [(1, (true, false)), (2, (false, true))] {
        env.state().borrow_mut().character_create_type = kind;
        let actual: (bool, bool) = env.eval(r#"
            return CharacterUpgrade_IsCreatedCharacterUpgrade(), CharacterUpgrade_IsCreatedCharacterTrialBoost()
        "#).unwrap();
        assert_eq!(actual, expected);
    }
    env.exec("CharacterUpgrade_ResetBoostData()").unwrap();
    assert_eq!(env.state().borrow().character_create_type, 0);
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_create_faction_tracks_selected_timerunning_season() {
    let env = load_blizzard_screen_before_workarounds(ScreenKind::CharacterCreate, |env| {
        env.exec(
            "OriginalCreateFaction = CharacterCreateRaceAndClassMixin.GetCreateCharacterFaction",
        )
        .unwrap();
    });
    env.exec("CharacterCreateFrame.ZoneChoiceFrame.useNPE = false; assert(not CharacterCreateFrame:HasService())").unwrap();
    for (season, expected) in [(Some(7), Some(2)), (None, None)] {
        env.state().borrow_mut().character_create_timerunning_season = season;
        let actual: Option<i32> = env.eval(r#"
            local consumer = { selectedRaceData = { isNeutralRace = true }, selectedClassData = {},
                selectedFaction = 2, ClassTrialCheckButton = { Button = CreateFrame('CheckButton') } }
            return OriginalCreateFaction(consumer)
        "#).unwrap();
        assert_eq!(actual, expected);
    }
    env.exec("C_CharacterCreation.SetTimerunningSeasonID(9)")
        .unwrap();
    assert_eq!(
        env.state().borrow().character_create_timerunning_season,
        Some(9)
    );
    env.exec("C_CharacterCreation.SetTimerunningSeasonID(nil)")
        .unwrap();
    assert_eq!(
        env.state().borrow().character_create_timerunning_season,
        None
    );
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_live_copy_tool(env: &WowLuaEnv, expected: (bool, bool, bool)) {
    let shown: bool = env
        .eval("CopyCharacterButton:UpdateButtonState(); return CopyCharacterButton:IsShown()")
        .unwrap();
    assert_eq!(shown, expected.0 || expected.1 || expected.2);
    let permissions: (bool, bool, bool) = env
        .eval(
            r#"
        return C_CharacterServices.IsLiveRegionCharacterCopyEnabled(),
               C_CharacterServices.IsLiveRegionAccountCopyEnabled(),
               C_CharacterServices.IsLiveRegionKeyBindingsCopyEnabled()
    "#,
        )
        .unwrap();
    assert_eq!(permissions, expected);
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_live_character_copy_button_tracks_eligibility() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for enabled in [true, false] {
        env.state()
            .borrow_mut()
            .character_services
            .live_character_copy_enabled = enabled;
        assert_live_copy_tool(&env, (enabled, false, false));
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_live_account_copy_button_tracks_eligibility() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for enabled in [true, false] {
        env.state()
            .borrow_mut()
            .character_services
            .live_account_copy_enabled = enabled;
        assert_live_copy_tool(&env, (false, enabled, false));
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_live_key_bindings_copy_button_tracks_eligibility() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for enabled in [true, false] {
        env.state()
            .borrow_mut()
            .character_services
            .live_key_bindings_copy_enabled = enabled;
        assert_live_copy_tool(&env, (false, false, enabled));
    }
}

#[test]
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn original_live_character_list_button_tracks_eligibility() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for enabled in [true, false] {
        env.exec(&format!(
            "A_Admin.SetLiveRegionCharacterListEnabled({enabled})"
        ))
        .unwrap();
        let actual: (bool, bool) = env.eval(r#"
            CopyCharacterButton:UpdateButtonState()
            return CopyCharacterButton:IsShown(), C_CharacterServices.IsLiveRegionCharacterListEnabled()
        "#).unwrap();
        assert_eq!(actual, (enabled, enabled));
    }
}

#[test]
#[cfg(classic_client_api)]
fn the_classic_copy_button_tracks_each_live_region_permission() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for index in 0..3 {
        for enabled in [true, false] {
            {
                let mut sim = env.state().borrow_mut();
                let services = &mut sim.character_services;
                *[
                    &mut services.live_character_list_enabled,
                    &mut services.live_character_copy_enabled,
                    &mut services.live_account_copy_enabled,
                ][index] = enabled;
            }
            let shown: bool = env
                .eval(
                    "CopyCharacterButton_UpdateButtonState(); return CopyCharacterButton:IsShown()",
                )
                .unwrap();
            assert_eq!(shown, enabled, "permission {index}");
        }
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn original_superdistrict_subregion_dropdown_tracks_catalog() {
    let env = load_blizzard_screen(ScreenKind::Login);
    for (input, expected, names) in [
        (
            "{{id='US',label='Region A'},{id='EU',label='Region B'}}",
            true,
            "US,EU",
        ),
        ("{{id='EU',label='Region B'}}", false, "EU"),
    ] {
        env.exec(&format!("A_Admin.SetLoginSubRegions({input})"))
            .unwrap();
        let (shown, actual): (bool, String) = env
            .eval(
                r#"
            SuperDistrictUI:OnShow()
            local dropdown = SuperDistrictUI.SubRegionDropdown
            dropdown:GenerateMenu()
            local ids = {}
            for _, description in dropdown:GetMenuDescription():EnumerateElementDescriptions() do
                table.insert(ids, description:GetData())
            end
            return dropdown:IsShown(), table.concat(ids, ",")
        "#,
            )
            .unwrap();
        assert_eq!(shown, expected);
        assert_eq!(actual, names);
    }
}

#[test]
#[cfg(feature = "client-wowforever")]
fn original_superdistrict_buttons_track_catalog() {
    let env = load_blizzard_screen(ScreenKind::Login);
    for (id, name) in [(73, "Supplied district A"), (81, "Supplied district B")] {
        let mut sim = env.state().borrow_mut();
        sim.super_district_info_by_id.clear();
        sim.super_district_info_by_id.insert(
            id,
            wow_ui_sim::c_api::c_district_utils::SuperDistrictInfo {
                super_district_id: id,
                display_name: name.into(),
                ..Default::default()
            },
        );
        drop(sim);
        env.exec(&format!("A_Admin.SetAvailableSuperDistrictIDs({{{id}}})"))
            .unwrap();
        let actual: (i32, String) = env
            .eval(
                r#"
            SuperDistrictUI:RefreshSuperDistrictButtons()
            local button = SuperDistrictUI.districtButtons[1]
            return #SuperDistrictUI.districtButtons, button and button.Title:GetText() or ""
        "#,
            )
            .unwrap();
        assert_eq!(actual, (1, name.into()));
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_allied_race_tooltip_tracks_supplied_requirements() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    // Use an opaque test identity for the missing Retail enum key, not a guessed native discriminant.
    env.exec("Enum.CreationRaceDisabledReason.LockedByAchievement = {}")
        .unwrap();
    for (requirement, other) in [
        ("Scenario expedition", "Scenario campaign"),
        ("Scenario campaign", "Scenario expedition"),
    ] {
        let text: String = env.eval(&format!(r#"
            A_Admin.SetAlliedRaceAchievementRequirements(1, '["{requirement}"]')
            local button = CreateFrame('CheckButton', nil, CharacterCreateFrame.RaceAndClassFrame, 'CharacterCreateAllianceAlliedRaceButtonTemplate')
            local race = CopyTable(C_CharacterCreation.GetRaceDataByID(1))
            race.enabled = false
            race.isAlliedRace = true
            race.disabledReason = Enum.CreationRaceDisabledReason.LockedByAchievement
            assert(debug.getinfo(button.SetRace, 'S').source:find('Blizzard_CharacterCreate.lua', 1, true))
            button:SetRace(race, 2, 'Alliance', 1)
            return button.postTooltipLines[#button.postTooltipLines].text
        "#)).unwrap();
        assert!(
            text.contains(requirement) && !text.contains(other),
            "{text}"
        );
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_trial_boost_predicate_tracks_supplied_availability() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for enabled in [true, false] {
        let actual: (bool, bool) = env.eval(&format!(r#"
            A_Admin.SetTrialBoostEnabled({enabled})
            assert(debug.getinfo(CharacterServices_CanTrialBoostCharacter, 'S').source:find('CharacterServices.lua', 1, true))
            return C_CharacterServices.IsTrialBoostEnabled(), CharacterServices_CanTrialBoostCharacter()
        "#)).unwrap();
        assert_eq!(actual, (enabled, enabled));
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_boost_button_tracks_supplied_display() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for (title, icon) in [("Expedition boost", 134400), ("Journey boost", 134414)] {
        let actual: (String, i32) = env.eval(&format!(r#"
            A_Admin.SetCharacterBoostDisplayData(5, '{{"level":80,"flowTitle":"{title}","icon":{icon}}}')
            CharacterSelect.VASPools:ReleaseAll()
            CharacterServicesMaster_UpdateBoostButtons({{{{serviceID=5,isVAS=false}}}}, {{[5]={{amount=1}}}})
            for button in CharacterSelect.VASPools:EnumerateActive() do
                return button.data.flowTitle, button.Icon:GetTextureFileID()
            end
            return '', 0
        "#)).unwrap();
        assert_eq!(actual, (title.into(), icon));
    }
}

#[test]
#[cfg(feature = "client-retail")]
fn original_vas_button_tracks_supplied_distribution() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    for amount in [2, 7] {
        let actual: (bool, String, String) = env.eval(&format!(r#"
            local service = Enum.ValueAddedServiceType.PaidNameChange
            A_Admin.SetCharacterVASDisplayData(service, '{{"flowTitle":"Name change"}}')
            A_Admin.SetCharacterVASDistributions(string.format('[{{"serviceType":%d,"amount":{amount},"inReview":false,"enabledOnRealm":false}}]', service))
            CharacterSelect.VASPools:ReleaseAll()
            CharacterServicesMaster_UpdateVASButtons({{{{serviceID=service,isVAS=true}}}})
            for button in CharacterSelect.VASPools:EnumerateActive() do
                return button.Number:IsShown(), button.Number:GetText(), button.upgradeInfo.tokenStatus
            end
            return false, '', ''
        "#)).unwrap();
        assert_eq!(actual, (true, amount.to_string(), "disabledOnRealm".into()));
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn original_glue_popup_dismissal_records_seen_expansion() {
    let env = load_blizzard_screen(ScreenKind::CharacterSelect);
    env.exec(POPUP_SEEN).unwrap();
}

#[cfg(feature = "client-retail")]
const POPUP_SEEN: &str = r#"
    local popup = UpgradePopupFrame
    assert(popup)
    CharacterSelect:Show()
    for _, row in ipairs({{7,8},{9,10}}) do
        SetCVar('seenCharacterUpgradePopup', row[1]-1)
        SetCVar('seenExpansionTrialPopup', row[1]-1)
        popup.data = {expansion=row[1],isExpansionTrial=false}
        popup:Show()
        assert(popup:IsVisible())
        popup:OnCloseClick()
        assert(tonumber(GetCVar('seenCharacterUpgradePopup'))==row[1])
        assert(tonumber(GetCVar('seenExpansionTrialPopup'))==row[1]-1)
        popup.data = {expansion=row[2],isExpansionTrial=true}
        popup:Show()
        popup:OnCloseClick()
        assert(tonumber(GetCVar('seenExpansionTrialPopup'))==row[2])
        assert(tonumber(GetCVar('seenCharacterUpgradePopup'))==row[1])
        popup.data = {expansion=row[1]-1,isExpansionTrial=true}
        popup:Show()
        popup:OnCloseClick()
        assert(tonumber(GetCVar('seenExpansionTrialPopup'))==row[2])
        assert(tonumber(GetCVar('seenCharacterUpgradePopup'))==row[1])
    end
"#;

#[cfg(feature = "client-retail")]
const RETAIL_HOVER_RACE: &str = r#"
    local wanted, template = ...
    local frame = CharacterCreateFrame.RaceAndClassFrame
    for button in frame.buttonPool:EnumerateActiveByTemplate(template) do
        if button.raceData.raceID == wanted then
            button:OnEnter()
            local rows = {}
            for row in frame.RacialAbilityList.buttonPool:EnumerateActive() do
                rows[row.layoutIndex - 1] = row
            end
            return rows
        end
    end
    error('missing stock race button: ' .. wanted)
"#;

#[cfg(feature = "client-retail")]
fn retail_hover_race(env: &WowLuaEnv, id: i64, faction: &str, suffix: &str, read: &str) -> String {
    let expr = format!(
        "local rows = (function(...) {RETAIL_HOVER_RACE} end)({id}, 'CharacterCreate{faction}{suffix}ButtonTemplate'); {read}"
    );
    env.eval(&expr).unwrap()
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_character_create_hover_orders_racial_abilities() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let read = r#"local names = {}; for i, row in ipairs(rows) do
        names[i] = row.racialAbilityData.name end; return table.concat(names, '|')"#;
    let void_elf = retail_hover_race(&env, 29, "Alliance", "AlliedRace", read);
    let nightborne = retail_hover_race(&env, 27, "Horde", "AlliedRace", read);
    assert_eq!(
        [void_elf.as_str(), nightborne.as_str()],
        [
            "Spatial Rift|Entropic Embrace|Preternatural Calm|Ethereal Connection|Chill of Night",
            "Arcane Pulse|Cantrips|Magical Affinity|Arcane Resistance|Ancient History",
        ]
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_character_create_hover_uses_short_racial_descriptions() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let read = "return rows[1] and rows[1].Text:GetText() or ''";
    let undead = retail_hover_race(&env, 5, "Horde", "", read);
    let orc = retail_hover_race(&env, 2, "Horde", "", read);
    assert_eq!(
        [undead.as_str(), orc.as_str()],
        [
            "Remove charm, fear, and sleep effects",
            "Enrage to increase damage",
        ]
    );
}

#[cfg(feature = "client-wowforever")]
fn forever_character_create_traits(env: &WowLuaEnv, race: i64) -> String {
    env.state().borrow_mut().character_create_selected_race_id = race;
    env.eval(
        r#"
        CharacterCreateFrame.RaceAndClassFrame:UpdateState()
        local texts = {}
        local details = CharacterCreateFrame.DetailsListVerticalLayoutFrame.RaceDetailsList
        for row in details.buttonPool:EnumerateActive() do
            texts[row.layoutIndex - 3] = row.Text:GetText() or ''
        end
        return table.concat(texts, '|')
    "#,
    )
    .unwrap()
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_character_create_details_use_native_racial_catalog() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let human = forever_character_create_traits(&env, 1);
    let orc = forever_character_create_traits(&env, 2);
    assert_eq!(
        [human.as_str(), orc.as_str()],
        [
            "|cnWHITE_FONT_COLOR:Will to Survive:|r Remove Stuns||cnWHITE_FONT_COLOR:Perception:|r Detect Stealthed enemies for 20 sec||cnWHITE_FONT_COLOR:Ruthless (Passive):|r Increases spell and ability critical chance by 2%||cnWHITE_FONT_COLOR:The Human Spirit (Passive):|r 5% increased Spirit",
            "|cnWHITE_FONT_COLOR:Blood Fury:|r Increases Attack Power and Spell Power by 10% for 15 sec||cnWHITE_FONT_COLOR:Shatter Curse:|r Removes Curses and Banes and reduces Magical damage taken by 5% for 8 sec||cnWHITE_FONT_COLOR:Savage (Passive):|r Increases spell and ability critical chance by 1%||cnWHITE_FONT_COLOR:Hardiness (Passive):|r Stun durations decreased by 20%",
        ]
    );
}

#[cfg(feature = "client-retail")]
fn retail_class_tooltip(env: &WowLuaEnv, class: i64) -> (String, String) {
    env.eval(&format!(r#"
        local frame = CharacterCreateFrame.RaceAndClassFrame
        for button in frame.buttonPool:EnumerateActiveByTemplate('CharacterCreateClassButtonTemplate') do
            if button.classData.classID == {class} then
                return button.tooltipLines[1].text, button.tooltipLines[3].text
            end
        end
        error('missing stock class button: {class}')
    "#)).unwrap()
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_character_create_class_tooltips_use_db2_text() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let paladin = retail_class_tooltip(&env, 2);
    let hunter = retail_class_tooltip(&env, 3);
    assert_eq!([paladin, hunter], [
        ("Paladins are heavily-armored fighters and defenders who use Holy magic to heal wounds and combat evil. They can focus on two-handed weapons, shields or healing.".into(),
         "Roles: |cffffffffTank, Healer, or Melee Damage|r".into()),
        ("Hunters are at home in the wilderness and have a special affinity for beasts. They rely on their weaponry and their pet to deal damage.".into(),
         "Roles: |cffffffffRanged or Melee Damage|r".into()),
    ]);
}

#[cfg(feature = "client-retail")]
#[test]
fn retail_character_create_class_animation_reads_class_kits_and_wait() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let mut observed = Vec::new();
    for class in [2, 3] {
        env.state().borrow_mut().character_create_selected_class_id = class;
        observed.push(
            env.eval::<(f64, Option<i64>, Option<i64>)>(
                r#"
            local frame = CharacterCreateFrame.RaceAndClassFrame
            frame:UpdateState()
            frame:StopActiveGroundEffect()
            frame:PlayClassIdleAnimation(true)
            local wait = frame.allowClassAnimationsAfterSeconds
            frame:PlayClassIdleAnimation(true, 0)
            return wait, frame.currentSpellVisualKitID, frame.currentGroundSpellVisualKitID
        "#,
            )
            .unwrap(),
        );
    }
    assert_eq!(
        observed,
        [
            (15.0, Some(128833), None),
            (15.0, Some(128903), Some(133832))
        ]
    );
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_character_create_class_details_use_db2_text() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    let mut descriptions = Vec::new();
    for class in [2, 3] {
        env.state().borrow_mut().character_create_selected_class_id = class;
        descriptions.push(
            env.eval::<String>(
                r#"
            CharacterCreateFrame.RaceAndClassFrame:UpdateState()
            local details = CharacterCreateFrame.DetailsListVerticalLayoutFrame.ClassDetailsList
            for row in details.labelPool:EnumerateActive() do
                return row.Label:GetText()
            end
            error('missing Camelot class description')
        "#,
            )
            .unwrap(),
        );
    }
    assert_eq!(
        descriptions,
        [
            "Paladins do battle to protect the world from the forces of shadow. Powerful warriors in their own right, they can also call upon the Light to heal wounds, create shields of force, and incinerate evil creatures.",
            "Hunters know the uncharted places of the world. Gifted with a deep empathy for all life, they have an uncanny knack for befriending wild animals and taming them as pets. In addition, hunters can use their finely honed senses to become master trackers. Wherever hunters go, they fight back the ravages of sickness, exploitation, and industrialization.",
        ]
    );
}

#[cfg(feature = "client-wowforever")]
fn supplied_primary<const N: usize>(
    abilities: [wow_ui_sim::lua_api::state::AlliedRaceRacialAbility; N],
) -> wow_ui_sim::c_api::c_character_creation::CreationRacialAbilities {
    use wow_ui_sim::c_api::c_character_creation::{CreationRacialAbilities, CreationRacialAbility};
    let primary = abilities
        .into_iter()
        .enumerate()
        .map(|(index, ability)| CreationRacialAbility {
            order: index as i32,
            ability,
        })
        .collect();
    CreationRacialAbilities {
        primary,
        extra: Vec::new(),
    }
}

#[cfg(feature = "client-wowforever")]
fn ordered_traits(label: &str) -> wow_ui_sim::c_api::c_character_creation::CreationRacialAbilities {
    use wow_ui_sim::c_api::c_character_creation::{CreationRacialAbilities, CreationRacialAbility};
    use wow_ui_sim::lua_api::state::AlliedRaceRacialAbility;
    let row = |order, text: &str| CreationRacialAbility {
        order,
        ability: AlliedRaceRacialAbility {
            name: label.into(),
            description: text.into(),
            icon: 136129,
        },
    };
    CreationRacialAbilities {
        primary: vec![row(8, label), row(-3, "Primary tie")],
        extra: vec![row(0, ""), row(-3, "Extra tie")],
    }
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_character_create_details_merge_signed_order_and_keep_blank_rows() {
    let env = load_blizzard_screen(ScreenKind::CharacterCreate);
    env.state()
        .borrow_mut()
        .character_create_racial_abilities
        .extend([
            (1, ordered_traits("Human last")),
            (2, ordered_traits("Orc last")),
        ]);
    let human = forever_character_create_traits(&env, 1);
    let orc = forever_character_create_traits(&env, 2);
    assert_eq!(
        [human.as_str(), orc.as_str()],
        [
            "Extra tie|Primary tie||Human last",
            "Extra tie|Primary tie||Orc last",
        ]
    );
}
