//! Regression coverage for native CVar profile metadata and console listing.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn wowless_cvar_profile_metadata_and_listing() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    let script = format!(
        r#"
        local function pack(...)
            return {{ n = select('#', ...), ... }}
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

        -- Existing curated profile/Retail defaults win over the generic dump.
        assert(C_CVar.GetCVarDefault("userFontScaleGlue") == "1.0")
        assert(C_CVar.GetCVarDefault("movieSubtitleBackground") == "1")

        local kiosk = info("kioskCanSessionExpire")
        assert(kiosk[2] == "1")
        assert(kiosk[3] == false and kiosk[4] == false and kiosk[5] == false)
        assert(kiosk[6] == true and kiosk[7] == false, "kiosk flags must be secure only")

        assert(listed("showInGameNavigation") == {retail_nav_text}, "showInGameNavigation listing")
        assert(listed("overrideArchive") == {ptr_archive_text}, "overrideArchive listing")
        assert(not listed("volumefogdisablenoise"), "legacy CVar must not be a console command")
        {forever_extra}
        "#,
        retail_nav_text = if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
            "true"
        } else {
            "false"
        },
        ptr_archive_text = if cfg!(feature = "client-ptr") {
            "true"
        } else {
            "false"
        },
        forever_extra = if cfg!(feature = "client-wowforever") {
            r#"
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
            "#
        } else {
            r#"
            assert(C_CVar.GetCVarDefault("encounterTimelineEnabled") == "1")
            "#
        }
    );
    env.exec(&script).expect("profile CVar metadata");
}
