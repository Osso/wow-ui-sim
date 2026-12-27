//! Regression coverage for declared standard-library alias function identities.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const REPRESENTATION_PROBE: &str = r#"
local function is_lua_function(func)
    return (pcall(coroutine.create, func))
end
assert(type(C_AddOns.GetAddOnMetadata) == "function")
assert(not is_lua_function(C_AddOns.GetAddOnMetadata), "declared namespace API must be a C closure")
local declared_ok, declared_value = pcall(C_AddOns.GetAddOnMetadata, "NoSuchAddon", "Title")
assert(declared_ok and type(declared_value) == "string", tostring(declared_value))
assert(is_lua_function(C_SpectatingUI.IsSpectating), "a kept undeclared name must be a Lua closure")
"#;

#[test]
fn wowless_generated_stdlib_aliases_are_distinct_closures() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        assert(type(string.gmatch) == "function" and type(string.gfind) == "function")
        assert(not rawequal(string.gmatch, string.gfind))
        local matches = {}
        for word in string.gmatch("alpha beta", "%a+") do matches[#matches + 1] = word end
        assert(#matches == 2 and matches[1] == "alpha" and matches[2] == "beta")
        local oldMatches = {}
        for word in string.gfind("alpha beta", "%a+") do oldMatches[#oldMatches + 1] = word end
        assert(#oldMatches == 2 and oldMatches[1] == "alpha" and oldMatches[2] == "beta")

        assert(type(bit.rshift) == "function" and type(bit.arshift) == "function")
        assert(not rawequal(bit.rshift, bit.arshift))
        assert(bit.rshift(16, 2) == 4 and bit.arshift(16, 2) == 4)
        "#,
    )
    .expect("standard-library aliases should remain callable and distinct");
}

#[cfg(all(feature = "client-retail", feature = "retail-12-1-5"))]
#[test]
fn wowless_generated_retail_library_aliases_are_distinct_closures() {
    let env = WowLuaEnv::new().expect("create bare retail environment");
    env.exec(
        r#"
        assert(type(string.concat) == "function" and not rawequal(string.concat, strconcat))
        assert(string.concat("a", "b") == "ab")
        assert(type(string.split) == "function" and not rawequal(string.split, strsplit))
        local first, second = string.split(",", "a,b")
        assert(first == "a" and second == "b")
        assert(type(string.join) == "function" and not rawequal(string.join, strjoin))
        assert(string.join("-", "a", "b") == "a-b")
        assert(type(fastrandom) == "function" and not rawequal(fastrandom, math.random))
        assert(type(fastrandom()) == "number")
        "#,
    )
    .expect("retail library aliases should remain callable and distinct");
}

#[test]
fn wowless_generated_declared_apis_are_c_closures_and_compat_globals_are_lua_closures() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(REPRESENTATION_PROBE)
        .expect("declared API representation contract");
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn fastrandom_takes_no_argument_an_upper_limit_or_a_range() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        local function is_integer_in(value, low, high)
            return value == math.floor(value) and value >= low and value <= high
        end
        for _ = 1, 100 do
            local fraction = fastrandom()
            assert(fraction >= 0 and fraction < 1, fraction)
            assert(is_integer_in(fastrandom(3), 1, 3))
            assert(is_integer_in(fastrandom(-2, 2), -2, 2))
        end
        assert(fastrandom(1) == 1 and fastrandom(7, 7) == 7)
        "#,
    )
    .expect("fastrandom ranges");
}
