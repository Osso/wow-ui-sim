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
/// character has both. The list is empty before the login sets the default filters.
const HELPERS: &str = r#"
    C_MountJournal.SetDefaultFilters()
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
            event = event .. " " .. tostring(first)
        elseif event == "PLAYER_MOUNT_DISPLAY_CHANGED" then
            event = event .. " " .. tostring(IsMounted())
        end
        table.insert(events, (event:gsub("UNIT_SPELLCAST_", "")))
    end)
    function wipeEvents()
        wipe(events)
    end
    function checkEvents(...)
        local expected, actual = table.concat({...}, ", "), table.concat(events, ", ")
        assert(actual == expected, actual)
        wipeEvents()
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

/// The player rides Swift Palomino, and the events of its summon are gone.
fn mounted_env() -> WowLuaEnv {
    let env = env();
    run(&env, r#"CastSpellByName("Swift Palomino")"#);
    finish_cast(&env);
    run(&env, "A_Admin.AdvanceTime(0.1) checkMount(91) wipeEvents()");
    env
}

/// The first two events are those of each cast (`docs/specs/spell-cast-times.md`). The order of the
/// mount events after them is a choice of the simulator.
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
    let cast_end = if cfg!(feature = "client-mists") {
        r#""SUCCEEDED", "STOP""#
    } else {
        r#""STOP", "SUCCEEDED""#
    };
    run(
        &env,
        &format!(
            r#"
            checkMount(91)
            assert(hasAura(23227))
            checkEvents({cast_end}, "COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED true")
            A_Admin.AdvanceTime(0.1)
            checkEvents("UNIT_AURA")
            A_Admin.AdvanceTime(0.1)
            checkEvents()
            "#
        ),
    );
}

#[test]
fn a_dismount_takes_the_aura_of_the_mount() {
    let env = mounted_env();
    run(
        &env,
        r#"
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
fn the_host_input_ends_the_active_mount() {
    let env = mounted_env();
    run(
        &env,
        r#"
        A_Admin.SetMounted(true)
        checkMount(91)
        checkEvents()
        A_Admin.SetMounted(false)
        checkMount(nil)
        assert(not hasAura(23227))
        checkEvents("COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED false")
        "#,
    );
}

/// `supply_mounted` is the input of the GUI.
#[test]
fn the_host_mounts_the_player_without_a_mount_of_the_journal() {
    let env = env();
    env.supply_mounted(true).expect("mounted input");
    run(
        &env,
        r#"
        assert(IsMounted() and activeMount() == nil)
        checkEvents("PLAYER_MOUNT_DISPLAY_CHANGED true")
        "#,
    );
    env.supply_mounted(true).expect("mounted input");
    run(&env, "checkEvents()");
    env.supply_mounted(false).expect("mounted input");
    run(
        &env,
        r#"checkMount(nil) checkEvents("PLAYER_MOUNT_DISPLAY_CHANGED false")"#,
    );
    env.supply_mounted(false).expect("mounted input");
    run(&env, "checkEvents()");
}

#[test]
fn a_mount_ends_with_its_aura() {
    let env = mounted_env();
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

/// Clean room answer 540, 3: INFERRED, the server takes the mount.
#[test]
fn death_ends_the_mount() {
    run(
        &mounted_env(),
        r#"
        A_Admin.SetPlayerHealth(1, 100)
        checkMount(91)
        A_Admin.SetPlayerHealth(0, 100)
        checkMount(nil)
        assert(UnitIsDead("player") and not hasAura(23227))
        checkEvents("COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED false")
        "#,
    );
}

/// The journal looks for combat only before the cast.
#[test]
fn combat_during_the_cast_does_not_stop_the_mount() {
    let env = env();
    run(
        &env,
        "C_MountJournal.SummonByID(91) A_Admin.SetInCombat(true)",
    );
    finish_cast(&env);
    run(&env, "checkMount(91)");
}

#[test]
fn the_journal_casts_the_spell_of_the_mount() {
    let env = env();
    run(
        &env,
        r#"
        C_MountJournal.SummonByID(91)
        checkMount(nil, "Swift Palomino")
        checkEvents("SENT", "START")
        "#,
    );
    finish_cast(&env);
    run(&env, "checkMount(91)");
}

#[test]
fn the_journal_dismounts_the_active_mount_without_a_cast() {
    let env = mounted_env();
    run(
        &env,
        r#"
        C_MountJournal.SummonByID(91)
        checkMount(nil)
        checkEvents("COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED false")
        "#,
    );
}

#[test]
fn the_journal_dismounts_before_it_casts_another_mount() {
    let env = mounted_env();
    run(
        &env,
        r#"
        C_MountJournal.SummonByID(6)
        checkMount(nil, "Brown Horse")
        checkEvents("COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED false",
            "SENT", "START")
        "#,
    );
    finish_cast(&env);
    run(&env, "checkMount(6)");
}

/// No cast record and no event of a cast.
#[test]
fn the_journal_refuses_a_mount_with_an_error_only() {
    let env = env();
    run(
        &env,
        r#"
        C_MountJournal.SummonByID(999999)
        checkEvents("ERROR You have no valid mounts.") -- no Lua global on Mists
        A_Admin.SetInCombat(true)
        C_MountJournal.SummonByID(91)
        checkEvents("ERROR " .. SPELL_FAILED_AFFECTING_COMBAT)
        A_Admin.SetMountCollected(91, false)
        wipeEvents()
        C_MountJournal.SummonByID(91)
        checkEvents("ERROR " .. MOUNT_JOURNAL_NOT_COLLECTED)
        checkMount(nil)
        "#,
    );
}

/// INFERRED: the client reads its own string table, not the Lua global.
#[test]
fn a_changed_global_does_not_change_the_error_of_the_client() {
    let env = env();
    run(
        &env,
        r#"
        local text = SPELL_FAILED_AFFECTING_COMBAT
        SPELL_FAILED_AFFECTING_COMBAT = "changed"
        A_Admin.SetInCombat(true)
        C_MountJournal.SummonByID(91)
        checkEvents("ERROR " .. text)
        "#,
    );
}

/// The dismount comes before the check.
#[test]
fn a_refused_second_mount_leaves_the_player_on_foot() {
    let env = mounted_env();
    run(
        &env,
        r#"
        A_Admin.SetInCombat(true)
        C_MountJournal.SummonByID(6)
        checkMount(nil)
        checkEvents("COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED false",
            "ERROR " .. SPELL_FAILED_AFFECTING_COMBAT)
        "#,
    );
}

/// Changes the favorite mark of a mount through its row in the journal. No mount has it at first.
const SET_FAVORITE: &str = r#"
    function setFavorite(mount, favorite)
        for index = 1, C_MountJournal.GetNumDisplayedMounts() do
            if C_MountJournal.GetDisplayedMountID(index) == mount then
                C_MountJournal.SetIsFavorite(index, favorite)
                return
            end
        end
        error("no row of mount " .. mount)
    end
"#;

#[test]
fn a_random_summon_without_a_favorite_is_an_error() {
    let env = env();
    run(&env, SET_FAVORITE);
    run(
        &env,
        r#"
        C_MountJournal.SummonByID(0)
        checkEvents("ERROR " .. ERR_MOUNT_NO_FAVORITES)
        setFavorite(91, true)
        A_Admin.SetMountCollected(91, false)
        wipeEvents()
        C_MountJournal.SummonByID(0)
        checkEvents("ERROR " .. ERR_MOUNT_NO_FAVORITES)
        A_Admin.SetInCombat(true)
        wipeEvents()
        C_MountJournal.SummonByID(0)
        checkEvents("ERROR " .. SPELL_FAILED_AFFECTING_COMBAT)
        checkMount(nil)
        "#,
    );
}

#[test]
fn a_random_summon_casts_the_favorite_and_then_dismounts() {
    let env = env();
    run(&env, SET_FAVORITE);
    run(
        &env,
        r#"
        setFavorite(6, true)
        C_MountJournal.SummonByID(0)
        checkMount(nil, "Brown Horse")
        "#,
    );
    finish_cast(&env);
    run(
        &env,
        r#"
        checkMount(6)
        C_MountJournal.SummonByID(0)
        checkMount(nil)
        "#,
    );
}

#[test]
fn a_random_summon_reaches_each_favorite() {
    let env = env();
    run(&env, SET_FAVORITE);
    run(
        &env,
        r#"
        setFavorite(6, true)
        setFavorite(91, true)
        local seen = {}
        for _ = 1, 64 do
            C_MountJournal.SummonByID(0)
            seen[assert(UnitCastingInfo("player"))] = true
            assert(SpellStopCasting())
            A_Admin.SetGCD(0)
        end
        assert(seen["Brown Horse"] and seen["Swift Palomino"])
        "#,
    );
}

/// The player rides Swift Palomino, and slot 1 has the action of Brown Horse.
fn mounted_env_with_action() -> WowLuaEnv {
    let env = mounted_env();
    run(
        &env,
        r#"
        for index = 1, C_MountJournal.GetNumDisplayedMounts() do
            if C_MountJournal.GetDisplayedMountID(index) == 6 then
                C_MountJournal.Pickup(index)
            end
        end
        -- PTR puts a replaced action on the cursor.
        A_Admin.ClearActionSlot(1)
        PlaceAction(1)
        assert(HasAction(1) and GetCursorInfo() == nil)
        wipeEvents()
        "#,
    );
    env
}

/// Retail, PTR and Forever: the action is `SummonByID`, with its dismount and its check.
#[cfg(not(feature = "client-mists"))]
#[test]
fn a_mount_action_is_the_function_of_the_journal() {
    let env = mounted_env_with_action();
    run(
        &env,
        r#"
        local kind, mount = GetActionInfo(1)
        assert(kind == "summonmount" and mount == 6)
        A_Admin.SetInCombat(true)
        wipeEvents()
        UseAction(1)
        checkMount(nil)
        checkEvents("COMPANION_UPDATE MOUNT", "PLAYER_MOUNT_DISPLAY_CHANGED false",
            "ERROR " .. SPELL_FAILED_AFFECTING_COMBAT)
        "#,
    );
}

/// Mists: the action is the spell. The active mount stays until the end of the cast.
#[cfg(feature = "client-mists")]
#[test]
fn a_mount_action_is_the_spell_of_the_mount() {
    let env = mounted_env_with_action();
    run(
        &env,
        r#"
        local kind, spell, companionType = GetActionInfo(1)
        assert(kind == "companion" and spell == 458 and companionType == "MOUNT")
        UseAction(1)
        checkMount(91, "Brown Horse")
        "#,
    );
    finish_cast(&env);
    run(&env, "checkMount(6) UseAction(1) checkMount(nil)");
}

/// The random favorite has its own ID on the cursor and in the action.
#[cfg(not(feature = "client-mists"))]
#[test]
fn the_random_favorite_goes_through_the_cursor_to_the_action_bar() {
    let env = env();
    run(&env, SET_FAVORITE);
    run(
        &env,
        r#"
        A_Admin.ClearActionBars()
        setFavorite(91, true)
        C_MountJournal.Pickup(0)
        local kind, mount, index = GetCursorInfo()
        assert(kind == "mount" and mount == 268435455 and index == 0)
        PlaceAction(1)
        kind, mount = GetActionInfo(1)
        assert(kind == "summonmount" and mount == 268435455)
        assert(C_ActionBar.GetActionTexture(1))
        UseAction(1)
        checkMount(nil, "Swift Palomino")
        "#,
    );
    finish_cast(&env);
    run(&env, "checkMount(91) UseAction(1) checkMount(nil)");
}

/// Mists cannot put the random favorite on the cursor.
#[cfg(feature = "client-mists")]
#[test]
fn the_random_favorite_only_makes_the_cursor_empty() {
    run(
        &env(),
        r#"
        PickupCompanion("MOUNT", 1)
        assert(GetCursorInfo() == "companion")
        C_MountJournal.Pickup(0)
        assert(GetCursorInfo() == nil)
        "#,
    );
}

/// The third value is the index in the list that the journal shows now, or 0.
#[cfg(not(feature = "client-mists"))]
#[test]
fn the_cursor_tells_the_index_in_the_displayed_list() {
    run(
        &env(),
        r#"
        C_MountJournal.SetSearch("Swift Palomino")
        C_MountJournal.Pickup(1)
        local kind, mount, index = GetCursorInfo()
        assert(kind == "mount" and mount == 91 and index == 1)
        C_MountJournal.SetSearch("Brown Horse")
        assert(select(3, GetCursorInfo()) == 0)
        "#,
    );
}
