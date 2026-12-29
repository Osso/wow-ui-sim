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

/// Calls each getter with one bad first argument. `reader` is the documented type of that argument.
fn run_getters(script: &str) {
    run(&format!(
        r#"
        local int32 = "outside of expected range -2147483648 to 2147483647 - "
        local index = "outside of expected range 0 to 4294967295 - "
        local getters = {{
            {{"GetAchievementByID", "achievementID", int32}},
            {{"GetToyByItemID", "itemID", int32}},
            {{"GetOwnedItemByID", "itemID", int32}},
            {{"GetEquipmentSet", "setID", int32}},
            {{"GetAction", "actionID", index}},
            {{"GetMerchantItem", "slot", index}},
            {{"GetShapeshift", "slot", index}},
            {{"GetTrainerService", "serviceIndex", index}},
            {{"GetSocketedRelic", "slotIndex", index}},
        }}
        for _, getter in ipairs(getters) do
            local name, argument, range = unpack(getter)
            local usage = "Usage: local data = C_TooltipInfo." .. name .. "(" .. argument .. ")"
            local function rejects(value, detail)
                local ok, message = pcall(C_TooltipInfo[name], value)
                assert(not ok and message == "bad argument #1 to '" .. name .. "' (" .. detail .. ")",
                    name .. " " .. tostring(value) .. ": " .. tostring(message))
            end
            {script}
        end"#
    ));
}

/// Clean room answer 492, part 2.
#[test]
fn a_tooltip_getter_gives_the_range_before_the_usage() {
    run_getters(
        r#"
        for _, value in ipairs({"abc", true, false, {}, 4294967296, 0/0}) do
            rejects(value, range .. usage)
        end
        rejects(nil, usage)
        "#,
    );
}

/// Clean room answer 492, part 3: only the reader of an index has no negative numbers.
#[test]
fn a_negative_number_is_an_error_for_an_index_only() {
    run_getters(
        r#"
        if range == index then
            rejects(-1, range .. usage)
        else
            assert(pcall(C_TooltipInfo[name], -1), name)
        end
        "#,
    );
}

/// Clean room answer 492, parts 1 and 3.
#[test]
fn a_tooltip_getter_reads_a_numeric_text_and_cuts_the_fraction() {
    run(r#"
        A_Admin.AddBagItem(0, 1, 19168, 1)
        for _, slot in ipairs({1, 1.9, "1", " +1 ", "1.9", "0x1", "1e0"}) do
            assert(C_TooltipInfo.GetBagItem(0, slot).id == 19168, tostring(slot))
        end
    "#);
}
