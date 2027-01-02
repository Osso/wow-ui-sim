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
    expect("0", GetEquipmentNameFromSpell())
    expect("0", GetFollowerTypeIDFromSpell())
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

const HELD: &str = r##"
    G = C_Garrison
    function use(item)
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 1, item, 1)
        C_Container.UseContainerItem(0, 1)
        assert(SpellIsTargeting(), item)
    end
    function count(item) return C_Item.GetItemCount(item) end
"##;

/// Golden Bananas gives the champions of an order hall the temporary ability 662. Follower 34 is of Draenor.
#[cfg(feature = "retail-12-1-0")]
#[test]
fn a_champion_takes_the_temporary_ability_of_an_item() {
    run(&format!(
        r#"{HELD}
        local champion = A_Admin.AddGarrisonFollower(478)
        use(139419)
        assert(count(139419) == 1 and GetFollowerTypeIDFromSpell() == 4)
        expect("2 true 0", SpellCanTargetGarrisonFollower(champion))
        expect("2 true 0", SpellCanTargetGarrisonFollower(0))
        expect("2 false 8", SpellCanTargetGarrisonFollowerAbility(champion, 0))
        expect("1 false", SpellCanTargetGarrisonMission())
        assert(G.TargetSpellHasFollowerTemporaryAbility() and not G.TargetSpellHasFollowerItemLevelUpgrade())
        assert(G.CanSpellTargetFollowerIDWithAddAbility(champion))
        expect("1 true", G.CastSpellOnFollower(champion))
        assert(not SpellIsTargeting() and count(139419) == 0)
        use(139419)
        expect("2 false 10", SpellCanTargetGarrisonFollower(champion))
        assert(not G.CanSpellTargetFollowerIDWithAddAbility(champion))
        "#
    ));
}

/// Fruitful Bauble is equipment: it takes the place of another ability.
#[cfg(feature = "retail-12-1-0")]
#[test]
fn equipment_takes_the_place_of_an_ability() {
    run(&format!(
        r#"{HELD}
        local champion = A_Admin.AddGarrisonFollower(478, [[{{"abilityIDs":[414]}}]])
        use(139792)
        assert(GetEquipmentNameFromSpell() == "Fruitful Bauble")
        expect("2 false 8", SpellCanTargetGarrisonFollower(champion))
        expect("2 true 1", SpellCanTargetGarrisonFollowerAbility(champion, 414))
        SpellStopTargeting()
        C_Container.PickupContainerItem(0, 1)
        expect("2 true 1", ItemCanTargetGarrisonFollowerAbility(champion, 414))
        expect("1 true", G.CastItemSpellOnFollowerAbility(champion, 414))
        assert(not CursorHasItem() and count(139792) == 0)
        local abilities = G.GetFollowerAbilities(champion)
        assert(#abilities == 1 and abilities[1].id == 674)
        "#
    ));
}

/// Balanced Weapon Enhancement adds 3 to the weapon, and the other item gives 2000 experience.
#[cfg(feature = "retail-12-1-0")]
#[test]
fn a_follower_takes_an_item_level_and_experience() {
    run(&format!(
        r#"{HELD}
        local follower = A_Admin.AddGarrisonFollower(34)
        local _, _, _, before = G.GetFollowerItems(follower)
        use(114128)
        assert(G.TargetSpellHasFollowerItemLevelUpgrade() and GetFollowerTypeIDFromSpell() == 1)
        expect("2 false 2", SpellCanTargetGarrisonFollowerAbility(follower, 0))
        expect("2 true 0", SpellCanTargetGarrisonFollower(follower))
        expect("1 true", G.CastSpellOnFollower(follower))
        local _, weapon, _, armor = G.GetFollowerItems(follower)
        assert(weapon == before + 3 and armor == before, tostring(weapon))
        use(122274)
        expect("1 true", G.CastSpellOnFollower(follower))
        assert(G.GetFollowerXP(follower) == 400 and G.GetFollowerLevel(follower) == 91)
        "#
    ));
}
