use super::CLIENT_ITEMS;
use crate::client_profile::{ACTIVE, ClientProfile, DEFAULT_MAX_PLAYER_LEVEL};
use crate::items::get_item;

#[test]
fn each_default_item_has_a_row_on_the_active_client() {
    let items = CLIENT_ITEMS;
    let ids = (items.worn.iter().map(|&(_, id)| id))
        .chain(items.carried_bags)
        .chain(items.toys.iter().map(|&(id, _)| id))
        .chain(items.heirlooms.iter().map(|seed| seed.item_id))
        .chain(items.auctions.map(|(id, _)| id))
        .chain([items.mail_gift.1])
        .chain([6948, 159, 4540, 7005]); // The default backpack.
    for id in ids {
        assert!(get_item(id).is_some(), "item {id} has no row on {ACTIVE:?}");
    }
}

#[test]
fn each_recipe_item_has_a_row_on_the_active_client() {
    let retail = matches!(ACTIVE, ClientProfile::Retail | ClientProfile::Ptr);
    for recipe in crate::lua_api::globals::profession_data::BLACKSMITHING_RECIPES.iter() {
        let output = recipe.output_item_id;
        // Three modeled Retail recipes have no output item.
        let without_output = retail && [100006, 100009, 100010].contains(&recipe.recipe_id);
        assert_eq!(output == 0, without_output, "{}", recipe.name);
        assert!(!recipe.reagents.is_empty(), "{}", recipe.name);
        let items = recipe.reagents.iter().map(|reagent| reagent.item_id);
        for item in items.chain((!without_output).then_some(output)) {
            assert!(get_item(item).is_some(), "{}: item {item}", recipe.name);
        }
    }
}

#[test]
fn the_default_character_can_wear_its_items() {
    let level_cap = match ACTIVE {
        ClientProfile::Era | ClientProfile::Anniversary => 60,
        ClientProfile::WowForever => 20, // The level of the shipped scenario.
        _ => DEFAULT_MAX_PLAYER_LEVEL,
    };
    for &(slot, id) in CLIENT_ITEMS.worn {
        let item = get_item(id).unwrap();
        let types: &[u8] = match slot {
            5 => &[5, 20],
            11 | 12 => &[11],
            13 | 14 => &[12],
            15 => &[16],
            16 => &[13, 17, 21],
            17 => &[14],
            _ => &[slot as u8],
        };
        assert!(
            types.contains(&item.inventory_type),
            "{} in slot {slot}",
            item.name
        );
        let level = i32::from(item.required_level);
        assert!(level <= level_cap, "{}: level {level}", item.name);
    }
}
