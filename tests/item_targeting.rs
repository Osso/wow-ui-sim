#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn item_targeting_uses_item_use_spells_and_returns_false_without_one() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r##"
        local _, helpfulSpell = C_Item.GetItemSpell(5512)
        local _, harmfulSpell = C_Item.GetItemSpell(6948)
        assert(helpfulSpell and helpfulSpell > 0, "Healthstone use spell must resolve")
        assert(harmfulSpell and harmfulSpell > 0, "Hearthstone use spell must resolve")
        assert(helpfulSpell ~= harmfulSpell, "test items must have distinct use spells")
        A_Admin.SetSpellTargeting(helpfulSpell, "helpful")
        A_Admin.SetSpellTargeting(harmfulSpell, "harmful")
        assert(C_Item.IsHelpfulItem(5512) == true)
        assert(C_Item.IsHarmfulItem(6948) == true)
        assert(C_Item.IsHarmfulItem(5512) == false)
        assert(C_Item.IsHelpfulItem(6948) == false)
        A_Admin.SetSpellTargeting(harmfulSpell, nil)
        assert(C_Item.IsHelpfulItem(6948) == true, "the class of the table")
        assert(C_Item.IsHarmfulItem(6948) == false, "the supplied class is removed")
        assert(C_Item.DoesItemExistByID(25), "no-spell fixture must be a mapped item")
        assert(select("#", C_Item.GetItemSpell(25)) == 0, "fixture must have no use spell")
        assert(C_Item.IsHelpfulItem(25) == false)
        assert(C_Item.IsHarmfulItem(25) == false)
        "##,
    )
    .expect("item targeting should classify supplied use spells");
}

#[test]
fn a_supplied_class_wins_over_the_spell_table() {
    let env = WowLuaEnv::new().expect("Lua environment should initialize");
    env.exec(
        r##"
        local function class(spell)
            return C_Spell.IsSpellHelpful(spell), C_Spell.IsSpellHarmful(spell)
        end
        local function assertClass(spell, helpful, harmful)
            local isHelpful, isHarmful = class(spell)
            assert(isHelpful == helpful and isHarmful == harmful, spell)
        end
        assertClass(853, false, true)
        A_Admin.SetSpellTargeting(853, "helpful")
        assertClass(853, true, false)
        A_Admin.SetSpellTargeting(853, nil)
        assertClass(853, false, true)

        assertClass(999999999, false, false)
        A_Admin.SetSpellTargeting(999999999, "harmful")
        assertClass(999999999, false, true)
        "##,
    )
    .expect("the supplied class should replace the class of the table");
}
