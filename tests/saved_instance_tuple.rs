//! VERIFIED (R88h308309, Retail 70688 and Forever 70707): `GetSavedInstanceInfo`
//! returns unsigned low/high packed instance IDs and encounter total/completed;
//! a missing row returns the fixed 14-value tuple and a non-numeric index errors
//! with `Usage: GetSavedInstanceInfo(index)`.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::{
    WowLuaEnv,
    state::{SavedInstanceEncounter, SavedInstanceRow},
};

fn env_with_mixed_row() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let encounter = |name: &str, defeated: bool| SavedInstanceEncounter {
        boss_name: name.into(),
        texture: 0,
        defeated,
    };
    let row = SavedInstanceRow {
        name: "Vault Tuple".into(),
        instance_id: 0xfedcba98_u32 as i32,
        instance_id2: 0x87654321_u32 as i32,
        encounters: vec![encounter("Boss One", true), encounter("Boss Two", false)],
        ..Default::default()
    };
    env.state().borrow_mut().world.saved_instances = vec![row];
    env
}

const TUPLE: &str = r#"
    local v = {GetSavedInstanceInfo(1)}
    assert(select('#', GetSavedInstanceInfo(1)) == 14, 'arity')
    assert(v[1] == 'Vault Tuple', 'name '..tostring(v[1]))
    assert(v[2] == 4275878552, 'low '..tostring(v[2]))
    assert(v[7] == 2271560481, 'high '..tostring(v[7]))
    assert(v[11] == 2 and v[12] == 1, 'counts '..tostring(v[11])..'/'..tostring(v[12]))
    local m = {GetSavedInstanceInfo(2)}
    assert(select('#', GetSavedInstanceInfo(2)) == 14, 'missing arity')
    assert(m[1] == nil and m[2] == 0 and m[3] == nil and m[4] == 0, 'missing 1-4')
    assert(m[5] == false and m[6] == false and m[7] == 0 and m[8] == false, 'missing 5-8')
    assert(m[9] == 0 and m[10] == '' and m[11] == 0 and m[12] == 0, 'missing 9-12')
    assert(m[13] == false and m[14] == 0, 'missing 13-14')
    for _, bad in ipairs({'x', true}) do
        local ok, err = pcall(GetSavedInstanceInfo, bad)
        assert(not ok and tostring(err):find('Usage: GetSavedInstanceInfo(index)', 1, true), 'usage '..tostring(err))
    end
    local ok, err = pcall(GetSavedInstanceInfo)
    assert(not ok and tostring(err):find('Usage: GetSavedInstanceInfo(index)', 1, true), 'usage nil '..tostring(err))
"#;

#[test]
fn saved_instance_tuple_unsigned_ids_counts_missing_and_usage() {
    env_with_mixed_row().exec(TUPLE).unwrap();
}
