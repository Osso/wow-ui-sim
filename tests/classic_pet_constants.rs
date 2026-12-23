//! Era and Anniversary publish the pet constants their documentation declares.
#![cfg(any(feature = "client-era", feature = "client-anniversary"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn classic_pet_documentation_loads_with_its_constants() {
    let env = WowLuaEnv::new().expect("lua env");
    let ui = wow_ui_sim::paths::default_blizzard_ui_addons_path().expect("Blizzard UI cache");
    let path = ui.join("Blizzard_APIDocumentationGenerated/PetConstantsDocumentation.lua");
    let source = std::fs::read_to_string(path).expect("original documentation");
    env.exec("APIDocumentation = { AddDocumentationTable = function() end }")
        .expect("documentation sink");
    env.exec(&source)
        .expect("original PetConstantsDocumentation");
    env.exec("assert(Constants.PetConsts_PreWrath.NUM_PET_SLOTS_HUNTER == 3)")
        .expect("pre-Wrath pet slots");
}
