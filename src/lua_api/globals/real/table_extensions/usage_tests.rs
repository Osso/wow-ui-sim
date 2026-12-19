use crate::lua_api::WowLuaEnv;

fn assert_lua(code: &str) {
    WowLuaEnv::new().unwrap().exec(code).unwrap();
}

#[test]
fn table_extensions_validate_table_arguments() {
    assert_lua(
        r#"
        local cases = {
            { table.count, "count = table.count", function(f) assert(f({2, 7, k = 8}) == 3) end },
            { table.indexof, "index = table.indexof", function(f) assert(f({2, 7}, 7) == 2) end },
            { table.contains, "containsValue = table.contains", function(f) assert(f({k = 7}, 7) and not f({}, 7)) end },
            { table.isempty, "empty = table.isempty", function(f) assert(f({}) and not f({k = 7})) end },
            { table.values, "values = table.values", function(f) assert(f({k = 7})[1] == 7) end },
            { table.removevalue, "removedCount = table.removevalue", function(f)
                local t = {7, 2, 7}
                assert(f(t, 7) == 2 and #t == 1 and t[1] == 2)
            end },
            { table.freeze, "frozen = table.freeze", function(f)
                local t = {7}
                assert(rawequal(t, f(t)) and table.isfrozen(t) and t[1] == 7)
            end },
            { table.isfrozen, "frozen = table.isfrozen", function(f)
                local t = {7}
                assert(not f(t))
                table.freeze(t)
                assert(f(t))
            end },
            { table.getcountinfo, "maxPositiveIntegerKey = table.getcountinfo", function(f)
                local total, integer, maximum = f({ [19] = true, [3] = true, k = true })
                assert(total == 3 and integer == 2 and maximum == 19)
            end },
        }
        for _, case in ipairs(cases) do
            local f, usage, check = unpack(case)
            check(f)
            local ok, err = pcall(f, 42)
            assert(not ok and err:find("bad argument #1", 1, true), tostring(err))
            assert(err:find(usage, 1, true), err)
            ok, err = pcall(f)
            assert(not ok and err:find(usage, 1, true), tostring(err))
        end
    "#,
    );
}

#[test]
fn table_extensions_validate_unordered_removal_before_mutation() {
    assert_lua(
        r#"
        local t = { 'first', 'middle', 'last' }
        for _, index in ipairs({ {}, math.huge, math.huge - math.huge, 2^31 }) do
            local ok, err = pcall(table.removeunordered, t, index)
            assert(not ok and err:find("bad argument #2", 1, true), tostring(err))
            assert(err:find("outside of expected range -2147483648 to 2147483647", 1, true), err)
            assert(#t == 3 and t[2] == 'middle' and t[3] == 'last')
        end
        local ok, err = pcall(table.removeunordered, nil, 2)
        assert(not ok and err:find("Usage: local value = table.removeunordered", 1, true), tostring(err))
        assert(table.removeunordered(t, "2") == 'middle')
        assert(#t == 2 and t[1] == 'first' and t[2] == 'last')
        assert(select('#', table.removeunordered(t, 9)) == 1 and #t == 2)
        assert(table.removeunordered(t) == 'last' and #t == 1)
    "#,
    );
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn table_extensions_validate_table_keys_input() {
    assert_lua(
        r#"
        local ok, err = pcall(table.keys, 42)
        assert(not ok and err:find("Usage: local keys = table.keys(table)", 1, true), tostring(err))
        assert(table.keys({ alpha = 1 })[1] == 'alpha')
        assert(table.keys({ beta = 2 })[1] == 'beta')
    "#,
    );
}
