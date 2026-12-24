#![cfg(feature = "bnet-presence")]
use wow_ui_sim::c_api::c_battle_net::Presence;
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn patch_12_0_1_presence_setters_are_published() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(type(rawget(C_BattleNet, 'SetAFK')) == 'function')
        assert(type(rawget(C_BattleNet, 'SetDND')) == 'function')
        C_BattleNet.SetAFK()
    "#,
    )
    .unwrap();
    let status = || env.state().borrow().bnet_presence;
    assert_eq!(status(), Presence::Afk);
    env.exec("C_BattleNet.SetDND(true)").unwrap();
    assert_eq!(status(), Presence::Dnd, "the request clears AFK");
    env.exec("C_BattleNet.SetAFK(false)").unwrap();
    assert_eq!(status(), Presence::Dnd);
    env.exec("C_BattleNet.SetDND(false)").unwrap();
    assert_eq!(status(), Presence::Available);
}
