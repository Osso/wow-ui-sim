//! Host-supplied startup inputs. These are simulator fixtures, not native defaults.

pub use sim_base::c_api::forever_startup::BankTabData;
pub use sim_base::c_api::forever_startup::ExternalEvent;
pub use sim_base::c_api::forever_startup::PurchasableBankTab;
pub use sim_base::c_api::forever_startup::StartupInputs;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::are_any_bank_types_viewable;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::bank_locked_reason;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::can_purchase_bank_tab;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::can_view_bank;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::fetch_purchased_bank_tab_data;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::has_max_bank_tabs;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::next_bank_tab;
use sim_system::c_api::forever_startup::register_common_startup;
use sim_system::c_api::forever_startup::register_forever_startup;
#[cfg(modern_retail_api)]
use sim_system::c_api::forever_startup::register_modern_shared_startup;
use sim_system::c_api::forever_startup::register_ptr_startup;
use sim_system::c_api::forever_startup::set_bank_viewable_types;
use sim_system::c_api::forever_startup::set_purchased_bank_tab_data;
#[cfg(feature = "client-wowforever")]
use sim_system::c_api::forever_startup::set_should_use_player_bags_in_bank;
pub(crate) mod bank_access;

#[cfg(modern_retail_api)]
use crate::c_api::helpers::ensure_namespace;
use crate::client_profile::{ACTIVE, ClientProfile};
pub use crate::lua_api::globals::auras::GroupBuffAlert;
use crate::lua_bridge::TableBuilder;
#[cfg(modern_retail_api)]
use crate::lua_bridge::table_set_rust_fn_static;
use rilua::LuaResult;
use rilua::vm::state::LuaState;

pub(crate) fn register(state: &mut LuaState) -> LuaResult<()> {
    register_common_startup(state)?;
    if ACTIVE == ClientProfile::Ptr {
        register_ptr_startup(state)?;
    }
    #[cfg(modern_retail_api)]
    if matches!(
        ACTIVE,
        ClientProfile::Retail | ClientProfile::Ptr | ClientProfile::WowForever
    ) {
        register_bank(state)?;
    }
    #[cfg(modern_retail_api)]
    if ACTIVE == ClientProfile::Ptr {
        register_modern_shared_startup(state)?;
    }
    if ACTIVE == ClientProfile::WowForever {
        register_forever_startup(state)?;
    }
    Ok(())
}

#[cfg(modern_retail_api)]
fn register_bank(state: &mut LuaState) -> LuaResult<()> {
    let bank = ensure_namespace(state, "C_Bank")?;
    for (name, method) in [
        (
            "AreAnyBankTypesViewable",
            are_any_bank_types_viewable as fn(&mut LuaState) -> LuaResult<u32>,
        ),
        ("CanViewBank", can_view_bank),
        ("FetchPurchasedBankTabData", fetch_purchased_bank_tab_data),
        ("CanPurchaseBankTab", can_purchase_bank_tab),
        ("FetchBankLockedReason", bank_locked_reason),
        ("HasMaxBankTabs", has_max_bank_tabs),
        ("FetchNextPurchasableBankTabData", next_bank_tab),
    ] {
        table_set_rust_fn_static(state, bank, name, method)?;
    }
    bank_access::register(state, bank)
}

pub(crate) fn register_admin(builder: TableBuilder) -> LuaResult<TableBuilder> {
    if !ACTIVE.shares_retail_12_api() {
        return Ok(builder);
    }
    let builder = builder
        .set_function("SetBankViewableTypes", set_bank_viewable_types)?
        .set_function("SetPurchasedBankTabData", set_purchased_bank_tab_data)?;
    #[cfg(feature = "client-wowforever")]
    let builder = builder.set_function(
        "SetShouldUsePlayerBagsInBank",
        set_should_use_player_bags_in_bank,
    )?;
    bank_access::register_admin(builder)
}
