//! Template helpers shared by the rilua loader/runtime path.

pub use sim_frames::lua_api::globals::template::assign_parent_key;
pub use sim_frames::lua_api::globals::template::declare_parent_key;
pub use sim_frames::lua_api::globals::template::fire_deferred_child_onloads;
pub use sim_frames::lua_api::globals::template::repair_direct_child_parent_keys;
pub use sim_frames::lua_api::globals::template::set_intrinsic;
pub(crate) mod direct;
