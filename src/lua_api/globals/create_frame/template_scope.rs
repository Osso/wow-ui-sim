pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::apply_full_lockdown;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::requested_scope;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::tainted_refusal;
pub(crate) use sim_frames::lua_api::globals::create_frame::template_scope::warn_missing_templates;
pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::with_forbidden_creation;
pub(super) use sim_frames::lua_api::globals::create_frame::template_scope::with_name_marks;
