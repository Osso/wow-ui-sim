//! PTR: supplied `partyLfgBackfillAllowed` drives `CanPartyLFGBackfill`.
//! INFERRED host observation; see docs/specs/lfg-backfill-eligibility.md.

#[cfg(feature = "client-ptr")]
#[test]
fn ptr_backfill_allowed_true_false_and_cleared() {
    use wow_ui_sim::lua_api::WowLuaEnv;

    let env = WowLuaEnv::new().unwrap();
    // Default (cleared) is false.
    let result: (bool, i64) = env
        .eval("return CanPartyLFGBackfill(), select('#', CanPartyLFGBackfill())")
        .unwrap();
    assert_eq!(result, (false, 1));

    env.exec(r#"A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":true}')"#)
        .unwrap();
    let result: bool = env.eval("return CanPartyLFGBackfill()").unwrap();
    assert!(result);

    env.exec(r#"A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":false}')"#)
        .unwrap();
    let result: bool = env.eval("return CanPartyLFGBackfill()").unwrap();
    assert!(!result);

    // Re-set true, then clear with an empty object.
    env.exec(r#"A_Admin.SetGlobalObservations('{"partyLfgBackfillAllowed":true}')"#)
        .unwrap();
    env.exec(r#"A_Admin.SetGlobalObservations('{}')"#).unwrap();
    let result: bool = env.eval("return CanPartyLFGBackfill()").unwrap();
    assert!(!result);
}

#[cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn backfill_query_absent_on_classic_profiles() {
    // Retail/WowForever share the global_observations query (Retail only for
    // backfill); PTR uses the narrow module above. Classic profiles must not
    // gain the global.
    use wow_ui_sim::lua_api::WowLuaEnv;

    let env = WowLuaEnv::new().unwrap();
    let present: bool = env
        .eval("return rawget(_G, 'CanPartyLFGBackfill') ~= nil")
        .unwrap();
    assert!(!present, "backfill query must not leak to classic profiles");
}
