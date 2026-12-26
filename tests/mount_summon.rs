//! The summon of a mount: its cast, its events, its aura and its refusals (clean room answer 307).
//! See `docs/specs/mount-journal-lifecycle.md`.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-mists",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

/// Brown Horse is mount 6 with spell 458, Swift Palomino mount 91 with spell 23227. The default
/// character has both.
const HELPERS: &str = r#"
    A_Admin.SetManualClock(1000)
    local events = {}
    local watcher = CreateFrame("Frame")
    for _, event in ipairs({
        "UNIT_SPELLCAST_SENT", "UNIT_SPELLCAST_START", "UNIT_SPELLCAST_SUCCEEDED",
        "UNIT_SPELLCAST_STOP", "UNIT_SPELLCAST_FAILED", "COMPANION_UPDATE",
        "PLAYER_MOUNT_DISPLAY_CHANGED", "UNIT_AURA", "UI_ERROR_MESSAGE",
        "MOUNT_JOURNAL_USABILITY_CHANGED",
    }) do
        watcher:RegisterEvent(event)
    end
    watcher:SetScript("OnEvent", function(_, event, first, second)
        if event == "UI_ERROR_MESSAGE" then
            event = "ERROR " .. second
        elseif event == "COMPANION_UPDATE" then
            event = event .. " " .. first
        elseif event == "PLAYER_MOUNT_DISPLAY_CHANGED" then
            event = event .. " " .. tostring(IsMounted())
        end
        table.insert(events, (event:gsub("UNIT_SPELLCAST_", "")))
    end)
    function checkEvents(...)
        local expected, actual = table.concat({...}, ", "), table.concat(events, ", ")
        assert(actual == expected, actual)
        wipe(events)
    end
    function activeMount()
        for _, mount in ipairs(C_MountJournal.GetMountIDs()) do
            if select(4, C_MountJournal.GetMountInfoByID(mount)) then
                return mount
            end
        end
    end
    function checkMount(mount, castName)
        local active, cast = activeMount(), (UnitCastingInfo("player"))
        assert(active == mount, tostring(active))
        assert(IsMounted() == (mount ~= nil))
        assert(cast == castName, tostring(cast))
    end
    function hasAura(spell)
        return C_UnitAuras.GetPlayerAuraBySpellID(spell) ~= nil
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, HELPERS);
    env
}

#[track_caller]
fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
}

/// Wait for the end of the cast, without the next frame.
fn finish_cast(env: &WowLuaEnv) {
    run(env, "A_Admin.AdvanceTime(3)");
    tick_casting(env);
}

/// The order of the events after `SUCCEEDED` is a choice of the simulator.
#[test]
fn a_mount_cast_sends_its_events_and_gives_the_aura() {
    let env = env();
    run(
        &env,
        r#"
        CastSpellByName("Swift Palomino")
        checkMount(nil, "Swift Palomino")
        checkEvents("SENT", "START")
        "#,
    );
    finish_cast(&env);
    run(
        &env,
        r#"
        checkMount(91)
        assert(hasAura(23227))
        checkEvents("SUCCEEDED", "STOP", "COMPANION_UPDATE MOUNT",
            "PLAYER_MOUNT_DISPLAY_CHANGED true")
        A_Admin.AdvanceTime(0.1)
        checkEvents("UNIT_AURA")
        A_Admin.AdvanceTime(0.1)
        checkEvents()
        "#,
    );
}

#[test]
fn a_dismount_takes_the_aura_of_the_mount() {
    let env = env();
    run(&env, r#"CastSpellByName("Swift Palomino")"#);
    finish_cast(&env);
    run(
        &env,
        r#"
        A_Admin.AdvanceTime(0.1)
        checkEvents("SENT", "START", "SUCCEEDED", "STOP", "COMPANION_UPDATE MOUNT",
            "PLAYER_MOUNT_DISPLAY_CHANGED true", "UNIT_AURA")
        Dismount()
        checkMount(nil)
        assert(not hasAura(23227))
        checkEvents("COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED false")
        A_Admin.AdvanceTime(0.1)
        checkEvents("UNIT_AURA")
        Dismount()
        A_Admin.AdvanceTime(0.1)
        checkEvents()
        "#,
    );
}

#[test]
fn a_mount_ends_with_its_aura() {
    let env = env();
    run(&env, r#"CastSpellByName("Swift Palomino")"#);
    finish_cast(&env);
    run(
        &env,
        r#"
        A_Admin.RemoveBuff(458)
        checkMount(91)
        A_Admin.RemoveBuff(23227)
        checkMount(nil)
        "#,
    );
}
