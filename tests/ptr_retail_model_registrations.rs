//! Retail and PTR share the Retail models. A merge with a Retail-only gate must not remove
//! these globals on PTR.

#![cfg(feature = "retail-12-1-5")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn merchant_repair_and_battlefield_globals_answer_calls() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        CanMerchantRepair()
        GetRepairAllCost()
        assert(type(RepairAllItems) == "function")
        GetMaxBattlefieldID()
        GetBattlefieldWinner()
        GetBattlefieldInstanceExpiration()
        IsPVPTimerRunning()
        GetPVPTimer()
    "#,
    )
    .expect("every global is registered and callable");
}

#[test]
fn player_action_globals_are_registered() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    env.exec(
        r#"
        for _, name in ipairs({
            "Dismount", "ToggleSheath", "FollowUnit", "IsOutOfBounds", "UnitIsControlling",
            "GetSheathState", "GetAllowLowLevelRaid", "SetAllowLowLevelRaid", "ToggleSelfHighlight",
        }) do
            assert(type(_G[name]) == "function", name)
        end
    "#,
    )
    .expect("every global is registered");
}
