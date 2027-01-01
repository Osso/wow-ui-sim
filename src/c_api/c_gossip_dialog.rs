pub use sim_base::c_api::c_gossip_dialog::GossipPresentation;
pub(crate) use sim_quests::c_api::c_gossip_dialog::register_admin;
mod option_actions;
pub use option_actions::{GossipOptionActions, GossipOptionConfirmation, GossipOptionRequest};
