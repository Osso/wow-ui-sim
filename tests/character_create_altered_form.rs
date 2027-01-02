#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn character_create_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("character-create environment");
    env.set_screen_mode(ScreenKind::Game);
    env.exec(
        r#"
        assert(rawget(C_CharacterCreation, 'SetViewingAlteredForm') == nil)
        assert(rawget(C_CharacterCreation, 'IsViewingAlteredForm') == nil)
        assert(rawget(C_CharacterCreation, 'GetCurrentCameraZoom') == nil)
        assert(rawget(C_CharacterCreation, 'SetCameraZoomLevel') == nil)
        assert(rawget(C_CharacterCreation, 'SetModelDressState') == nil)
        assert(rawget(C_CharacterCreation, 'SetSelectedPreviewGearType') == nil)
        "#,
    )
    .expect("altered-form methods are not installed on Game");
    env.set_screen_mode(ScreenKind::CharacterCreate);
    env
}

#[test]
fn altered_form_methods_are_glue_only_and_use_lua_truthiness() {
    let env = character_create_env();
    env.state()
        .borrow_mut()
        .character_create_altered_form_races
        .insert(1);
    env.exec(
        r#"
        local set = rawget(C_CharacterCreation, 'SetViewingAlteredForm')
        local isViewing = rawget(C_CharacterCreation, 'IsViewingAlteredForm')
        assert(type(set) == 'function' and type(isViewing) == 'function')
        assert(select('#', isViewing()) == 1 and isViewing() == false)
        local usage = "bad argument #1 to 'set' (Usage: C_CharacterCreation.SetViewingAlteredForm(isViewingAlteredForm))"
        for _, call in ipairs({
            function() set() end,
            function() set(nil) end,
        }) do
            local ok, message = pcall(call)
            assert(not ok and message:find(usage, 1, true), tostring(message))
        end
        assert(set(0) == nil and isViewing() == true, 'zero is truthy')
        assert(select('#', set({})) == 0 and isViewing() == true, 'table is truthy')
        set(false)
        assert(isViewing() == false)
        "#,
    )
    .expect("altered-form Glue API registration, usage text, truthiness and return count");
}

#[test]
fn altered_form_requires_a_host_supplied_model() {
    let env = character_create_env();
    env.exec(
        r#"
        C_CharacterCreation.SetViewingAlteredForm(true)
        assert(C_CharacterCreation.IsViewingAlteredForm() == false)
        C_CharacterCreation.SetSelectedRace(2)
        assert(C_CharacterCreation.IsViewingAlteredForm() == false)
        C_CharacterCreation.SetSelectedRace(1)
        "#,
    )
    .expect("races without supplied altered models report false");
    assert_eq!(env.state().borrow().character_create_selected_race_id, 1);

    env.state()
        .borrow_mut()
        .character_create_altered_form_races
        .insert(1);
    env.exec("assert(C_CharacterCreation.IsViewingAlteredForm() == false)")
        .expect("a missing-model set request stores false");

    env.exec("C_CharacterCreation.SetViewingAlteredForm(0)")
        .expect("set altered form for a supplied model");
    env.exec("assert(C_CharacterCreation.IsViewingAlteredForm() == true)")
        .expect("the host-supplied model exposes the stored choice");
}

const ALTERED_FORM_WITH_MODELS: &str = r#"
    C_CharacterCreation.SetViewingAlteredForm(true)
    C_CharacterCreation.SetSelectedRace(1)
    assert(C_CharacterCreation.IsViewingAlteredForm() == true, 'same race keeps value')
    C_CharacterCreation.SetSelectedSex(1)
    assert(C_CharacterCreation.IsViewingAlteredForm() == true, 'sex rebuild keeps altered-form value')
    C_CharacterCreation.SetSelectedClass(2)
    assert(C_CharacterCreation.IsViewingAlteredForm() == true, 'class rebuild keeps altered-form value')
    C_CharacterCreation.ResetCharCustomize()
    assert(C_CharacterCreation.IsViewingAlteredForm() == true, 'customization rebuild keeps altered-form value')
    C_CharacterCreation.SetSelectedRace(2)
    assert(C_CharacterCreation.IsViewingAlteredForm() == false, 'actual race change clears value')
"#;

fn set_orc_altered_form_model(env: &WowLuaEnv, available: bool) {
    let state = env.state();
    let mut sim = state.borrow_mut();
    if available {
        sim.character_create_altered_form_races.insert(2);
    } else {
        sim.character_create_altered_form_races.remove(&2);
    }
}

fn assert_rebuild_without_model_clears_altered_form(env: &WowLuaEnv, rebuild: &str) {
    env.exec("C_CharacterCreation.SetViewingAlteredForm(true)")
        .unwrap();
    set_orc_altered_form_model(env, false);
    env.exec(rebuild).unwrap();
    env.exec("assert(C_CharacterCreation.IsViewingAlteredForm() == false)")
        .unwrap();
    set_orc_altered_form_model(env, true);
    env.exec("assert(C_CharacterCreation.IsViewingAlteredForm() == false)")
        .unwrap();
}

fn assert_creation_entry_clears_altered_form(env: &WowLuaEnv) {
    env.exec("C_CharacterCreation.SetViewingAlteredForm(true)")
        .unwrap();
    env.set_screen_mode(ScreenKind::CharacterCreate);
    env.exec("assert(C_CharacterCreation.IsViewingAlteredForm() == false)")
        .unwrap();
    env.exec("C_CharacterCreation.SetViewingAlteredForm(true); C_CharacterCreation.SetInCharacterCreate(true)").unwrap();
    env.exec("assert(C_CharacterCreation.IsViewingAlteredForm() == false)")
        .unwrap();
}

#[test]
fn altered_form_state_tracks_character_create_screen_and_selection_setters() {
    let env = character_create_env();
    env.state()
        .borrow_mut()
        .character_create_altered_form_races
        .extend([1, 2]);
    env.exec(ALTERED_FORM_WITH_MODELS).unwrap();
    env.state().borrow_mut().character_create_reset.races = vec![2];
    for rebuild in [
        "C_CharacterCreation.SetSelectedSex(0)",
        "C_CharacterCreation.ResetCharCustomize()",
        "C_CharacterCreation.SetSelectedClass(1)",
    ] {
        assert_rebuild_without_model_clears_altered_form(&env, rebuild);
    }
    assert_creation_entry_clears_altered_form(&env);
}

#[test]
fn set_blur_enabled_stores_required_lua_truthiness_without_a_getter() {
    let env = character_create_env();
    env.set_screen_mode(ScreenKind::Game);
    let game_api_absent: bool = env
        .eval("return rawget(C_CharacterCreation, 'SetBlurEnabled') == nil")
        .expect("Game screen API should be queryable");
    assert!(game_api_absent);

    env.set_screen_mode(ScreenKind::CharacterSelect);
    let initial_blur_state = env.state().borrow().character_create_blur_enabled;
    env.exec(
        r#"
        local set = rawget(C_CharacterCreation, 'SetBlurEnabled')
        assert(type(set) == 'function')
        assert(rawget(C_CharacterCreation, 'GetBlurEnabled') == nil)
        local usage = "Usage: C_CharacterCreation.SetBlurEnabled(enabled)"
        for _, call in ipairs({ function() set() end, function() set(nil) end }) do
            local ok, message = pcall(call)
            assert(not ok and message:find("bad argument #1", 1, true), tostring(message))
            assert(message:find(usage, 1, true), tostring(message))
        end
        "#,
    )
    .expect("SetBlurEnabled registration and required input errors");
    assert_eq!(
        env.state().borrow().character_create_blur_enabled,
        initial_blur_state
    );

    env.exec(
        r#"
        local set = C_CharacterCreation.SetBlurEnabled
        assert(select('#', set(0)) == 0)
        assert(select('#', set({})) == 0)
        "#,
    )
    .expect("zero and tables are truthy and the setter returns no values");
    assert!(env.state().borrow().character_create_blur_enabled);

    env.exec("assert(select('#', C_CharacterCreation.SetBlurEnabled('')) == 0)")
        .expect("empty strings are truthy and the setter returns no values");
    assert!(env.state().borrow().character_create_blur_enabled);

    env.exec("assert(select('#', C_CharacterCreation.SetBlurEnabled(false)) == 0)")
        .expect("false disables the selected camera profile");
    assert!(!env.state().borrow().character_create_blur_enabled);
}
