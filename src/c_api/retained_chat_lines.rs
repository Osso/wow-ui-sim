pub(super) use sim_social::c_api::retained_chat_lines::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use sim_social::c_api::retained_chat_lines::register_admin;
