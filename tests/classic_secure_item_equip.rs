//! The original secure `item` action of Wrath, Mists, Era and Anniversary requests
//! the equip of an equippable item. See `docs/specs/item-equip-by-name.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

#[cfg(not(feature = "client-wrath"))]
#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

use wow_ui_sim::lua_api::state::BagItem;

const SKINNING_KNIFE: u32 = 7005;

#[cfg(feature = "client-wrath")]
fn env() -> crate::common::LockedEnv {
    crate::common::action_bar_fixture::wrath_env()
}

#[cfg(not(feature = "client-wrath"))]
fn env() -> wow_ui_sim::lua_api::WowLuaEnv {
    selected_game_ui::load_selected_game_ui("", &["Blizzard_UIPanels_Game"])
}

fn knife() -> BagItem {
    BagItem {
        owned_identity: Some(91),
        item_id: SKINNING_KNIFE,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

#[test]
fn secure_item_action_requests_the_equip_of_a_carried_item() {
    let env = env();
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.player.equipped_items.clear();
        sim.bag_items.insert((0, 3), knife());
        sim.equippable_items.insert(SKINNING_KNIFE);
        sim.lua_errors.clear();
    }

    env.exec(
        r#"
        assert(not IsEquippedItem or not IsEquippedItem("Skinning Knife"))
        local button = CreateFrame("Button", nil, UIParent, "SecureActionButtonTemplate")
        button:SetAttribute("type", "item")
        button:SetAttribute("item", "Skinning Knife")
        SecureActionButton_OnClick(button, "LeftButton", false, false, true)
        "#,
    )
    .expect("original secure item action");

    let sim = env.state().borrow();
    let requests: Vec<_> = sim
        .item_equip
        .requests
        .iter()
        .map(|request| (request.item_id, request.destination))
        .collect();
    assert_eq!(requests, [(SKINNING_KNIFE, None)]);
    assert!(sim.lua_errors.is_empty(), "{:?}", sim.lua_errors);
}
