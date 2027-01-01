#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use wow_ui_sim::lua_api::WowLuaEnv;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_bank_bag_button_adds_one_to_native_slot() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        env.exec(BANK_INVENTORY_SLOTS).unwrap();
    });
}

#[cfg(feature = "client-wowforever")]
const BANK_INVENTORY_SLOTS: &str = r#"
    for _, bank in ipairs({{Enum.BankType.Character, 63}, {Enum.BankType.Account, 103}}) do
        for _, page in ipairs({1, 2}) do
            local kind, first = unpack(bank)
            assert(C_Bank.BankBagTypeAndIDToInvSlot(kind, page) == first + page - 1)
            local receiver = {bankType = kind, bagSlotID = page}
            assert(BankItemButtonBagMixin.BagInventorySlot(receiver) == first + page)
        end
    end
    assert(C_Bank.BankBagTypeAndIDToInvSlot(Enum.BankType.Character, 0) == 62)
    assert(C_Bank.BankBagTypeAndIDToInvSlot(Enum.BankType.Account, 11) == 113)
    assert(select('#', C_Bank.BankBagTypeAndIDToInvSlot(Enum.BankType.Guild, 1)) == 1)
    assert(C_Bank.BankBagTypeAndIDToInvSlot(Enum.BankType.Guild, 1) == nil)
"#;

#[cfg(feature = "client-wowforever")]
fn assert_bank_cooldown_refresh(bank: &str, item: u32, duration: u32) {
    crate::common::forever_game_env()
        .exec(&format!(
            "local bank, bag, item, duration = Enum.BankType.{bank}, Enum.BagIndex.{bank}BankTab_1, {item}, {duration}\n{}",
            include_str!("fixtures/forever_fix_52/bank_cooldown.lua")
        ))
        .unwrap();
}

#[cfg(feature = "client-wowforever")]
#[test]
fn character_bank_refreshes_live_item_cooldown() {
    assert_bank_cooldown_refresh("Character", 6948, 27);
}

#[cfg(feature = "client-wowforever")]
#[test]
fn account_bank_refreshes_live_item_cooldown() {
    assert_bank_cooldown_refresh("Account", 5512, 43);
}

#[test]
fn legacy_bank_sorts_target_distinct_bank_types() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(LEGACY_BANK_SORTS).unwrap();
}

const LEGACY_BANK_SORTS: &str = r#"
    A_Admin.SetManualClock(100)
    local character, account = Enum.BankType.Character, Enum.BankType.Account
    local characterBag, accountBag = Enum.BagIndex.CharacterBankTab_1, Enum.BagIndex.AccountBankTab_1
    A_Admin.SetBankViewableTypes({character, account})
    local function prepare(bank, bag, item, count)
        A_Admin.SetPurchasedBankTabData(bank, {{ID=bag,name='Bank',icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
        A_Admin.AddBagItem(bag, 8, item, count)
    end
    prepare(character, characterBag, 2840, 5)
    prepare(account, accountBag, 2835, 12)
    assert(select('#', C_Container.SortBankBags()) == 0)
    assert(C_Container.GetContainerItemID(characterBag, 8) == 2840)
    A_Admin.AdvanceTime(0.1)
    assert(C_Container.GetContainerItemInfo(characterBag, 1).stackCount == 5)
    assert(C_Container.GetContainerItemID(accountBag, 8) == 2835)
    assert(select('#', C_Container.SortAccountBankBags()) == 0)
    A_Admin.AdvanceTime(0.1)
    assert(C_Container.GetContainerItemInfo(accountBag, 1).stackCount == 12)
    assert(C_Container.GetContainerItemID(characterBag, 1) == 2840)
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_account_bank_confirmation_uses_refundability_and_deposits() {
    let env = crate::common::forever_game_env();
    env.exec(DEPOSIT_SETUP).unwrap();
    let mut sim = env.state().borrow_mut();
    for (slot, id, delta) in [(1, 101, -300), (2, 102, -7200)] {
        sim.bag_items.get_mut(&(0, slot)).unwrap().owned_identity = Some(id);
        sim.item_equip
            .inputs
            .entry(id)
            .or_default()
            .refund_timer_delta = Some(delta);
    }
    drop(sim);
    env.exec(DEPOSIT_CONFIRM).unwrap();
}

#[cfg(feature = "client-wowforever")]
const DEPOSIT_SETUP: &str = r#"
    local bank, bag = Enum.BankType.Account, Enum.BagIndex.AccountBankTab_1
    A_Admin.ClearBags()
    A_Admin.AddBagItem(0, 1, 2840, 7)
    A_Admin.AddBagItem(0, 2, 2835, 13)
    A_Admin.SetBankViewableTypes({bank})
    A_Admin.SetPurchasedBankTabData(bank, {{ID=bag,name='Materials',icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
    A_Admin.SetBankAccess(bank, '{"autoDeposit":true}')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Banker)
    BankFrame.BankPanel:SetBankType(bank)
    assert(BankFrame:GetActiveBankType() == bank, 'original account bank is not selected')
    assert(bag == 15 and C_Container.GetContainerNumSlots(bag) > 0, 'Forever account-tab enum no longer addresses its purchased bag')
"#;

#[cfg(feature = "client-wowforever")]
const DEPOSIT_CONFIRM: &str = r#"
    local bag = Enum.BagIndex.AccountBankTab_1
    local deposit = StaticPopupDialogs.ACCOUNT_BANK_DEPOSIT_ALL_NO_REFUND_CONFIRM.OnAccept
    assert(BankUtil_IsAccountBankDepositRefundable(ItemLocation:CreateFromBagAndSlot(0, 1)), 'original warning missed live refund')
    assert(not BankUtil_IsAccountBankDepositRefundable(ItemLocation:CreateFromBagAndSlot(0, 2)), 'original warning accepted expired refund')
    SetCVar('bankAutoDepositReagents', '0')
    deposit()
    assert(C_Container.GetContainerItemID(0, 1) == 2840 and C_Container.GetContainerItemID(0, 2) == 2835)
    SetCVar('bankAutoDepositReagents', '1')
    deposit()
    assert(C_Container.GetContainerItemID(0, 1) == nil and C_Container.GetContainerItemID(0, 2) == nil, 'confirmation did not move both stacks')
    assert(C_Container.GetContainerItemInfo(bag, 1).stackCount == 7)
    assert(C_Container.GetContainerItemInfo(bag, 2).stackCount == 13)
    assert(not C_Item.CanBeRefunded(ItemLocation:CreateFromBagAndSlot(bag, 1)))
"#;

#[cfg(feature = "client-wowforever")]
#[test]
fn original_bank_interaction_consumes_supplied_tab_data() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_UIPanels_Game"));
        env.exec(
            r#"
            local bankType = Enum.BankType.Character
            A_Admin.SetBankViewableTypes({ bankType })
            A_Admin.SetShouldUsePlayerBagsInBank(true)
            A_Admin.SetPurchasedBankTabData(bankType, {
                {
                    ID = Enum.BagIndex.CharacterBankTab_1,
                    name = "First host tab",
                    icon = 123,
                    depositFlags = 0,
                    tabCleanupConfirmation = "Confirm first cleanup",
                    tabNameEditBoxHeader = "Rename first tab",
                },
                {
                    ID = Enum.BagIndex.CharacterBankTab_2,
                    name = "Second host tab",
                    icon = 456,
                    depositFlags = 1,
                    tabCleanupConfirmation = "Confirm second cleanup",
                    tabNameEditBoxHeader = "Rename second tab",
                },
            })
            assert(not pcall(A_Admin.SetBankViewableTypes, { 999 }))
            assert(not pcall(A_Admin.SetPurchasedBankTabData, 999, {}))
            A_Admin.FireEvent(
                "PLAYER_INTERACTION_MANAGER_FRAME_SHOW",
                Enum.PlayerInteractionType.Banker
            )
            assert(BankFrame:IsShown(), "the original banker interaction opens BankFrame")
            local tabs = BankFrame.BankPanel.purchasedBankTabData
            assert(#tabs == 2)
            assert(tabs[1].name == "First host tab" and tabs[1].bankType == bankType)
            assert(tabs[2].name == "Second host tab" and tabs[2].bankType == bankType)
            assert(tabs[2].icon == 456 and tabs[2].depositFlags == 1)
            "#,
        )
        .expect("selected bank interaction should consume supplied C_Bank state");
    });
}

#[test]
fn bank_interaction_uses_supplied_tab_catalog_and_closes() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == "Blizzard_UIPanels_Game"));
        env.exec(r#"
            local bank = Enum.BankType.Character
            A_Admin.SetBankViewableTypes({bank})
            A_Admin.SetPurchasedBankTabData(bank, {
                {ID=Enum.BagIndex.CharacterBankTab_1,name='Materials',icon=123,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'},
                {ID=Enum.BagIndex.CharacterBankTab_2,name='Equipment',icon=456,depositFlags=1,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'},
            })
            A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Banker)
            assert(BankFrame:IsShown())
            local tabs=BankFrame.BankPanel.purchasedBankTabData
            assert(#tabs==2 and tabs[1].name=='Materials' and tabs[2].name=='Equipment')
            C_Bank.CloseBankFrame()
            assert(not C_Bank.CanViewBank(bank))
        "#).unwrap();
    });
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn mainline_bank_purchased_tabs_show_all_item_slots() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        env.exec(r#"
            local bank = Enum.BankType.Character
            for _, tabID in ipairs({Enum.BagIndex.CharacterBankTab_1, Enum.BagIndex.CharacterBankTab_2}) do
                A_Admin.SetBankViewableTypes({bank})
                A_Admin.SetPurchasedBankTabData(bank, {{ID=tabID,name='Materials',icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
                A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW',Enum.PlayerInteractionType.Banker)
                A_Admin.FireEvent('BANK_TABS_CHANGED',bank)
                assert(BankFrame:IsShown())
                local panel = BankFrame.BankPanel
                local slots = {}
                for button in panel:EnumerateValidItems() do
                    assert(button:IsVisible() and button:GetBankTabID()==tabID, 'visible item belongs to selected bank tab')
                    slots[button:GetContainerSlotID()] = true
                end
                for i=1,98 do assert(slots[i], 'missing visible bank slot '..i) end
                assert(not slots[99])
                local other = tabID == Enum.BagIndex.CharacterBankTab_1 and Enum.BagIndex.CharacterBankTab_2 or Enum.BagIndex.CharacterBankTab_1
                assert(C_Container.GetContainerNumSlots(other)==0)
                C_Bank.CloseBankFrame()
            end
        "#).unwrap();
    });
}

#[cfg(feature = "client-wowforever")]
#[test]
fn forever_bank_displays_supplied_bag_capacity() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        crate::common::panel_fixtures::clear_recorded_lua_errors(env);
        env.exec(BANK_CAPACITY_SCENARIO).unwrap();
        assert!(
            env.state().borrow().lua_errors.is_empty(),
            "{:?}",
            env.state().borrow().lua_errors
        );
    });
}

#[cfg(feature = "client-wowforever")]
const BANK_CAPACITY_SCENARIO: &str = r#"
    local bank = Enum.BankType.Character
    A_Admin.SetBankViewableTypes({bank})
    A_Admin.SetPurchasedBankTabData(bank, {{ID=Enum.BagIndex.CharacterBankTab_1,name='Materials',icon=123,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
    A_Admin.SetBankAccess(bank, '{"maximumTabs":3}')
    A_Admin.FireEvent('PLAYER_INTERACTION_MANAGER_FRAME_SHOW', Enum.PlayerInteractionType.Banker)
    assert(BankFrame:IsShown())
    local tabID = Enum.BagIndex.CharacterBankTab_1
    local slots = {}
    for button in BankFrame.BankPanel:EnumerateValidItems() do
        assert(button:IsVisible() and button:GetBankTabID() == tabID)
        slots[button:GetContainerSlotID()] = true
    end
    assert(C_Bank.ShouldUsePlayerBagsInBank())
    for index = 1, 24 do assert(slots[index], "missing visible bank slot "..index) end
    assert(not slots[25])
    assert(C_Container.GetContainerNumSlots(Enum.BagIndex.CharacterBankTab_2) == 0)
    for _, capacity in ipairs({3, 5}) do
        A_Admin.SetBankAccess(bank, ('{"maximumTabs":%d}'):format(capacity))
        BankFrame:RefreshBagButtons()
        local visible = 0
        for button in BankFrame.itemButtonBagPool:EnumerateActive() do
            assert(button:IsShown())
            assert(button.DisabledOverlay:IsShown())
            visible = visible + 1
        end
        assert(visible == capacity - 1)
    end
"#;
