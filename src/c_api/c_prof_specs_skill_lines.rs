pub(crate) use sim_items::c_api::c_prof_specs_skill_lines::register;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
mod admin_input;
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub(crate) use admin_input::register_admin;
