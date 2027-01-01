#[cfg(not(classic_client_api))]
pub use sim_system::lua_api::globals::strings::string_data::frame_tutorials::FRAME_TUTORIAL_CONSTANTS;
#[cfg(classic_client_api)]
pub use sim_system::lua_api::globals::strings::string_data::frame_tutorials::FRAME_TUTORIAL_CONSTANTS;
pub use sim_system::lua_api::globals::strings::string_data::frame_tutorials::FRAME_TUTORIAL_COUNT;
#[cfg(modern_retail_api)]
pub use sim_system::lua_api::globals::strings::string_data::frame_tutorials::MODERN_FRAME_TUTORIAL_CONSTANTS;
#[cfg(feature = "client-ptr")]
pub use sim_system::lua_api::globals::strings::string_data::frame_tutorials::PTR_FRAME_TUTORIAL_CONSTANTS;
#[cfg(all(test, any(modern_retail_api, classic_client_api)))]
mod tests {
    use crate::lua_api::WowLuaEnv;

    /// Number of names, `NUM_LE_FRAME_TUTORIALS`, and three values that differ between the
    /// clients (0 = no global).
    const CAPTURED: &str = if cfg!(classic_client_api) {
        "58 58 ARTIFACT_KNOWLEDGE=31 INVENTORY_FIXUP_CHECK_EXPANSION_LEGION=33 WOWHACK_TALE_SAVE=0"
    } else if cfg!(feature = "client-ptr") {
        "167 167 ARTIFACT_KNOWLEDGE=41 INVENTORY_FIXUP_CHECK_EXPANSION_LEGION=43 WOWHACK_TALE_SAVE=167"
    } else {
        "163 163 ARTIFACT_KNOWLEDGE=41 INVENTORY_FIXUP_CHECK_EXPANSION_LEGION=43 WOWHACK_TALE_SAVE=0"
    };

    #[test]
    fn frame_tutorials_are_those_of_the_client_capture() {
        let env = WowLuaEnv::new().unwrap();
        let found: String = env
            .eval(
                r#"
                local names, values = 0, {}
                for name, value in pairs(_G) do
                    if type(name) == "string" and name:find("^LE_FRAME_TUTORIAL_") then
                        names = names + 1
                        assert(not values[value], name .. " has the value of " .. tostring(values[value]))
                        values[value] = name
                    end
                end
                local text = names .. " " .. NUM_LE_FRAME_TUTORIALS
                for _, name in ipairs({
                    "ARTIFACT_KNOWLEDGE",
                    "INVENTORY_FIXUP_CHECK_EXPANSION_LEGION",
                    "WOWHACK_TALE_SAVE",
                }) do
                    text = text .. " " .. name .. "=" .. (_G["LE_FRAME_TUTORIAL_" .. name] or 0)
                end
                return text
                "#,
            )
            .unwrap();
        assert_eq!(found, CAPTURED);
    }
}
