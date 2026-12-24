//! The Accept buttons of the original bind-on-use, use and no-refund popups of
//! Mists, Era and Anniversary confirm the pending item use.
#![cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]

use crate::classic_bags_bank::classic_env;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::c_api::container_actions::ContainerUseRequest;
use wow_ui_sim::c_api::item_spell::item_equip::{OwnedItemEquipInputs, UsePromptInputs};
use wow_ui_sim::lua_api::state::BagItem;

const HEARTHSTONE: u32 = 6948;

#[test]
fn accept_on_the_bind_popup_uses_the_pending_item() {
    let env = classic_env();
    {
        let mut sim = env.state().borrow_mut();
        let item = BagItem {
            owned_identity: Some(61),
            item_id: HEARTHSTONE,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        };
        sim.bag_items.insert((0, 2), item);
        sim.container_actions.usable_items.insert(HEARTHSTONE);
        sim.pending_item_use = Some(61);
    }

    env.exec(
        r#"
        local popup = assert(StaticPopup_Show("USE_BIND"), "popup")
        _G[popup:GetName().."Button1"]:Click()
        assert(not popup:IsShown(), "the popup closes")
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    let sim = env.state().borrow();
    assert_eq!(
        sim.container_actions.use_requests,
        [ContainerUseRequest {
            bag: 0,
            slot: 2,
            item_id: HEARTHSTONE
        }]
    );
    assert_eq!(sim.pending_item_use, None);
}

/// The use call saves the pending item, its event shows the popup, and Accept
/// submits the use.
#[test]
fn accept_on_the_no_refund_popup_uses_the_item() {
    let env = classic_env();
    {
        let mut sim = env.state().borrow_mut();
        let item = BagItem {
            owned_identity: Some(62),
            item_id: HEARTHSTONE,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        };
        // The use takes the first copy, so this one replaces the default Hearthstone.
        sim.bag_items.insert((0, 1), item);
        sim.container_actions.usable_items.insert(HEARTHSTONE);
        let inputs = OwnedItemEquipInputs {
            use_prompts: UsePromptInputs {
                no_refund: true,
                ..Default::default()
            },
            ..Default::default()
        };
        sim.item_equip.inputs.insert(62, inputs);
    }

    env.exec(
        r#"
        C_Item.UseItemByName(6948)
        local popup = assert(StaticPopup_FindVisible("USE_NO_REFUND_CONFIRM"), "popup")
        _G[popup:GetName().."Button1"]:Click()
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    let sim = env.state().borrow();
    assert_eq!(
        sim.container_actions.use_requests,
        [ContainerUseRequest {
            bag: 0,
            slot: 1,
            item_id: HEARTHSTONE
        }]
    );
    assert_eq!(sim.pending_item_use, None);
}

#[test]
fn accept_on_the_before_use_popup_uses_the_item() {
    let env = classic_env();
    {
        let mut sim = env.state().borrow_mut();
        let item = BagItem {
            owned_identity: Some(63),
            item_id: HEARTHSTONE,
            stack_count: 1,
            hyperlink: None,
            durability: None,
            applied_transmog: None,
        };
        // The seeded Hearthstone in slot 1 would be used first.
        sim.bag_items.clear();
        sim.bag_items.insert((0, 2), item);
        sim.container_actions.usable_items.insert(HEARTHSTONE);
        let inputs = OwnedItemEquipInputs {
            use_prompts: UsePromptInputs {
                before_use: true,
                ..Default::default()
            },
            ..Default::default()
        };
        sim.item_equip.inputs.insert(63, inputs);
    }

    env.exec(
        r#"
        assert(C_Item.ConvertItemToBindToAccount == nil, "no account conversion here")
        C_Item.UseItemByName(6948)
        local popup = assert(StaticPopup_FindVisible("CONFIM_BEFORE_USE"), "popup")
        _G[popup:GetName().."Button1"]:Click()
        "#,
    )
    .unwrap_or_else(|error| panic!("{error}"));

    assert_eq!(recorded_lua_errors(&env), Vec::<String>::new());
    let sim = env.state().borrow();
    assert_eq!(
        sim.container_actions.use_requests,
        [ContainerUseRequest {
            bag: 0,
            slot: 2,
            item_id: HEARTHSTONE
        }]
    );
    assert_eq!(sim.pending_item_use, None);
}
