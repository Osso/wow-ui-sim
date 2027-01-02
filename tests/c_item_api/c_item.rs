use crate::support::env;
use wow_ui_sim::c_api::bag_info::BagInfo;
use wow_ui_sim::lua_api::state::BagItem;

#[test]
fn test_c_item_surface_registers_expected_methods() {
    let env = env();
    let all_present: bool = env
        .eval(
            r#"
            local methods = {
                "DoesItemExist",
                "DoesItemExistByID",
                "GetItemID",
                "IsItemDataCached",
                "IsItemDataCachedByID",
                "GetItemIDForItemInfo",
                "GetItemIcon",
                "GetItemName",
                "GetItemIconByID",
                "GetItemNameByID",
                "GetItemQualityByID",
                "GetItemMaxStackSizeByID",
                "GetItemMaxStackSize",
                "GetItemInfoInstant",
                "GetItemInfo",
                "GetDetailedItemLevelInfo",
                "GetItemSubClassInfo",
                "GetItemClassInfo",
                "GetItemCount",
                "GetItemLink",
                "GetItemCooldown",
                "GetItemGUID",
                "IsHelpfulItem",
                "IsHarmfulItem",
                "GetItemInventorySlotInfo",
            }
            for _, method_name in ipairs(methods) do
                if type(C_Item[method_name]) ~= "function" then
                    return false
                end
            end
            return true
            "#,
        )
        .unwrap();
    assert!(
        all_present,
        "C_Item should expose the full method surface after registration refactors"
    );
}

#[test]
fn test_c_item_get_item_info_returns_nothing_for_unknown_positive_id() {
    let env = env();
    let count: i32 = env
        .eval("return select('#', C_Item.GetItemInfo(424242))")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn the_use_spell_of_an_item_gives_its_class() {
    let env = env();
    env.exec(
        r#"
        -- The Hearthstone has the caster as its target; item 25 has no use spell.
        assert(C_Item.IsHelpfulItem(6948) == true and C_Item.IsHarmfulItem(6948) == false)
        assert(C_Item.IsHelpfulItem(25) == false and C_Item.IsHarmfulItem(25) == false)
        "#,
    )
    .unwrap();
}

#[test]
fn test_c_item_get_item_info_returns_data() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemInfo(6948)").unwrap();
    assert_eq!(name, "Hearthstone");
}

#[test]
fn test_c_item_get_item_info_instant_by_id() {
    let env = env();
    let (item_id, item_type, item_sub_type): (i64, String, String) =
        env.eval("return C_Item.GetItemInfoInstant(12345)").unwrap();
    assert_eq!(item_id, 12345);
    // Bijou's Belongings.
    assert_eq!(
        (item_type.as_str(), item_sub_type.as_str()),
        ("Quest", "Quest")
    );
}

#[test]
fn test_c_item_every_positive_id_exists_and_only_a_row_is_cached() {
    let env = env();
    let (exists, cached): (bool, bool) = env
        .eval("return C_Item.DoesItemExistByID(224116), C_Item.IsItemDataCachedByID(224116)")
        .unwrap();

    assert!(exists, "the client does not look in its data");
    // Runed Null Stone Rod is a Retail item.
    let has_data = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    assert_eq!(cached, has_data);
}

#[test]
fn test_c_item_get_item_info_instant_by_link() {
    let env = env();
    let item_id: i64 = env
        .eval(r#"return C_Item.GetItemInfoInstant("|cffffffff|Hitem:12345::::::::80:::::|h[Test]|h|r")"#)
        .unwrap();
    assert_eq!(item_id, 12345);
}

#[test]
fn test_c_item_get_item_info_instant_invalid() {
    let env = env();
    let count: i32 = env
        .eval("return select('#', C_Item.GetItemInfoInstant(nil))")
        .unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_c_item_get_item_id_for_item_info_integer() {
    let env = env();
    let id: i64 = env.eval("return C_Item.GetItemIDForItemInfo(999)").unwrap();
    assert_eq!(id, 999);
}

#[test]
fn test_c_item_get_item_id_for_item_info_link() {
    let env = env();
    let id: i64 = env
        .eval(
            r#"return C_Item.GetItemIDForItemInfo("|cffffffff|Hitem:42::::::::80:::::|h[X]|h|r")"#,
        )
        .unwrap();
    assert_eq!(id, 42);
}

#[test]
fn test_c_item_get_item_id_for_item_info_unresolved_name() {
    let env = env();
    // WM23-item-a-C_Item-queries.md: unresolved strings can resolve to item ID zero.
    let id: i32 = env
        .eval(r#"return C_Item.GetItemIDForItemInfo("not a link")"#)
        .unwrap();
    assert_eq!(id, 0);
}

#[test]
fn test_c_item_get_item_icon_by_id() {
    let env = env();
    let icon: i32 = env.eval("return C_Item.GetItemIconByID(1)").unwrap();
    assert_eq!(icon, 134400);
}

#[test]
fn test_c_item_get_item_quality_by_id() {
    let env = env();
    let quality: i32 = env.eval("return C_Item.GetItemQualityByID(1)").unwrap();
    assert_eq!(quality, 1);
}

#[test]
fn test_c_item_get_item_max_stack_size_by_id() {
    let env = env();
    let stack_size: i32 = env
        .eval("return C_Item.GetItemMaxStackSizeByID(6948)")
        .unwrap();
    assert_eq!(stack_size, 1);
}

#[test]
fn test_c_item_get_item_max_stack_size_by_id_synthetic_item() {
    let env = env();
    let stack_size: i32 = env
        .eval("return C_Item.GetItemMaxStackSizeByID(999999999)")
        .unwrap();
    assert_eq!(stack_size, 1);
}

#[test]
fn test_c_item_get_item_max_stack_size_invalid_item_returns_numeric_fallback() {
    let env = env();
    let stack_size: i32 = env
        .eval("return C_Item.GetItemMaxStackSizeByID(nil)")
        .unwrap();
    assert_eq!(stack_size, 0);
}

#[test]
fn test_c_item_get_item_max_stack_size_invalid_item_is_comparable() {
    let env = env();
    let is_stackable: bool = env
        .eval("return C_Item.GetItemMaxStackSizeByID('not an item') > 1")
        .unwrap();
    assert!(!is_stackable);
}

#[test]
fn test_c_item_get_item_max_stack_size_from_item_link() {
    let env = env();
    let stack_size: i32 = env
        .eval("return C_Item.GetItemMaxStackSize('|Hitem:6948::::::::80:70:::::::::|h[Hearthstone]|h')")
        .unwrap();
    assert_eq!(stack_size, 1);
}

#[test]
fn test_c_item_get_item_link() {
    let env = env();
    let link: String = env.eval("return C_Item.GetItemLink(6948)").unwrap();
    assert!(link.contains("Hitem:6948"));
    assert!(link.contains("[Hearthstone]"));
}

#[test]
fn test_c_item_item_location_queries_return_seeded_backpack_metadata() {
    let env = env();
    let (item_id, icon, icon_by_id, name, link_ok, link_or_err): (
        Option<i64>,
        Option<i64>,
        i64,
        String,
        bool,
        String,
    ) = env
        .eval(
            r#"
            local itemLocation = { bagID = 0, slotIndex = 1 }
            local ok, linkOrErr = pcall(function()
                return C_Item.GetItemLink(itemLocation)
            end)

            return C_Item.GetItemID(itemLocation),
                C_Item.GetItemIcon(itemLocation),
                C_Item.GetItemIconByID(6948),
                C_Item.GetItemName(itemLocation),
                ok,
                tostring(linkOrErr)
            "#,
        )
        .unwrap();

    assert_eq!(
        item_id,
        Some(6948),
        "The seeded backpack hearthstone should resolve through C_Item.GetItemID(ItemLocation)"
    );
    assert_eq!(
        icon,
        Some(icon_by_id),
        "The seeded backpack hearthstone should resolve through C_Item.GetItemIcon(ItemLocation)"
    );
    assert_eq!(
        name, "Hearthstone",
        "The seeded backpack hearthstone should resolve through C_Item.GetItemName(ItemLocation)"
    );
    assert!(
        link_ok,
        "C_Item.GetItemLink(ItemLocation) should not error: {link_or_err}"
    );
    assert!(
        link_or_err.contains("Hitem:6948") && link_or_err.contains("[Hearthstone]"),
        "C_Item.GetItemLink(ItemLocation) should return the seeded backpack hearthstone link: {link_or_err}"
    );
}

#[test]
fn item_location_equipment_queries_read_modeled_occupancy() {
    let env = env();
    env.exec("A_Admin.EquipItem(18, 6948) A_Admin.UnequipItem(17)")
        .unwrap();
    let (id, exists, link, empty_id, empty_exists, empty_link): (
        Option<i64>,
        bool,
        Option<String>,
        Option<i64>,
        bool,
        Option<String>,
    ) = env
        .eval(
            "return C_Item.GetItemID({ equipmentSlotIndex = 18 }), \
         C_Item.DoesItemExist({ equipmentSlotIndex = 18 }), \
         C_Item.GetItemLink({ equipmentSlotIndex = 18 }), \
         C_Item.GetItemID({ equipmentSlotIndex = 17 }), \
         C_Item.DoesItemExist({ equipmentSlotIndex = 17 }), \
         C_Item.GetItemLink({ equipmentSlotIndex = 17 })",
        )
        .unwrap();
    assert_eq!(id, Some(6948));
    assert!(exists);
    assert_eq!(
        link,
        env.eval::<Option<String>>("return C_Item.GetItemLink(6948)")
            .unwrap()
    );
    assert_eq!(empty_id, None);
    assert!(!empty_exists);
    assert_eq!(empty_link, None);
}

#[test]
fn item_location_bag_link_preserves_captured_hyperlink() {
    let env = env();
    let captured = "|Hitem:6948::::::::70:::::1:12345|h[Captured Hearthstone]|h";
    env.state().borrow_mut().bag_items.insert(
        (5, 8),
        BagItem {
            item_id: 6948,
            stack_count: 1,
            hyperlink: Some(captured.to_string()),
            durability: None,
            applied_transmog: None,
            owned_identity: None,
        },
    );
    let (item_link, container_link): (String, String) = env.eval(
        "return C_Item.GetItemLink({ bagID = 5, slotIndex = 8 }), C_Container.GetContainerItemLink(5, 8)"
    ).unwrap();
    assert_eq!(item_link, captured);
    assert_eq!(item_link, container_link);
}

#[test]
fn item_location_equipped_bag_uses_modeled_inventory_slot_and_captured_link() {
    let env = env();
    let captured = "|Hitem:194019|h[Captured reagent bag]|h";
    env.state().borrow_mut().bag_info.insert(
        5,
        BagInfo {
            num_slots: 36,
            family: 4,
            name: Some("Captured reagent bag".to_string()),
            inventory_slot: Some(25),
            item_id: Some(194019),
            hyperlink: Some(captured.to_string()),
            owned_identity: None,
        },
    );
    let (id, exists, link): (Option<i64>, bool, Option<String>) = env
        .eval(
            "return C_Item.GetItemID({ equipmentSlotIndex = 25 }), \
         C_Item.DoesItemExist({ equipmentSlotIndex = 25 }), \
         C_Item.GetItemLink({ equipmentSlotIndex = 25 })",
        )
        .unwrap();
    assert_eq!(id, Some(194019));
    assert!(exists);
    assert_eq!(link.as_deref(), Some(captured));
}

#[test]
fn item_location_empty_and_uncataloged_links_are_nil() {
    let env = env();
    env.exec("A_Admin.AddBagItem(0, 5, 987654, 1)").unwrap();
    let (id, exists, link, empty_id, empty_exists, empty_link): (
        Option<i64>,
        bool,
        Option<String>,
        Option<i64>,
        bool,
        Option<String>,
    ) = env
        .eval(
            "return C_Item.GetItemID({ bagID = 0, slotIndex = 5 }), \
         C_Item.DoesItemExist({ bagID = 0, slotIndex = 5 }), \
         C_Item.GetItemLink({ bagID = 0, slotIndex = 5 }), \
         C_Item.GetItemID({ bagID = 0, slotIndex = 6 }), \
         C_Item.DoesItemExist({ bagID = 0, slotIndex = 6 }), \
         C_Item.GetItemLink({ bagID = 0, slotIndex = 6 })",
        )
        .unwrap();
    assert_eq!(id, Some(987654));
    assert!(exists);
    assert_eq!(link, None);
    assert_eq!(empty_id, None);
    assert!(!empty_exists);
    assert_eq!(empty_link, None);
}

#[test]
fn test_c_item_get_item_name_by_id() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemNameByID(6948)").unwrap();
    assert_eq!(name, "Hearthstone");
}

#[test]
fn test_c_item_get_item_name_by_id_unknown() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemNameByID(99999999)").unwrap();
    assert_eq!(name, "Unknown");
}

#[test]
fn test_c_item_get_item_sub_class_info_weapon() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemSubClassInfo(2, 7)").unwrap();
    assert_eq!(name, "One-Handed Swords");
}

#[test]
fn test_c_item_get_item_sub_class_info_armor() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemSubClassInfo(4, 4)").unwrap();
    assert_eq!(name, "Plate");
}

// Classic clients publish their own ItemClass/ItemSubClass rows (data/blizzard/db2/),
// covered by tests/classic_item_catalog.rs.
#[test]
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists"
)))]
fn test_c_item_get_item_sub_class_info_valid_auction_subclass_fallback() {
    let env = env();
    let name: String = env
        .eval("return C_Item.GetItemSubClassInfo(0, 11)")
        .unwrap();
    assert_eq!(name, "Combat Curio");
}

/// Answer 462: the limit is the rows of the ItemSubClass table.
#[test]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
fn consumable_subclasses_end_at_the_last_table_row() {
    let expected = if cfg!(feature = "client-wowforever") {
        "Draughts|Devices|Temporary"
    } else {
        "RESERVED 13|RESERVED 14|RESERVED 15"
    };
    let names: String = env()
        .eval(
            r#"
            local names = {}
            for subclass = 13, 15 do
                local name, isArmor = C_Item.GetItemSubClassInfo(0, subclass)
                assert(isArmor == false)
                names[#names + 1] = name
            end
            assert(C_Item.GetItemSubClassInfo(0, 16) == nil)
            return table.concat(names, "|")
            "#,
        )
        .unwrap();
    assert_eq!(names, expected);
}

#[test]
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists"
)))]
fn test_c_item_get_item_sub_class_info_profession() {
    let env = env();
    let names = [
        "Blacksmithing",
        "Leatherworking",
        "Alchemy",
        "Herbalism",
        "Cooking",
        "Mining",
        "Tailoring",
        "Engineering",
        "Enchanting",
        "Fishing",
        "Skinning",
        "Jewelcrafting",
        "Inscription",
        "Archaeology",
    ];
    for (subclass, expected) in names.iter().enumerate() {
        let actual: (String, bool) = env
            .eval(&format!(
                "return C_Item.GetItemSubClassInfo(19, {subclass})"
            ))
            .unwrap();
        assert_eq!(
            actual,
            (expected.to_string(), false),
            "profession subclass {subclass}"
        );
    }
    let missing: Option<String> = env
        .eval("return C_Item.GetItemSubClassInfo(19, 14)")
        .unwrap();
    assert_eq!(missing, None);
}

#[test]
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists"
)))]
fn test_c_item_get_item_sub_class_info_syndicator_search_bootstrap_labels() {
    let env = env();
    let mismatches: String = env
        .eval(
            r#"
            assert(GetLocale() == "enUS", "Syndicator's manual keyword assertion is locale-specific")
            local checks = {
                {9, {
                    "leatherworking", "tailoring", "engineering", "blacksmithing",
                    "cooking", "alchemy", "first aid", "enchanting", "fishing",
                    "jewelcrafting", "inscription",
                }},
                {17, {
                    "dragonkin", "flying", "undead", "critter", "magic",
                    "elemental", "beast", "aquatic", [0] = "humanoid",
                }},
                {16, {
                    "warrior", "paladin", "hunter", "rogue", "priest",
                    "death knight", "shaman", "mage", "warlock", "monk",
                    "druid", "demon hunter",
                }},
                {0, {
                    "potions", "elixirs", "flasks & phials", nil, "food & drink",
                    nil, "bandages", "other", "vantus runes", "utility curio",
                    "combat curio", [0] = "explosives and devices",
                }},
                {15, {[5] = "mount"}},
                {19, {
                    [0] = "blacksmithing", "leatherworking", "alchemy", "herbalism",
                    "cooking", "mining", "tailoring", "engineering", "enchanting",
                    "fishing", "skinning", "jewelcrafting", "inscription", "archaeology",
                }},
                {20, {
                    [0] = "decor", "housing dye", "room", "room customization",
                    "exterior customization", "service item",
                }},
            }
            local mismatches = {}
            for _, classChecks in ipairs(checks) do
                local classID, subclasses = classChecks[1], classChecks[2]
                for subclassID, expected in pairs(subclasses) do
                    local actual = C_Item.GetItemSubClassInfo(classID, subclassID)
                    if classID == 19 then
                        assert(actual ~= nil, "profession keyword must exist")
                        if actual:lower() ~= expected then
                            -- Syndicator AddKeywordManual rejects differing English keywords.
                            assert(GetLocale() ~= "enUS", actual:lower(), expected)
                        end
                    end
                    if actual and actual:lower() ~= expected then
                        table.insert(mismatches, classID .. ":" .. subclassID .. ":" .. actual .. ":" .. expected)
                    end
                end
            end
            return table.concat(mismatches, "|")
            "#,
        )
        .unwrap();
    assert_eq!(mismatches, "");
}

#[test]
fn test_c_item_get_item_sub_class_info_unknown() {
    let env = env();
    let name: Option<String> = env
        .eval("return C_Item.GetItemSubClassInfo(99, 99)")
        .unwrap();
    assert_eq!(name, None);
}

#[test]
fn test_c_item_get_item_class_info() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemClassInfo(2)").unwrap();
    assert_eq!(name, "Weapon");
}

#[test]
#[cfg(not(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-mists"
)))]
fn test_c_item_get_item_class_info_retail_tradeskill() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemClassInfo(7)").unwrap();
    assert_eq!(name, "Tradeskill");
}

// Vanilla ItemClass (data/blizzard/db2/era-1.15.9.70003) has no class 17.
#[test]
#[cfg(not(any(feature = "client-era", feature = "client-anniversary")))]
fn test_c_item_get_item_class_info_retail_battle_pets() {
    let env = env();
    let name: String = env.eval("return C_Item.GetItemClassInfo(17)").unwrap();
    assert_eq!(name, "Battle Pets");
}

#[test]
fn test_c_item_get_detailed_item_level_info() {
    let env = env();
    let count: i32 = env
        .eval("return select('#', C_Item.GetDetailedItemLevelInfo(99999999))")
        .unwrap();
    assert_eq!(count, 0, "an unknown item has no values");
    for argument in ["", "nil", "{}"] {
        let call = format!("C_Item.GetDetailedItemLevelInfo({argument})");
        let error = env.exec(&call).unwrap_err().to_string();
        assert!(
            error.contains("Usage: C_Item.GetDetailedItemLevelInfo(itemInfo)"),
            "{error}"
        );
    }
}

/// The level of the character is 80; only the level in the link counts.
#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn the_detailed_item_level_reads_the_level_and_the_bonus_lists_of_the_link() {
    let env = env();
    let levels = |item: &str| -> (i32, bool, i32) {
        env.eval(&format!("return C_Item.GetDetailedItemLevelInfo({item})"))
            .unwrap()
    };
    // A list for a raid version; the third value is the level of the table.
    assert_eq!(levels("71588"), (15, false, 37));
    assert_eq!(
        levels("'item:71588::::::::90:70:::1:9055'"),
        (46, false, 37)
    );
    // A list with a curve over the level of the player; modifier 9 replaces that level.
    let (low, _, _) = levels("'item:37715::::::::10:70:::1:4196'");
    assert!(low < 34, "{low}");
    assert_eq!(levels("'item:37715::::::::90:70:::1:4196'").0, 34);
    assert_eq!(levels("'item:37715::::::::10:70:::1:4196:1:9:90'").0, 34);
    // The default scaling list is not for an item ID.
    assert_eq!(levels("134603"), (14, false, 31));
    // An heirloom has the value of its curve at the level of the link.
    assert_eq!(levels("'item:42943::::::::40:70'").0, 40);
}

#[test]
fn test_c_item_get_detailed_item_level_info_real() {
    let env = env();
    let (level, preview, sparse): (i32, bool, i32) = env
        .eval("return C_Item.GetDetailedItemLevelInfo(6948)")
        .unwrap();
    assert!(level > 0 && sparse > 0 && !preview);
}

#[test]
fn test_c_item_get_current_item_level_from_item_location() {
    let env = env();
    let level: i32 = env
        .eval("return C_Item.GetCurrentItemLevel({ bagID = 0, slotIndex = 1 })")
        .unwrap();
    assert_eq!(level, 1);
}

#[test]
fn test_c_item_get_quality_and_stack_count_from_item_location() {
    let env = env();
    env.exec("A_Admin.AddBagItem(0, 5, 159, 5)").unwrap();
    let (quality, count): (i32, i32) = env
        .eval("return C_Item.GetItemQuality({ bagID = 0, slotIndex = 5 }), C_Item.GetStackCount({ bagID = 0, slotIndex = 5 })")
        .unwrap();
    assert_eq!(quality, 1);
    assert_eq!(count, 5);
}

#[test]
fn test_c_item_get_stack_count_reads_modeled_locations_without_item_metadata() {
    let env = env();
    env.exec(
        "A_Admin.AddBagItem(0, 5, 987654, 7); A_Admin.EquipItem(18, 987654); \
         A_Admin.UnequipItem(17)",
    )
    .unwrap();
    let (equipped, bag, empty_equipment, empty_bag): (i32, i32, i32, i32) = env
        .eval(
            "return C_Item.GetStackCount({ equipmentSlotIndex = 18 }), \
             C_Item.GetStackCount({ bagID = 0, slotIndex = 5 }), \
             C_Item.GetStackCount({ equipmentSlotIndex = 17 }), \
             C_Item.GetStackCount({ bagID = 0, slotIndex = 6 })",
        )
        .unwrap();
    assert_eq!((equipped, bag, empty_equipment, empty_bag), (1, 7, 0, 0));
}

#[test]
fn test_c_item_get_stack_count_rejects_non_locations() {
    let env = env();
    for argument in ["987654", "'item:987654'", "nil"] {
        let (ok, error): (bool, String) = env
            .eval(&format!(
                "local ok, result = pcall(C_Item.GetStackCount, {argument}); return ok, tostring(result)"
            ))
            .unwrap();
        assert!(!ok, "accepted non-location {argument}");
        assert!(error.contains("GetStackCount"), "{argument}: {error}");
        assert!(error.contains("table"), "{argument}: {error}");
    }
}

#[test]
fn test_c_item_binding_probes_give_false_for_an_empty_location() {
    let env = env();
    env.state().borrow_mut().bag_items.clear();
    let (is_bound, is_bound_until_equip): (bool, bool) = env
        .eval("return C_Item.IsBound({ bagID = 0, slotIndex = 1 }), C_Item.IsBoundToAccountUntilEquip({ bagID = 0, slotIndex = 1 })")
        .unwrap();
    assert!(!is_bound);
    assert!(!is_bound_until_equip);
}

#[test]
fn test_c_item_get_item_count() {
    let env = env();
    let count: i32 = env.eval("return C_Item.GetItemCount(12345)").unwrap();
    assert_eq!(count, 0);
}

#[test]
fn test_c_item_does_item_exist_by_id_resolves_profession_overrides() {
    let env = env();
    let (exists, name): (bool, String) = env
        .eval("return C_Item.DoesItemExistByID(2852), C_Item.GetItemNameByID(2852)")
        .unwrap();
    assert!(
        exists,
        "C_Item.DoesItemExistByID(2852) must resolve via profession_item_overrides — \
         otherwise NonEmptyItem:ContinueWithCancelOnItemLoad raises and \
         ProfessionsRecipeSchematicForm:Init aborts before initializing reagentSlots"
    );
    assert_eq!(name, "Copper Chain Pants");
}

#[cfg(feature = "client-retail")]
#[test]
fn item_use_spell_installed_trinket_consumer_records_real_use_and_passive_results() {
    use std::path::{Path, PathBuf};
    use wow_ui_sim::lua_api::state::EquippedItem;
    use wow_ui_sim::toc::TocFile;

    let Some(core_dir) = std::env::var_os("ELLESMERE_UI_PATH").map(PathBuf::from) else {
        eprintln!(
            "skipping installed trinket consumer: set ELLESMERE_UI_PATH to the EllesmereUI addon directory"
        );
        return;
    };
    let addon_dir = core_dir
        .parent()
        .expect("EllesmereUI must have an addon parent directory")
        .join("EllesmereUICooldownManager");
    let toc_path = wow_ui_sim::loader::find_toc_file(&addon_dir)
        .expect("installed cooldown manager must have a profile-selected TOC");
    let toc = TocFile::from_file(&toc_path).expect("parse installed cooldown manager TOC");
    let consumer = "EUI_CDM_HookTrinkets.lua";
    assert!(
        toc.files.iter().any(|path| path == Path::new(consumer)),
        "installed cooldown manager TOC must select the original trinket consumer"
    );

    let env = env();
    let gate = std::fs::read_to_string(core_dir.join("EllesmereUI_ClientGate.lua"))
        .expect("read unchanged installed client gate");
    env.exec(&gate)
        .expect("load unchanged installed client gate");
    env.exec(
        r#"
        assert(not EUI_CLIENT_BLOCKED, 'installed EllesmereUI must allow this client')
        -- Supply the surrounding framework's shell pool and empty collections.
        -- Inventory, item/spell queries and the complete consumer remain real.
        ItemSpellConsumer = {
            _hookInternals = {hookFrameData = {}},
            barDataByKey = {},
            _ecmeFC = {},
            TakeShell = function() return CreateFrame('Frame') end,
        }
        "#,
    )
    .unwrap();
    let source = std::fs::read_to_string(addon_dir.join(consumer))
        .expect("read complete unchanged installed trinket consumer");
    let mut separator = String::from("=");
    while source.contains(&format!("]{separator}]")) {
        separator.push('=');
    }
    env.exec(&format!(
        "assert(loadstring([{separator}[{source}]{separator}], '@{consumer}'))('EllesmereUICooldownManager', ItemSpellConsumer)"
    ))
    .expect("load complete unchanged installed trinket consumer");
    env.exec(
        "assert(ItemSpellConsumer._hookInternals.broken == false); ItemSpellConsumer._trinketFrames[13] = CreateFrame('Frame')",
    )
    .unwrap();

    let item = |item_id| EquippedItem::new(item_id);
    env.state()
        .borrow_mut()
        .player
        .equipped_items
        .insert(13, item(18820));
    let use_spell: i64 = env
        .eval("ItemSpellConsumer.UpdateTrinketFrame(13); return ItemSpellConsumer._trinketFrames[13]._trinketSpellID")
        .expect("original consumer must store the equipped item's actual use spell");
    assert_eq!(use_spell, 23271, "Talisman of Ephemeral Power use spell");

    env.state()
        .borrow_mut()
        .player
        .equipped_items
        .insert(13, item(19379));
    let passive_spell: Option<i64> = env
        .eval("ItemSpellConsumer.UpdateTrinketFrame(13); return ItemSpellConsumer._trinketFrames[13]._trinketSpellID")
        .expect("original consumer must clear the previous use spell for a passive trinket");
    assert_eq!(
        passive_spell, None,
        "Neltharion's Tear has no activated use"
    );
}

/// INFERRED: a new link has the level and the specialization of the player.
#[cfg(modern_retail_api)]
#[test]
fn a_new_item_link_has_the_level_and_the_specialization_of_the_player() {
    let env = wow_ui_sim::lua_api::WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.player.class_index = 2;
        sim.player.active_spec_index = 1;
        sim.player.level = 42;
    }
    let link = |expression: &str| -> String { env.eval(&format!("return {expression}")).unwrap() };
    let specialization: i32 = env
        .eval("return (C_SpecializationInfo.GetSpecializationInfo(1))")
        .unwrap();
    let own = &format!("|Hitem:6948::::::::42:{specialization}:");
    let first = link("select(2, C_Item.GetItemInfo(6948))");
    assert!(first.contains(own), "{first}");
    assert!(link("C_TooltipInfo.GetHyperlink('item:6948').hyperlink").contains(own));
    // A link that names a character keeps it.
    let other = link("C_TooltipInfo.GetHyperlink('item:6948::::::::80:70').hyperlink");
    assert!(other.contains("|Hitem:6948::::::::80:70:"), "{other}");

    env.state().borrow_mut().player.level = 43;
    assert!(link("select(2, C_Item.GetItemInfo(6948))").contains("|Hitem:6948::::::::43:"));
}
