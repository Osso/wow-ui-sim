use crate::lua_api::WowLuaEnv;

fn assert_lua(code: &str) {
    WowLuaEnv::new().unwrap().exec(code).unwrap();
}

fn assert_lua_with_profile(code: &str) {
    let forever = cfg!(feature = "client-wowforever");
    assert_lua(&format!("local forever = {forever}\n{code}"));
}

#[test]
fn table_extensions_validate_search_and_collection_arguments() {
    assert_lua_with_profile(
        r#"
        local cases = {
            { table.count, "count = table.count", function(f) assert(f({2, 7, k = 8}) == 3 and f({}) == 0) end },
            { table.indexof, "index = table.indexof", function(f) assert(f({2, 7}, 7) == 2 and f({2, 7}, 2) == 1) end },
            { table.contains, "containsValue = table.contains", function(f) assert(f({k = 7}, 7) and not f({}, 7)) end },
            { table.isempty, "empty = table.isempty", function(f) assert(f({}) and not f({k = 7})) end },
            { table.values, "values = table.values", function(f) assert(f({k = 7})[1] == 7 and f({k = 2})[1] == 2) end },
            { table.removevalue, "removedCount = table.removevalue", function(f)
                local t = {7, 2, 7}
                assert(f(t, 7) == 2 and #t == 1 and t[1] == 2 and f(t, 7) == 0)
            end },
        }
        for _, case in ipairs(cases) do
            local f, usage, check = unpack(case)
            check(f)
            local expected = "Usage: local " .. usage
            if forever and (f == table.contains or f == table.removevalue) then
                expected = "table expected"
            end
            local ok, err = pcall(f, 42)
            assert(not ok and err:find("bad argument #1", 1, true), tostring(err))
            assert(err:find(expected, 1, true), err)
            ok, err = pcall(f)
            assert(not ok and err:find(expected, 1, true), tostring(err))
        end
    "#,
    );
}

#[test]
fn table_extensions_validate_freeze_arguments_and_preserve_identity() {
    assert_lua(
        r#"
        local t = {7}
        assert(not table.isfrozen(t))
        assert(rawequal(t, table.freeze(t)) and table.isfrozen(t) and t[1] == 7)
        local other = {2}
        assert(rawequal(other, table.freeze(other)) and table.isfrozen(other) and other[1] == 2)
        for _, name in ipairs({'freeze', 'isfrozen'}) do
            local ok, err = pcall(table[name], 42)
            assert(not ok and err:find('Usage: local frozen = table.' .. name, 1, true), tostring(err))
        end
    "#,
    );
}

#[test]
fn table_extensions_validate_countinfo_arguments_and_return_three_counts() {
    assert_lua(
        r#"
        local counts = { table.getcountinfo({ [19] = true, [3] = true, k = true }) }
        assert(#counts == 3 and counts[1] == 3 and counts[2] == 2 and counts[3] == 19)
        local empty = { table.getcountinfo({}) }
        assert(#empty == 3 and empty[1] == 0 and empty[2] == 0 and empty[3] == 0)
        local ok, err = pcall(table.getcountinfo)
        assert(not ok and err:find('maxPositiveIntegerKey = table.getcountinfo', 1, true), tostring(err))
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

#[test]
fn table_extensions_validate_table_keys_input() {
    assert_lua_with_profile(
        r#"
        local expected = forever and "table expected" or "Usage: local keys = table.keys(table)"
        local ok, err = pcall(table.keys, 42)
        assert(not ok and err:find(expected, 1, true), tostring(err))
        assert(table.keys({ alpha = 1 })[1] == 'alpha')
        assert(table.keys({ beta = 2 })[1] == 'beta')
    "#,
    );
}
