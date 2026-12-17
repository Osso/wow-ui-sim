//! PTR GroupFinder reads the supplied backfill observation, not party membership.
#![cfg(feature = "client-ptr")]

#[test]
fn ptr_boost_status_is_independent_of_backfill_and_resets_on_omission() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(select('#', IsCharacterNewlyBoosted()) == 1 and IsCharacterNewlyBoosted() == false)
        A_Admin.SetGlobalObservations('{"characterNewlyBoosted":true}')
        assert(IsCharacterNewlyBoosted() == true and not CanPartyLFGBackfill())
        assert(not pcall(A_Admin.SetGlobalObservations, '{"characterNewlyBoosted":1}'))
        assert(IsCharacterNewlyBoosted() == true)
        A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":true}')
        assert(IsCharacterNewlyBoosted() == false and CanPartyLFGBackfill())
        assert(not pcall(A_Admin.SetGlobalObservations, '{"unknownObservation":true}'))
        assert(CanPartyLFGBackfill())
        A_Admin.SetGlobalObservations([[{"lfdRoleRestrictions":{"1203":[true,false,true]}}]])
        assert(GetLFDRoleRestrictions(1203))
        assert(not GetLFDRoleRestrictions(2748))
    "#,
    )
    .unwrap();
}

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
