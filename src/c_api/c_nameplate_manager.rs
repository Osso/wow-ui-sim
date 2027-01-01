#[cfg(feature = "nameplate-hit-test-insets")]
pub(super) use hit_test::register;
#[cfg(feature = "nameplate-configuration")]
pub(super) use sim_frames::c_api::c_nameplate_manager::register_configuration;

#[cfg(feature = "nameplate-hit-test-insets")]
mod hit_test {
    pub(crate) use sim_frames::c_api::c_nameplate_manager::hit_test::register;
}
