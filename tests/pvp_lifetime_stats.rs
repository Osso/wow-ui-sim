use wow_ui_sim::lua_api::WowLuaEnv;

/// The supplied snapshot (kills, dishonorable kills, highest rank) and what the client returns of it.
fn lifetime_stats(env: &WowLuaEnv, supplied: &str) -> String {
    env.exec(&format!("A_Admin.SetPVPLifetimeStats({supplied})"))
        .expect("lifetime snapshot should be seeded");
    env.eval("return strjoin(' ', GetPVPLifetimeStats())")
        .expect("lifetime snapshot should be readable")
}

#[test]
fn lifetime_stats_read_each_supplied_field() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    // 3.3.5 has no dishonorable kills: `hk, highestRank` in the stock `HonorFrame.lua`.
    let expected = if cfg!(feature = "client-wrath") {
        ["91 10", "22 4"]
    } else {
        ["91 7 10", "22 1 4"]
    };
    assert_eq!(lifetime_stats(&env, "91, 7, 10"), expected[0]);
    assert_eq!(lifetime_stats(&env, "22, 1, 4"), expected[1]);
}
