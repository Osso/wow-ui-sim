use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn callstack_height_tracks_nested_lua_calls() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    let (shallow, nested): (i64, i64) = env
        .eval(
            r#"
            local shallow = GetCallstackHeight()
            local function nested_call() return GetCallstackHeight() end
            return shallow, nested_call()
            "#,
        )
        .expect("nested stack heights should be readable");
    assert!(nested > shallow, "nested={nested}, shallow={shallow}");
}

/// The table of clean-room answer 30.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn callstack_height_counts_lua_and_native_callers_from_one() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(
        r#"
        local function one() local height = GetCallstackHeight(); return height end
        local function two() local height = one(); return height end
        local function check(label, want, got)
            assert(got == want, label .. ": want " .. want .. ", got " .. tostring(got))
        end
        local direct = GetCallstackHeight()
        check("chunk", 1, direct)
        check("one Lua function", 2, (one()))
        check("two Lua functions", 3, (two()))
        check("pcall of the native function", 2, (select(2, pcall(GetCallstackHeight))))
        check("pcall of a Lua function", 3, (select(2, pcall(one))))
        "#,
    )
    .expect("heights should match the client");
}
