//! The error texts of the number arguments (clean room answers 348 and 350; spec number-argument-errors).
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

/// Clean room answer 350, part 6.
#[test]
fn a_plain_spell_id_accepts_a_secret_value_from_an_untainted_caller_only() {
    run(r#"
        local secret = secretwrap(430)
        assert(pcall(C_Spell.IsSelfBuff, secret))
        debug.setstacktaint("Addon")
        local ok, message = pcall(C_Spell.IsSelfBuff, secret)
        assert(not ok and message == "bad argument #1 to 'IsSelfBuff' (Usage: local hasSelfEffectsOnly"
            .. " = C_Spell.IsSelfBuff(spellID). Secret values are only allowed during untainted "
            .. "execution for this argument.)", message)
    "#);
}

/// Clean room answer 350, part 4: the argument number is the position on the stack of the client.
#[cfg(feature = "retail-12-1-5")]
#[test]
fn an_import_entry_names_its_bad_field() {
    run(r#"
        local usage = "Usage: local success, importError = "
            .. "C_ClassTalents.ImportLoadout(configID, entries, name [, importString]))"
        local range = "outside of expected range -2147483648 to 2147483647 - "
        local function fails(text, entry, ...)
            local ok, message = pcall(C_ClassTalents.ImportLoadout, 1, entry, "Name", ...)
            assert(not ok and message == "bad argument #" .. text .. usage, message)
        end
        local function entry(field, value)
            local row = {nodeID = 1, ranksGranted = 0, ranksPurchased = 1, selectionEntryID = 2}
            row[field] = value
            return {row}
        end
        for _, field in ipairs({"nodeID", "ranksGranted", "ranksPurchased", "selectionEntryID"}) do
            local start = " to 'ImportLoadout' (Current Field: [" .. field .. "], "
            fails("5" .. start .. range, entry(field, "abc"))
            fails("6" .. start .. range, entry(field, 2147483648), "text")
            fails("5" .. start, entry(field, nil))
            assert(pcall(C_ClassTalents.ImportLoadout, 1, entry(field, -1), "Name"))
        end
        fails("4 to 'ImportLoadout' (", {7})
        fails("2 to 'ImportLoadout' (", 7)
    "#);
}
