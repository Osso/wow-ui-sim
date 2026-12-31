use super::*;

const SULFURON_HAMMER: u32 = 17193;
const HEARTHSTONE: u32 = 6948;

fn shows_item_level(env: &WowLuaEnv, item: u32) -> bool {
    env.eval(&format!(
        r#"
        local level = ITEM_LEVEL:format((select(4, C_Item.GetItemInfo({item}))))
        for _, line in ipairs(C_TooltipInfo.GetItemByID({item}).lines) do
            if line.leftText == level then return true end
        end
        return false
        "#
    ))
    .unwrap()
}

#[test]
fn only_equippable_items_show_their_level_where_the_client_has_the_row() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let client_has_row = !cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath"
    ));
    assert_eq!(shows_item_level(&env, SULFURON_HAMMER), client_has_row);
    assert!(!shows_item_level(&env, HEARTHSTONE));
}

#[cfg(feature = "client-wrath")]
#[test]
fn the_option_of_wrath_shows_the_item_level() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.exec("SetCVar('showItemLevel', '1')").unwrap();
    assert!(shows_item_level(&env, SULFURON_HAMMER));
    assert!(!shows_item_level(&env, HEARTHSTONE));
}
