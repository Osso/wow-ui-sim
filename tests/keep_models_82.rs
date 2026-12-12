//! keep-models-82 (PR #49): owned-keystone queries follow player presence.
//! Q3 proved for Forever 70707 that no player means no keystone context and
//! the getters publish nothing; a present context with no matching field
//! publishes 0. Retail reuse is INFERRED.

#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::OwnedKeystone;

fn env_with_retained_key() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.state().borrow_mut().mythic_plus.owned_keystone = Some(OwnedKeystone {
        level: 12,
        challenge_map_id: 499,
    });
    env
}

const TRANSITION_LUA: &str = r#"
    local function probe()
        local levelCount, level = select('#', C_MythicPlus.GetOwnedKeystoneLevel()),
            C_MythicPlus.GetOwnedKeystoneLevel()
        local mapCount, map = select('#', C_MythicPlus.GetOwnedKeystoneChallengeMapID()),
            C_MythicPlus.GetOwnedKeystoneChallengeMapID()
        local rawCount, raw = select('#', C_MythicPlus.GetOwnedKeystoneMapID()),
            C_MythicPlus.GetOwnedKeystoneMapID()
        return levelCount, level or -1, mapCount, map or -1, rawCount, raw or -1
    end
    A_Admin.SetPlayerPresent(true)
    local present = {probe()}
    A_Admin.SetPlayerPresent(false)
    local absent = {probe()}
    A_Admin.SetPlayerPresent(true)
    local restored = {probe()}
    return {present, absent, restored}
    "#;

fn probe_phases(env: &WowLuaEnv) -> ([i32; 6], [i32; 6], [i32; 6]) {
    let phases: Vec<Vec<i32>> = env.eval(TRANSITION_LUA).expect("presence transition probe");
    let phase = |row: &[i32]| <[i32; 6]>::try_from(row).expect("six probe values per phase");
    (phase(&phases[0]), phase(&phases[1]), phase(&phases[2]))
}

#[test]
fn owned_keystone_queries_follow_player_presence_transitions() {
    let env = env_with_retained_key();
    let (present, absent, restored) = probe_phases(&env);
    assert_eq!(present, [1, 12, 1, 499, 1, 2649]);
    assert_eq!(absent, [0, -1, 0, -1, 0, -1]);
    assert_eq!(restored, [1, 12, 1, 499, 1, 2649]);
}

#[test]
fn owned_keystone_present_zero_survives_presence_toggle() {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.state().borrow_mut().mythic_plus.owned_keystone = Some(OwnedKeystone {
        level: 0,
        challenge_map_id: 0,
    });
    let (present, absent, restored) = probe_phases(&env);
    assert_eq!(present, [1, 0, 1, 0, 0, -1]);
    assert_eq!(absent, [0, -1, 0, -1, 0, -1]);
    assert_eq!(restored, [1, 0, 1, 0, 0, -1]);
}
