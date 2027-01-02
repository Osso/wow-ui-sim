//! Tests for `C_ClassTalents` flag probes backed by `TalentState`:
//!
//! - `C_ClassTalents.CanChangeTalents()` — `(canChange, canAdd,
//!   changeError_nilable)`
//! - `C_ClassTalents.GetHasStarterBuild()`
//! - `C_ClassTalents.GetStarterBuildActive()`
//!
//! Replaces the former `stub_false` entries in
//! `NAMESPACE_FALSE_STUBS`. Defaults: `canChange=true`,
//! `hasStarterBuild=false`, `isStarterBuildActive=false`.

#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn can_change_talents_defaults_to_true_with_nil_error() {
    let env = env();
    let (can_change, can_add, error_is_nil): (bool, bool, bool) = env
        .eval(
            r#"
            local canChange, canAdd, err = C_ClassTalents.CanChangeTalents()
            return canChange, canAdd, err == nil
            "#,
        )
        .unwrap();
    assert!(can_change);
    assert!(can_add);
    assert!(error_is_nil, "third return is nil when canChange is true");
}

#[test]
fn can_change_talents_returns_error_string_when_blocked() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.talents.can_change_talents = false;
    }

    let (can_change, can_add, error_type): (bool, bool, String) = env
        .eval(
            r#"
            local canChange, canAdd, err = C_ClassTalents.CanChangeTalents()
            return canChange, canAdd, type(err)
            "#,
        )
        .unwrap();
    assert!(!can_change);
    assert!(!can_add);
    assert_eq!(error_type, "string");
}

#[test]
fn get_has_starter_build_defaults_to_false() {
    let env = env();
    let has_starter: bool = env
        .eval("return C_ClassTalents.GetHasStarterBuild()")
        .unwrap();
    assert!(!has_starter);
}

#[test]
fn get_has_starter_build_reflects_talent_state_field() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.talents.has_starter_build = true;
    }
    let has_starter: bool = env
        .eval("return C_ClassTalents.GetHasStarterBuild()")
        .unwrap();
    assert!(has_starter);
}

#[test]
fn is_starter_build_active_defaults_to_false() {
    let env = env();
    let active: bool = env
        .eval("return C_ClassTalents.GetStarterBuildActive()")
        .unwrap();
    assert!(!active);
}

#[test]
fn is_starter_build_active_reflects_talent_state_field() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.talents.is_starter_build_active = true;
    }
    let active: bool = env
        .eval("return C_ClassTalents.GetStarterBuildActive()")
        .unwrap();
    assert!(active);
}

#[test]
fn has_unspent_hero_talent_points_defaults_to_remaining_points_for_active_subtree() {
    let env = env();
    if cfg!(feature = "client-wowforever") {
        // Camelot class trees contain no hero subtalent rows.
        env.exec(
            r#"
            for _, classID in ipairs({2,8}) do
                A_Admin.SetPlayerClass(classID)
                local canSpend, points=C_ClassTalents.HasUnspentHeroTalentPoints()
                assert(canSpend==false and points==0)
            end
        "#,
        )
        .unwrap();
        return;
    }
    crate::common::learn_hero_talents(&env);
    let (has_unspent, num_points): (bool, i32) = env
        .eval("return C_ClassTalents.HasUnspentHeroTalentPoints()")
        .unwrap();
    assert!(has_unspent);
    assert_eq!(
        num_points, 10,
        "level 80 gives the points of the levels 71 to 80"
    );
}

/// `TraitCurrencySource`: one class point at each even level from 10, one specialization point at
/// each odd level from 11, hero points from 71, and ten more points from 81 to 90.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_level_gives_the_talent_points() {
    let env = env();
    env.exec(
        r#"
        local function points(level)
            A_Admin.SetPlayerLevel(level)
            local config = C_ClassTalents.GetActiveConfigID()
            local found = {}
            for index, info in ipairs(C_Traits.GetTreeCurrencyInfo(config, 790, false)) do
                found[index] = info.maxQuantity
            end
            return table.concat(found, " ", 1, 3)
        end
        for level, wanted in pairs({
            [9] = "0 0 0", [10] = "1 0 0", [11] = "1 1 0", [70] = "31 30 0",
            [80] = "31 30 10", [90] = "34 34 13",
        }) do
            local got = points(level)
            assert(got == wanted, level .. ": " .. got)
        end
        "#,
    )
    .unwrap();
}
