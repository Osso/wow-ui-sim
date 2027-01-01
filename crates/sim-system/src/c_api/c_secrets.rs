#[cfg(any(
    any(feature = "retail-12-1-5", feature = "client-wowforever"),
    feature = "client-ptr"
))]
pub(crate) use sim_base::c_api::c_secrets::push_stat_number;
