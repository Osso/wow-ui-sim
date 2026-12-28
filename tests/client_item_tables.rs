//! `C_Item` reads the item table of the active client. See `docs/specs/client-item-tables.md`.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::ToyData;

/// `GetItemInfoInstant` as text: every value after the ID.
fn instant(env: &WowLuaEnv, query: &str) -> String {
    env.eval(&format!(
        r#"
        local values = {{ C_Item.GetItemInfoInstant({query}) }}
        for index, value in ipairs(values) do values[index] = tostring(value) end
        return table.concat(values, ",")
        "#
    ))
    .unwrap()
}

fn value_count(env: &WowLuaEnv, call: &str) -> i32 {
    env.eval(&format!("return select('#', {call})")).unwrap()
}

#[test]
fn an_item_that_is_not_equippable_has_the_class_of_its_item_row() {
    let env = WowLuaEnv::new().unwrap();
    let era = matches!(ACTIVE, ClientProfile::Era | ClientProfile::Anniversary);
    let water_subclass = if era { 0 } else { 5 };
    let bar_subclass = if era { 0 } else { 7 };
    let location = match ACTIVE {
        ClientProfile::Wrath => "",
        _ => "INVTYPE_NON_EQUIP_IGNORE",
    };
    for (item, class, subclass) in [
        (159, 0, water_subclass), // Refreshing Spring Water, a consumable
        (2840, 7, bar_subclass),  // Copper Bar, a trade good
        (6948, 15, 0),            // Hearthstone
    ] {
        env.exec(&format!(
            r#"
            local _, _, _, equipLoc, _, class, subclass = C_Item.GetItemInfoInstant({item})
            assert(class == {class} and subclass == {subclass}, class .. "/" .. subclass)
            assert(equipLoc == "{location}", equipLoc)
            local info = {{ C_Item.GetItemInfo({item}) }}
            assert(info[9] == "{location}", info[9])
            assert(info[12] == {class} and info[13] == {subclass}, info[12] .. "/" .. info[13])
            assert(info[6] == C_Item.GetItemClassInfo({class}), info[6])
            assert(info[7] == C_Item.GetItemSubClassInfo({class}, {subclass}), info[7])
            "#
        ))
        .unwrap();
    }
}

#[test]
fn an_item_has_the_values_of_the_active_client() {
    let env = WowLuaEnv::new().unwrap();
    // Worn Shortsword: item level and price, from the ItemSparse row of each client.
    let expected = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::Mists => (1, 3),
        _ => (2, 7),
    };
    let actual: (i32, i32) = env
        .eval(
            r#"
            local info = { C_Item.GetItemInfo(25) }
            assert(info[1] == "Worn Shortsword" and info[9] == "INVTYPE_WEAPONMAINHAND", info[9])
            return info[4], info[11]
            "#,
        )
        .unwrap();
    assert_eq!(actual, expected);
}

#[test]
fn each_equippable_item_has_the_equip_location_of_its_inventory_type() {
    let env = WowLuaEnv::new().unwrap();
    // Thrown weapons and relics have other inventory types on some clients.
    let (thrown, relic) = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => (25861, None),
        ClientProfile::Mists => (25861, Some(1254)),
        ClientProfile::Wrath => (25861, Some(22396)),
        ClientProfile::Era | ClientProfile::Anniversary | ClientProfile::WowForever => {
            (2947, Some(22396))
        }
    };
    let items = [
        (804, "INVTYPE_BAG"),     // Large Blue Sack
        (5976, "INVTYPE_TABARD"), // Guild Tabard
        (2512, "INVTYPE_AMMO"),   // Rough Arrow
        (thrown, "INVTYPE_THROWN"),
        (2508, "INVTYPE_RANGEDRIGHT"), // Old Blunderbuss
    ];
    for (item, token) in items
        .into_iter()
        .chain(relic.map(|item| (item, "INVTYPE_RELIC")))
    {
        let locations: (String, String) = env
            .eval(&format!(
                "return (select(9, C_Item.GetItemInfo({item}))), \
                 (select(4, C_Item.GetItemInfoInstant({item})))"
            ))
            .unwrap();
        assert_eq!(locations, (token.into(), token.into()), "item {item}");
    }
}

/// Clean room answer 129: `GetItemInfoInstant` needs only the `Item` row. ID 17 has no
/// `ItemSparse` row in any of the six tables.
#[test]
fn an_item_row_without_a_sparse_row_has_only_instant_values() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(value_count(&env, "C_Item.GetItemInfo(17)"), 0);
    assert_eq!(value_count(&env, "C_Item.GetItemInfoInstant(17)"), 7);
    assert!(instant(&env, "17").starts_with("17,"));
}

/// The icon is a value of the `Item` row, so each getter has it without an `ItemSparse` row.
#[test]
fn each_getter_gives_the_icon_of_the_item_row() {
    let env = WowLuaEnv::new().unwrap();
    // 18154 has only an `Item` row on Retail and PTR, and both rows on the other clients.
    // An `Item`-only row on each client, the Hearthstone, and an ID without rows.
    for (item, icon) in [(17, 132759), (18154, 135724), (6948, 134414), (1, 134400)] {
        env.exec(&format!(
            r#"
            assert(C_Item.GetItemIconByID({item}) == {icon}, "GetItemIconByID")
            local id, _, _, _, instant = C_Item.GetItemInfoInstant({item})
            assert(id == nil and {icon} == 134400 or instant == {icon}, "GetItemInfoInstant")
            A_Admin.AddBagItem(0, 1, {item}, 1)
            local info = C_Container.GetContainerItemInfo(0, 1)
            assert(info.iconFileID == {icon}, "bag slot")
            assert(C_Item.GetItemIcon({{ bagID = 0, slotIndex = 1 }}) == {icon}, "GetItemIcon")
            "#
        ))
        .unwrap();
    }
}

#[test]
fn an_id_without_rows_gives_no_values() {
    let env = WowLuaEnv::new().unwrap();
    for query in ["424242", "-5", "0", "'No Such Item'"] {
        for function in ["GetItemInfo", "GetItemInfoInstant"] {
            let count = value_count(&env, &format!("C_Item.{function}({query})"));
            assert_eq!(count, 0, "{function}({query})");
        }
    }
}

#[test]
fn only_ids_above_zero_exist() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Item.DoesItemExistByID(424242))
        for _, item in ipairs({ 0, -1, -5 }) do
            assert(not C_Item.DoesItemExistByID(item), item)
            assert(not C_Item.IsItemDataCachedByID(item), item)
        end
        "#,
    )
    .unwrap();
}

/// Clean room answer 129: the client searches a name in the items of the player only.
#[test]
fn a_name_finds_only_an_item_that_the_player_has() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(value_count(&env, "C_Item.GetItemInfo('Copper Bar')"), 0);
    env.exec(
        r#"
        A_Admin.AddBagItem(0, 10, 2840, 1)
        assert(C_Item.GetItemInfo("copper BAR") == "Copper Bar")
        assert(C_Item.GetItemIDForItemInfo("Copper Bar") == 2840)
        "#,
    )
    .unwrap();
}

fn toy(item_id: u32, name: &str, is_collected: bool) -> ToyData {
    ToyData {
        item_id,
        name: name.into(),
        icon: 0,
        is_collected,
        is_usable: true,
    }
}

#[test]
fn a_name_finds_equipment_and_collected_toys() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.world.toys = vec![
            toy(18984, "Test Drum", true),
            toy(18986, "Test Kite", false),
        ];
        let equipment = sim.player.equipped_items.values_mut().next();
        equipment.expect("the player has equipment").item_id = 25;
    }
    let ids: (u32, u32, u32, u32) = env
        .eval(
            r#"
            return C_Item.GetItemIDForItemInfo("test drum"),
                C_Item.GetItemIDForItemInfo("Test Kite") or 0,
                C_Item.GetItemIDForItemInfo("Skinning Knife"),
                C_Item.GetItemIDForItemInfo("Worn Shortsword")
            "#,
        )
        .unwrap();
    assert_eq!(ids, (18984, 0, 7005, 25));
}

/// The detailed rows have 211993 on all clients; only the Retail and PTR tables have it.
#[test]
fn a_detailed_row_without_a_table_row_does_not_exist() {
    let env = WowLuaEnv::new().unwrap();
    let exists = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
    let counts = if exists { (17, 7) } else { (0, 0) };
    let info = value_count(&env, "C_Item.GetItemInfo(211993)");
    let instant = value_count(&env, "C_Item.GetItemInfoInstant(211993)");
    assert_eq!((info, instant), counts);
}

/// A saved state of another client can name an item that this client does not have.
#[test]
fn an_owned_item_without_a_row_has_no_values() {
    let env = crate::common::env_with_tooltip_data();
    assert!(wow_ui_sim::items::get_item(99_999_999).is_none());
    env.exec(
        r##"
        A_Admin.EquipItem(1, 99999999)
        A_Admin.AddBagItem(0, 10, 99999999, 1)
        assert(GetInventoryItemID("player", 1) == 99999999)
        assert(select("#", C_Item.GetItemInfo(99999999)) == 0)
        assert(type(UnitArmor("player")) == "number")
        GameTooltip:SetOwner(UIParent, "ANCHOR_NONE")
        GameTooltip:SetInventoryItem("player", 1)
        "##,
    )
    .unwrap();
}

/// 25 has a table row, 99999999 has none, and 211993 has a detailed row.
#[test]
fn an_item_of_the_host_wins_over_the_table_and_the_detailed_rows() {
    let env = WowLuaEnv::new().unwrap();
    let mut supplied = wow_ui_sim::items::get_item(2840).unwrap().clone();
    supplied.name = "Host Item";
    supplied.item_level = 321;
    supplied.icon_file_data_id = 135_000;
    supplied.item_class = Some(4);
    supplied.item_subclass = Some(2);
    for id in [25, 211_993, 99_999_999] {
        let state = env.state();
        state
            .borrow_mut()
            .item_overrides
            .insert(id, supplied.clone());
        let icon = crate::common::texture_text(135_000, r"Icons\INV_Shield_55");
        env.exec(&format!(
            r#"
            local info = {{ C_Item.GetItemInfo({id}) }}
            assert(info[1] == "Host Item" and info[4] == 321 and tostring(info[10]) == [[{icon}]], info[1])
            assert(info[12] == 4 and info[13] == 2)
            local item, _, _, _, icon, class, subclass = C_Item.GetItemInfoInstant({id})
            assert(item == {id} and icon == 135000 and class == 4 and subclass == 2)
            "#
        ))
        .unwrap();
    }
}

/// Copper Bar under another name, for the readers of one value.
fn supply_host_item(env: &WowLuaEnv, id: u32) {
    let supplied = wow_ui_sim::items::ItemInfo {
        name: "Host Item",
        quality: 4,
        item_level: 321,
        icon_file_data_id: 135_000,
        socket_types: [7, 0, 0],
        ..wow_ui_sim::items::get_item(2840).unwrap().clone()
    };
    env.state().borrow_mut().item_overrides.insert(id, supplied);
}

#[test]
fn the_queries_of_one_value_read_the_item_of_the_host() {
    let env = WowLuaEnv::new().unwrap();
    supply_host_item(&env, 25);
    env.exec(
        r#"
        assert(C_Item.GetItemNameByID(25) == "Host Item")
        assert(C_Item.GetItemIconByID(25) == 135000)
        assert(C_Item.GetItemQualityByID(25) == 4)
        assert(C_Item.GetDetailedItemLevelInfo(25) == 321)
        "#,
    )
    .unwrap();
}

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
#[test]
fn the_item_tooltip_reads_the_item_of_the_host() {
    let env = WowLuaEnv::new().unwrap();
    supply_host_item(&env, 25);
    let title: String = env
        .eval("return C_TooltipInfo.GetItemByID(25).lines[1].leftText")
        .unwrap();
    assert_eq!(title, "Host Item");
}

#[test]
fn the_auction_house_reads_the_item_of_the_host() {
    let env = WowLuaEnv::new().unwrap();
    supply_host_item(&env, 25);
    let row = wow_ui_sim::lua_api::state::AuctionBrowseResult {
        auction_id: Some(1),
        item_id: 25,
        item_level: 321,
        min_price: 100,
        total_quantity: 1,
        contains_owner_item: false,
    };
    env.state().borrow_mut().auction_browse_results = vec![row];
    let modern = matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    );
    let query = if modern {
        "return C_AuctionHouse.GetItemKeyInfo(C_AuctionHouse.MakeItemKey(25, 321)).itemName"
    } else {
        "return (GetAuctionItemInfo('list', 1))"
    };
    let name: String = env.eval(query).unwrap();
    assert_eq!(name, "Host Item");
}

/// The bare environment has no `ShowItemSocketingFrame` of the Blizzard UI.
#[cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-wrath"
))]
#[test]
fn the_socket_panel_reads_the_items_of_the_host() {
    let env = WowLuaEnv::new().unwrap();
    supply_host_item(&env, 2933);
    supply_host_item(&env, 40111);
    env.exec("A_Admin.EquipItem(11, 2933)").unwrap();
    let state = env.state();
    let mut sim = state.borrow_mut();
    let ring = sim.player.equipped_items.get_mut(&11).unwrap();
    // The link holds the gem 40111; the Wrath link holds its enchantment.
    let gem_field = if cfg!(feature = "client-wrath") {
        3518
    } else {
        40111
    };
    ring.hyperlink = Some(format!("|Hitem:2933:0:{gem_field}:0:0|h[Ring]|h"));
    drop(sim);
    env.exec(
        r#"
        ShowItemSocketingFrame = ShowItemSocketingFrame or function() end
        SocketInventoryItem(11)
        local sockets = GetSocketItemInfo and _G or C_ItemSocketInfo
        assert(sockets.GetSocketItemInfo() == "Host Item")
        assert(sockets.GetExistingSocketInfo(1) == "Host Item")
        "#,
    )
    .unwrap();
}
