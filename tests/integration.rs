#[cfg(target_os = "linux")]
extern crate wow_ui_sim_dylib;

wow_ui_sim_test_harness::integration_tests!();

#[cfg(feature = "client-wowforever")]
#[path = "common/quest_scenario.rs"]
mod quest_scenario;

#[cfg(feature = "client-wowforever")]
#[path = "../patch-tests/forever_runtime_contracts.rs"]
mod forever_runtime_contracts;

#[cfg(feature = "client-wowforever")]
#[path = "../patch-tests/patch_1_60_1_source_model.rs"]
mod patch_1_60_1_source_model;
