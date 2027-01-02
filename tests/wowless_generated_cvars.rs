//! Regression coverage for native CVar profile metadata and console listing.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn wowless_cvar_profile_metadata_and_listing() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(&profile_metadata_probe())
        .expect("profile CVar metadata");
}

fn profile_metadata_probe() -> String {
    let retail_nav = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
    let retail = ACTIVE == ClientProfile::Retail;
    let profile_extra = match ACTIVE {
        ClientProfile::Retail => RETAIL_METADATA.to_owned(),
        ClientProfile::WowForever => format!("{NEWER_METADATA}\n{FOREVER_METADATA}"),
        _ => NEWER_METADATA.to_owned(),
    };
    format!("local retailNav, retail = {retail_nav}, {retail}\n{PROFILE_METADATA}\n{profile_extra}")
}

const PROFILE_METADATA: &str = r#"
    local function pack(...)
        return { n = select('#', ...), ... }
    end

    local function info(name)
        local values = pack(C_CVar.GetCVarInfo(name))
        assert(values.n == 7, name .. " info arity: " .. tostring(values.n))
        return values
    end

    local function listed(name)
        local target = name:lower()
        for _, record in ipairs(ConsoleGetAllCommands()) do
            if record.command:lower() == target and record.commandType == 0 then
                return true
            end
        end
        return false
    end

    assert(C_CVar.GetCVarDefault("movieSubtitleBackground") == "2", "captured default")

    local kiosk = info("kioskCanSessionExpire")
    assert(kiosk[2] == "1")
    assert(kiosk[3] == false and kiosk[4] == false and kiosk[5] == false)
    assert(kiosk[6] == true and kiosk[7] == retail, "only Retail has a read-only kiosk flag")

    assert(listed("showInGameNavigation") == retailNav, "showInGameNavigation listing")
    assert(listed("overrideArchive") == retailNav, "overrideArchive listing")
    assert(listed("volumefogdisablenoise") == retail, "fog CVar listing")
    assert(C_CVar.GetCVarDefault("encounterTimelineEnabled") == "1")
"#;

/// CVars of the 12.1.7 and Forever captures that 12.1.5 does not have.
const NEWER_METADATA: &str = r#"
    local focus = info("gamepadFocusStateOpacity")
    assert(focus[2] == "0.500000", "default " .. tostring(focus[2]))
    assert(focus[3] == false and focus[4] == true and focus[5] == false, "character flag")
    assert(focus[6] == false and focus[7] == false, "secure/readonly flags")
    assert(listed("gamepadfocusstateopacity"), "new CVar must be listed")

    local cursor = info("smartNavigationCursorFlipHorizontal")
    assert(cursor[2] == "0", "default " .. tostring(cursor[2]))
    assert(listed("smartnavigationcursorfliphorizontal"), "missing cursor CVar")
"#;

/// A CVar of a newer client is not registered on 12.1.5: a write stores nothing (clean room 287).
const RETAIL_METADATA: &str = r#"
    for _, name in ipairs({
        "gamepadFocusStateOpacity", "smartNavigationCursorFlipHorizontal", "instantQuestText",
    }) do
        assert(C_CVar.GetCVar(name) == nil and C_CVar.GetCVarDefault(name) == nil, name)
        assert(pack(C_CVar.SetCVar(name, "1")).n == 0, name .. " write")
        assert(C_CVar.GetCVar(name) == nil, name .. " stored value")
        assert(pack(C_CVar.GetCVarInfo(name)).n == 0, name .. " metadata")
        assert(not listed(name), name .. " listing")
    end

    local texture = info("volumeFogUse16BitTexture")
    assert(texture[1] == "1" and texture[2] == "1", "captured fog default")
"#;

const FOREVER_METADATA: &str = r#"
    local timeline = info("encounterTimelineEnabled")
    assert(timeline[2] == "1", "Forever timeline curated default")
    assert(listed("encountertimelineenabled"), "Forever timeline CVar must be listed")
    for name, expected in pairs({
        encounterTimelineHideForOtherRoles = "0",
        encounterTimelineHideLongCountdowns = "0",
        encounterTimelineHideQueuedCountdowns = "0",
        encounterTimelineHighlightDuration = "5000",
        encounterTimelineIconographyEnabled = "1",
        encounterTimelineIconographyHiddenMask = string.char(1),
    }) do
        assert(C_CVar.GetCVarDefault(name) == expected, name)
    end
"#;

#[test]
fn profile_cvar_defaults_match_confirmed_registrations() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    let expected = match ACTIVE {
        ClientProfile::Retail => RETAIL_DEFAULTS,
        ClientProfile::WowForever => FOREVER_DEFAULTS,
        ClientProfile::Ptr => &[("userFontScaleGlue", "1.390000")],
        _ => unreachable!(),
    };
    for (name, default) in expected {
        let script = format!("local name, wanted = {name:?}, {default:?}\n{CHECK_DEFAULT}");
        env.exec(&script)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
}

/// The captures of Retail, PTR and Forever have the same value for each name.
#[test]
fn defaults_follow_the_captured_client_lists() {
    WowLuaEnv::new()
        .expect("create bare simulator environment")
        .exec(
            r#"
            for name, expected in pairs({
                accessibilityScreenNarrationEnabled = "1",
                accessibilityScreenNarrationSpeechRate = "0",
                accessibilityScreenNarrationSpeechVolume = "100",
                accessibilityScreenNarrationVoice = "1",
                discordClientEnabled = "1",
                discordDisplayName = "0",
                housingLayout_Camera_MaxDistance = "120.000000",
                movieSubtitleBackground = "2",
                nameplateCheckDistanceForTarget = "0",
                nameplateEnemyNpcAuraDisplay = string.char(2) .. "G",
                nameplateEnemyPlayerAuraDisplay = string.char(2) .. "G",
                nameplateNotSelectedAlpha = "-1.000000",
                nameplateShowAllPersonalAuras = "0",
                nameplateShowFriendlyRealmName = "1",
                raidFramesDispelIndicatorOverlayAnimation = "0",
                worldMapShowCursorCoords = "1",
                worldMapShowPlayerCoords = "1",
            }) do
                local actual = C_CVar.GetCVarDefault(name)
                assert(actual == expected, name .. ": " .. tostring(actual))
            end
            "#,
        )
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_defaults_replace_the_retail_values() {
    WowLuaEnv::new()
        .expect("create bare simulator environment")
        .exec(
            r#"
            for name, expected in pairs({
                cameraDistanceMaxZoomFactor = "1.000000",
                nameplateShowEnemies = "0",
                nameplateShowAll = "1",
                telemetryWowPackage = "Blizzard.Telemetry.Wow_Camelot",
                whisperMode = "inline",
                GamePadEnable = "1",
                GamepadPossessBarOverride = "1",
                encounterTimelineEnabled = "1",
                encounterTimelineHighlightDuration = "5000",
                encounterTimelineIconographyHiddenMask = string.char(1),
                -- simulator choices
                lockActionBars = "0",
                showTutorials = "0",
            }) do
                local actual = C_CVar.GetCVarDefault(name)
                assert(actual == expected, name .. ": " .. tostring(actual))
            end
            "#,
        )
        .unwrap();
}

// Clean-room 2026-12-20 item 11. Keep Retail's literals and use text that
// round-trips to the confirmed float32 registrations in both profiles.
// Float default text (including all Forever strings) is INFERRED from the
// six-decimal convention in data/third-party/warcraft-wiki/patch-api/sources/12.1.0-api-changes.wikitext:1322
// and :1333 (userFontScaleGlue default=1.390000); round-tripping alone does not
// select six decimals.
const RETAIL_DEFAULTS: &[(&str, &str)] = &[
    ("GamePadCameraPitchSpeed", "1"),
    ("GamePadCameraYawSpeed", "1"),
    ("userFontScale", "1.000000"),
    ("userFontScaleGlue", "1.390000"),
    ("KioskLobbyKickSeconds", "30"),
];
const FOREVER_DEFAULTS: &[(&str, &str)] = &[
    ("GamePadCameraPitchSpeed", "1.000000"),
    ("GamePadCameraYawSpeed", "1.300000"),
    ("userFontScale", "1.000000"),
    ("userFontScaleGlue", "1.390000"),
    ("KioskLobbyKickSeconds", "30.000000"),
];

const CHECK_DEFAULT: &str = r#"
    local default = C_CVar.GetCVarDefault(name)
    assert(default == wanted, 'namespace default: ' .. tostring(default))
    assert(GetCVarDefault(name) == wanted, 'global default')
    local _, infoDefault = C_CVar.GetCVarInfo(name)
    assert(infoDefault == wanted, 'metadata default')
"#;

/// docs/specs/help-tips.md
#[test]
fn the_host_hides_the_stock_help_tips() {
    use crate::common::blizzard_addon_harness as closure;
    let ui = wow_ui_sim::client_profile::blizzard_ui_addons_dir_under(std::path::Path::new(env!(
        "WOW_UI_SIM_TEST_SOURCE_ROOT"
    )));
    for shown in [false, true] {
        let env = closure::new_blizzard_addon_env(&ui);
        env.state().borrow_mut().show_help_tips = shown;
        closure::load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_SharedXML"], &[]);
        assert_eq!(
            env.eval::<bool>("return HelpTip:AreHelpTipsEnabled()")
                .unwrap(),
            shown
        );
        env.exec("assert(GetCVar('hideHelptips') == nil)").unwrap();
    }
}

/// The client gives nil for a name that its CVar list does not have.
#[test]
fn names_of_other_clients_have_no_value() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        for _, name in ipairs({ "hideHelptips", "questHelper", "colorNameplateNameBySelection",
            "worldMapOpacity", "nameplateShowFriends", "unlockedExpansionLandingPages" }) do
            assert(GetCVar(name) == nil and GetCVarDefault(name) == nil, name)
            assert(select('#', C_CVar.SetCVar(name, "1")) == 0, name)
        end
        "#,
    )
    .unwrap();
}
