use super::*;

const SULFURON_HAMMER: u32 = 17193;
const HEARTHSTONE: u32 = 6948;
const SMALL_BROWN_POUCH: u32 = 4500;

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
fn the_item_class_decides_if_the_level_is_shown() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let client_has_row = !cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wrath"
    ));
    assert_eq!(shows_item_level(&env, SULFURON_HAMMER), client_has_row);
    for item in [HEARTHSTONE, SMALL_BROWN_POUCH] {
        assert!(!shows_item_level(&env, item), "{item}");
    }
}

/// 191223 is a profession tool, 180653 the Mythic Keystone, which is in the reagent class.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn profession_equipment_has_a_level_and_a_keystone_has_none() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    assert!(shows_item_level(&env, 191223));
    assert!(!shows_item_level(&env, 180653));
}

/// Forever keeps the arrow and the ankh in the classes projectile and reagent.
#[cfg(feature = "client-wowforever")]
#[test]
fn projectiles_and_reagents_have_a_level() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    for item in [2512, 17030] {
        assert!(shows_item_level(&env, item), "{item}");
    }
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn the_level_line_has_its_number_and_the_normal_color() {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    env.exec(&format!(
        r#"
        local line = C_TooltipInfo.GetItemByID({SULFURON_HAMMER}).lines[2]
        local level = select(4, C_Item.GetItemInfo({SULFURON_HAMMER}))
        assert(line.itemLevel == level, tostring(line.itemLevel))
        assert(math.abs(line.leftColor.b - NORMAL_FONT_COLOR.b) < 0.01, line.leftColor.b)
        "#
    ))
    .unwrap();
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
