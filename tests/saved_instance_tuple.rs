//! VERIFIED (R88h308309, Retail 70688 and Forever 70707): `GetSavedInstanceInfo`
//! returns unsigned low/high packed instance IDs and encounter total/completed;
//! a missing row returns the fixed 14-value tuple and a non-numeric index errors
//! with `Usage: GetSavedInstanceInfo(index)`.
//! VERIFIED (R88h311, Retail 70688 and Forever 70707): `SetSavedInstanceExtend(index, extend)`
//! requires a numeric index and a boolean, returns nothing, and mutates the row's extended
//! flag (slot 6) unless difficulty flag `0x10` blocks the write; out-of-range indices no-op.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::{
    WowLuaEnv,
    state::{SavedInstanceEncounter, SavedInstanceRow},
};

const LOW_ID: u32 = 0xfedcba98;
const HIGH_ID: u32 = 0x87654321;
const DETAIL_SIZE: u32 = 0x89abcdef;

fn env_with_mixed_row() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    let encounter = |name: &str, defeated: bool| SavedInstanceEncounter {
        boss_name: name.into(),
        texture: 0,
        defeated,
    };
    let row = SavedInstanceRow {
        name: "Vault Tuple".into(),
        instance_id: LOW_ID as i32,
        instance_id2: HIGH_ID as i32,
        map_id: -2147483647,
        map_type: 2,
        map_size: 52,
        difficulty_size: DETAIL_SIZE,
        extension_policy: true,
        difficulty_flags: 16,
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
    assert(v[8] == true and v[9] == 2309737967 and v[10] == '', 'map and difficulty')
    assert(v[13] == true and v[14] == -2147483647, 'extension and signed map')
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
    let env = env_with_mixed_row();
    env.exec(TUPLE).unwrap();
    {
        let mut sim = env.state().borrow_mut();
        let row = &mut sim.world.saved_instances[0];
        row.difficulty_size = 0;
        row.difficulty_flags = 0;
        row.map_type = 1;
    }
    env.exec(
        "local v={GetSavedInstanceInfo(1)}; assert(v[8]==false and v[9]==52 and v[13]==false)",
    )
    .unwrap();
    env.state().borrow_mut().world.saved_instances[0].extension_policy = false;
    env.exec("assert(select(13, GetSavedInstanceInfo(1)) == true)")
        .unwrap();
    env.state().borrow_mut().world.saved_instances[0].extended = true;
    env.exec("assert(select(13, GetSavedInstanceInfo(1)) == false)")
        .unwrap();
}

const EXTEND: &str = r#"
    local function slot6() return select(6, GetSavedInstanceInfo(1)) end
    assert(slot6() == false)
    assert(select('#', SetSavedInstanceExtend(1, true)) == 0, 'blocked arity')
    assert(slot6() == false, 'difficulty flag 0x10 blocks write')
"#;

const EXTEND_CALLS: &str = r#"
    assert(select('#', SetSavedInstanceExtend(1, true)) == 0, 'set arity')
    assert(select(6, GetSavedInstanceInfo(1)) == true, 'slot6 set')
    assert(select(13, GetSavedInstanceInfo(1)) == false, 'slot13 cleared')
    assert(select('#', SetSavedInstanceExtend(1, false)) == 0, 'clear arity')
    assert(select(6, GetSavedInstanceInfo(1)) == false, 'slot6 cleared')
    for _, i in ipairs({0, -1, 2, 99}) do
        assert(select('#', SetSavedInstanceExtend(i, true)) == 0, 'oor arity '..i)
    end
    assert(select(6, GetSavedInstanceInfo(1)) == false, 'oor must not mutate')
    for _, a in ipairs({{'x', true}, {true, true}, {1, 'x'}, {1, 1}, {1, nil}, {nil, true}}) do
        assert(not pcall(SetSavedInstanceExtend, a[1], a[2]))
    end
    assert(not pcall(SetSavedInstanceExtend))
    assert(not pcall(SetSavedInstanceExtend, 1))
    assert(select(6, GetSavedInstanceInfo(1)) == false, 'bad args must not mutate')
"#;

const EXTEND_POLICY: &str = r#"
    assert(select(13, GetSavedInstanceInfo(1)) == true, 'policy forces slot13')
    assert(select(6, GetSavedInstanceInfo(1)) == false)
    assert(select('#', SetSavedInstanceExtend(1, true)) == 0, 'policy arity')
    assert(select(6, GetSavedInstanceInfo(1)) == true, 'policy must not block write')
    assert(select(13, GetSavedInstanceInfo(1)) == false, 'policy slot13 cleared')
"#;

#[test]
fn set_saved_instance_extend_slot6_mutation_and_guards() {
    let env = env_with_mixed_row();
    env.exec(EXTEND).unwrap();
    env.state().borrow_mut().world.saved_instances[0].difficulty_flags = 0;
    env.exec(EXTEND_CALLS).unwrap();
    env.state().borrow_mut().world.saved_instances[0].extension_policy = false;
    env.exec(EXTEND_POLICY).unwrap();
    assert!(env.state().borrow().world.saved_instances[0].extended);
}
