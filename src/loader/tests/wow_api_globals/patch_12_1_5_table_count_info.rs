//! Bounded table counting and creation-hint contracts.

use crate::lua_api::WowLuaEnv;

#[cfg(not(feature = "client-wrath"))]
#[test]
fn table_create_requires_the_array_hint() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local usage = 'Usage: local table = table.create(arraySizeHint [, nodeSizeHint])'
        local function create(...)
            table.create(...)
        end
        local function check(...)
            local ok, err = pcall(create, ...)
            assert(not ok and type(err) == 'string', tostring(err))
            assert(err:match('bad argument #1 to .- %((.*)%)$') == usage, err)
        end
        check()
        check(nil)
        check(nil, 2)
        "#,
    )
    .unwrap();
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn table_create_valid_hints_return_empty_tables() {
    let env = WowLuaEnv::new().unwrap();
    env.eval::<()>(
        r#"
        local function check(value)
            assert(type(value) == 'table' and next(value) == nil)
        end
        check(table.create(3))
        check(table.create(3, 2))
        check(table.create(0, 0))
        check(table.create(1, nil))
        assert(table.create(0) ~= table.create(0))
    "#,
    )
    .unwrap();
}

#[cfg(feature = "table-count-info")]
#[test]
fn table_getcountinfo_counts_mixed_and_empty_tables() {
    let env = WowLuaEnv::new().unwrap();
    env.eval::<()>(
        r#"
        local values = {[1]='a', [3]=false, [-1]='negative', [1.5]='fractional', named='x'}
        assert(type(table.getcountinfo) == 'function')
        assert(select('#', table.getcountinfo(values)) == 3)
        local total, positive, maximum = table.getcountinfo(values)
        assert(total == 5 and positive == 2 and maximum == 3)
        assert(select('#', table.getcountinfo({})) == 3)
        total, positive, maximum = table.getcountinfo({})
        assert(total == 0 and positive == 0 and maximum == 0)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "table-count-info")]
#[test]
fn table_count_retains_single_return() {
    let env = WowLuaEnv::new().unwrap();
    env.eval::<()>(
        r#"
        local values = {[1]='a', [3]=false, [-1]='negative', [1.5]='fractional', named='x'}
        assert(select('#', table.count(values)) == 1)
        assert(table.count(values) == 5)
        assert(table.count({}) == 0)
    "#,
    )
    .unwrap();
}

#[cfg(not(feature = "table-count-info"))]
#[test]
fn table_getcountinfo_is_absent_before_ptr() {
    let env = WowLuaEnv::new().unwrap();
    let kind: String = env.eval("return type(table.getcountinfo)").unwrap();
    assert_eq!(kind, "nil");
}
