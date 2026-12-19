use crate::lua_api::WowLuaEnv;

#[test]
fn string_extensions_validate_arguments_and_coerce_numbers_as_lua_strings() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
        local cases = {
            {string.contains, 'string.contains(str, substring)', 123, 2, true, 9, false},
            {string.startswith, 'string.startswith(str, prefix)', 123, 12, true, 23, false},
            {string.endswith, 'string.endswith(str, suffix)', 123, 23, true, 12, false},
            {string.ltrim, 'string.ltrim(str [, characters])', 112, 1, '2', 2, '112'},
            {string.rtrim, 'string.rtrim(str [, characters])', 122, 2, '1', 1, '122'},
        }
        for _, case in ipairs(cases) do
            local f, usage, first, second, want, other, otherWant = unpack(case)
            assert(f(first, second) == want and f(first, other) == otherWant, usage)
            local ok, err = pcall(f, nil, second)
            assert(not ok and err:find('bad argument #1', 1, true), tostring(err))
            assert(err:find(usage, 1, true), err)
            ok, err = pcall(f, first, {})
            assert(not ok and err:find('bad argument #2', 1, true), tostring(err))
            assert(err:find(usage, 1, true), err)
        end
        assert(string.ltrim('  x ', nil) == 'x ')
        assert(string.rtrim(' x  ') == ' x')
    "#,
        )
        .unwrap();
}
