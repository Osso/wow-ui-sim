//! The Accept buttons of the original item popups of Mists, Era, Anniversary and Wrath
//! confirm the pending item use or the pending enchantment.
#![cfg(any(classic_client_api, feature = "client-wrath"))]

use crate::classic_bags_bank::classic_env;
use crate::common::item_use::take_used;
use crate::common::panel_fixtures::recorded_lua_errors;
use wow_ui_sim::c_api::item_spell::item_confirmations::ConfirmationKind;
use wow_ui_sim::c_api::item_spell::item_equip::{OwnedItemEquipInputs, UsePromptInputs};
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

const HEARTHSTONE: u32 = 6948;
const IDENTITY: u64 = 61;

/// The only item of the bags is a Hearthstone in slot 2 that asks `prompts` before its use.
fn env_with_item(prompts: UsePromptInputs) -> WowLuaEnv {
    let env = classic_env();
    let mut sim = env.state().borrow_mut();
    let item = BagItem {
        owned_identity: Some(IDENTITY),
        item_id: HEARTHSTONE,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    };
    sim.bag_items.clear();
    sim.bag_items.insert((0, 2), item);
    let inputs = OwnedItemEquipInputs {
        use_prompts: prompts,
        ..Default::default()
    };
    sim.item_equip.inputs.insert(IDENTITY, inputs);
    drop(sim);
    env
}

fn accept(env: &WowLuaEnv, popup: &str) {
    env.exec(&format!(
        r#"
        local popup = assert(StaticPopup_FindVisible("{popup}"), "{popup} is not shown")
        _G[popup:GetName().."Button1"]:Click()
        assert(not popup:IsShown(), "the popup closes")
        "#
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(recorded_lua_errors(env), Vec::<String>::new());
}

fn assert_accept_uses_the_item(prompts: UsePromptInputs, popup: &str) {
    let env = env_with_item(prompts);
    env.exec("(C_Container and C_Container.UseContainerItem or UseContainerItem)(0, 2)")
        .unwrap_or_else(|error| panic!("{error}"));
    assert_eq!(take_used(&env), None, "{popup} comes before the use");
    accept(&env, popup);
    assert_eq!(take_used(&env), Some((Some(0), 2)), "{popup}");
    assert_eq!(env.state().borrow().pending_item_use, None);
}

#[test]
fn accept_on_the_bind_popup_uses_the_item() {
    let prompts = UsePromptInputs {
        bind: true,
        ..Default::default()
    };
    assert_accept_uses_the_item(prompts, "USE_BIND");
}

#[test]
fn accept_on_the_end_of_trade_time_popup_uses_the_item() {
    let prompts = UsePromptInputs {
        end_bound_tradeable: true,
        ..Default::default()
    };
    assert_accept_uses_the_item(prompts, "END_BOUND_TRADEABLE");
}

/// Wrath has no frame for this event.
#[cfg(classic_client_api)]
#[test]
fn accept_on_the_no_refund_popup_uses_the_item() {
    let prompts = UsePromptInputs {
        no_refund: true,
        ..Default::default()
    };
    assert_accept_uses_the_item(prompts, "USE_NO_REFUND_CONFIRM");
}

/// Wrath has no frame for this event.
#[cfg(classic_client_api)]
#[test]
fn accept_on_the_before_use_popup_uses_the_item() {
    let prompts = UsePromptInputs {
        before_use: true,
        ..Default::default()
    };
    assert_accept_uses_the_item(prompts, "CONFIM_BEFORE_USE");
}

/// Accept sends the pending request once. The event of the server has the name of its popup.
fn assert_accept_submits(kind: ConfirmationKind, function: &str, popup: &str, target: &str) {
    let env = env_with_item(UsePromptInputs::default());
    env.exec(&format!(
        r#"
        A_Admin.SetPendingItemConfirmation("{function}", {target}, 7418)
        A_Admin.FireEvent("{popup}", "Minor Health", "Minor Stamina")
        "#
    ))
    .unwrap_or_else(|error| panic!("{error}"));
    accept(&env, popup);
    let sim = env.state().borrow();
    assert!(sim.item_confirmations.pending.is_none());
    let submitted: Vec<_> = sim
        .item_confirmations
        .submitted
        .iter()
        .map(|r| r.kind)
        .collect();
    assert_eq!(submitted, [kind]);
}

#[test]
fn accept_on_the_enchant_popups_submits_the_enchantment() {
    use ConfirmationKind::*;
    let bag_item = "{bagID = 0, slotIndex = 2}";
    assert_accept_submits(BindEnchant, "BindEnchant", "BIND_ENCHANT", bag_item);
    assert_accept_submits(
        ReplaceEnchant,
        "ReplaceEnchant",
        "REPLACE_ENCHANT",
        bag_item,
    );
    assert_accept_submits(
        ReplaceTradeEnchant,
        "ReplaceTradeEnchant",
        "TRADE_REPLACE_ENCHANT",
        "\"trade-item\"",
    );
}

/// Wrath has no frame for this event.
#[cfg(classic_client_api)]
#[test]
fn accept_on_the_action_popup_submits_the_binding() {
    assert_accept_submits(
        ConfirmationKind::BindAction,
        "ActionBindsItem",
        "ACTION_WILL_BIND_ITEM",
        "{bagID = 0, slotIndex = 2}",
    );
}
