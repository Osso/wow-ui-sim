//! PTR GroupFinder reads the supplied backfill observation, not party membership.
#![cfg(feature = "client-ptr")]

#[test]
fn ptr_backfill_allowed_true_false_and_cleared() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function check(expected)
            assert(select('#', CanPartyLFGBackfill()) == 1)
            assert(CanPartyLFGBackfill() == expected)
        end
        check(false)
        A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":true}')
        check(true)
        A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":false}')
        check(false)
        A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":true}')
        A_Admin.SetGlobalObservations('{}')
        check(false)
    "#,
    )
    .unwrap();
}
