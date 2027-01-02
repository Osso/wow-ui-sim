//! Tests for `C_ClassTalents` flag probes backed by `TalentState`:
//!
//! - `C_ClassTalents.CanChangeTalents()` — `(canChange, canAdd,
//!   changeError_nilable)`
//! - `C_ClassTalents.GetHasStarterBuild()`
//! - `C_ClassTalents.GetStarterBuildActive()`
//!
//! Defaults: `canChange=true`; a new config of Retail and PTR has the starter build.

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

/// The default player has the committed starter build of its specialization. Forever has no rows.
#[test]
fn a_new_config_has_the_starter_build() {
    let env = env();
    let (has_build, is_active): (bool, bool) = env
        .eval("return C_ClassTalents.GetHasStarterBuild(), C_ClassTalents.GetStarterBuildActive()")
        .unwrap();
    let has_rows = !cfg!(feature = "client-wowforever");
    assert_eq!((has_build, is_active), (has_rows, has_rows));
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn each_specialization_gets_all_points_of_its_starter_build() {
    let env = env();
    env.exec(
        r#"
        A_Admin.SetPlayerLevel(90)
        for classID = 1, GetNumClasses() do
            A_Admin.SetPlayerClass(classID)
            for index = 1, C_SpecializationInfo.GetNumSpecializationsForClassID(classID) do
                A_Admin.SetSpec(index)
                local spec = PlayerUtil and PlayerUtil.GetCurrentSpecID() or index
                local config = C_ClassTalents.GetActiveConfigID()
                local tree = C_Traits.GetConfigInfo(config).treeIDs[1]
                local info = C_Traits.GetTreeCurrencyInfo(config, tree, false)
                local where = classID .. "/" .. spec
                assert(C_ClassTalents.GetStarterBuildActive(), where .. ": not active")
                assert(info[1].spent == 34 and info[2].spent == 34,
                    where .. ": " .. info[1].spent .. " " .. info[2].spent)
                assert(not C_ClassTalents.HasUnspentTalentPoints(), where .. ": unspent points")
                assert(not C_Traits.ConfigHasStagedChanges(config), where .. ": staged")
                assert(C_ClassTalents.GetNextStarterBuildPurchase() == nil, where .. ": next step")
            end
        end
        "#,
    )
    .unwrap();
}

/// `Enum.LoadConfigResult`: 1 is NoChangesNecessary, 2 is LoadInProgress.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_starter_build_is_switched_off_and_on() {
    let env = env();
    env.exec(
        r#"
        local config = C_ClassTalents.GetActiveConfigID()
        local function spent() return C_Traits.GetTreeCurrencyInfo(config, 790, false)[1].spent end
        local full = spent()
        assert(full > 0, "no build")
        assert(C_ClassTalents.SetStarterBuildActive(true) == 1, "same value")
        assert(C_ClassTalents.SetStarterBuildActive(false) == 2, "off")
        assert(not C_ClassTalents.GetStarterBuildActive() and spent() == full, "ranks stay")
        C_Traits.ResetTree(config, 790)
        C_Traits.CommitConfig(config)
        A_Admin.SetPlayerLevel(70)
        assert(spent() == 0, "without the flag the level gives no build")
        assert(C_ClassTalents.GetNextStarterBuildPurchase() == nil, "no step without the flag")
        assert(C_ClassTalents.SetStarterBuildActive(true) == 2, "on")
        assert(C_ClassTalents.GetStarterBuildActive() and spent() == 31, "build")
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn a_refused_starter_build_sends_its_event() {
    let env = env();
    env.exec(
        r#"
        C_ClassTalents.SetStarterBuildActive(false)
        refused = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("STARTER_BUILD_ACTIVATION_FAILED")
        frame:SetScript("OnEvent", function() refused = refused + 1 end)
        "#,
    )
    .unwrap();
    env.fire_on_update(0.1).unwrap();
    env.state().borrow_mut().talents.can_change_talents = false;
    env.exec("result = C_ClassTalents.SetStarterBuildActive(true)")
        .unwrap();
    env.fire_on_update(0.1).unwrap();
    let got: (i32, i32, bool) = env
        .eval("return result, refused, C_ClassTalents.GetStarterBuildActive()")
        .unwrap();
    assert_eq!(got, (2, 1, false));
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
