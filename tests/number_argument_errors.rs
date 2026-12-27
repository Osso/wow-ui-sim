//! The error texts of the number arguments (clean room answer 348; spec number-argument-errors).
//! `number_ids` has the int32 reader, `resistance_percent` the float reader and
//! `tooltip_azerite_essence` the enum reader.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) {
    WowLuaEnv::new()
        .unwrap()
        .exec(&format!(
            r#"
            local query = C_Reputation.GetFactionDataByIndex
            local usage =
                "Usage: local factionData = C_Reputation.GetFactionDataByIndex(factionSortIndex)"
            local function rejects(value, detail)
                local ok, message = pcall(query, value)
                assert(not ok and message ==
                    "bad argument #1 to 'GetFactionDataByIndex' (" .. detail .. ")", message)
            end
            {script}"#
        ))
        .unwrap();
}

#[test]
fn a_bad_uint32_gives_the_range_before_the_usage() {
    run(r#"
        local values = {-1, 4294967296, 0/0, math.huge, -math.huge, {}, true, print, "x"}
        for _, value in ipairs(values) do
            rejects(value, "outside of expected range 0 to 4294967295 - " .. usage)
        end
    "#);
}

#[test]
fn nil_gives_the_usage_alone() {
    run("rejects(nil, usage)");
}

/// INFERRED.
#[test]
fn a_numeric_text_is_a_number() {
    run(r#"assert(pcall(query, "4000000000.5"))"#);
}

#[test]
fn a_secret_value_gives_the_secret_reason_before_the_number_test() {
    run(r#"
        local values = {secretwrap(1), secretwrap(-1), secretwrap("x")}
        debug.setstacktaint("Addon")
        for _, value in ipairs(values) do
            rejects(value, usage .. ". Secret values are only allowed during untainted "
                .. "execution for this argument.")
        end
    "#);
}
