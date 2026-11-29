#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

wow_ui_sim_test_harness::integration_tests!();

#[cfg(feature = "client-wowforever")]
#[path = "common/quest_scenario.rs"]
mod quest_scenario;
