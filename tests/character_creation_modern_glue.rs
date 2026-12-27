//! Camera zoom, paid-service flag and auxiliary models of character creation (answer 357).
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn create_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    env.exec(
        r#"
        C_CharacterCreation.SetSelectedRace(1)
        C_CharacterCreation.SetSelectedClass(1)
        C_CharacterCreation.SetSelectedSex(0)
        "#,
    )
    .unwrap();
    env
}

fn zoom_is_custom(env: &WowLuaEnv) -> bool {
    env.state().borrow().character_create_camera_zoom_is_custom
}

#[test]
fn zoom_camera_cuts_the_amount_and_stays_in_range() {
    let env = create_env();
    env.exec(
        r#"
        local api = C_CharacterCreation
        local function zoom(amount, expected)
            assert(select('#', api.ZoomCamera(amount, 1, false)) == 0)
            assert(api.GetCurrentCameraZoom() == expected, api.GetCurrentCameraZoom())
        end
        api.SetCameraZoomLevel(50)
        zoom(0.9, 50)
        zoom(-1.9, 49)
        zoom(500, 100)
        zoom(-500, 0)
        assert(not pcall(api.ZoomCamera))
        "#,
    )
    .unwrap();
}

#[test]
fn a_forced_zoom_has_no_limit_and_is_not_a_zoom_of_the_player() {
    let env = create_env();
    env.exec("C_CharacterCreation.SetCameraZoomLevel(50); C_CharacterCreation.ZoomCamera(10, 1)")
        .unwrap();
    assert!(zoom_is_custom(&env));
    env.exec("C_CharacterCreation.ZoomCamera(0, 1, true)")
        .unwrap();
    assert!(zoom_is_custom(&env), "an equal level keeps the mark");
    env.exec(
        "C_CharacterCreation.ZoomCamera(100, 1, true)
        assert(C_CharacterCreation.GetCurrentCameraZoom() == 160)",
    )
    .unwrap();
    assert!(!zoom_is_custom(&env));
    env.exec(
        "C_CharacterCreation.ZoomCamera(0, 1, false)
        assert(C_CharacterCreation.GetCurrentCameraZoom() == 100)",
    )
    .unwrap();
    assert!(zoom_is_custom(&env));
}

#[test]
fn the_paid_service_flag_is_stored() {
    let env = create_env();
    env.exec("assert(select('#', C_CharacterCreation.SetPaidService(true)) == 0)")
        .unwrap();
    assert!(env.state().borrow().character_creation.is_paid_service);
    env.exec("C_CharacterCreation.SetPaidService(false)")
        .unwrap();
    assert!(!env.state().borrow().character_creation.is_paid_service);
}

#[test]
fn an_auxiliary_model_gets_the_lowest_index_that_is_free() {
    let env = create_env();
    env.exec(
        r#"
        api = C_CharacterCreation
        assert(api.CreateAuxModel(892, true, true) == 0 and api.CreateAuxModel(892) == 1)
        assert(select('#', api.CreateAuxModel(0)) == 1 and api.CreateAuxModel(0) == nil)
        assert(select('#', api.DestroyAuxModel(0)) == 0)
        assert(api.CreateAuxModel(892) == 2, "the client frees the index later")
        api.EquipWeaponsOnAuxModel(1, 1)
        api.PlaySpellVisualKitOnAuxModel(1, 131927, true)
        api.SetAuxModelHiddenState(1, true)
        api.DestroyAuxModel(77)
        "#,
    )
    .unwrap();
    env.process_timers().unwrap();
    env.exec("assert(api.CreateAuxModel(892) == 0 and api.CreateAuxModel(892) == 3)")
        .unwrap();
}

#[test]
fn a_new_race_class_or_sex_removes_the_auxiliary_models() {
    create_env()
        .exec(
            r#"
            local api = C_CharacterCreation
            local function nextIndex(expected, change, value)
                change(value)
                local index = api.CreateAuxModel(892)
                assert(index == expected, value .. ": " .. index)
            end
            assert(api.CreateAuxModel(892) == 0)
            nextIndex(1, api.SetSelectedRace, 1)
            nextIndex(0, api.SetSelectedRace, 3)
            nextIndex(1, api.SetSelectedClass, 9999)
            nextIndex(0, api.SetSelectedClass, 2)
            nextIndex(0, api.SetSelectedClass, 2)
            nextIndex(1, api.SetSelectedRace, 3)
            nextIndex(0, api.SetSelectedSex, 1)
            "#,
        )
        .unwrap();
}

#[test]
fn the_members_exist_only_on_the_glue_screens() {
    let env = create_env();
    env.set_screen_mode(ScreenKind::Game);
    env.exec(
        r#"
        for _, name in ipairs({ "ZoomCamera", "SetPaidService", "CreateAuxModel" }) do
            assert(C_CharacterCreation[name] == nil, name)
        end
        "#,
    )
    .unwrap();
}
