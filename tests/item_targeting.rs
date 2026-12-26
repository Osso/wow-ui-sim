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
        A_Admin.SetSpellTargeting(helpfulSpell, nil)
        assert(C_Item.IsHelpfulItem(5512) == false, "the classification is removed")
        assert(C_Item.DoesItemExistByID(25), "no-spell fixture must be a mapped item")
        assert(select("#", C_Item.GetItemSpell(25)) == 0, "fixture must have no use spell")
        assert(C_Item.IsHelpfulItem(25) == false)
        assert(C_Item.IsHarmfulItem(25) == false)
        "##,
    )
    .expect("item targeting should classify supplied use spells");
}
