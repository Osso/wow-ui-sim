#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "garrison-host-inputs"
))]
pub(crate) use sim_base::lua_api::globals::real::merchant_purchases::Cost;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use sim_base::lua_api::globals::real::merchant_purchases::affordable;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use sim_base::lua_api::globals::real::merchant_purchases::bag_item_count;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use sim_base::lua_api::globals::real::merchant_purchases::pay_costs;
