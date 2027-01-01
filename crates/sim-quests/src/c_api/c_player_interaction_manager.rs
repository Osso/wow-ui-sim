#[cfg(feature = "garrison-host-inputs")]
pub(crate) use sim_base::c_api::c_player_interaction_manager::ARCHITECT_INTERACTION;
#[cfg(feature = "garrison-host-inputs")]
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_base::c_api::c_player_interaction_manager::COVENANT_SANCTUM_INTERACTION;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use sim_base::c_api::c_player_interaction_manager::GARRISON_TALENT_INTERACTION;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::c_player_interaction_manager::QUEST_GIVER_INTERACTION;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use sim_base::c_api::c_player_interaction_manager::RECRUITER_INTERACTION;
#[cfg(feature = "garrison-host-inputs")]
pub(crate) use sim_base::c_api::c_player_interaction_manager::SHIPMENT_CRAFTER_INTERACTION;
pub(crate) use sim_base::c_api::c_player_interaction_manager::TAXI_NODE_INTERACTION;
pub(crate) use sim_base::c_api::c_player_interaction_manager::clear_interaction_type;
#[cfg(not(feature = "client-wrath"))]
pub(crate) use sim_base::c_api::c_player_interaction_manager::fire_frame_hide;
