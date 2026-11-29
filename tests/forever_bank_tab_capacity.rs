#![cfg(feature = "client-wowforever")]

use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;

#[test]
fn camelot_bank_pages_use_supplied_owned_bag_capacity() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        env.exec(PAGES).unwrap();
    });
}

const PAGES: &str = r#"
    local bank = Enum.BankType.Character
    A_Admin.SetBankViewableTypes({bank})
    A_Admin.SetShouldUsePlayerBagsInBank(true)
    local tab = Enum.BagIndex.CharacterBankTab_1
    local perPage = BankFrame.BankPanel:GetMaximumTotalSlotsPerPage()
    for _, slots in ipairs({perPage, perPage + 1}) do
        A_Admin.SetPurchasedBankTabData(bank, {{ID=tab,name='Materials',icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename',numSlots=slots}})
        BankFrame:RefreshPageTabs(1)
        local shown = 0
        for button in BankFrame.bankPageTabPool:EnumerateActive() do
            if button:IsShown() and button.bankType == bank then shown = shown + 1 end
        end
        assert(shown == math.ceil(slots / perPage), 'wrong number of visible bank-page tabs')
        assert(C_Container.GetContainerNumSlots(tab) == slots, 'owned bank bag capacity is missing')
    end
    A_Admin.SetPurchasedBankTabData(bank, {})
    assert(C_Container.GetContainerNumSlots(tab) == 0)
    A_Admin.SetPurchasedBankTabData(bank, {{ID=tab,name='Bank',icon=134400,depositFlags=0,tabCleanupConfirmation='Clean',tabNameEditBoxHeader='Rename'}})
    assert(C_Container.GetContainerNumSlots(tab) == 28, 'inferred classic base bank capacity')
"#;
