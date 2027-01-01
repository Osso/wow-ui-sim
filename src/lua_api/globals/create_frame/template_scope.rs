pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::apply_full_lockdown;
pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::requested_scope;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::tainted_refusal;
pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::with_forbidden_creation;
