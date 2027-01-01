#[cfg(modern_retail_api)]
pub(super) use sim_items::c_api::forever_startup::bank_access::register;
pub(super) use sim_items::c_api::forever_startup::bank_access::register_admin;
#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
const BANK_SCENARIO: &str = r#"
    local char, account = Enum.BankType.Character, Enum.BankType.Account
    assert(not C_Bank.AreAnyBankTypesViewable())
    A_Admin.SetBankViewableTypes({account, char})
    local order = C_Bank.FetchViewableBankTypes()
    assert(order[1] == account and order[2] == char)
    A_Admin.SetMoney(1000)
    A_Admin.SetBankAccess(char, '{"lockedReason":2,"maxTabs":true,"money":0}')
    A_Admin.SetBankAccess(account, '{"money":200,"moneyTransfer":true,"autoDeposit":true,"disallowedItemIds":[221125],"offer":{"tabCost":500,"canAfford":true,"purchasePromptTitle":"Additional tab","purchasePromptBody":"Purchase a tab","purchasePromptConfirmation":"Buy"},"nextTab":{"ID":14,"name":"New tab","icon":456,"depositFlags":0,"tabCleanupConfirmation":"Clean","tabNameEditBoxHeader":"Rename"}}')
    assert(C_Bank.AreAnyBankTypesViewable() and C_Bank.CanViewBank(char) and C_Bank.CanViewBank(account))
    assert(not C_Bank.CanUseBank(char) and C_Bank.CanUseBank(account))
    assert(C_Bank.FetchBankLockedReason(char)==2 and C_Bank.FetchBankLockedReason(account)==nil)
    assert(C_Bank.HasMaxBankTabs(char) and not C_Bank.HasMaxBankTabs(account))
    assert(not C_Bank.DoesBankTypeSupportAutoDeposit(char) and C_Bank.DoesBankTypeSupportAutoDeposit(account))
    assert(not C_Bank.DoesBankTypeSupportMoneyTransfer(char) and C_Bank.DoesBankTypeSupportMoneyTransfer(account))
    assert(not C_Bank.CanDepositMoney(char) and C_Bank.CanDepositMoney(account))
    assert(not C_Bank.CanWithdrawMoney(char) and C_Bank.CanWithdrawMoney(account))
    C_Bank.DepositMoney(account,300)
    assert(GetMoney()==700 and C_Bank.FetchDepositedMoney(account)==500)
    C_Bank.DepositMoney(char,100)
    assert(GetMoney()==700 and C_Bank.FetchDepositedMoney(char)==0)
    C_Bank.WithdrawMoney(account,100)
    assert(GetMoney()==800 and C_Bank.FetchDepositedMoney(account)==400)
    C_Bank.WithdrawMoney(char,100)
    assert(GetMoney()==800)
"#;

#[cfg(all(test, any(feature = "client-retail", feature = "client-wowforever")))]
#[test]
fn bank_access_transfers_and_tab_catalog() {
    let env = crate::lua_api::WowLuaEnv::new().unwrap();
    env.exec(BANK_SCENARIO).unwrap();
    env.exec(r#"
        local char, account = Enum.BankType.Character, Enum.BankType.Account
        assert(not C_Bank.CanPurchaseBankTab(char) and C_Bank.CanPurchaseBankTab(account))
        assert(C_Bank.FetchNextPurchasableBankTabData(account).tabCost==500 and C_Bank.FetchNextPurchasableBankTabData(char)==nil)
        C_Bank.PurchaseBankTab(char)
        assert(GetMoney()==800)
        C_Bank.PurchaseBankTab(account)
        assert(GetMoney()==300 and C_Bank.FetchNumPurchasedBankTabs(account)==1)
        assert(C_Bank.FetchPurchasedBankTabIDs(account)[1]==14 and #C_Bank.FetchPurchasedBankTabIDs(char)==0)
        assert(C_Bank.FetchPurchasedBankTabData(account)[1].name=='New tab' and #C_Bank.FetchPurchasedBankTabData(char)==0)
        C_Bank.UpdateBankTabSettings(account,14,'Crafting','789',3)
        local tab=C_Bank.FetchPurchasedBankTabData(account)[1]
        assert(tab.name=='Crafting' and tab.icon==789 and tab.depositFlags==3)
        C_Bank.UpdateBankTabSettings(account,14,'Equipment',123,1)
        assert(C_Bank.FetchPurchasedBankTabData(account)[1].name=='Equipment')
        A_Admin.EquipItem(1,221125); A_Admin.EquipItem(3,221140)
        assert(not C_Bank.IsItemAllowedInBankType(account,{equipmentSlotIndex=1}))
        assert(C_Bank.IsItemAllowedInBankType(account,{equipmentSlotIndex=3}))
        C_Bank.CloseBankFrame()
        assert(not C_Bank.AreAnyBankTypesViewable() and not C_Bank.CanUseBank(account))
        A_Admin.SetBankViewableTypes({char})
        C_Bank.CloseBankFrame()
        assert(not C_Bank.CanViewBank(char))
    "#).unwrap();
}
