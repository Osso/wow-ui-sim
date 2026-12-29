#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn clamp_requires_number_arguments_and_handles_inverted_limits() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local usage = 'Usage: local clampedValue = math.clamp(value, minimum, maximum)'
        local function bad(index, ...)
            local ok, reason = pcall(math.clamp, ...)
            local pattern = '^bad argument #' .. index .. ' to .- %((.*)%)$'
            assert(not ok and reason:match(pattern) == usage, tostring(reason))
        end
        bad(1, '5', 2, 3)
        bad(2, 5, nil, 3)
        bad(3, 5, 2)
        assert(math.clamp(6, 7, 3) == 3)
        assert(math.clamp(math.huge, 1, 5) == 5)
        assert(pcall(math.clamp, 0/0, 0, 1))
    "#,
    )
    .unwrap();
}

#[test]
fn source_location_is_the_raw_source_of_the_direct_caller() {
    let env = WowLuaEnv::new().unwrap();
    env.exec_named(
        "function Inner() local loc = GetSourceLocation(); return loc end",
        "@Inner.lua",
    )
    .unwrap();
    env.exec_named(
        "\n\nLocation = Inner()\n_, Native = pcall(GetSourceLocation)",
        "@Outer.lua",
    )
    .unwrap();
    assert_eq!(
        env.eval::<(String, String)>("return Location, Native")
            .unwrap(),
        ("@Inner.lua:1".to_owned(), "=[C]:-1".to_owned())
    );
}

#[test]
fn call_height_includes_native_protected_call_frames() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local base = GetCallstackHeight()
        local function nested() local n = GetCallstackHeight(); return n end
        local ok, height = pcall(nested)
        assert(ok and height == base + 2, tostring(height)..' vs '..base)
    "#,
    )
    .unwrap();
}

#[test]
fn frame_source_location_is_the_create_frame_caller_unless_the_cvar_is_off() {
    let env = WowLuaEnv::new().unwrap();
    env.exec_named(
        "On = CreateFrame('Frame')\nC_CVar.SetCVar('enableSourceLocationLookup', '0')\nOff = CreateFrame('Frame')",
        "@Creator.lua",
    )
    .unwrap();
    assert_eq!(
        env.eval::<(String, String)>("return On:GetSourceLocation(), Off:GetSourceLocation()")
            .unwrap(),
        ("Creator.lua:1".to_owned(), "UnknownFile:0".to_owned())
    );
}
