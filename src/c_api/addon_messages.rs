//! Outbound intent records of addon messages. Acceptance is local simulator policy, not
//! network delivery or native throttling. See docs/specs/addon-messages.md.

pub(super) use sim_system::c_api::addon_messages::register_chat;
pub(super) use sim_system::c_api::addon_messages::send_game_data;
#[cfg(modern_retail_api)]
mod commentator;

#[cfg(modern_retail_api)]
pub(super) use commentator::register_commentator_chat;
