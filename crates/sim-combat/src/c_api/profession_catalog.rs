#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use sim_base::c_api::profession_catalog::number;
#[cfg(any(
    feature = "client-wrath",
    feature = "client-era",
    feature = "client-anniversary"
))]
pub(crate) use sim_base::c_api::profession_catalog::text;
