//! The slot argument of the `C_ActionBar` queries. See `docs/specs/action-count-outputs.md`.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

/// INFERRED on Era and Anniversary, VERIFIED on the other clients (clean room answer 224).
const LAST_SLOT: u32 = if cfg!(any(feature = "client-ptr", feature = "client-wowforever")) {
    408
} else {
    228
};

const HELPERS: &str = r#"
    QUERIES = {
        GetActionDisplayCount = 1, GetActionUseCount = 1, GetActionCooldown = 1,
        GetActionCharges = 1, GetActionLossOfControlCooldownInfo = 1, IsUsableAction = 2,
        GetActionTexture = 1, HasAction = 1,
    }
    function expectCount(slot, wanted)
        for name, results in pairs(QUERIES) do
            local count = select('#', C_ActionBar[name](slot))
            local expected = wanted and results or 0
            assert(count == expected, name .. '(' .. tostring(slot) .. ') gave ' .. count)
        end
    end
    function expectError(slot, text)
        for name in pairs(QUERIES) do
            local ok, err = pcall(C_ActionBar[name], slot)
            assert(not ok, name .. ' accepted ' .. tostring(slot))
            assert(string.find(err, text, 1, true), name .. ': ' .. err)
            assert(string.find(err, 'C_ActionBar.' .. name .. '(actionID', 1, true), err)
        end
    end
"#;

/// Spell 19750 is on the first and the last slot of the bars.
fn bars() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("environment");
    {
        let mut sim = env.state().borrow_mut();
        sim.action_bars.clear();
        sim.action_bars.extend([(1, 19750), (LAST_SLOT, 19750)]);
    }
    env.exec(HELPERS).unwrap();
    env.exec(&format!("LAST = {LAST_SLOT}")).unwrap();
    env
}

fn run(code: &str) {
    bars().exec(code).unwrap();
}

#[test]
fn a_slot_outside_the_bars_gives_no_value() {
    run("for _, slot in ipairs({0, LAST + 1, 4294967295}) do expectCount(slot, false) end");
}

#[test]
fn each_slot_of_the_bars_gives_values_also_an_empty_slot() {
    run("for _, slot in ipairs({1, 2, LAST}) do expectCount(slot, true) end");
}

#[test]
fn a_fraction_selects_the_slot_after_the_subtraction_of_one() {
    run(r#"
        for _, slot in ipairs({0.5, 1, 1.5, LAST, LAST + 0.5, '1'}) do
            expectCount(slot, true)
            assert(C_ActionBar.HasAction(slot) == true, tostring(slot))
        end
        assert(C_ActionBar.HasAction(2.5) == false)
    "#);
}

#[test]
fn a_missing_slot_is_a_usage_error() {
    run(r#"
        expectError(nil, '(Usage: ')
        for name in pairs(QUERIES) do assert(not pcall(C_ActionBar[name]), name) end
    "#);
}

#[test]
fn a_number_outside_the_argument_type_is_a_range_error() {
    run(r#"
        local text = '(outside of expected range 0 to 4294967295 - Usage: '
        for _, slot in ipairs({
            -1, -0.5, 4294967296, math.huge, 0/0, '-1', 'abc', '17a', '', true, false, {},
        }) do
            expectError(slot, text)
        end
    "#);
}

/// The usage texts are VERIFIED (clean room answers 224 and 234), the name in quotes is INFERRED.
#[test]
fn the_errors_have_the_text_of_the_client() {
    run(r#"
        local usages = {
            GetActionDisplayCount = {'?', 'local displayCount = ', ' [, maxDisplayCount, replacementString]'},
            GetActionUseCount = {'GetActionUseCount', 'local count = '},
            GetActionCooldown = {'?', 'local cooldownInfo = '},
            GetActionCharges = {'?', 'local chargeInfo = '},
            GetActionLossOfControlCooldownInfo = {'?', 'local lossOfControlInfo = '},
            IsUsableAction = {'IsUsableAction', 'local isUsable, isLackingResources = '},
            GetActionTexture = {'GetActionTexture', 'local textureFileID = '},
            HasAction = {'HasAction', 'local hasAction = '},
        }
        local function expect(name, slot, text)
            local _, err = pcall(C_ActionBar[name], slot)
            assert(string.find(err, text, 1, true), err)
        end
        for name in pairs(QUERIES) do
            local quoted, returns, optional = unpack(usages[name])
            local start = "bad argument #1 to '" .. quoted .. "' ("
            local usage = 'Usage: ' .. returns .. 'C_ActionBar.' .. name
                .. '(actionID' .. (optional or '') .. '))'
            expect(name, nil, start .. usage)
            expect(name, -1, start .. 'outside of expected range 0 to 4294967295 - ' .. usage)
        end
    "#);
}

#[test]
fn a_numeric_string_is_a_number() {
    run(r#"
        A_Admin.SetActionSlot(17, 19750)
        expectCount('17', true)
        assert(C_ActionBar.HasAction('17') == true)
        expectCount('0', false)
    "#);
}

/// The simulator keeps the gamepad actions above the slots of the client.
#[cfg(feature = "client-wowforever")]
#[test]
fn the_gamepad_storage_of_the_simulator_gives_values() {
    run(r#"
        local first = C_GamepadUI.GetFirstGamepadActionStorageSlotIndex()
        local last = first + 83
        assert(C_GamepadUI.IsValidGamepadActionStorageSlotIndex(last))
        A_Admin.SetActionSlot(first, 19750)
        for _, slot in ipairs({first, last}) do expectCount(slot, true) end
        assert(C_ActionBar.HasAction(first) == true)
        assert(C_ActionBar.HasAction(last) == false)
        for _, slot in ipairs({LAST + 1, first - 1, last + 1}) do expectCount(slot, false) end
    "#);
}

#[test]
fn the_display_count_reads_its_other_arguments_before_the_slot_range() {
    run(r#"
        assert(not pcall(C_ActionBar.GetActionDisplayCount, 0, {}))
        assert(not pcall(C_ActionBar.GetActionDisplayCount, 0, 9, {}))
    "#);
}

#[test]
fn the_count_text_of_a_button_without_an_action_is_empty() {
    run(r#"
        local text = CreateFrame('Frame'):CreateFontString(nil, 'ARTWORK', 'GameFontNormal')
        text:SetText('7')
        text:SetText(C_ActionBar.GetActionDisplayCount(0))
        assert((text:GetText() or '') == '')
    "#);
}
