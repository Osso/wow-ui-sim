#[cfg(modern_retail_api)]
pub(super) use sim_social::c_api::c_party_info::outgoing_invites::register;
pub(crate) use sim_social::c_api::c_party_info::outgoing_invites::register_admin;
#[cfg(classic_client_api)]
pub(super) use sim_social::c_api::c_party_info::outgoing_invites::register_global;
