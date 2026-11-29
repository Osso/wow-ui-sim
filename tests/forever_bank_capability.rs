#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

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

#[cfg(feature = "client-retail")]
#[test]
fn retail_bank_purchased_tabs_show_all_item_slots() {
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
        assert!(env.state().borrow().lua_errors.is_empty(), "{:?}", env.state().borrow().lua_errors);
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
    for index = 1, 98 do assert(slots[index], "missing visible fixed bank slot "..index) end
    assert(not slots[99])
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
