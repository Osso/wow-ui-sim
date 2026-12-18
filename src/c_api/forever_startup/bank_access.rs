//! INFERRED bank session, balance and tab operations shared by the two modern profiles.
use super::{BankTabData, PurchasableBankTab, StartupInputs, read_bank_type};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::c_api::{helpers::set_table_array, item_location::read_numeric_item_slot};
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::globals::state_backed_queries::dispatch_event_now;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::borrow_state;
use crate::lua_api::methods::borrow_state_mut;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::methods::create_table;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_api::state::SimState;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use crate::lua_bridge::table_set_rust_fn_static;
use crate::lua_bridge::{FromStack, TableBuilder, stack_val};
use rilua::LuaResult;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
use rilua::Val;
use rilua::runtime_error;
use rilua::vm::state::LuaState;
use std::collections::HashSet;

#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
mod item_moves;
#[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
pub(crate) use item_moves::use_container_slot;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BankAccess {
    pub money: i64,
    pub money_transfer: bool,
    pub auto_deposit: bool,
    pub disallowed_item_ids: HashSet<u32>,
    pub next_tab: Option<BankTabData>,
    pub maximum_tabs: Option<usize>,
}

#[derive(serde::Deserialize)]
#[serde(rename_all = "camelCase")]
struct BankScenario {
    #[serde(flatten)]
    access: BankAccess,
    locked_reason: Option<i32>,
    offer: Option<PurchasableBankTab>,
    #[serde(default)]
    max_tabs: bool,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) fn register(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    #[cfg(any(feature = "client-retail", feature = "client-wowforever"))]
    item_moves::register(state, ns)?;
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    if crate::client_profile::ACTIVE.shares_retail_12_api() {
        register_forever_tab_queries(state, ns)?;
    }
    for (name, method) in [
        ("CanUseBank", can_use as fn(&mut LuaState) -> LuaResult<u32>),
        ("DoesBankTypeSupportAutoDeposit", supports_auto_deposit),
        ("DoesBankTypeSupportMoneyTransfer", supports_money_transfer),
        ("CanDepositMoney", can_deposit),
        ("CanWithdrawMoney", can_withdraw),
        ("DepositMoney", deposit),
        ("WithdrawMoney", withdraw),
        ("FetchPurchasedBankTabIDs", purchased_ids),
        ("CloseBankFrame", close),
        ("PurchaseBankTab", purchase),
        ("UpdateBankTabSettings", update_tab),
        ("IsItemAllowedInBankType", item_allowed),
    ] {
        table_set_rust_fn_static(state, ns, name, method)?;
    }
    Ok(())
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn register_forever_tab_queries(
    state: &mut LuaState,
    ns: rilua::vm::gc::arena::GcRef<rilua::vm::table::Table>,
) -> LuaResult<()> {
    table_set_rust_fn_static(state, ns, "FetchMaxNumBankTabs", fetch_max_tabs)?;
    table_set_rust_fn_static(
        state,
        ns,
        "BankBagTypeAndIDToInvSlot",
        bank_bag_inventory_slot,
    )
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn bank_bag_inventory_slot(state: &mut LuaState) -> LuaResult<u32> {
    use crate::c_api::bag_info::{ACCOUNT_BANK_TYPE, CHARACTER_BANK_TYPE};
    // VERIFIED (R88h168, 70707): the API publishes the native offsets. The UI adds one.
    const CHARACTER_START: f64 = 63.0;
    const ACCOUNT_START: f64 = 103.0;
    let bank = read_bank_type(stack_val(state, 1))?;
    let ordinal = u32::from_stack(state, 2)?;
    let index = f64::from(ordinal) - 1.0;
    let result = match bank {
        CHARACTER_BANK_TYPE => Val::Num(CHARACTER_START + index),
        ACCOUNT_BANK_TYPE => Val::Num(ACCOUNT_START + index),
        _ => Val::Nil,
    };
    state.push(result);
    Ok(1)
}

pub(super) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    builder.set_function("SetBankAccess", supply)
}

fn supply(state: &mut LuaState) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let json = String::from_stack(state, 2)?;
    let scenario: BankScenario =
        serde_json::from_str(&json).map_err(|e| runtime_error(format!("SetBankAccess: {e}")))?;
    if scenario.access.money < 0
        || scenario
            .locked_reason
            .is_some_and(|r| !(0..=3).contains(&r))
    {
        return Err(runtime_error(
            "SetBankAccess: invalid balance or lock reason",
        ));
    }
    sync_bank_access(
        &mut borrow_state_mut(state)?.forever_startup,
        bank,
        scenario,
    );
    Ok(0)
}

fn sync_bank_access(model: &mut StartupInputs, bank: i32, scenario: BankScenario) {
    model.bank_locked_reasons.remove(&bank);
    if let Some(reason) = scenario.locked_reason {
        model.bank_locked_reasons.insert(bank, reason);
    }
    model.purchasable_bank_types.remove(&bank);
    model.next_bank_tabs.remove(&bank);
    model.max_bank_tab_types.remove(&bank);
    if scenario.max_tabs {
        model.max_bank_tab_types.insert(bank);
    }
    if let Some(offer) = scenario.offer {
        model.next_bank_tabs.insert(bank, offer);
        if scenario.access.next_tab.is_some() && !scenario.max_tabs {
            model.purchasable_bank_types.insert(bank);
        }
    }
    model.bank_access.insert(bank, scenario.access);
}

// Forever 70707 BankDocumentation.lua:196–209. INFERRED (R88h90): the
// default character/account capacity follows the published 9-tab BagIndex
// ranges (forever_finite_constants.rs). A scenario may supply another limit.
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn fetch_max_tabs(state: &mut LuaState) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let host = borrow_state(state)?;
    let model = &host.forever_startup;
    let default_capacity = match bank {
        0 | 2 => 9,
        _ => 0,
    };
    let capacity = model
        .bank_access
        .get(&bank)
        .and_then(|access| access.maximum_tabs)
        .unwrap_or(default_capacity);
    let purchased = model.purchased_bank_tabs.get(&bank).map_or(0, Vec::len);
    let capacity = capacity.max(purchased);
    drop(host);
    state.push(Val::Num(capacity as f64));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn usable(model: &StartupInputs, bank: i32) -> bool {
    model.viewable_bank_types.contains(&bank)
        && model.bank_locked_reasons.get(&bank).copied().unwrap_or(0) == 0
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn project_bool(
    state: &mut LuaState,
    project: impl FnOnce(&SimState, i32) -> bool,
) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let yes = project(&*borrow_state(state)?, bank);
    state.push(Val::Bool(yes));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn can_use(state: &mut LuaState) -> LuaResult<u32> {
    project_bool(state, |host, bank| usable(&host.forever_startup, bank))
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn supports_auto_deposit(state: &mut LuaState) -> LuaResult<u32> {
    project_bool(state, |host, bank| {
        host.forever_startup
            .bank_access
            .get(&bank)
            .is_some_and(|access| access.auto_deposit)
    })
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn supports_money_transfer(state: &mut LuaState) -> LuaResult<u32> {
    project_bool(state, |host, bank| {
        host.forever_startup
            .bank_access
            .get(&bank)
            .is_some_and(|access| access.money_transfer)
    })
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn can_deposit(state: &mut LuaState) -> LuaResult<u32> {
    project_bool(state, |host, bank| {
        transfer_access(host, bank).is_some() && host.player.money > 0
    })
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn can_withdraw(state: &mut LuaState) -> LuaResult<u32> {
    project_bool(state, |host, bank| {
        transfer_access(host, bank).is_some_and(|access| access.money > 0)
    })
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn transfer_access(host: &SimState, bank: i32) -> Option<&BankAccess> {
    if !usable(&host.forever_startup, bank) {
        return None;
    }
    host.forever_startup
        .bank_access
        .get(&bank)
        .filter(|access| access.money_transfer)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn deposit(state: &mut LuaState) -> LuaResult<u32> {
    transfer(state, true)
}
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn withdraw(state: &mut LuaState) -> LuaResult<u32> {
    transfer(state, false)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn transfer(state: &mut LuaState, depositing: bool) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let amount = i64::from_stack(state, 2)?;
    if amount <= 0 {
        return Ok(0);
    }
    let changed = update_balances(&mut *borrow_state_mut(state)?, bank, amount, depositing);
    if changed {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "ACCOUNT_MONEY", &[])?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn update_balances(host: &mut SimState, bank: i32, amount: i64, depositing: bool) -> bool {
    let Some(access) = transfer_access(host, bank) else {
        return false;
    };
    let player = host.player.money;
    let stored = access.money;
    let (source, target) = if depositing {
        (player, stored)
    } else {
        (stored, player)
    };
    if source < amount {
        return false;
    }
    let Some(target) = target.checked_add(amount) else {
        return false;
    };
    let (player, stored) = if depositing {
        (source - amount, target)
    } else {
        (target, source - amount)
    };
    host.player.money = player;
    store_balance(&mut host.forever_startup, bank, stored);
    true
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn store_balance(model: &mut StartupInputs, bank: i32, stored: i64) {
    model
        .bank_access
        .get_mut(&bank)
        .expect("checked bank access")
        .money = stored;
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn purchased_ids(state: &mut LuaState) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let ids: Vec<u32> = borrow_state(state)?
        .forever_startup
        .purchased_bank_tabs
        .get(&bank)
        .into_iter()
        .flatten()
        .map(|tab| tab.id)
        .collect();
    let array = create_table(state);
    for (i, id) in ids.into_iter().enumerate() {
        set_table_array(state, array, i as i64 + 1, Val::Num(f64::from(id)));
    }
    state.push(array);
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn close(state: &mut LuaState) -> LuaResult<u32> {
    let was_open = {
        let mut host = borrow_state_mut(state)?;
        let open = !host.forever_startup.viewable_bank_types.is_empty();
        host.forever_startup.viewable_bank_types.clear();
        open
    };
    if was_open {
        dispatch_event_now(state, "BANKFRAME_CLOSED", &[])?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn purchase(state: &mut LuaState) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    if crate::lua_api::globals::real::protected_globals::refuse_tainted_caller(state)? {
        return Ok(0);
    }
    let purchased = purchase_tab(&mut *borrow_state_mut(state)?, bank);
    if purchased {
        dispatch_event_now(state, "PLAYER_MONEY", &[])?;
        dispatch_event_now(state, "BANK_TABS_CHANGED", &[Val::Num(f64::from(bank))])?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn purchase_tab(host: &mut SimState, bank: i32) -> bool {
    let model = &mut host.forever_startup;
    if !usable(model, bank) || !model.purchasable_bank_types.contains(&bank) {
        return false;
    }
    let Some(offer) = model.next_bank_tabs.get(&bank) else {
        return false;
    };
    let Ok(cost) = i64::try_from(offer.tab_cost) else {
        return false;
    };
    // R88h267 VERIFIED: native purchase separately checks eligibility, offer
    // presence and affordability (money >= cost).
    if host.player.money < cost {
        return false;
    }
    let Some(tab) = model
        .bank_access
        .get_mut(&bank)
        .and_then(|access| access.next_tab.take())
    else {
        return false;
    };
    host.player.money -= cost;
    model.purchased_bank_tabs.entry(bank).or_default().push(tab);
    model.next_bank_tabs.remove(&bank);
    model.purchasable_bank_types.remove(&bank);
    true
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn update_tab(state: &mut LuaState) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let id = u32::from_stack(state, 2)?;
    let name = String::from_stack(state, 3)?;
    let icon = read_icon(state)?;
    let flags = u32::from_stack(state, 5)?;
    let changed = change_tab(
        &mut borrow_state_mut(state)?.forever_startup,
        bank,
        id,
        name,
        icon,
        flags,
    );
    if changed {
        dispatch_event_now(
            state,
            "BANK_TAB_SETTINGS_UPDATED",
            &[Val::Num(f64::from(bank))],
        )?;
        dispatch_event_now(
            state,
            "BANK_BAG_SLOT_FLAGS_UPDATED",
            &[Val::Num(f64::from(id))],
        )?;
    }
    Ok(0)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn read_icon(state: &mut LuaState) -> LuaResult<u32> {
    if matches!(stack_val(state, 4), Val::Num(_)) {
        return u32::from_stack(state, 4);
    }
    String::from_stack(state, 4)?
        .parse()
        .map_err(|_| runtime_error("bank tab icon must be a file ID"))
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn change_tab(
    model: &mut StartupInputs,
    bank: i32,
    id: u32,
    name: String,
    icon: u32,
    flags: u32,
) -> bool {
    if !usable(model, bank) {
        return false;
    }
    let Some(tab) = model
        .purchased_bank_tabs
        .get_mut(&bank)
        .and_then(|tabs| tabs.iter_mut().find(|tab| tab.id == id))
    else {
        return false;
    };
    tab.name = name;
    tab.icon = icon;
    tab.deposit_flags = flags;
    true
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn item_allowed(state: &mut LuaState) -> LuaResult<u32> {
    let bank = read_bank_type(stack_val(state, 1))?;
    let location = stack_val(state, 2);
    let slot = read_numeric_item_slot(state, location);
    let allowed = {
        let host = borrow_state(state)?;
        let id = slot.and_then(|slot| slot.item_id(&host));
        id.is_some_and(|id| item_allowed_in_bank(&host, bank, id))
    };
    state.push(Val::Bool(allowed));
    Ok(1)
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn item_allowed_in_bank(host: &SimState, bank: i32, id: u32) -> bool {
    host.forever_startup
        .bank_access
        .get(&bank)
        .is_some_and(|access| !access.disallowed_item_ids.contains(&id))
}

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
