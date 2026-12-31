//! Uniqueness, set and spell queries of `C_Item` over the item data of the client.
#![cfg(any(feature = "client-retail", feature = "client-mists"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn item_uniqueness_distinguishes_missing_and_inferred_success_pairs() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(r#"
        assert(select('#', C_Item.GetItemUniqueness(25)) == 0)
        assert(select('#', C_Item.GetItemUniqueness(999999)) == 0)
        local count, a, b = (function(...) return select('#', ...), ... end)(C_Item.GetItemUniqueness(5509))
        assert(count == 2 and a == 0 and b == 0)
        local flaggedCount, x, y = (function(...) return select('#', ...), ... end)(C_Item.GetItemUniqueness(776))
        assert(flaggedCount == 2 and x == 0 and y == 0)
        assert(not pcall(C_Item.GetItemUniqueness))
    "#).unwrap();
}

#[test]
fn item_uniqueness_by_id_keeps_the_flag_and_the_category_apart() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local unique, name, count, category = C_Item.GetItemUniquenessByID(5509)
        assert(unique == false and category == 3 and type(name) == 'string' and count == 1)
        unique, name, count, category = C_Item.GetItemUniquenessByID(776)
        assert(unique == true and name == nil and count == nil and category == nil)
        unique, name, count, category = C_Item.GetItemUniquenessByID('item:13503')
        assert(unique == true and category == 130)
        assert(C_Item.GetItemUniquenessByID(25) == false)
        assert(select('#', C_Item.GetItemUniquenessByID(999999999)) == 0)
    "#,
    )
    .unwrap();
}

#[cfg(feature = "client-retail")]
#[test]
fn item_effects_give_the_equipable_spell_and_the_transmog_set() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Item.GetFirstTriggeredSpellForItem(208451, 4) == 431869)
        assert(C_Item.GetFirstTriggeredSpellForItem(25, 1) == nil)
        assert(C_Item.GetItemLearnTransmogSet(136854) == 4)
        assert(C_Item.GetItemLearnTransmogSet(25) == nil)
        assert(C_Item.GetDelvePreviewItemLink(25, 7):find('|Hitem:25:', 1, true))
        assert(C_Item.GetDelvePreviewItemLink(999999999, 7) == nil)
    "#,
    )
    .unwrap();
}
