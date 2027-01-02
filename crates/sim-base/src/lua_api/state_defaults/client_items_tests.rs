use super::CLIENT_ITEMS;
use crate::client_profile::{ACTIVE, ClientProfile, DEFAULT_MAX_PLAYER_LEVEL};
use crate::items::get_item;

#[test]
fn each_default_item_has_a_row_on_the_active_client() {
    let items = CLIENT_ITEMS;
    let worn = items.armor.iter().chain(items.hands);
    let ids = (worn.map(|&(_, id)| id))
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
    for recipe in crate::lua_api::globals::profession_data::RECIPES.iter() {
        assert!(!recipe.reagents.is_empty(), "{}", recipe.name);
        let items = recipe.reagents.iter().map(|reagent| reagent.item_id);
        for item in items.chain([recipe.output_item_id]) {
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
    for &(slot, id) in CLIENT_ITEMS.armor.iter().chain(CLIENT_ITEMS.hands) {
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

/// The item tables have no proficiencies; `tests/class_outfits.rs` checks the spells that need a weapon.
#[test]
fn each_class_item_fits_its_slot() {
    use super::super::class_outfits::outfit;
    use crate::c_api::item_spell::cursor_slot_compatibility::equipment_slots;
    let mut sim = crate::lua_api::SimState::default();
    for (class, spec) in (1..=13).flat_map(|class| (1..=4).map(move |spec| (class, spec))) {
        let items = outfit(class, spec);
        sim.player.class_index = class;
        sim.player.active_spec_index = spec;
        // A Fury Warrior holds a two-hand weapon in each hand.
        sim.item_equip.offhand_two_hand_marker = (class, spec) == (1, 2);
        assert!(items.contains_key(&16), "class {class} has no weapon");
        for (slot, id) in items {
            let item = get_item(id).unwrap_or_else(|| panic!("item {id} on {ACTIVE:?}"));
            assert!(
                equipment_slots(&sim, id, [Some(spec), None]).any(|fitting| fitting == slot),
                "{} in slot {slot} of class {class}",
                item.name
            );
        }
    }
}
