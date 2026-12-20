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
    let ptr_archive = ACTIVE == ClientProfile::Ptr;
    let profile_extra = if ACTIVE == ClientProfile::WowForever {
        FOREVER_METADATA
    } else {
        "assert(C_CVar.GetCVarDefault('encounterTimelineEnabled') == '1')"
    };
    format!(
        "local retailNav, ptrArchive = {retail_nav}, {ptr_archive}\n{PROFILE_METADATA}\n{profile_extra}"
    )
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
        for _, record in ipairs(C_Console.GetAllCommands()) do
            if record.command:lower() == target and record.commandType == 0 then
                return true
            end
        end
        return false
    end

    local focus = info("gamepadFocusStateOpacity")
    assert(focus[2] == "0.500000", "default " .. tostring(focus[2]))
    assert(focus[3] == false and focus[4] == true and focus[5] == false, "character flag")
    assert(focus[6] == false and focus[7] == false, "secure/readonly flags")
    assert(listed("gamepadfocusstateopacity"), "new Retail/Forever CVar must be listed")

    local cursor = info("smartNavigationCursorFlipHorizontal")
    assert(cursor[2] == "0", "default " .. tostring(cursor[2]))
    assert(listed("smartnavigationcursorfliphorizontal"), "missing cursor CVar")

    assert(C_CVar.GetCVarDefault("movieSubtitleBackground") == "1", "curated default")

    local kiosk = info("kioskCanSessionExpire")
    assert(kiosk[2] == "1")
    assert(kiosk[3] == false and kiosk[4] == false and kiosk[5] == false)
    assert(kiosk[6] == true and kiosk[7] == false, "kiosk flags must be secure only")

    assert(listed("showInGameNavigation") == retailNav, "showInGameNavigation listing")
    assert(listed("overrideArchive") == ptrArchive, "overrideArchive listing")
    assert(not listed("volumefogdisablenoise"), "legacy CVar must not be a console command")
"#;

const FOREVER_METADATA: &str = r#"
    local timeline = info("encounterTimelineEnabled")
    assert(timeline[2] == "1", "Forever timeline curated default")
    assert(C_CVar.GetCVarDefault("encounterTimelineEnabled") == "1")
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
        ClientProfile::Ptr => &[("userFontScaleGlue", "1.0")],
        _ => unreachable!(),
    };
    for (name, default) in expected {
        let script = format!("local name, wanted = {name:?}, {default:?}\n{CHECK_DEFAULT}");
        env.exec(&script)
            .unwrap_or_else(|err| panic!("{name}: {err}"));
    }
}

// Clean-room 2026-12-20 item 11. Keep Retail's literals and use text that
// round-trips to the confirmed float32 registrations in both profiles.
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
    if name == 'userFontScaleGlue' then
        C_CVar.SetTempCVar(name, '1.5')
        assert(C_CVar.GetCVar(name) == '1.5', 'temporary current value')
        assert(C_CVar.GetCVarDefault(name) == wanted, 'immutable default')
        C_CVar.RemoveTempCVar(name)
    end
"#;
