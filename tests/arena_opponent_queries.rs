//! Arena opponent queries on the clients whose UI calls them without a nil check.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use wow_ui_sim::c_api::c_pvp::ArenaOpponent;
use wow_ui_sim::lua_api::WowLuaEnv;

fn supply_opponent(env: &WowLuaEnv, unit: &str, guid: &str, spec_id: u32) {
    env.state().borrow_mut().arena_opponents.insert(
        unit.to_string(),
        ArenaOpponent {
            guid: guid.to_string(),
            class_index: 8,
            spec_id,
            gender: 3,
        },
    );
}

#[test]
fn arena_opponent_queries_follow_supplied_opponents() {
    let env = WowLuaEnv::new().expect("Lua environment");
    let read = "return GetNumArenaOpponents(), GetNumArenaOpponentSpecs(), \
                select('#', GetArenaOpponentSpec(1)), UnitExists('arena1')";
    let empty: (i64, i64, i64, bool) = env.eval(read).expect("queries outside an arena");
    assert_eq!(empty, (0, 0, 0, false));

    supply_opponent(&env, "arena1", "Player-1-00000001", 62);
    supply_opponent(&env, "arena2", "Player-1-00000002", 0);
    let supplied: (i64, i64, i64, bool) = env.eval(read).expect("queries inside an arena");
    assert_eq!(supplied, (2, 1, 2, true));
    let known: (i64, i64, i64) = env
        .eval("local spec, gender = GetArenaOpponentSpec(1) return spec, gender, select('#', GetArenaOpponentSpec(2))")
        .expect("specialization and gender");
    assert_eq!(known, (62, 3, 0));
    let guid: String = env.eval("return UnitGUID('arena2')").expect("arena GUID");
    assert_eq!(guid, "Player-1-00000002");
}
