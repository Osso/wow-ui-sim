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
//! RED on base d98ce6f1ca: Forever secure copies are the same function object
//! as ordinary `_G` (legacy copy); Retail setters likewise share the object
//! before the publisher replaces them only when the publisher runs after the
//! copy — the fresh-env distinctness assertion is the binding check. PTR is a
//! preservation selector (same-object setters, no secure getters) and passes
//! at base.

use wow_ui_sim::lua_api::WowLuaEnv;

const SIX: [&str; 6] = [
    "UnitGetAvailableRoles",
    "UnitHasIncomingResurrection",
    "UnitHasLFGDeserter",
    "UnitHasLFGRandomCooldown",
    "UnitSetRole",
    "UnitSetRoleEnum",
];

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("lua env should initialize")
}

fn full_startup_env() -> WowLuaEnv {
    let env = env();
    crate::common::load_game_startup_inventory(&env);
    env.apply_post_load_workarounds();
    wow_ui_sim::startup::fire_startup_events_for_screen(
        &env,
        wow_ui_sim::screen::ScreenKind::Game,
    );
    env
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn model_profiles_secure_six_are_distinct_flag3_counterparts() {
    test_timeout! {
        let env = env();
        let names = SIX
            .iter()
            .map(|name| format!("'{name}'"))
            .collect::<Vec<_>>()
            .join(", ");
        let probe = format!(
            r#"
            local names = {{{names}}}
            for _, name in ipairs(names) do
                local ordinary = rawget(_G, name)
                assert(type(ordinary) == "function",
                    name .. " must stay registered in ordinary _G")
                local secure = rawget(__secureenv, name)
                assert(type(secure) == "function",
                    name .. " must be published to secureenv on model profiles")
                assert(not rawequal(ordinary, secure),
                    name .. " secure copy must be a distinct flag-3 object, not the legacy same-object copy")
            end
            "#
        );
        env.exec(&probe)
            .expect("six secure counterparts must be distinct flag-3 objects");
        env.exec_rilua_secure(
            r#"
            assert(type(UnitHasLFGDeserter) == "function")
            assert(UnitHasLFGDeserter("player") == false,
                "secure deserter probe must return false without deserter state")
            assert(UnitHasLFGRandomCooldown("player") == false,
                "secure cooldown probe must return false without cooldown state")
            assert(UnitHasIncomingResurrection("player") == false,
                "secure resurrection probe must return false without pending resurrection")
            local tank, healer, damage = UnitGetAvailableRoles("player")
            assert(type(tank) == "boolean" and type(healer) == "boolean"
                and type(damage) == "boolean",
                "secure available-roles probe must return three bools")
            assert(UnitSetRoleEnum("player", 0) == true,
                "secure enum setter must commit the tank role")
            assert(UnitGroupRolesAssigned("player") == "TANK",
                "secure setter must be visible through the live getter")
            assert(UnitSetRole("player", "NONE") == true,
                "secure string setter must clear the role")
            assert(UnitGroupRolesAssigned("player") == "NONE",
                "secure clear must be visible through the live getter")
            "#,
        )
        .expect("secure chunks must call the six through their secure names");
    }
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn full_startup_original_consumers_read_live_secure_six() {
    test_timeout! {
        let env = env();
        env.exec(
            r#"
            local names = {
                "UnitGetAvailableRoles", "UnitSetRoleEnum", "UnitSetRole",
            }
            for _, name in ipairs(names) do
                assert(not rawequal(rawget(_G, name), rawget(__secureenv, name)),
                    name .. " secure copy must stay distinct after bootstrap")
            end
            "#,
        )
        .expect("fresh env: secure six must not be the legacy same-object copy");
        let env = full_startup_env();
        env.exec_rilua_secure(
            r#"
            assert(type(RolePollPopup_Show) == "function",
                "shipped RolePoll owner must load at full startup")
            assert(type(UnitPopupSetRoleTankButton) == "table",
                "shipped UnitPopup role mixins must load at full startup")
            local tank, healer, damage = UnitGetAvailableRoles("player")
            assert(type(tank) == "boolean" and tank == true,
                "shipped available-roles default must include tank for the player")
            assert(type(healer) == "boolean" and type(damage) == "boolean",
                "shipped available-roles must return three bools")
            assert(UnitHasLFGDeserter("player") == false,
                "shipped deserter probe must read false for the player")
            assert(UnitHasLFGRandomCooldown("player") == false,
                "shipped cooldown probe must read false for the player")
            assert(UnitHasIncomingResurrection("player") == false,
                "shipped resurrection probe must read false without resurrection")
            local context = { unit = "player" }
            assert(UnitPopupSetRoleTankButton:IsEnabled(context) == true,
                "shipped grid must enable the tank role from live availability")
            assert(UnitPopupSetRoleTankButton:OnClick(context) == MenuResponse.Close,
                "shipped popup write must close through the secure setter")
            assert(UnitGroupRolesAssigned("player") == "TANK",
                "shipped popup write must commit through the secure setter")
            assert(UnitPopupSetRoleNoneButton:OnClick(context) == MenuResponse.Close,
                "shipped popup clear must close through the secure setter")
            assert(UnitGroupRolesAssigned("player") == "NONE",
                "shipped popup clear must commit through the secure setter")
            "#,
        )
        .expect("original consumers must read live values through secure six");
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
