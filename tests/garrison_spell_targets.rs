#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
//! The garrison target queries. See `docs/specs/garrison-spell-targets.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

/// `returns(...)` gives the number of the values and the values as one text.
const RETURNS: &str = r##"
    function returns(...)
        local values = {select("#", ...)}
        for index = 1, select("#", ...) do values[index + 1] = tostring((select(index, ...))) end
        return table.concat(values, " ")
    end
    function expect(expected, ...)
        local actual = returns(...)
        assert(actual == expected, actual .. " is not " .. expected)
    end
"##;

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(RETURNS).expect("define the helpers");
    env.exec(script)
        .unwrap_or_else(|error| panic!("{script}: {error}"));
}

const REFUSALS: &str = r#"
    expect("2 false 2", SpellCanTargetGarrisonFollower(0))
    expect("2 false 2", SpellCanTargetGarrisonFollower("0x0000000000000001"))
    expect("2 false 3", SpellCanTargetGarrisonFollowerAbility(0, 0))
    expect("2 false 3", SpellCanTargetGarrisonFollowerAbility(nil, "12"))
    expect("1 false", SpellCanTargetGarrisonMission())
    expect("0 ", GetEquipmentNameFromSpell())
    expect("0 ", GetFollowerTypeIDFromSpell())
"#;

#[test]
fn no_spell_waits() {
    run(REFUSALS);
}

/// Flash of Light waits for a friend.
#[test]
fn a_spell_for_a_unit_waits() {
    run(&format!(
        r#"
        A_Admin.SetPlayerPower(100000, 100000, 0)
        A_Admin.LearnSpell(19750)
        C_CVar.SetCVar("autoSelfCast", "0")
        ClearTarget()
        CastSpellByID(19750)
        assert(SpellIsTargeting())
        {REFUSALS}"#
    ));
}

#[test]
fn the_follower_query_takes_each_argument() {
    run(r#"
        expect("2 false 2", SpellCanTargetGarrisonFollower())
        for _, follower in ipairs({"text", {}, true, 12}) do
            expect("2 false 2", SpellCanTargetGarrisonFollower(follower))
        end
        "#);
}

#[test]
fn an_ability_that_is_no_number_raises_the_usage() {
    run(r#"
        local function refuses(name, ...)
            local ok, message = pcall(_G[name], ...)
            local usage = "Usage: " .. name .. "(followerID, garrAbilityID)"
            assert(not ok and message:find(usage, 1, true), tostring(message))
        end
        for _, name in ipairs({"SpellCanTargetGarrisonFollowerAbility", "ItemCanTargetGarrisonFollowerAbility"}) do
            refuses(name)
            refuses(name, 0)
            refuses(name, 0, "text")
            refuses(name, 0, {})
        end
        refuses("ItemCanTargetGarrisonFollowerAbility", nil, 0)
        refuses("ItemCanTargetGarrisonFollowerAbility", "text", 0)
        "#);
}

#[test]
fn the_item_query_is_about_the_item_on_the_cursor() {
    run(r#"
        ClearCursor()
        expect("0", ItemCanTargetGarrisonFollowerAbility(0, 0))
        A_Admin.EquipItem(16, 2092)
        PickupInventoryItem(16)
        assert(CursorHasItem())
        expect("2 false 2", ItemCanTargetGarrisonFollowerAbility(0, "0"))
        ClearCursor()
        expect("0", ItemCanTargetGarrisonFollowerAbility(0, 0))
        "#);
}
