//! Integration tests for the shapeshift/stance globals registered in
//! `src/lua_api/globals/real/shapeshift.rs`.
//!
//! Verifies `GetShapeshiftFormInfo`, `GetShapeshiftFormCooldown`, and
//! `CastShapeshiftForm` against `state.shapeshift_forms` /
//! `state.shapeshift_cooldowns`. `GetNumShapeshiftForms` is exercised by
//! `tests/social_probes.rs`.

use wow_ui_sim::client_profile::LEARNS_FROM_CLASS_DATA;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::{ShapeshiftForm, SpellCooldownState};

const WRATH_INFO: bool = cfg!(feature = "client-wrath");

fn env_with_druid_forms() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    {
        let mut state = env.state().borrow_mut();
        state.shapeshift_forms = vec![
            ShapeshiftForm {
                name: "Bear Form".to_string(),
                texture: "Interface/Icons/Ability_Racial_BearForm".to_string(),
                spell_id: 5487,
                is_active: false,
                is_castable: true,
            },
            ShapeshiftForm {
                name: "Cat Form".to_string(),
                texture: "Interface/Icons/Ability_Druid_CatForm".to_string(),
                spell_id: 768,
                is_active: false,
                is_castable: true,
            },
        ];
    }
    env
}

#[test]
fn seeded_paladin_exposes_its_forms() {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    env.publish_tooltip_getters_for_tests();
    env.exec("A_Admin.SetPlayerLevel(22); A_Admin.SetPlayerClass(2)")
        .unwrap();
    let (count, names): (i32, String) = env.eval(PALADIN_AURA_NAMES).unwrap();
    if cfg!(feature = "client-mists") {
        assert_eq!((count, names.as_str()), (1, "Seal of Command"));
        return;
    }
    let expected = if LEARNS_FROM_CLASS_DATA {
        "Devotion Aura,Retribution Aura,Concentration Aura"
    } else {
        "Devotion Aura,Crusader Aura,Concentration Aura"
    };
    assert_eq!((count, names.as_str()), (3, expected));
}

const PALADIN_AURA_NAMES: &str = if WRATH_INFO {
    r#"
        local _, first = GetShapeshiftFormInfo(1)
        local _, second = GetShapeshiftFormInfo(2)
        local _, third = GetShapeshiftFormInfo(3)
        return GetNumShapeshiftForms(), table.concat({first, second, third}, ',')
    "#
} else {
    r#"
        local names = {}
        for i = 1, GetNumShapeshiftForms() do
            local texture, _, _, spellID = GetShapeshiftFormInfo(i)
            local data = C_TooltipInfo.GetShapeshift(i)
            assert(texture and spellID > 0 and data.id == spellID, 'form identity')
            names[i] = data.lines[1].leftText
        end
        return GetNumShapeshiftForms(), table.concat(names, ',')
    "#
};

#[test]
fn get_shapeshift_form_cooldown_invalid_index_returns_zero_state() {
    let env = env_with_druid_forms();
    let (start, duration, enable): (f64, f64, f64) = env
        .eval("return GetShapeshiftFormCooldown(0)")
        .expect("invalid shapeshift cooldown index");

    assert_eq!((start, duration, enable), (0.0, 0.0, 1.0));
}

#[test]
fn get_shapeshift_form_info_reports_all_four_fields() {
    let env = env_with_druid_forms();
    if WRATH_INFO {
        env.exec(
            r#"
            local texture, name, active, castable = GetShapeshiftFormInfo(1)
            assert(select('#', GetShapeshiftFormInfo(1)) == 4)
            assert(texture == [[Interface\Icons\Ability_Racial_BearForm]] and name == 'Bear Form')
            assert(active == nil and castable == 1)
        "#,
        )
        .unwrap();
        return;
    }
    let (texture, is_active, is_castable, spell_id): (String, bool, bool, i32) = env
        .eval("return GetShapeshiftFormInfo(1)")
        .expect("eval GetShapeshiftFormInfo");
    assert_eq!(texture, "Interface/Icons/Ability_Racial_BearForm");
    assert!(!is_active);
    assert!(is_castable);
    assert_eq!(spell_id, 5487);
}

#[test]
fn get_shapeshift_form_info_out_of_range_returns_nil() {
    let env = env_with_druid_forms();
    let is_nil: bool = env.eval("return GetShapeshiftFormInfo(99) == nil").unwrap();
    assert!(is_nil);
}

#[test]
fn get_shapeshift_form_info_zero_index_returns_nil() {
    let env = env_with_druid_forms();
    let result: bool = if WRATH_INFO {
        env.eval("return not pcall(GetShapeshiftFormInfo, 0)")
            .unwrap()
    } else {
        env.eval("return GetShapeshiftFormInfo(0) == nil").unwrap()
    };
    assert!(result, "profile-specific invalid index contract");
}

#[test]
fn get_shapeshift_form_cooldown_defaults_to_zero_with_enable_one() {
    let env = env_with_druid_forms();
    let (start, duration, enable): (f64, f64, f64) = env
        .eval("return GetShapeshiftFormCooldown(1)")
        .expect("eval GetShapeshiftFormCooldown");
    assert_eq!(start, 0.0);
    assert_eq!(duration, 0.0);
    assert_eq!(enable, 1.0, "enable is always 1 when no cooldown");
}

#[test]
fn get_shapeshift_form_cooldown_reads_state_entry() {
    let env = env_with_druid_forms();
    {
        let mut state = env.state().borrow_mut();
        let cooldown = SpellCooldownState {
            start: 100.0,
            duration: 30.0,
        };
        if cfg!(feature = "client-wowforever") {
            state.spell_cooldowns.insert(768, cooldown);
        } else {
            state.shapeshift_cooldowns.insert(2, cooldown);
        }
    }
    let (start, duration, enable): (f64, f64, f64) =
        env.eval("return GetShapeshiftFormCooldown(2)").unwrap();
    assert_eq!(start, 100.0);
    assert_eq!(duration, 30.0);
    assert_eq!(enable, 1.0);
}

#[test]
fn cast_shapeshift_form_activates_target_form() {
    let env = env_with_druid_forms();
    env.exec("CastShapeshiftForm(1)").unwrap();
    let state = env.state().borrow();
    assert!(state.shapeshift_forms[0].is_active);
    assert!(!state.shapeshift_forms[1].is_active);
}

#[test]
fn get_shapeshift_form_reports_active_form_index() {
    let env = env_with_druid_forms();
    {
        let mut state = env.state().borrow_mut();
        state.shapeshift_forms[1].is_active = true;
    }

    let active_index: i32 = env.eval("return GetShapeshiftForm()").unwrap();

    assert_eq!(active_index, 2);
}

#[test]
fn cast_shapeshift_form_clears_previously_active_form() {
    let env = env_with_druid_forms();
    {
        let mut state = env.state().borrow_mut();
        state.shapeshift_forms[1].is_active = true;
    }
    env.exec("CastShapeshiftForm(1)").unwrap();
    let state = env.state().borrow();
    assert!(state.shapeshift_forms[0].is_active);
    assert!(
        !state.shapeshift_forms[1].is_active,
        "previously active form should be cleared"
    );
}

#[test]
fn cast_shapeshift_form_toggles_off_when_already_active() {
    let env = env_with_druid_forms();
    {
        let mut state = env.state().borrow_mut();
        state.shapeshift_forms[0].is_active = true;
    }
    env.exec("CastShapeshiftForm(1)").unwrap();
    let state = env.state().borrow();
    assert!(
        !state.shapeshift_forms[0].is_active,
        "casting current form drops back to humanoid"
    );
}

#[test]
fn cast_shapeshift_form_fires_update_event() {
    let env = env_with_druid_forms();
    let fired: bool = env
        .eval(
            r#"
            local fired = false
            local f = CreateFrame("Frame")
            f:RegisterEvent("UPDATE_SHAPESHIFT_FORM")
            f:SetScript("OnEvent", function() fired = true end)
            CastShapeshiftForm(1)
            return fired
            "#,
        )
        .unwrap();
    assert!(fired, "CastShapeshiftForm must fire UPDATE_SHAPESHIFT_FORM");
}

#[test]
fn cast_shapeshift_form_out_of_range_is_silent_noop() {
    let env = env_with_druid_forms();
    env.exec("CastShapeshiftForm(99)").unwrap();
    let state = env.state().borrow();
    assert!(state.shapeshift_forms.iter().all(|f| !f.is_active));
}
