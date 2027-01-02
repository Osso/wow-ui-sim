use super::*;

const HEARTHSTONE: u32 = 6948;
const THUNDERFURY: u32 = 19019;
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
)))]
const ALCHEMIST_STONE: u32 = 13503;
const HEALTHSTONE: u32 = 5509;
/// An item with an effect and a level on all clients.
const MANNA_BISCUIT: u32 = 13724;
const LIONHEART_HELM: u32 = 12640;
/// Blue Murloc Egg; on Forever it has no account flag, but Zergling Leash has.
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
const ACCOUNT_ITEM: u32 = if cfg!(feature = "client-wowforever") {
    13582
} else {
    20371
};
#[cfg(not(feature = "client-wowforever"))]
const ARCANIST_CROWN: u32 = 16795;

const HAS_DURABILITY_COLUMN: bool = cfg!(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
));

pub(super) fn tooltip_env(class: i32, level: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.publish_tooltip_getters_for_tests();
    let mut sim = env.state().borrow_mut();
    sim.player.class_index = class;
    sim.player.level = level;
    drop(sim);
    env
}

/// The left texts of a tooltip; a red one begins with "!".
pub(super) fn rows_of(env: &WowLuaEnv, tooltip: &str) -> Vec<String> {
    let text: String = env
        .eval(&format!(
            r#"
            local rows = {{}}
            for _, line in ipairs({tooltip}.lines) do
                -- A line of the older clients without a color has the normal color.
                local color = line.leftColor
                local is_red = color and color.r > 0.9 and color.g < 0.2
                rows[#rows + 1] = (is_red and "!" or "") .. line.leftText
            end
            return table.concat(rows, "\n")
            "#
        ))
        .unwrap();
    text.lines().map(str::to_string).collect()
}

pub(super) fn item_rows(env: &WowLuaEnv, item: u32) -> Vec<String> {
    rows_of(env, &format!("C_TooltipInfo.GetItemByID({item})"))
}

pub(super) fn has(rows: &[String], row: &str) -> bool {
    rows.iter().any(|shown| shown == row)
}

#[test]
fn an_owned_item_is_soulbound_and_a_catalog_item_tells_when_it_binds() {
    let env = tooltip_env(1, 90);
    assert!(has(&item_rows(&env, HEARTHSTONE), "Binds when picked up"));
    assert!(has(&item_rows(&env, LIONHEART_HELM), "Binds when equipped"));

    let carried = rows_of(&env, "C_TooltipInfo.GetOwnedItemByID(6948)");
    assert!(has(&carried, "Soulbound"), "{carried:?}");
    env.exec("A_Admin.EquipItem(1, 12640)").unwrap();
    let worn = rows_of(&env, "C_TooltipInfo.GetInventoryItem('player', 1)");
    assert!(has(&worn, "Soulbound"), "{worn:?}");
}

/// The row and `C_Item.IsBound` have one source. A helm that was worn stays bound in the bag, and
/// another helm of the same kind there is not bound.
#[test]
fn an_item_that_was_worn_stays_bound_in_the_bag() {
    let env = tooltip_env(1, 90);
    env.state().borrow_mut().bag_items.clear();
    env.exec(
        r#"
        local pickup = C_Container and C_Container.PickupContainerItem or PickupContainerItem
        local function check(slot, bound, text)
            assert(C_Item.IsBound({ bagID = 0, slotIndex = slot }) == bound, text)
            local rows = {}
            for index, line in ipairs(C_TooltipInfo.GetBagItem(0, slot).lines) do
                rows[index] = line.leftText
            end
            assert(tContains(rows, text), table.concat(rows, "/"))
        end
        A_Admin.EquipItem(1, 12640)
        assert(C_Item.IsBound({ equipmentSlotIndex = 1 }))
        PickupInventoryItem(1)
        pickup(0, 1)
        A_Admin.AddBagItem(0, 2, 12640, 1)
        check(1, true, ITEM_SOULBOUND)
        check(2, false, ITEM_BIND_ON_EQUIP)
        "#,
    )
    .unwrap();
}

/// Bread of the mage, a map that begins a quest, and a pet for the account.
#[test]
fn conjured_quest_and_account_items_have_their_rows() {
    let env = tooltip_env(1, 90);
    let strings = |key: &str| -> String { env.eval(&format!("return {key}")).unwrap() };
    let bread = item_rows(&env, 5349);
    assert!(has(&bread, &strings("ITEM_CONJURED")), "{bread:?}");
    let map = item_rows(&env, 1357);
    assert!(has(&map, &strings("ITEM_STARTS_QUEST")), "{map:?}");
    #[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
    {
        let key = if cfg!(feature = "client-mists") {
            "ITEM_BIND_TO_BNETACCOUNT"
        } else {
            "ITEM_BIND_TO_ACCOUNT"
        };
        let pet = item_rows(&env, ACCOUNT_ITEM);
        assert!(has(&pet, &strings(key)), "{pet:?}");
    }
}

/// Defender's Hefty Satchel binds to the account until somebody equips it.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn an_account_item_that_binds_when_equipped_says_so() {
    let env = tooltip_env(1, 90);
    env.exec(
        r#"
        local function has(tooltip, text)
            for _, line in ipairs(tooltip.lines) do
                if line.leftText == text then return true end
            end
        end
        assert(has(C_TooltipInfo.GetItemByID(218033), ITEM_BIND_TO_ACCOUNT_UNTIL_EQUIP))
        A_Admin.AddBagItem(0, 1, 218033, 1)
        local place = { bagID = 0, slotIndex = 1 }
        assert(C_Item.IsBoundToAccountUntilEquip(place) and not C_Item.IsBound(place))
        assert(has(C_TooltipInfo.GetBagItem(0, 1), ITEM_ACCOUNTBOUND_UNTIL_EQUIP))
        "#,
    )
    .unwrap();
}

#[test]
fn the_unique_row_names_the_rule_of_the_item() {
    let env = tooltip_env(1, 90);
    assert!(has(&item_rows(&env, THUNDERFURY), "Unique"));
    let healthstone = if cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    )) {
        "Unique"
    } else {
        "Unique: Healthstone (1)"
    };
    assert!(has(&item_rows(&env, HEALTHSTONE), healthstone));
    let helm = item_rows(&env, LIONHEART_HELM);
    assert!(
        !helm.iter().any(|row| row.starts_with("Unique")),
        "{helm:?}"
    );
}

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
)))]
#[test]
fn a_limit_of_equipped_items_is_unique_equipped() {
    let rows = item_rows(&tooltip_env(1, 90), ALCHEMIST_STONE);
    let unique: Vec<_> = rows
        .iter()
        .filter(|row| row.starts_with("Unique"))
        .collect();
    assert_eq!(unique[0], "Unique-Equipped", "{rows:?}");
    if cfg!(feature = "client-wowforever") {
        assert_eq!(unique.len(), 1, "{rows:?}");
    } else {
        let category = unique[1];
        assert!(
            category.starts_with("Unique-Equipped: ") && category.ends_with(" (1)"),
            "{category}"
        );
    }
}

#[test]
fn a_missed_level_is_red_and_level_one_is_no_requirement() {
    let item = wow_ui_sim::items::get_item(THUNDERFURY).unwrap();
    let level = i32::from(item.required_level);
    let row = format!("Requires Level {level}");
    let below = tooltip_env(1, level - 1);
    assert!(has(&item_rows(&below, THUNDERFURY), &format!("!{row}")));
    // Retail and PTR hide a level that the player has on an item that he cannot give away.
    let hides_met = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    let met = item_rows(&tooltip_env(1, level), THUNDERFURY);
    assert_eq!(has(&met, &row), !hides_met, "{met:?}");
    let hearthstone = item_rows(&below, HEARTHSTONE);
    assert!(!hearthstone.iter().any(|row| row.contains("Requires Level")));
}

#[cfg(not(feature = "client-wowforever"))]
#[test]
fn the_class_row_is_red_for_another_class() {
    const WARRIOR: i32 = 1;
    const MAGE: i32 = 8;
    let (mage, warrior) = (tooltip_env(MAGE, 90), tooltip_env(WARRIOR, 90));
    assert!(has(&item_rows(&mage, ARCANIST_CROWN), "Classes: Mage"));
    assert!(has(&item_rows(&warrior, ARCANIST_CROWN), "!Classes: Mage"));
    let helm = item_rows(&mage, LIONHEART_HELM);
    assert!(!helm.iter().any(|row| row.contains("Classes")), "{helm:?}");
}

#[test]
fn the_durability_is_full_without_a_supplied_value() {
    let env = tooltip_env(1, 90);
    let catalog = item_rows(&env, LIONHEART_HELM);
    assert_eq!(has(&catalog, "Durability 100 / 100"), HAS_DURABILITY_COLUMN);

    env.exec("A_Admin.EquipItem(1, 12640)").unwrap();
    let mut sim = env.state().borrow_mut();
    sim.equipped_item_durability.insert(1, (27, 83));
    drop(sim);
    let worn = rows_of(&env, "C_TooltipInfo.GetInventoryItem('player', 1)");
    assert!(has(&worn, "Durability 27 / 83"), "{worn:?}");

    env.state()
        .borrow_mut()
        .equipped_item_durability
        .insert(1, (0, 83));
    let broken = rows_of(&env, "C_TooltipInfo.GetInventoryItem('player', 1)");
    assert!(has(&broken, "!Durability 0 / 83"), "{broken:?}");
}

#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath"
)))]
#[test]
fn the_description_is_quoted_behind_the_unique_row() {
    let rows = item_rows(&tooltip_env(1, 90), ALCHEMIST_STONE);
    let place = |start: &str| rows.iter().position(|row| row.starts_with(start));
    let description = place("\"Can be used for transmutations").expect("no description");
    assert!(place("Unique").unwrap() < description, "{rows:?}");
    assert!(rows[description].ends_with('"'), "{rows:?}");
}

#[test]
fn the_effects_stand_before_the_requirements_only_on_the_modern_clients() {
    let rows = item_rows(&tooltip_env(1, 1), MANNA_BISCUIT);
    let place = |start: &str| rows.iter().position(|row| row.starts_with(start));
    let (effect, level) = (place("Use: ").unwrap(), place("!Requires Level").unwrap());
    let effects_first = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    assert_eq!(effect < level, effects_first, "{rows:?}");
}
