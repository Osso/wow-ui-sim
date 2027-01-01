pub use sim_quests::lua_api::globals::quest_surface::handlers::can_abandon_quest;
#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_abandon_quest_items;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_abandon_quest_items;
#[cfg(not(any(feature = "client-wrath", classic_client_api)))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_abandon_quest_name;
#[cfg(any(feature = "client-wrath", classic_client_api))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_abandon_quest_name;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_num_quest_log_rewards;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_num_quest_watches;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_index_for_watch;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_link;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_index_by_id;
#[cfg(classic_client_api)]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_is_auto_complete;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_pushable;
#[cfg(not(feature = "client-wrath"))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_quest_type;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_required_money;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_reward_info;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_selected_id;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_selection;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_log_title;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_sort_index;
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_ui_map_id;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::get_quest_watch_index;
pub use sim_quests::lua_api::globals::quest_surface::handlers::is_quest_complete;
#[cfg(not(feature = "client-wowforever"))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::is_quest_watched;
pub use sim_quests::lua_api::globals::quest_surface::handlers::is_unit_on_quest;
pub use sim_quests::lua_api::globals::quest_surface::handlers::noop;
#[cfg(not(feature = "client-wrath"))]
pub use sim_quests::lua_api::globals::quest_surface::handlers::quest_poi_get_quest_id_by_visible_index;
pub use sim_quests::lua_api::globals::quest_surface::handlers::return_false;
pub use sim_quests::lua_api::globals::quest_surface::handlers::return_zero;
pub use sim_quests::lua_api::globals::quest_surface::handlers::select_quest_log_entry;
