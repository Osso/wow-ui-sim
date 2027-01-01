#[cfg(not(feature = "client-wrath"))]
pub(super) use sim_system::c_api::emotes::register;
#[cfg(feature = "client-wrath")]
pub(super) use sim_system::c_api::emotes::register_emote_request;
