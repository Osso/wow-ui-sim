//! Last-login time in the guild list of Wrath, Mists, Era and Anniversary.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// The default guild lists Uther (online) and Jaina (offline).
#[test]
fn the_time_is_split_into_years_months_days_and_hours() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(
        r#"
        local function shown(index)
            return string.format("%d %d %d %d", GetGuildRosterLastOnline(index))
        end
        assert(GetGuildRosterInfo(2) == "Jaina")
        assert(shown(2) == "0 0 0 0", "not supplied")
        A_Admin.SetGuildMemberLastOnline("Jaina", 24 * (360 + 2 * 30 + 3) + 5)
        assert(shown(2) == "1 2 3 5", shown(2))
        assert(shown(1) == "0 0 0 0", "other member")
        assert(GetGuildRosterLastOnline(99) == nil)
        "#,
    )
    .expect("last login");
}

#[cfg(feature = "client-wrath")]
#[test]
fn the_stock_guild_list_shows_the_days() {
    let env = WowLuaEnv::new().expect("Lua environment");
    crate::common::load_game_startup_inventory(&env);
    env.exec(
        r#"
        A_Admin.SetGuildMemberLastOnline("Jaina", 77)
        local text = GuildFrame_GetLastOnline(2)
        assert(text == string.format(LASTONLINE_DAYS, 3), text)
        "#,
    )
    .expect("stock text");
}
