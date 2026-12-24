//! `C_Item` reads the item table of the active client. See `docs/specs/client-item-tables.md`.

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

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

#[cfg(not(feature = "client-anniversary"))]
#[test]
fn an_item_that_is_not_equippable_has_the_class_of_its_item_row() {
    let env = WowLuaEnv::new().unwrap();
    let era = ACTIVE == ClientProfile::Era;
    let water_subclass = if era { 0 } else { 5 };
    let bar_subclass = if era { 0 } else { 7 };
    for (item, class, subclass) in [
        (159, 0, water_subclass), // Refreshing Spring Water, a consumable
        (2840, 7, bar_subclass),  // Copper Bar, a trade good
        (6948, 15, 0),            // Hearthstone
    ] {
        env.exec(&format!(
            r#"
            local _, _, _, equipLoc, _, class, subclass = C_Item.GetItemInfoInstant({item})
            assert(class == {class} and subclass == {subclass}, class .. "/" .. subclass)
            assert(equipLoc == "", equipLoc)
            local info = {{ C_Item.GetItemInfo({item}) }}
            assert(info[12] == {class} and info[13] == {subclass}, info[12] .. "/" .. info[13])
            assert(info[6] == C_Item.GetItemClassInfo({class}), info[6])
            assert(info[7] == C_Item.GetItemSubClassInfo({class}, {subclass}), info[7])
            "#
        ))
        .unwrap();
    }
}

#[cfg(not(feature = "client-anniversary"))]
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

/// Clean room answer 129: `GetItemInfoInstant` needs only the `Item` row. ID 17 has no
/// `ItemSparse` row in any of the six tables.
#[cfg(not(feature = "client-anniversary"))]
#[test]
fn an_item_row_without_a_sparse_row_has_only_instant_values() {
    let env = WowLuaEnv::new().unwrap();
    assert_eq!(value_count(&env, "C_Item.GetItemInfo(17)"), 0);
    assert_eq!(value_count(&env, "C_Item.GetItemInfoInstant(17)"), 7);
    assert!(instant(&env, "17").starts_with("17,"));
}

#[cfg(not(feature = "client-anniversary"))]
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

#[cfg(feature = "client-anniversary")]
#[test]
fn a_client_without_a_table_gives_placeholder_values() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local name, link = C_Item.GetItemInfo(424242)
        assert(name == "Unknown" and link:find("Hitem:424242", 1, true), link)
        "#,
    )
    .unwrap();
    assert_eq!(
        instant(&env, "424242"),
        "424242,Miscellaneous,Junk,,134400,15,0"
    );
    assert_eq!(value_count(&env, "C_Item.GetItemInfo(-5)"), 0);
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

#[test]
fn a_name_finds_equipment_and_collected_toys() {
    let env = WowLuaEnv::new().unwrap();
    let (collected, missing) = {
        let state = env.state();
        let mut sim = state.borrow_mut();
        sim.world.toys.truncate(2);
        let [first, second] = &mut sim.world.toys[..] else {
            panic!("the default collection has two toys");
        };
        (first.name, first.is_collected) = ("Test Drum".into(), true);
        (second.name, second.is_collected) = ("Test Kite".into(), false);
        let equipment = sim.player.equipped_items.values_mut().next();
        equipment.expect("the player has equipment").item_id = 25;
        (sim.world.toys[0].item_id, sim.world.toys[1].item_id)
    };
    assert_ne!(collected, missing);
    let ids: (u32, u32, u32) = env
        .eval(
            r#"
            return C_Item.GetItemIDForItemInfo("test drum"),
                C_Item.GetItemIDForItemInfo("Test Kite") or 0,
                C_Item.GetItemIDForItemInfo("Skinning Knife")
            "#,
        )
        .unwrap();
    assert_eq!(ids, (collected, 0, 7005));
    if ACTIVE != ClientProfile::Anniversary {
        let sword: u32 = env
            .eval("return C_Item.GetItemIDForItemInfo('Worn Shortsword')")
            .unwrap();
        assert_eq!(sword, 25);
    }
}
