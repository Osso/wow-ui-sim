#[cfg(modern_retail_api)]
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
pub(crate) use sim_social::c_api::pvp_match_type::scoreboard::active_match_state;
