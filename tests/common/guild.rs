//! The guild of the default character. The default Wrath character has none.

use wow_ui_sim::lua_api::WowLuaEnv;

/// On Wrath, join the guild and get the roster that the other clients have by default.
pub fn supply_default_guild(env: &WowLuaEnv) {
    if !cfg!(feature = "client-wrath") {
        return;
    }
    env.exec(
        r#"
        A_Admin.JoinGuild("Heroes of Azeroth", "Member", 2)
        A_Admin.SetGuildRoster('[{"name": "Uther", "rankIndex": 1, "online": true}, ' ..
            '{"name": "Jaina", "rankIndex": 2, "online": false}]')
        "#,
    )
    .expect("supply a guild");
}
