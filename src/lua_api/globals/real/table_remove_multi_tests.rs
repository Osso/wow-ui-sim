use crate::lua_api::WowLuaEnv;

fn assert_lua(code: &str) {
    WowLuaEnv::new().unwrap().exec(code).unwrap();
}

#[test]
fn the_removed_values_come_back_and_the_rest_moves_down() {
    assert_lua(
        r#"
        local function check(expected, rest, ...)
            local t = {'a', 'b', 'c', 'd', 'e'}
            local removed = {table.removemulti(t, ...)}
            assert(table.concat(removed) == expected, table.concat(removed))
            assert(table.concat(t) == rest and #t == #rest, table.concat(t))
        end
        check('bcd', 'ae', 2, 3)
        check('e', 'abcd')
        check('e', 'abcd', nil, nil)
        check('b', 'acde', 2)
        check('abcde', '', 1, 5)
        check('', 'abcde', 5, 0)
        check('a', 'bcde', 1.9)
        check('', 'abcde', 1, -0.5)
        check('bc', 'ade', '2', '2')
        assert(select('#', table.removemulti({1, 2, 3}, 1, 2)) == 2)
        assert(select('#', table.removemulti({1, 2, 3}, 1, 0)) == 0)
        "#,
    );
}

#[test]
fn a_range_outside_the_table_is_an_error() {
    assert_lua(
        r#"
        for _, range in ipairs({{0, 1}, {-1, 1}, {4, 1}, {4, 0}, {1, -1}, {2, 3}}) do
            local t = {1, 2, 3}
            local ok, message = pcall(table.removemulti, t, range[1], range[2])
            assert(not ok and message:find('parameters out of bounds', 1, true), tostring(message))
            assert(#t == 3)
        end
        -- An empty table has no range to test.
        assert(select('#', table.removemulti({})) == 0)
        assert(select('#', table.removemulti({}, 7, -3)) == 0)
        "#,
    );
}

#[test]
fn a_wrong_argument_is_an_error_also_for_an_empty_table() {
    assert_lua(
        r#"
        local function fails(reason, ...)
            local ok, message = pcall(table.removemulti, ...)
            assert(not ok and message:find(reason, 1, true), tostring(message))
        end
        fails('table expected, got no value')
        fails('table expected, got nil', nil)
        fails('number expected, got string', {}, 'x')
        fails('number expected, got table', {}, 1, {})
        fails('integer overflow attempting to store 2147483648.000000', {}, 2147483648)
        fails('integer overflow attempting to store', {1}, 1, 0 / 0)
        fails('integer overflow attempting to store', {1}, 1, math.huge)
        "#,
    );
}

#[test]
fn a_frozen_table_keeps_its_values() {
    assert_lua(
        r#"
        local t = table.freeze({1, 2, 3})
        local ok, message = pcall(table.removemulti, t, 1, 2)
        assert(not ok)
        assert(message:find('attempted to perform indexed assignment on a frozen table', 1, true))
        assert(#t == 3 and t[1] == 1)
        assert(select('#', table.removemulti(t, 3, 0)) == 0)
        assert(select('#', table.removemulti(table.freeze({}))) == 0)
        "#,
    );
}
