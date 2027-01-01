pub use sim_base::c_api::c_quest_log::portrait::QuestLogPortrait;
#[cfg(any(feature = "client-wowforever", classic_client_api))]
pub(crate) use sim_quests::c_api::c_quest_log::portrait::get_offer_portrait;
#[cfg(not(feature = "client-wrath"))]
#[cfg(classic_client_api)]
pub(crate) use sim_quests::c_api::c_quest_log::portrait::get_portrait;
pub(crate) use sim_quests::c_api::c_quest_log::portrait::register_admin;
#[cfg(modern_retail_api)]
pub(crate) use sim_quests::c_api::c_quest_log::portrait::should_show;
