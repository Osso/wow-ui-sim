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

/// Clean-room answer 30: a script call adds no frame of its own.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn a_script_runs_directly_above_its_caller() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(
        r#"
        local shown
        local frame = CreateFrame("Frame", nil, UIParent)
        frame:Hide()
        frame:SetScript("OnShow", function() shown = GetCallstackHeight() end)
        frame:SetScript("OnEvent", function() EventHeight = GetCallstackHeight() end)
        frame:RegisterEvent("PLAYER_LOGIN")
        frame:Show()
        assert(shown == 3, "OnShow: want 3, got " .. tostring(shown))
        "#,
    )
    .expect("OnShow height should match the client");
    env.fire_event("PLAYER_LOGIN").expect("event should fire");
    env.exec("assert(EventHeight == 1, 'OnEvent: want 1, got ' .. tostring(EventHeight))")
        .expect("OnEvent height should match the client");
}

/// Clean-room answer 408, part 3; the heights count from the caller of the protected call.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
#[test]
fn protected_calls_put_one_frame_between_caller_and_function() {
    let env = WowLuaEnv::new().expect("lua env should initialize");
    env.exec(
        r#"
        local caller = GetCallstackHeight()
        local function height() local result = GetCallstackHeight(); return result end
        local function check(label, want, got)
            assert(got == caller + want, label .. ": want +" .. want .. ", got " .. tostring(got))
        end
        check("xpcall", 2, (select(2, xpcall(height, print))))
        check("securecallfunction", 2, (securecallfunction(height)))
        check("securecall", 2, (securecall(height)))
        local function runtime_error() local missing = nil; missing() end
        local function thrown_error() error("thrown") end
        check("handler after a runtime error", 3, (select(2, xpcall(runtime_error, height))))
        check("handler after error()", 4, (select(2, xpcall(thrown_error, height))))
        "#,
    )
    .expect("heights should match the client");
}
