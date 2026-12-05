#![cfg(feature = "bnet-presence")]
use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn patch_12_0_1_presence_setters_are_published() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(type(rawget(C_BattleNet, 'SetAFK')) == 'function')
        assert(type(rawget(C_BattleNet, 'SetDND')) == 'function')
        C_BattleNet.SetAFK()
        C_BattleNet.SetDND(true)
    "#).unwrap();
    assert!(env.state().borrow().bnet_presence.is_afk);
    assert!(env.state().borrow().bnet_presence.is_dnd);
    env.exec("C_BattleNet.SetAFK(false); C_BattleNet.SetDND(false)").unwrap();
    assert!(!env.state().borrow().bnet_presence.is_afk);
    assert!(!env.state().borrow().bnet_presence.is_dnd);
}
