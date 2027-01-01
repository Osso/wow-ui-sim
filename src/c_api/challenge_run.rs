#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    not(feature = "client-wrath")
))]
pub(crate) use sim_social::c_api::challenge_run::is_active;
pub(crate) use sim_social::c_api::challenge_run::register;
pub(crate) use sim_social::c_api::challenge_run::register_admin;
