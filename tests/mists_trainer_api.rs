#![cfg(feature = "client-mists")]

#[path = "common/selected_game_ui.rs"]
mod selected_game_ui;

const BUY_A_RECIPE: &str = r#"
        CastSpellByID(2018)
        local known = {}
        for index = 1, GetNumTradeSkills() do known[GetTradeSkillInfo(index)] = true end
        HideUIPanel(TradeSkillFrame)
        A_Admin.OpenTrainer("Blacksmithing")
        assert(ClassTrainerFrame:IsVisible(), "trainer window opens")
        local function service(name)
            for index = 1, GetNumTrainerServices() do
                local serviceName, _, kind = GetTrainerServiceInfo(index)
                assert(kind == "header" or not known[serviceName] or kind == "used", serviceName)
                if serviceName == name then return index, kind end
            end
        end
        local belt, kind = service("Runed Copper Belt")
        assert(kind == "available", kind)
        assert(select(2, service("Rough Bronze Boots")) == "unavailable")
        BuyTrainerService(belt)
        assert(not service("Runed Copper Belt"), "used services start hidden")
        SetTrainerServiceTypeFilter("used", true)
        assert(select(2, service("Runed Copper Belt")) == "used")
"#;

/// The Blacksmithing trainer offers only recipes that the character does not
/// know. A bought recipe changes from available to used.
#[test]
fn trainer_services_change_from_available_to_used() {
    let env = selected_game_ui::load_selected_game_ui("", &["Blizzard_FrameXML"]);
    {
        let mut sim = env.state().borrow_mut();
        sim.lua_errors.clear();
        sim.player.money = 10_000;
    }
    env.exec(BUY_A_RECIPE).expect("trainer window");
    assert_eq!(env.state().borrow().player.money, 10_000 - 800);
    let errors = env.state().borrow().lua_errors.clone();
    assert!(errors.is_empty(), "Lua errors: {errors:?}");
}
