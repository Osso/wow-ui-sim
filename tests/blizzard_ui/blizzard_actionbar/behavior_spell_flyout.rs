//! Behavior pin: `SpellFlyout:Toggle(button, flyoutID, ...)` opens the
//! hidden flyout, asks the flyout API for slot data, creates one
//! `SpellFlyoutPopupButton` per visible known spell, and closes again when
//! toggled from the same button.

use crate::common;
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
#[cfg(feature = "client-ptr")]
use wow_ui_sim::loader::BlizzardAddonOverride;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{SpellFlyoutInfo, SpellFlyoutSlot};

const ROOT: &str = "Blizzard_ActionBar";
#[cfg(feature = "client-ptr")]
const STARTUP_OVERRIDES: &[BlizzardAddonOverride<'static>] = &[BlizzardAddonOverride {
    addon: ROOT,
    extra_roots: &["Blizzard_GamepadSharedUtility"],
}];
const FLYOUT_ID: u32 = 7001;
const FIRST_SPELL_ID: u32 = 19750;
const SECOND_SPELL_ID: u32 = 35395;
#[cfg(feature = "client-retail")]
const NAMED_CALL_PET_SPELL_ID: u32 = 901001;
#[cfg(feature = "client-retail")]
const EMPTY_NAME_CALL_PET_SPELL_ID: u32 = 901002;
#[cfg(feature = "client-retail")]
const MISSING_NAME_CALL_PET_SPELL_ID: u32 = 901003;
#[cfg(feature = "client-retail")]
const UNMAPPED_CALL_PET_SPELL_ID: u32 = 901004;
#[cfg(feature = "client-retail")]
const INVALID_INDEX_CALL_PET_SPELL_ID: u32 = 901005;

post_wrath_ui_fixture! {
#[cfg(not(feature = "client-ptr"))]
#[test]
fn spell_flyout_toggle_shows_populates_and_hides_from_same_button() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        seed_spell_flyout(env);
        install_test_flyout_button(env);

        assert_flyout_hidden_by_default(env);
        toggle_spell_flyout(env);
        assert_flyout_shown_with_seeded_spells(env);
        toggle_spell_flyout(env);
        assert_flyout_hidden_after_second_toggle(env);
    });
    }
}

#[cfg(feature = "client-ptr")]
#[test]
fn spell_flyout_toggle_shows_populates_and_hides_from_same_button() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], STARTUP_OVERRIDES, |env, _loaded| {
        seed_spell_flyout(env);
        install_test_flyout_button(env);

        assert_flyout_hidden_by_default(env);
        toggle_spell_flyout(env);
        assert_flyout_shown_with_seeded_spells(env);
        toggle_spell_flyout(env);
        assert_flyout_hidden_after_second_toggle(env);
    });
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn spell_flyout_filters_call_pet_slots_using_supplied_names() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == ROOT));
        assert_spell_flyout_toggle_is_original(env);
        seed_call_pet_flyout(env);
        install_test_flyout_button(env);
        apply_call_pet_wrong_producer_overlay(env);
        toggle_spell_flyout(env);
        assert_call_pet_flyout_results(env);
    });
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn spell_flyout_consumer_preserves_slots_without_call_pet_catalog() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, loaded| {
        assert!(loaded.iter().any(|name| name == ROOT));
        seed_spell_flyout(env);
        install_test_flyout_button(env);
        toggle_spell_flyout(env);
        // Preservation only: SpellFlyout.lua:270 tests the first result's
        // truthiness, so zero values and two nils have the same consumer effect.
        assert_flyout_shown_with_seeded_spells(env);
    });
    }
}

#[cfg(feature = "client-retail")]
#[test]
fn spell_flyout_count_accepts_numeric_string_display_limit() {
    test_timeout! {
    with_blizzard_addon_startup_shape(&[ROOT], &[], |env, _loaded| {
        let updated: bool = env
            .eval(
                r#"
                local countText = {}
                function countText:SetText(value)
                    self.value = value
                end
                _G.SpellFlyoutNativeCountProbeCount = countText

                local button = {
                    spellID = 19750,
                    maxDisplayCount = "9999",
                }
                function button:GetName()
                    return "SpellFlyoutNativeCountProbe"
                end

                local succeeded = pcall(SpellFlyoutPopupButtonMixin.UpdateCount, button)
                return succeeded and type(countText.value) == "string"
                "#,
            )
            .expect("the selected Retail SpellFlyout consumer should run");

        assert!(
            updated,
            "SpellFlyoutPopupButtonMixin:UpdateCount must accept a native numeric-string maximum"
        );
    });
    }
}
}

fn seed_spell_flyout(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.known_spells.insert(FIRST_SPELL_ID);
    state.known_spells.insert(SECOND_SPELL_ID);
    state.spell_flyouts.insert(
        FLYOUT_ID,
        SpellFlyoutInfo {
            name: "Test flyout".to_string(),
            description: "Seeded ActionBar flyout".to_string(),
            is_known: true,
            texture_id: None,
            slots: vec![
                SpellFlyoutSlot {
                    spell_id: FIRST_SPELL_ID,
                    override_spell_id: FIRST_SPELL_ID,
                    is_known: true,
                    spell_name: Some("Flash of Light".to_string()),
                    spec_id: Some(0),
                },
                SpellFlyoutSlot {
                    spell_id: SECOND_SPELL_ID,
                    override_spell_id: SECOND_SPELL_ID,
                    is_known: true,
                    spell_name: Some("Crusader Strike".to_string()),
                    spec_id: Some(0),
                },
            ],
        },
    );
}

#[cfg(feature = "client-retail")]
fn seed_call_pet_flyout(env: &WowLuaEnv) {
    seed_call_pet_inputs(env);
    seed_call_pet_slots(env);
}

#[cfg(feature = "client-retail")]
fn seed_call_pet_inputs(env: &WowLuaEnv) {
    let mut state = env.state().borrow_mut();
    state.call_pet_spell_indices.extend([
        (NAMED_CALL_PET_SPELL_ID, 0),
        (EMPTY_NAME_CALL_PET_SPELL_ID, 1),
        (MISSING_NAME_CALL_PET_SPELL_ID, 2),
        (INVALID_INDEX_CALL_PET_SPELL_ID, 5),
    ]);
    state.player_call_pet_names = vec![Some("Kado".to_string()), Some(String::new()), None];
    state.known_spells.extend([
        NAMED_CALL_PET_SPELL_ID,
        EMPTY_NAME_CALL_PET_SPELL_ID,
        MISSING_NAME_CALL_PET_SPELL_ID,
        UNMAPPED_CALL_PET_SPELL_ID,
        INVALID_INDEX_CALL_PET_SPELL_ID,
    ]);
}

#[cfg(feature = "client-retail")]
fn seed_call_pet_slots(env: &WowLuaEnv) {
    let slots = [
        NAMED_CALL_PET_SPELL_ID,
        EMPTY_NAME_CALL_PET_SPELL_ID,
        MISSING_NAME_CALL_PET_SPELL_ID,
        UNMAPPED_CALL_PET_SPELL_ID,
        INVALID_INDEX_CALL_PET_SPELL_ID,
    ]
    .map(call_pet_flyout_slot)
    .to_vec();
    env.state().borrow_mut().spell_flyouts.insert(
        FLYOUT_ID,
        SpellFlyoutInfo {
            name: "Call-pet test flyout".to_string(),
            description: "Explicit call-pet inputs".to_string(),
            is_known: true,
            texture_id: None,
            slots,
        },
    );
}

#[cfg(feature = "client-retail")]
fn call_pet_flyout_slot(spell_id: u32) -> SpellFlyoutSlot {
    SpellFlyoutSlot {
        spell_id,
        override_spell_id: spell_id,
        is_known: true,
        spell_name: Some("Fixture call-pet spell".to_string()),
        spec_id: Some(0),
    }
}

#[cfg(feature = "client-retail")]
fn apply_call_pet_wrong_producer_overlay(env: &WowLuaEnv) {
    let Ok(path) = std::env::var("WOW_SIM_CALL_PET_WRONG_PRODUCER_OVERLAY") else {
        return;
    };
    let overlay = std::fs::read_to_string(path).expect("call-pet overlay should be readable");
    env.exec(&overlay)
        .expect("call-pet overlay should leave the producer callable");
}

#[cfg(feature = "client-retail")]
fn assert_spell_flyout_toggle_is_original(env: &WowLuaEnv) {
    let source: String = env
        .eval("return debug.getinfo(SpellFlyoutMixin.Toggle, 'S').source")
        .expect("SpellFlyout source probe must run");
    assert!(
        source.contains("SpellFlyout.lua"),
        "Toggle must come from the selected Shared/SpellFlyout.lua consumer: {source}"
    );
}

#[cfg(feature = "client-retail")]
fn assert_call_pet_flyout_results(env: &WowLuaEnv) {
    let (is_shown, first_spell_id, second_spell_id, third_spell_id, fourth_visible) =
        observe_call_pet_flyout_buttons(env);
    assert!(is_shown, "SpellFlyout should open");
    assert_eq!(first_spell_id, NAMED_CALL_PET_SPELL_ID as i64);
    assert_eq!(second_spell_id, UNMAPPED_CALL_PET_SPELL_ID as i64);
    assert_eq!(third_spell_id, INVALID_INDEX_CALL_PET_SPELL_ID as i64);
    assert!(
        !fourth_visible,
        "nameless call-pet entries should be hidden"
    );
    assert_call_pet_api_results(env);
}

#[cfg(feature = "client-retail")]
fn observe_call_pet_flyout_buttons(env: &WowLuaEnv) -> (bool, i64, i64, i64, bool) {
    env.eval(
        r#"
        local function visible_spell_id(index)
            local button = _G["SpellFlyoutPopupButton" .. index]
            if button and button:IsShown() then return button.spellID end
            return -1
        end
        return SpellFlyout:IsShown() == true,
               visible_spell_id(1), visible_spell_id(2), visible_spell_id(3),
               visible_spell_id(4) ~= -1
        "#,
    )
    .expect("call-pet results should reach the original flyout")
}

#[cfg(feature = "client-retail")]
fn assert_call_pet_api_results(env: &WowLuaEnv) {
    let results_match: bool = env
        .eval(
            r##"
            local named_count = select("#", GetCallPetSpellInfo(901001))
            local named_index, named_name = GetCallPetSpellInfo(901001)
            local empty_count = select("#", GetCallPetSpellInfo(901002))
            local empty_index, empty_name = GetCallPetSpellInfo(901002)
            local missing_count = select("#", GetCallPetSpellInfo(901003))
            local missing_index, missing_name = GetCallPetSpellInfo(901003)
            local unmapped_count = select("#", GetCallPetSpellInfo(901004))
            local invalid_index_count = select("#", GetCallPetSpellInfo(901005))
            return named_count == 2 and named_index == 0 and named_name == "Kado"
                and empty_count == 2 and empty_index == 1 and empty_name == ""
                and missing_count == 2 and missing_index == 2 and missing_name == nil
                and unmapped_count == 0 and invalid_index_count == 0
            "##,
        )
        .expect("call-pet API result probe should run");

    assert!(
        results_match,
        "call-pet API arity and values should match host inputs"
    );
}

fn install_test_flyout_button(env: &WowLuaEnv) {
    let installed: bool = env
        .eval(
            r#"
            local button = CreateFrame(
                "Button",
                "SpellFlyoutBehaviorButton",
                UIParent,
                "FlyoutButtonTemplate"
            )
            button:SetSize(36, 36)
            button:SetPoint("CENTER")
            button:SetPopupDirection("RIGHT")
            button:SetPopup(SpellFlyout)
            return SpellFlyoutBehaviorButton ~= nil
                and button:GetPopup() == SpellFlyout
                and button:GetPopupDirection() == "RIGHT"
            "#,
        )
        .expect("test flyout button installation must run cleanly");
    assert!(installed, "test flyout button must be available globally");
}

fn toggle_spell_flyout(env: &WowLuaEnv) {
    let toggled: bool = env
        .eval(&format!(
            "SpellFlyout:Toggle(SpellFlyoutBehaviorButton, {FLYOUT_ID}, true, 0, false); return true"
        ))
        .expect("SpellFlyout:Toggle must run cleanly");
    assert!(
        toggled,
        "SpellFlyout:Toggle must complete without Lua errors"
    );
}

fn assert_flyout_hidden_by_default(env: &WowLuaEnv) {
    let is_shown: bool = env
        .eval("return SpellFlyout:IsShown() == true")
        .expect("SpellFlyout default visibility probe must run cleanly");
    assert!(!is_shown, "SpellFlyout must start hidden");
}

#[cfg(not(any(feature = "client-ptr", feature = "client-wowforever")))]
fn assert_flyout_shown_with_seeded_spells(env: &WowLuaEnv) {
    let (is_shown, first_id, second_id, third_visible): (bool, i64, i64, bool) = env
        .eval(
            r#"
            local first = SpellFlyoutPopupButton1
            local second = SpellFlyoutPopupButton2
            local third = SpellFlyoutPopupButton3
            return SpellFlyout:IsShown() == true,
                   first and first:IsShown() and first.spellID or -1,
                   second and second:IsShown() and second.spellID or -1,
                   third and third:IsShown() == true or false
            "#,
        )
        .expect("SpellFlyout populated-button probe must run cleanly");

    assert!(is_shown, "first toggle must show SpellFlyout");
    assert_eq!(first_id, FIRST_SPELL_ID as i64);
    assert_eq!(second_id, SECOND_SPELL_ID as i64);
    assert!(
        !third_visible,
        "flyout must render exactly two seeded spell buttons"
    );
}

// Forever Shared/SpellFlyout.lua:214-215,338-339 creates unnamed pooled
// buttons in self.buttons, rather than Retail's numbered global buttons.
#[cfg(any(feature = "client-ptr", feature = "client-wowforever"))]
fn assert_flyout_shown_with_seeded_spells(env: &WowLuaEnv) {
    let (is_shown, button_count, first_id, second_id): (bool, i64, i64, i64) = env
        .eval(
            r#"
            local buttons = SpellFlyout.buttons or {}
            local first = buttons[1]
            local second = buttons[2]
            return SpellFlyout:IsShown() == true,
                   #buttons,
                   first and first:IsShown() and first.spellID or -1,
                   second and second:IsShown() and second.spellID or -1
            "#,
        )
        .expect("SpellFlyout populated-button probe must run cleanly");

    assert!(is_shown, "first toggle must show SpellFlyout");
    assert_eq!(
        button_count, 2,
        "flyout must render two seeded spell buttons"
    );
    assert_eq!(first_id, FIRST_SPELL_ID as i64);
    assert_eq!(second_id, SECOND_SPELL_ID as i64);
}

fn assert_flyout_hidden_after_second_toggle(env: &WowLuaEnv) {
    let is_shown: bool = env
        .eval("return SpellFlyout:IsShown() == true")
        .expect("SpellFlyout post-toggle visibility probe must run cleanly");
    assert!(
        !is_shown,
        "second toggle from the same flyout button must hide SpellFlyout"
    );
}
