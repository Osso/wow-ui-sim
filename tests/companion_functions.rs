//! The five functions of the companion lists (clean room answer 315, D and E). See
//! `docs/specs/companion-functions.md`. Wrath reads its lists from the scenario:
//! `tests/wrath_character_pane.rs`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

/// The character has two mounts: Brown Horse (mount 6, spell 458) and Swift Palomino (mount 91,
/// spell 23227).
const SETUP: &str = r#"
    A_Admin.SetManualClock(1000)
    A_Admin.ClearActionBars()
    for _, mount in ipairs(C_MountJournal.GetMountIDs()) do
        A_Admin.SetMountCollected(mount, mount == 6 or mount == 91)
    end
    local events = {}
    local watcher = CreateFrame("Frame")
    watcher:RegisterEvent("COMPANION_LEARNED")
    watcher:RegisterEvent("COMPANION_UNLEARNED")
    watcher:RegisterEvent("COMPANION_UPDATE")
    watcher:SetScript("OnEvent", function(_, event, kind)
        table.insert(events, event .. " " .. tostring(kind))
    end)
    function checkEvents(...)
        local expected, actual = table.concat({...}, ", "), table.concat(events, ", ")
        assert(actual == expected, actual)
        wipe(events)
    end
    function checkValues(expected, ...)
        local values = {}
        for index = 1, select('#', ...) do
            values[index] = tostring((select(index, ...)))
        end
        local actual = table.concat(values, " ")
        assert(actual == expected, actual)
    end
    function checkUsage(usage, call, ...)
        local ok, message = pcall(call, ...)
        assert(not ok and message:find("Usage: " .. usage, 1, true), tostring(message))
    end
    function castName()
        return (UnitCastingInfo("player"))
    end
"#;

fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(&env, SETUP);
    env
}

#[track_caller]
fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).unwrap_or_else(|error| panic!("{error}"));
}

fn finish_cast(env: &WowLuaEnv) {
    run(env, "A_Admin.AdvanceTime(3)");
    tick_casting(env);
}

/// A mount of the journal is in the count, but it has no information.
#[test]
fn the_mount_list_has_a_count_and_no_information() {
    run(
        &env(),
        r#"
        assert(GetNumCompanions("MOUNT") == 2 and GetNumCompanions("mount") == 2)
        assert(select('#', GetCompanionInfo("MOUNT", 1)) == 0)
        assert(select('#', GetCompanionInfo("MOUNT", 3)) == 0)
        "#,
    );
}

/// Valorous Charger (mount 987, spell 254471) is a spell of the book and no companion.
#[test]
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
fn a_charger_of_the_paladin_is_no_companion() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        let mut charger = sim.world.mounts[0].clone();
        (charger.mount_id, charger.spell_id) = (987, 254471);
        charger.name = "Valorous Charger".to_string();
        charger.is_collected = true;
        sim.world.mounts.push(charger);
    }
    run(
        &env,
        r#"
        assert(GetNumCompanions("MOUNT") == 2, GetNumCompanions("MOUNT"))
        A_Admin.SetActionSlot(1, 254471)
        A_Admin.SetActionSlot(2, 458)
        checkValues("spell 254471", GetActionInfo(1))
        checkValues("companion 458 MOUNT", GetActionInfo(2))
        local macro = CreateMacro("Ride", "134400", "/cast Valorous Charger", false)
        A_Admin.SetMacroActionSlot(3, macro)
        checkValues("macro 254471 spell", GetActionInfo(3))
        "#,
    );
}

#[test]
#[cfg(classic_client_api)]
fn the_cooldown_of_a_companion_is_the_one_of_its_spell() {
    run(
        &env(),
        r#"
        checkValues("0 0 1", GetCompanionCooldown("MOUNT", 1))
        local spell = select(2, C_MountJournal.GetMountInfoByID(6))
        A_Admin.SetSpellCooldown(spell, 30)
        local cooling = 0
        for index = 1, GetNumCompanions("MOUNT") do
            local start, duration, enable = GetCompanionCooldown("mount", index)
            assert(enable == 1 and (duration == 0 or duration == 30), duration)
            assert(start == (duration == 30 and GetTime() or 0), start)
            cooling = cooling + duration
        end
        assert(cooling == 30, cooling)
        assert(select('#', GetCompanionCooldown("MOUNT", 3)) == 0)
        checkUsage("GetCompanionCooldown(type, index)", GetCompanionCooldown, "PET", 1)
        checkUsage("GetCompanionCooldown(type, index)", GetCompanionCooldown, "MOUNT")
        "#,
    );
}

#[test]
fn a_bad_type_or_index_is_the_usage_error() {
    run(
        &env(),
        r#"
        for _, kind in ipairs({"PET", ""}) do
            checkUsage("GetNumCompanions(type)", GetNumCompanions, kind)
            checkUsage("DismissCompanion(type)", DismissCompanion, kind)
        end
        checkUsage("GetNumCompanions(type)", GetNumCompanions)
        for name, call in pairs({
            GetCompanionInfo = GetCompanionInfo,
            CallCompanion = CallCompanion,
            PickupCompanion = PickupCompanion,
        }) do
            local usage = name .. "(type, index)"
            checkUsage(usage, call, "PET", 1)
            checkUsage(usage, call, "MOUNT")
            checkUsage(usage, call, "MOUNT", 0)
            checkUsage(usage, call, "MOUNT", "one")
        end
        "#,
    );
}

#[test]
fn a_call_casts_the_spell_and_does_not_dismount() {
    let env = env();
    run(
        &env,
        r#"
        CallCompanion("MOUNT", 3)
        CallCompanion("MOUNT", -1)
        assert(castName() == nil, "an index outside the list")
        CallCompanion("MOUNT", "2")
        assert(castName() == "Swift Palomino")
        "#,
    );
    finish_cast(&env);
    run(
        &env,
        r#"
        checkEvents("COMPANION_UPDATE MOUNT")
        CallCompanion("MOUNT", 2)
        assert(castName() == "Swift Palomino" and IsMounted(), "no toggle")
        "#,
    );
}

#[test]
fn a_dismiss_cancels_the_mounts_of_the_list_only() {
    let env = env();
    run(
        &env,
        r#"
        DismissCompanion("MOUNT")
        checkEvents()
        CallCompanion("MOUNT", 1)
        "#,
    );
    finish_cast(&env);
    run(
        &env,
        r#"
        checkEvents("COMPANION_UPDATE MOUNT")
        DismissCompanion("CRITTER")
        assert(IsMounted())
        DismissCompanion("MOUNT")
        assert(not IsMounted())
        checkEvents("COMPANION_UPDATE MOUNT")
        A_Admin.SetMounted(true)
        DismissCompanion("MOUNT")
        assert(IsMounted(), "a mount that is not in the list")
        "#,
    );
}

#[test]
fn a_companion_goes_through_the_cursor_to_the_action_bar() {
    run(
        &env(),
        r#"
        PickupCompanion("MOUNT", 3)
        assert(GetCursorInfo() == nil)
        PickupCompanion("MOUNT", 2)
        checkValues("companion 2 MOUNT", GetCursorInfo())
        PlaceAction(1)
        assert(GetCursorInfo() == nil)
        checkValues("companion 23227 MOUNT", GetActionInfo(1))
        assert(C_ActionBar.IsUsableAction(1) == true)
        A_Admin.SetMountCollected(91, false)
        assert(C_ActionBar.IsUsableAction(1) == false)
        A_Admin.SetMountCollected(91, true)
        UseAction(1)
        assert(castName() == "Swift Palomino")
        "#,
    );
}

/// The same spell is put down, another one is dropped.
#[test]
fn a_pickup_with_a_spell_on_the_cursor_makes_the_cursor_empty() {
    run(
        &env(),
        r#"
        for _, second in ipairs({1, 2}) do
            PickupCompanion("MOUNT", 1)
            assert(GetCursorInfo() == "companion")
            PickupCompanion("MOUNT", second)
            assert(GetCursorInfo() == nil)
        end
        "#,
    );
}

#[test]
fn an_addon_in_combat_changes_no_cursor_and_no_action() {
    let env = env();
    run(
        &env,
        r#"
        function pickup() PickupCompanion("MOUNT", 1) end
        function place() PlaceAction(1) end
        debug.setobjecttaint(pickup, "CompanionAddon")
        debug.setobjecttaint(place, "CompanionAddon")
        PickupAction(1)
        ClearCursor()
        A_Admin.SetInCombat(true)
        pickup()
        assert(GetCursorInfo() == nil)
        "#,
    );
    // The read of `pickup` taints its chunk, so the secure pickup has its own one.
    run(
        &env,
        r#"
        PickupCompanion("MOUNT", 1)
        assert(GetCursorInfo() == "companion")
        place()
        assert(GetCursorInfo() == nil and not HasAction(1), "a refused place empties the cursor")
        "#,
    );
}

#[test]
fn a_changed_list_sends_its_events() {
    run(
        &env(),
        r#"
        A_Admin.SetMountCollected(91, false)
        checkEvents("COMPANION_UNLEARNED nil", "COMPANION_UPDATE nil")
        assert(GetNumCompanions("MOUNT") == 1)
        A_Admin.SetMountCollected(91, false)
        checkEvents()
        A_Admin.SetMountCollected(91, true)
        checkEvents("COMPANION_LEARNED nil", "COMPANION_UPDATE nil")
        "#,
    );
}
