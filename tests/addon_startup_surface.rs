//! What an addon uses while it starts. Each case comes from the start of the public ElvUI on Mists.
//! See docs/specs/addon-startup.md.

use wow_ui_sim::lua_api::WowLuaEnv;

fn load_addon(name: &str, files: &[(&str, &str)]) -> WowLuaEnv {
    let root = tempfile::tempdir().expect("addon root");
    let folder = root.path().join(name);
    std::fs::create_dir(&folder).expect("addon folder");
    let mut toc = format!(
        "## Interface: {}\n",
        wow_ui_sim::toc::ACTIVE_INTERFACE_VERSION
    );
    for (file, text) in files {
        std::fs::write(folder.join(file), text).expect("addon file");
        toc += &format!("{file}\n");
    }
    let toc_path = folder.join(format!("{name}.toc"));
    std::fs::write(&toc_path, toc).expect("addon TOC");
    let env = WowLuaEnv::new().expect("Lua environment");
    wow_ui_sim::loader::load_addon(&env.loader_env(), &toc_path).expect("load the addon");
    env
}

#[test]
fn player_login_reaches_the_frames_of_each_addon() {
    for name in ["ElvUI_Libraries", "AnotherAddon"] {
        let env = load_addon(
            name,
            &[(
                "main.lua",
                r#"
                LoginCount = 0
                local frame = CreateFrame("Frame")
                frame:RegisterEvent("PLAYER_LOGIN")
                frame:SetScript("OnEvent", function() LoginCount = LoginCount + 1 end)
                "#,
            )],
        );
        env.fire_event("PLAYER_LOGIN").expect("fire PLAYER_LOGIN");
        let count: i64 = env.eval("return LoginCount").unwrap();
        assert_eq!(count, 1, "{name}");
    }
}

#[test]
fn an_xml_script_reads_its_globals_when_it_runs() {
    let env = load_addon(
        "LateGlobals",
        &[(
            "frames.xml",
            r#"<Ui xmlns="http://www.blizzard.com/wow/ui/">
                <Frame name="LateAssignFrame" hidden="true">
                    <Scripts><OnShow>self.value = LATE_VALUE</OnShow></Scripts>
                </Frame>
                <Frame name="LateArgumentFrame" hidden="true">
                    <Scripts><OnShow>LateTarget:Record("text", LATE_VALUE, true)</OnShow></Scripts>
                </Frame>
            </Ui>"#,
        )],
    );
    env.exec(
        r#"
        LATE_VALUE = "late"
        LateTarget = {}
        function LateTarget:Record(...) self.recorded = {...} end
        LateAssignFrame:Show()
        LateArgumentFrame:Show()
        assert(LateAssignFrame.value == "late", tostring(LateAssignFrame.value))
        local text, value, flag = unpack(LateTarget.recorded)
        assert(text == "text" and value == "late" and flag == true, tostring(value))
        LATE_VALUE = "changed"
        LateAssignFrame:Hide()
        LateAssignFrame:Show()
        assert(LateAssignFrame.value == "changed", tostring(LateAssignFrame.value))
        "#,
    )
    .unwrap();
}

#[test]
fn unit_sex_takes_a_number_as_the_text_of_a_unit() {
    let env = WowLuaEnv::new().unwrap();
    env.exec("assert(UnitSex(2) == nil); assert(type(UnitSex('player')) == 'number')")
        .unwrap();
}

#[cfg(community_api)]
#[test]
fn a_map_position_has_the_methods_of_its_mixin() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        Vector2DMixin = {}
        function Vector2DMixin:GetXY() return self.x, self.y end
        function Vector2DMixin:SetXY(x, y) self.x, self.y = x, y end
        local map = C_Map.GetBestMapForUnit("player")
        local position = C_Map.GetPlayerMapPosition(map, "player")
        position:SetXY(0.25, 0.75)
        local x, y = position:GetXY()
        assert(x == 0.25 and y == 0.75)
        "#,
    )
    .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn classic_clients_have_no_secret_restriction() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Secrets.HasSecretRestrictions() == false)
        assert(C_Secrets.ShouldUnitHealthMaxBeSecret("target") == false)
        assert(C_Secrets.ShouldSpellCooldownBeSecret(6673) == false)
        assert(C_Secrets.GetSpellCastSecrecy(6673) == 0)
        assert(C_Secrets.GetPowerTypeSecrecy(0) == 0)
        assert(C_Secrets.CanCompareUnitTokens("player", "target") == true)
        assert(C_Secrets.ShouldSpellBookItemCooldownBeSecret == nil)
        assert(canaccesssecrets and hasanysecretvalues("text", 1) == false)
        "#,
    )
    .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn a_season_is_active_only_when_the_realm_has_one() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(C_Seasons.GetActiveSeason() == nil and C_Seasons.HasActiveSeason() == false)
        A_Admin.SetActiveSeason(2)
        assert(C_Seasons.GetActiveSeason() == 2 and C_Seasons.HasActiveSeason() == true)
        A_Admin.SetActiveSeason(nil)
        assert(C_Seasons.GetActiveSeason() == nil and C_Seasons.HasActiveSeason() == false)
        "#,
    )
    .unwrap();
}

#[cfg(classic_client_api)]
#[test]
fn classic_clients_have_the_shared_queries_that_addons_start_with() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        C_ChatInfo.RegisterAddonMessagePrefix("START")
        assert(C_ChatInfo.SendAddonMessage("START", "one", "WHISPER", "Bob-Realm") == 0)
        assert(C_ChatInfo.SendAddonMessageLogged("START", "", nil, nil) ~= nil)

        local before = C_Container.GetInsertItemsLeftToRight()
        C_Container.SetInsertItemsLeftToRight(not before)
        assert(C_Container.GetInsertItemsLeftToRight() == not before)
        assert(C_Container.GetSortBagsRightToLeft == nil)

        assert(UnitPowerDisplayMod(0) == 1)
        A_Admin.SetUnitPowerDisplayMod(7, 100)
        assert(UnitPowerDisplayMod(7) == 100)

        local cooldown = CreateFrame("Cooldown")
        assert(cooldown:GetCountdownFormatter() == nil)
        assert(type(C_QuestLog.GetQuestObjectives) == "function")
        "#,
    )
    .unwrap();
    let messages = env.state().borrow().message_log.len();
    assert!(messages >= 1, "the accepted message is recorded");
}
