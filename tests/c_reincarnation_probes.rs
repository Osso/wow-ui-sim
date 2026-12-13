#![cfg(any(
    feature = "client-retail",
    feature = "client-wowforever",
    feature = "client-ptr"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn reincarnation_defaults_start_and_stop_character_state() {
    let env = env();
    let result: String = env
        .eval(
            r#"
            if C_Reincarnation.IsReincarnating() ~= false then return "initial-active" end
            local initial = C_Reincarnation.GetReincarnatingCharacter()
            if initial ~= nil then return "initial-character" end
            C_Reincarnation.StartReincarnation("guid-1", "Ari", "Paladin", 61)
            if C_Reincarnation.IsReincarnating() ~= true then return "active" end
            local guid, name, className, level = C_Reincarnation.GetReincarnatingCharacter()
            if guid ~= "guid-1" or name ~= "Ari" or className ~= "Paladin" or level ~= 61 then
                return "character"
            end
            C_Reincarnation.StartReincarnation("guid-2", "Bee", "Priest", 70)
            local guid2 = C_Reincarnation.GetReincarnatingCharacter()
            if guid2 ~= "guid-1" then return "double-start" end
            if C_Reincarnation.StopReincarnation() ~= true then return "stop" end
            if C_Reincarnation.IsReincarnating() ~= false then return "inactive" end
            if C_Reincarnation.GetReincarnatingCharacter() ~= nil then return "cleared" end
            if C_Reincarnation.StopReincarnation() ~= false then return "double-stop" end
            return "ok"
            "#,
        )
        .expect("reincarnation model should be callable");

    assert_eq!(result, "ok");
}
