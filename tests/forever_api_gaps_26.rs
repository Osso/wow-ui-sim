#![cfg(feature = "client-wowforever")]

use crate::common::forever_game_env;
use wow_ui_sim::c_api::item_spell::item_equip::OwnedItemEquipInputs;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{BagItem, LootSlot};

fn item(id: u32, identity: u64) -> BagItem {
    BagItem {
        owned_identity: Some(identity),
        item_id: id,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

fn open_equip_confirmation(env: &WowLuaEnv, id: u32, identity: u64, conversion: bool) {
    let mut sim = env.state().borrow_mut();
    sim.bag_items.clear();
    sim.bag_items.insert((0, 1), item(id, identity));
    sim.item_equip.inputs.insert(
        identity,
        OwnedItemEquipInputs {
            account_conversion: conversion,
            refund_timer_delta: (!conversion).then_some(0),
            ..Default::default()
        },
    );
    drop(sim);
    env.exec(&format!("C_Item.EquipItemByName({id}); assert(CursorHasItem())"))
        .unwrap();
}

const ACCEPT_EQUIP: &str = r#"
    local dialog = assert(StaticPopup_FindVisible('EQUIP_BIND_REFUNDABLE'))
    dialog:GetButton1():Click()
    assert(not dialog:IsShown() and not CursorHasItem())
    assert(C_Container.GetContainerItemInfo(0, 1).isLocked)
"#;

#[test]
fn refundable_popup_accept_submits_the_selected_instance() {
    let env = forever_game_env();
    for (id, identity) in [(7005, 41), (5956, 42)] {
        open_equip_confirmation(&env, id, identity, false);
        env.exec(ACCEPT_EQUIP).unwrap();
        let sim = env.state().borrow();
        let request = sim.item_equip.requests.last().expect("no equip request");
        assert_eq!((request.item_id, request.identity), (id, identity));
    }
}

const CANCEL_EQUIP: &str = r#"
    local dialog = assert(StaticPopup_FindVisible('EQUIP_BIND_REFUNDABLE'))
    assert(C_Container.GetContainerItemInfo(0, 1).isLocked)
    dialog:GetButton2():Click()
    assert(not dialog:IsShown() and not CursorHasItem())
    assert(not C_Container.GetContainerItemInfo(0, 1).isLocked)
"#;

#[test]
fn refundable_popup_cancel_releases_the_selected_instance() {
    let env = forever_game_env();
    for (id, identity) in [(7005, 51), (5956, 52)] {
        open_equip_confirmation(&env, id, identity, false);
        env.exec(CANCEL_EQUIP).unwrap();
        let sim = env.state().borrow();
        assert!(sim.item_equip.requests.is_empty());
        assert_eq!(sim.bag_items[&(0, 1)].owned_identity, Some(identity));
    }
}

const ACCEPT_CONVERSION: &str = r#"
    local dialog = assert(StaticPopup_FindVisible('CONVERT_TO_BIND_TO_ACCOUNT_CONFIRM'))
    dialog:GetButton1():Click()
    assert(not dialog:IsShown() and not CursorHasItem())
    assert(C_Container.GetContainerItemInfo(0, 1).isLocked)
"#;

#[test]
fn account_conversion_popup_accept_keeps_only_the_request_lock() {
    let env = forever_game_env();
    for (id, identity) in [(7005, 61), (5956, 62)] {
        open_equip_confirmation(&env, id, identity, true);
        env.exec(ACCEPT_CONVERSION).unwrap();
        let sim = env.state().borrow();
        assert_eq!(sim.item_equip.conversion_requests.last(), Some(&identity));
        assert_eq!(sim.bag_items[&(0, 1)].owned_identity, Some(identity));
        assert!(sim.item_equip.requests.is_empty());
    }
}

const CANCEL_CONVERSION: &str = r#"
    local dialog = assert(StaticPopup_FindVisible('CONVERT_TO_BIND_TO_ACCOUNT_CONFIRM'))
    assert(C_Container.GetContainerItemInfo(0, 1).isLocked)
    dialog:GetButton2():Click()
    assert(not dialog:IsShown() and not CursorHasItem())
    assert(not C_Container.GetContainerItemInfo(0, 1).isLocked)
"#;

#[test]
fn account_conversion_popup_cancel_leaves_the_selected_item_usable() {
    let env = forever_game_env();
    for (id, identity) in [(7005, 71), (5956, 72)] {
        open_equip_confirmation(&env, id, identity, true);
        env.exec(CANCEL_CONVERSION).unwrap();
        let sim = env.state().borrow();
        assert_eq!(sim.bag_items[&(0, 1)].owned_identity, Some(identity));
        assert!(sim.item_equip.conversion_requests.is_empty());
    }
}

const RADIAL_SIT: &str = r#"
    local radial = CreateFrame('Frame')
    local menu = CreateFrame('Frame', nil, radial, 'GamepadRadialContextMenu')
    menu:Init(radial)
    menu:OnButton(GAMEPAD_DPAD_BOTTOM, true)
    menu:OnButton(GAMEPAD_DPAD_BOTTOM, false)
"#;

#[test]
fn radial_stance_action_toggles_from_both_ground_states() {
    let env = forever_game_env();
    for sitting in [false, true] {
        env.state().borrow_mut().player.movement.sitting = sitting;
        env.exec(RADIAL_SIT).unwrap();
        let sim = env.state().borrow();
        assert_eq!(sim.player.movement.sitting, !sitting);
        assert!(!sim.player.movement.descending);
    }
}

const MOUNT_EQUIPMENT_SETUP: &str = r#"
    A_Admin.SetPlayerLevel(60)
    ToggleCollectionsJournal(1)
"#;
const CONFIRM_MOUNT_EQUIPMENT: &str = r#"
    local location = ItemLocation:CreateFromBagAndSlot(0, 1)
    MountJournal_SetPendingApply(MountJournal, Item:CreateFromItemLocation(location))
    MountJournal_OnDialogApplyEquipmentChoice(MountJournal, true)
    assert(MountJournal_HasPendingMountEquipment(MountJournal))
"#;

#[test]
fn mount_slot_confirmation_waits_for_each_supplied_outcome() {
    let env = forever_game_env();
    env.exec(MOUNT_EQUIPMENT_SETUP).unwrap();
    for (id, success) in [(168416, false), (168417, true)] {
        env.state().borrow_mut().bag_items.insert((0, 1), item(id, u64::from(id)));
        env.exec(CONFIRM_MOUNT_EQUIPMENT).unwrap();
        env.exec(&format!("A_Admin.CompleteMountEquipment({success})")).unwrap();
        env.exec("assert(not MountJournal_HasPendingMountEquipment(MountJournal))").unwrap();
        assert_eq!(env.state().borrow().bag_items.contains_key(&(0, 1)), !success);
        let applied: Option<i64> = env.eval("return MountJournal.currentItem and MountJournal.currentItem:GetItemID()").unwrap();
        assert_eq!(applied, success.then_some(i64::from(id)));
    }
}

const REFUND_POPUP: &str = r#"
    MerchantFrame.refundBag, MerchantFrame.refundSlot, MerchantFrame.refundItemEquipped = 1, REFUND_SLOT, false
    StackSplitFrame:Show()
    StaticPopupDialogs.CONFIRM_REFUND_TOKEN_ITEM.OnAccept(nil, nil)
    assert(not StackSplitFrame:IsShown())
"#;

#[test]
fn merchant_refund_confirmation_credits_only_the_selected_purchase() {
    use wow_ui_sim::c_api::container_purchase::PurchaseRecord;
    let env = forever_game_env();
    env.exec("A_Admin.OpenMerchant()").unwrap();
    for (slot, id, price) in [(1, 7005, 273), (2, 5956, 618)] {
        let identity = u64::from(id);
        let mut sim = env.state().borrow_mut();
        sim.bag_items.insert((1, slot), item(id, identity));
        sim.purchase_inputs.containers.insert((0, slot - 1), identity);
        sim.purchase_inputs.container_counts.insert(0, 2);
        sim.purchase_inputs.records.insert(identity, PurchaseRecord { money: price, ..Default::default() });
    }
    for (slot, price) in [(2, 618), (1, 273)] {
        let before: i64 = env.eval("return GetMoney()").unwrap();
        env.exec(&format!("REFUND_SLOT = {slot}")).unwrap();
        env.exec(REFUND_POPUP).unwrap();
        let after: i64 = env.eval("return GetMoney()").unwrap();
        assert_eq!(after, before + i64::try_from(price).unwrap());
        assert!(!env.state().borrow().bag_items.contains_key(&(1, slot)));
    }
}

const INTERACT_TAP: &str = r#"
    local bar = GamepadMainActionBarFrame
    local button = bar:GetActionBars().topBar.Right.ActionButton1
    local click = button:GetScript('OnClick')
    click(button, 'LeftButton', true)
    click(button, 'LeftButton', false)
"#;

#[test]
fn gamepad_loot_tap_distinguishes_manual_and_automatic_claim() {
    let env = forever_game_env();
    env.exec("A_Admin.SetTarget('Loot source', 20, 1, true)").unwrap();
    for (automatic, id) in [(false, 117), (true, 159)] {
        env.exec(&format!("GamepadMainActionBarFrame.autoLootOnTap = {automatic}")).unwrap();
        let mut sim = env.state().borrow_mut();
        sim.loot_frame_open = true;
        sim.loot_slots = vec![LootSlot::Item(item(id, u64::from(id)))];
        let target = sim.current_target.as_mut().unwrap();
        target.interaction.has_loot = true;
        target.interaction.in_range = true;
        drop(sim);
        env.exec(INTERACT_TAP).unwrap();
        let sim = env.state().borrow();
        assert_eq!(sim.loot_frame_open, !automatic);
        assert_eq!(sim.bag_items.values().any(|row| row.item_id == id), automatic);
    }
}

const DUNGEON_SCORE_LINK: &str = r#"
    HideUIPanel(ItemRefTooltip)
    ItemRefTooltip:ClearLines()
    ItemRefTooltip:ClearHandlerInfo()
    local link = ('dungeonScore:%d:Player-1-00000012:Fixture:1:600:60:2:0:0'):format(PROBE_SCORE)
    SetItemRef(link, '|H' .. link .. '|h[Dungeon Score]|h', 'LeftButton')
    assert(ItemRefTooltip:IsVisible())
    local text = ''
    for i = 1, ItemRefTooltip:NumLines() do
        local line = _G['ItemRefTooltipTextLeft' .. i]
        text = text .. (line and line:GetText() or '') .. '\n'
    end
    assert(text:find(EXPECTED_RATING, 1, true), text)
"#;

#[test]
fn dungeon_score_chat_tooltip_uses_each_supplied_color_band() {
    let env = forever_game_env();
    env.state().borrow_mut().dungeon_score_color_bands =
        [(900, [40, 150, 210]), (1800, [180, 90, 220])].into();
    for (score, markup) in [(1050, "|cff2896d21050|r"), (1950, "|cffb45adc1950|r")] {
        env.exec(&format!("PROBE_SCORE = {score}; EXPECTED_RATING = {markup:?}")).unwrap();
        env.exec(DUNGEON_SCORE_LINK).unwrap();
    }
}

const PING_MACRO: &str = r##"
    local button = assert(ActionButton1)
    local slot = button.action
    local spellName = assert(C_Spell.GetSpellName(853))
    local cast = '/cast ' .. spellName
    local macro = CreateMacro('PingProbe', 'INV_Misc_QuestionMark', cast)
    A_Admin.SetMacroActionSlot(slot, macro)
    assert(not button:GetIsPingable())
    assert(button:GetTargetInfo().spellID == nil)
    EditMacro(macro, nil, nil, '#showtooltip\n' .. cast)
    assert(button:GetIsPingable())
    assert(button:GetTargetInfo().spellID == 853)
"##;

#[test]
fn action_button_ping_requires_the_macro_tooltip_directive() {
    let env = forever_game_env();
    env.exec(PING_MACRO).unwrap();
}
