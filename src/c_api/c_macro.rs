#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::c_macro::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_combat::c_api::c_macro::register_admin;
#[cfg(classic_client_api)]
pub(crate) use sim_combat::c_api::c_macro::register_classic;
#[cfg(any(
    feature = "retail-12-1-5",
    feature = "client-wowforever",
    classic_client_api
))]
pub(crate) mod line_callback {
    #[cfg(not(feature = "client-wrath"))]
    pub(crate) use sim_combat::c_api::c_macro::line_callback::dispatch_if_installed;
}
