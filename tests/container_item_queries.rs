//! Retail 12.1.5 / Forever 1.60.1 ContainerDocumentation.lua
//! `PlayerHasHearthstone` (:430), `GetContainerItemEquipmentSetInfo` (:157),
//! `SetBagPortraitTexture` (:459) and ItemDocumentation.lua
//! `GetItemInventorySlotKey` (:673) over the bag, equipment and set models.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::{self, item_use::take_used};
use wow_ui_sim::c_api::container_purchase::{PurchaseComponent, PurchaseDetails, PurchaseRecord};
use wow_ui_sim::lua_api::WowLuaEnv;

const HEARTHSTONE: &str = r#"
    A_Admin.ClearBags()
    assert(C_Container.PlayerHasHearthstone() == nil)
    A_Admin.AddBagItem(2, 5, 6948, 1)
    assert(C_Container.PlayerHasHearthstone() == 6948)
    A_Admin.RemoveBagItem(2, 5)
    assert(C_Container.PlayerHasHearthstone() == nil)
"#;

const EQUIPMENT_SETS: &str = r#"
    A_Admin.ClearBags()
    local weapon = GetInventoryItemID("player", 16)
    A_Admin.AddBagItem(0, 1, weapon, 1)
    A_Admin.AddBagItem(0, 2, 6948, 1)
    local inSet, list = C_Container.GetContainerItemEquipmentSetInfo(0, 1)
    assert(inSet == false and list == "")
    C_EquipmentSet.CreateEquipmentSet("Raid")
    C_EquipmentSet.SaveEquipmentSet(C_EquipmentSet.GetEquipmentSetID("Raid"))
    C_EquipmentSet.CreateEquipmentSet("Arena")
    C_EquipmentSet.SaveEquipmentSet(C_EquipmentSet.GetEquipmentSetID("Arena"))
    inSet, list = C_Container.GetContainerItemEquipmentSetInfo(0, 1)
    assert(inSet == true and list == "Raid, Arena", list)
    inSet, list = C_Container.GetContainerItemEquipmentSetInfo(0, 2)
    assert(inSet == false and list == "")
"#;

const SLOT_KEYS: &str = r#"
    assert(C_Item.GetItemInventorySlotKey(Enum.InventoryType.IndexHeadType) == "INVTYPE_HEAD")
    assert(C_Item.GetItemInventorySlotKey(Enum.InventoryType.IndexTabardType) == "INVTYPE_TABARD")
    assert(not pcall(C_Item.GetItemInventorySlotKey, 99))
"#;

/// The original ContainerFrameMixin:UpdateMiscellaneousFrames
/// (Blizzard_UIPanels_Game/Mainline/ContainerFrame.lua:822-828) paints bag
/// portraits through `PortraitFrameMixin:SetPortraitToBag`.
const BAG_PORTRAITS: &str = r#"
    SetCVar("combinedBags", "0")
    local slot = C_Container.ContainerIDToInventoryID(1)
    for _, bagItem in ipairs({ 804, 805 }) do
        CloseAllBags()
        A_Admin.EquipItem(slot, bagItem)
        ToggleBag(1)
        local frame = ContainerFrameUtil_GetShownFrameForID(1)
        local icon = frame.PortraitContainer.portrait:GetTexture()
        assert(icon == C_Item.GetItemIconByID(bagItem), tostring(icon))
    end
"#;

#[cfg(feature = "client-retail")]
#[test]
fn container_frame_portrait_follows_the_equipped_bag() {
    let env = WowLuaEnv::new().expect("Lua environment");
    common::load_game_startup_inventory(&env);
    env.exec(BAG_PORTRAITS)
        .expect("bag portrait follows the equipped bag");
}

#[test]
fn player_hearthstone_follows_the_bag_contents() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(HEARTHSTONE).expect("hearthstone follows the bags");
}

#[test]
fn use_hearthstone_casts_only_from_carried_slots() {
    let env = WowLuaEnv::new().unwrap();
    let use_hearthstone = || {
        env.eval::<bool>("return C_Container.UseHearthstone()")
            .unwrap()
    };
    env.exec(
        "A_Admin.SetManualClock(100); A_Admin.ClearBags(); A_Admin.AddBagItem(-1, 1, 6948, 1)",
    )
    .unwrap();
    assert!(!use_hearthstone());
    assert_eq!(take_used(&env), None);
    env.exec("A_Admin.AddBagItem(2, 5, 6948, 1)").unwrap();
    assert!(use_hearthstone());
    assert_eq!(take_used(&env), Some((Some(2), 5)));
    env.exec("A_Admin.RemoveBagItem(2, 5); A_Admin.AddBagItem(0, 3, 6948, 1)")
        .unwrap();
    assert!(use_hearthstone());
    assert_eq!(take_used(&env), Some((Some(0), 3)));
    assert!(use_hearthstone());
    env.exec("A_Admin.AdvanceTime(11)").unwrap();
    wow_ui_sim::lua_api::cast_completion::tick_casting(&env);
    env.exec("assert(select(2, C_Container.GetItemCooldown(6948)) >= 1800)")
        .unwrap();
}

#[test]
fn original_refund_popup_displays_distinct_cost_components() {
    let env = WowLuaEnv::new().unwrap();
    common::load_game_startup_inventory(&env);
    supply_refund_prices(&env);
    env.exec(REFUND_POPUP).unwrap();
}

fn supply_refund_prices(env: &WowLuaEnv) {
    let mut sim = env.state().borrow_mut();
    sim.player.present = true;
    let input = &mut sim.purchase_inputs;
    input.inventory_count = 40;
    input.carried_count = 2;
    for (slot, money, count, currency, item_id) in [
        (35, 12345, 7, "Copper Coupon", 2840),
        (36, 67890, 3, "Silver Coupon", 159),
    ] {
        let id = slot as u64;
        input.inventory.insert(slot, id);
        input.records.insert(
            id,
            PurchaseRecord {
                money,
                item_quantities: [0, count, 0, 0, 0],
                currency_quantities: [0, 0, count + 1, 0, 0],
                ..Default::default()
            },
        );
        input.details.insert(id, refund_details(item_id, currency));
    }
}

fn refund_details(item_id: u32, currency: &str) -> PurchaseDetails {
    let mut details = PurchaseDetails::default();
    details.items[1] = Some(PurchaseComponent {
        icon_file_id: None,
        text: format!("item:{item_id}"),
    });
    details.currencies[2] = Some(PurchaseComponent {
        icon_file_id: Some(134400),
        text: currency.into(),
    });
    details
}

const REFUND_POPUP: &str = r#"
    local observed
    hooksecurefunc('StaticPopup_Show', function(dialog, text)
        if dialog == 'CONFIRM_REFUND_TOKEN_ITEM' then observed = text end
    end)
    A_Admin.ClearBags()
    local button = ContainerFrame1:AcquireNewItemButton()
    for slot, row in ipairs({{12345, 7, 'item:2840', 'Copper Coupon'}, {67890, 3, 'item:159', 'Silver Coupon'}}) do
        local money, count, hyperlink, name = unpack(row)
        A_Admin.AddBagItem(0, slot, 6948, 1)
        button:SetID(slot); button:SetBagID(0)
        observed = nil
        assert(ContainerFrame_GetExtendedPriceString(button, false))
        assert(observed:find(GetMoneyString(money), 1, true), observed)
        assert(observed:find(ITEM_QUANTITY_TEMPLATE:format(count, hyperlink), 1, true), observed)
        assert(observed:find(CURRENCY_QUANTITY_TEMPLATE:format(count + 1, name), 1, true), observed)
        assert(select('#', C_Container.GetContainerItemPurchaseItem(0, slot, 2, false)) == 0)
        assert(select('#', C_Container.GetContainerItemPurchaseCurrency(0, slot, 2, false)) == 0)
        StaticPopup_Hide('CONFIRM_REFUND_TOKEN_ITEM')
    end
"#;

#[test]
fn container_item_set_info_follows_the_saved_sets() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(EQUIPMENT_SETS)
        .expect("set info follows saved sets");
}

#[test]
fn item_inventory_slot_key_follows_the_inventory_type() {
    let env = WowLuaEnv::new().expect("Lua environment");
    env.exec(SLOT_KEYS)
        .expect("slot keys follow the inventory type");
}

#[test]
fn original_container_headers_show_equipped_bag_names_and_icons() {
    let env = WowLuaEnv::new().expect("Lua environment");
    common::load_game_startup_inventory(&env);
    env.exec(
        r#"
        SetCVar("combinedBags", "0")
        A_Admin.SetManualClock(100)
        A_Admin.ClearBags()
        A_Admin.AddBagItem(0, 2, 804, 1)
        C_Container.PickupContainerItem(0, 2)
        PutItemInBag(C_Container.ContainerIDToInventoryID(2))
        A_Admin.AdvanceTime(.1)
        for _, expected in ipairs({
            {1, 4500, "Traveler's Backpack", 133633},
            {2, 804, "Large Blue Sack", 133641},
        }) do
            local bag, item, name, icon = unpack(expected)
            CloseAllBags()
            ToggleBag(bag)
            local frame = ContainerFrameUtil_GetShownFrameForID(bag)
            assert(frame:IsVisible())
            assert(frame.TitleContainer.TitleText:GetText() == name)
            assert(frame.PortraitContainer.portrait:GetTexture() == icon)
            local slot = C_Container.ContainerIDToInventoryID(bag)
            assert(GetInventoryItemID("player", slot) == item)
            assert(GetInventoryItemTexture("player", slot) == icon)
        end
    "#,
    )
    .unwrap();
}
