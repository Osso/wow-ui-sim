#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

//! retire-workarounds-96: the six VERIFIED R88y flag-3 Unit globals leave the
//! temporary legacy copy; on Forever they gain distinct flag-3 secure
//! counterparts after the `_G` snapshot. See
//! docs/specs/secure-legacy-unit-globals-retire-workarounds-96.md.
//!
//! RED on base d98ce6f1ca (Forever only): the secure copies are the same
//! function object as ordinary `_G` (legacy copy), so the distinctness
//! assertion fails. Retail never routed the six through the legacy copy (the
//! getters were excluded and the setters were PTR-only compatibility), so the
//! Retail runs are preservation and pass at base. PTR is a preservation
//! selector (same-object setters, no secure getters) and passes at base.

use wow_ui_sim::lua_api::WowLuaEnv;

const SIX_CSV: &str = "'UnitGetAvailableRoles', 'UnitHasIncomingResurrection', \
    'UnitHasLFGDeserter', 'UnitHasLFGRandomCooldown', 'UnitSetRole', 'UnitSetRoleEnum'";

const DISTINCT_PROBE: &str = r#"
    local names = { __SIX__ }
    for _, name in ipairs(names) do
        local ordinary = rawget(_G, name)
        assert(type(ordinary) == "function", name .. " must stay in ordinary _G")
        local secure = rawget(__secureenv, name)
        assert(type(secure) == "function", name .. " must publish to secureenv")
        assert(not rawequal(ordinary, secure),
            name .. " secure copy must be a distinct flag-3 object")
    end
"#;

fn distinct_probe() -> String {
    DISTINCT_PROBE.replace("__SIX__", SIX_CSV)
}

const SECURE_CALLS: &str = r#"
    assert(UnitHasLFGDeserter("player") == false, "secure deserter must read false")
    assert(UnitHasLFGRandomCooldown("player") == false, "secure cooldown must read false")
    assert(UnitHasIncomingResurrection("player") == false, "secure resurrection must read false")
    local tank, healer, damage = UnitGetAvailableRoles("player")
    assert(type(tank) == "boolean" and type(healer) == "boolean"
        and type(damage) == "boolean", "secure available roles must return three bools")
    assert(UnitSetRoleEnum("player", 0) == true, "secure enum setter must commit")
    assert(UnitGroupRolesAssigned("player") == "TANK", "secure enum commit must read back")
    assert(UnitSetRole("player", "NONE") == true, "secure string setter must commit")
    assert(UnitGroupRolesAssigned("player") == "NONE", "secure string commit must read back")
"#;

// Shipped RolePoll / UnitPopup code loads into ordinary `_G`, so it runs there.
const ORDINARY_CONSUMERS: &str = r#"
    assert(type(RolePollPopup_Show) == "function", "shipped RolePoll must load")
    local tank, healer, damage = UnitGetAvailableRoles("player")
    assert(type(tank) == "boolean" and type(healer) == "boolean"
        and type(damage) == "boolean", "available roles must return three bools")
    RolePollPopup_Show(RolePollPopup)
    assert(RolePollPopupRoleButtonTank:IsEnabled() == tank, "shipped poll tank state")
    assert(RolePollPopupRoleButtonHealer:IsEnabled() == healer, "shipped poll healer state")
    assert(RolePollPopupRoleButtonDPS:IsEnabled() == damage, "shipped poll damage state")
    assert(UnitHasLFGDeserter("player") == false, "deserter must read false")
    assert(UnitHasLFGRandomCooldown("player") == false, "cooldown must read false")
    assert(UnitHasIncomingResurrection("player") == false, "resurrection must read false")
    local context = { unit = "player" }
    assert(UnitPopupSetRoleTankButton:OnClick(context) == MenuResponse.Close, "popup write")
    assert(UnitGroupRolesAssigned("player") == "TANK", "shipped popup write must commit")
    assert(UnitPopupSetRoleNoneButton:OnClick(context) == MenuResponse.Close, "popup clear")
    assert(UnitGroupRolesAssigned("player") == "NONE", "shipped popup clear must commit")
"#;

const SECURE_WRITE: &str = r#"
    assert(UnitSetRoleEnum("player", Enum.LFGRole.Healer) == true, "secure setter commits")
"#;

const ORDINARY_READBACK: &str = r#"
    assert(UnitPopupSetRoleHealerButton:IsChecked({ unit = "player" }),
        "shipped popup must observe the secure write")
    RolePollPopup_Show(RolePollPopup)
    assert(RolePollPopup.role == Enum.LFGRole.Healer, "shipped poll must read secure write")
    assert(RolePollPopupRoleButtonHealer.checkButton:GetChecked(), "shipped poll checks healer")
"#;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

fn full_startup_env() -> WowLuaEnv {
    let env = env();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(&env, wow_ui_sim::screen::ScreenKind::Game);
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
fn assert_distinct(env: &WowLuaEnv) {
    env.exec(&distinct_probe())
        .expect("six secure counterparts must be distinct flag-3 objects");
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_secure_six_are_distinct_flag3_counterparts() {
    test_timeout! {
        let env = env();
        assert_distinct(&env);
        env.exec_rilua_secure(SECURE_CALLS)
            .expect("secure chunks must call the six through their secure names");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_original_consumers_read_live_secure_six() {
    test_timeout! {
        let env = full_startup_env();
        assert_distinct(&env);
        env.exec(ORDINARY_CONSUMERS)
            .expect("original consumers must read the live ordinary six");
        env.exec_rilua_secure(SECURE_WRITE)
            .expect("secure chunk must write through the secure setter");
        env.exec(ORDINARY_READBACK)
            .expect("original consumers must observe the secure write");
        assert!(
            env.state().borrow().lua_errors.is_empty(),
            "full startup secure-six consumer Lua errors: {:?}",
            env.state().borrow().lua_errors
        );
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_publication_stays_equal_to_base() {
    let env = env();
    env.exec(
        r#"
        for _, name in ipairs({
            "UnitGetAvailableRoles", "UnitHasIncomingResurrection",
            "UnitHasLFGDeserter", "UnitHasLFGRandomCooldown",
        }) do
            assert(type(rawget(_G, name)) == "function",
                name .. " must stay registered in ordinary _G on PTR")
            assert(rawget(__secureenv, name) == nil,
                name .. " must have no secure copy on PTR, as at base")
        end
        for _, name in ipairs({ "UnitSetRole", "UnitSetRoleEnum" }) do
            assert(type(rawget(_G, name)) == "function",
                name .. " must stay registered in ordinary _G on PTR")
            assert(rawequal(rawget(_G, name), rawget(__secureenv, name)),
                name .. " secure copy must stay the same object on PTR, as at base")
        end
        "#,
    )
    .expect("PTR publication must stay equal to base");
}
