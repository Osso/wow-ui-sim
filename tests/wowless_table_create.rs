//! Wowless generated.apiNamespaces.table.create.genusage.arg{1,2}.toobig.
#![cfg(not(feature = "client-wrath"))]

#[test]
fn rejects_out_of_range_array_and_node_hints() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local function check_rejection(index, ok, err)
            local expected = 'bad argument #' .. index
            assert(ok == false, 'table.create accepted argument #' .. index .. ' = 2^31')
            assert(type(err) == 'string' and err:find(expected, 1, true),
                'expected ' .. expected .. ', got ' .. tostring(err))
        end

        -- Keep the array hint first: the unfixed allocator requires an external memory guard.
        check_rejection(1, pcall(table.create, 2 ^ 31, 1))
        check_rejection(2, pcall(table.create, 1, 2 ^ 31))

        local array = table.create(1)
        local mixed = table.create(1, 1)
        assert(next(array) == nil and next(mixed) == nil)
        array[1] = 'first'
        mixed[1] = 'second'
        mixed.key = 'node'
        assert(array[1] == 'first' and mixed[1] == 'second' and mixed.key == 'node')
        "#,
    )
    .unwrap();
}
