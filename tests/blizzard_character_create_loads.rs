#![cfg(feature = "client-retail")]
use std::path::PathBuf;

use wow_ui_sim::loader::discover_blizzard_addons_for_screen;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::paths::default_blizzard_ui_addons_path;
use wow_ui_sim::screen::ScreenKind;
use wow_ui_sim::startup::settle_headless_startup;

fn blizzard_ui_dir() -> std::path::PathBuf {
    default_blizzard_ui_addons_path().expect("Blizzard UI cache should be synced")
}

fn load_character_create_screen() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("Failed to create Lua environment");
    env.set_screen_size(1024.0, 768.0);
    env.set_screen_mode(ScreenKind::CharacterCreate);

    {
        let mut state = env.state().borrow_mut();
        state.addon_base_paths = vec![blizzard_ui_dir()];
    }

    wow_ui_sim::xml::register_intrinsic_templates();

    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::CharacterCreate);
    for (name, toc_path) in &addons {
        load_addon(&env.loader_env(), toc_path)
            .unwrap_or_else(|err| panic!("[load {name}] FAILED: {err}"));
    }

    env.apply_post_load_workarounds();
    settle_headless_startup(&env);
    env
}

#[test]
fn blizzard_character_create_addon_is_discovered_for_glue_screen() {
    let ui = blizzard_ui_dir();
    let addons = discover_blizzard_addons_for_screen(&ui, ScreenKind::CharacterCreate);
    let names: Vec<&str> = addons.iter().map(|(name, _)| name.as_str()).collect();

    assert!(
        names.contains(&"Blizzard_CharacterCreate"),
        "Blizzard_CharacterCreate (## AllowLoad: Glue) should appear in the CharacterCreate screen addon set; got: {names:?}"
    );
    assert!(
        names.contains(&"Blizzard_CharacterCustomize"),
        "Blizzard_CharacterCustomize (RequiredDep of Blizzard_CharacterCreate) should also be discovered; got: {names:?}"
    );
}

#[test]
fn blizzard_character_create_loads_on_character_create_screen() {
    let env = load_character_create_screen();

    let mixins_present: bool = env
        .eval(
            "return type(CharacterCreateMixin) == 'table' \
                and type(CharacterCreateRaceAndClassMixin) == 'table' \
                and type(CharacterCreateNavButtonMixin) == 'table' \
                and type(CharacterCreateNavForwardButtonMixin) == 'table' \
                and type(CharacterCreateClassButtonMixin) == 'table' \
                and type(CharacterCreateRaceButtonMixin) == 'table' \
                and type(CharacterCreateSpecButtonMixin) == 'table' \
                and type(CharacterCreateFactionHeaderMixin) == 'table' \
                and type(ClassTrialCheckButtonMixin) == 'table' \
                and type(CharacterCreateFrameRacialAbilityMixin) == 'table' \
                and type(CharacterCreateRacialAbilityListMixin) == 'table' \
                and type(CharacterCreateEditBoxMixin) == 'table' \
                and type(CharacterCreateNameAvailabilityStateMixin) == 'table' \
                and type(CharacterCreateRandomNameButtonMixin) == 'table' \
                and type(CharacterCreateClassTrialSpecsMixin) == 'table' \
                and type(CharacterCreateZoneChoiceMixin) == 'table' \
                and type(CharacterCreateStartingZoneMixin) == 'table' \
                and type(CharacterCreateStartingZoneArtMixin) == 'table' \
                and type(CharacterCreateStartingZoneButtonMixin) == 'table'",
        )
        .expect("mixin query should succeed");
    assert!(
        mixins_present,
        "Blizzard_CharacterCreate mixin tables should be defined after load"
    );

    let tooltip_present: bool = env
        .eval("return CharCreateTooltip ~= nil")
        .expect("CharCreateTooltip query should succeed");
    assert!(
        tooltip_present,
        "CharCreateTooltip (declared in Blizzard_CharacterCreate.xml) should be defined"
    );
}

#[test]
fn original_name_availability_shows_the_supplied_rejection_tooltip() {
    let env = load_character_create_screen();
    let cases = [
        ("A", "CHAR_NAME_TOO_SHORT"),
        ("Ari7", "CHAR_NAME_INVALID_CHARACTER"),
    ];
    let status = "CharacterCreateFrame.NameChoiceFrame.EditBox.NameAvailabilityState";
    let mut observed = Vec::new();
    for (name, reason) in cases {
        env.exec(&format!(
            "{status}:SetCheckDelaySeconds(0); {status}:CheckName('{name}')"
        ))
        .unwrap();
        wow_ui_sim::startup::process_pending_timers(&env);
        let text: String = env
            .eval(&format!("return {status}:NarrationGetName() or ''"))
            .unwrap();
        let expected: String = env.eval(&format!("return {reason}")).unwrap();
        assert!(!expected.is_empty());
        observed.push((text, expected));
    }
    assert!(
        observed.iter().all(|(text, expected)| text == expected),
        "rejection tooltips: {observed:?}"
    );
}

#[test]
fn original_name_check_shows_the_delayed_availability_result() {
    let env = load_character_create_screen();
    let edit_box = "CharacterCreateFrame.NameChoiceFrame.EditBox";
    let status = format!("{edit_box}.NameAvailabilityState");
    // The stock screen shows the name box in its last step only; a hidden edit box gets no
    // OnTextChanged.
    env.exec(&format!(
        "CharacterCreateFrame.NameChoiceFrame:Show() {status}:SetCheckDelaySeconds(0)"
    ))
    .unwrap();
    for (name, reason) in [
        ("Arianna", "CHAR_CREATE_NAME_AVILABLE"),
        ("lightbringer", "CHAR_CREATE_NAME_IN_USE"),
    ] {
        env.exec(&format!("{edit_box}:SetText('{name}')")).unwrap();
        env.fire_on_update(0.016).unwrap();
        // The stock check delay, then the server result.
        wow_ui_sim::startup::process_pending_timers(&env);
        let (text, expected): (String, String) = env
            .eval(&format!(
                "return {status}:NarrationGetName() or '', {reason}"
            ))
            .unwrap();
        assert_eq!(text, expected, "{name}");
    }
}
