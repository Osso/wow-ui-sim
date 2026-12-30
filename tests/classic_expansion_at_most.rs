use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

fn check(body: &str) {
    WowLuaEnv::new().unwrap().exec(body).unwrap();
}

#[test]
fn only_the_classic_clients_compare_the_level() {
    let compares = !matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    check(&format!(
        r##"
        local compares, current = {compares}, GetClassicExpansionLevel()
        for _, level in ipairs({{ 0, 1, 2, 3, 4, 5, 11, 4294967295 }}) do
            local atLeast, atMost = true, false
            if compares then atLeast, atMost = current >= level, current <= level end
            assert(ClassicExpansionAtLeast(level) == atLeast, "at least " .. level)
            assert(ClassicExpansionAtMost(level) == atMost, "at most " .. level)
            local text, fraction = tostring(level), level + 0.5
            assert(ClassicExpansionAtLeast(text) == atLeast, "text")
            if level < 4294967295 then
                assert(ClassicExpansionAtMost(fraction) == atMost, "the fraction is cut off")
            end
        end
        assert(select("#", ClassicExpansionAtMost(8)) == 1)
        "##
    ));
}

#[test]
fn a_bad_level_gives_the_error_of_the_client() {
    check(
        r#"
        for name, result in pairs({ ClassicExpansionAtLeast = "isAtLeast", ClassicExpansionAtMost = "isAtMost" }) do
            local call = _G[name]
            local usage = "Usage: local " .. result .. " = " .. name .. "(expansionLevel)"
            local function assertError(expected, ...)
                local ok, message = pcall(call, ...)
                assert(not ok and message:find("bad argument #1", 1, true), message)
                assert(message:find("(" .. expected .. ")", 1, true), message)
            end
            assertError(usage)
            assertError(usage, nil)
            for _, value in ipairs({ -1, 2 ^ 32, 0 / 0, {}, "x" }) do
                assertError("outside of expected range 0 to 4294967295 - " .. usage, value)
            end
        end
        "#,
    );
}

/// The documentation of the Classic clients has no rule for secret arguments here.
#[test]
#[cfg(modern_retail_api)]
fn a_secret_level_needs_an_untainted_caller() {
    check(
        r#"
        local secret = secretwrap(8)
        assert(type(ClassicExpansionAtMost(secret)) == "boolean")
        local function tainted()
            assert(not pcall(ClassicExpansionAtMost, secret))
            assert(type(ClassicExpansionAtMost(8)) == "boolean")
        end
        debug.setobjecttaint(tainted, "ClassicExpansionProbe")
        tainted()
        "#,
    );
}
