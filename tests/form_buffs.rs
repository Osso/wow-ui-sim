//! The active form of the stance bar and its buff always agree, and `IsStealthed` counts Prowl.
//! See `docs/specs/shapeshift-forms.md`.

use wow_ui_sim::lua_api::WowLuaEnv;

const CAT_FORM: u32 = 768;

/// The probe collects the events and reads the form, the buff and the stealth state.
const PROBE: &str = r#"
    CAT_FORM, PROWL = 768, 5215
    events = {}
    local frame = CreateFrame("Frame")
    frame:RegisterEvent("UPDATE_SHAPESHIFT_FORM")
    frame:RegisterEvent("UPDATE_STEALTH")
    frame:RegisterEvent("UNIT_AURA")
    frame:SetScript("OnEvent", function(_, event) table.insert(events, event) end)
    function has_buff(spell)
        return C_UnitAuras.GetPlayerAuraBySpellID(spell) ~= nil
    end
    function cast(spell)
        A_Admin.SetGCD(0)
        CastSpellByID(spell)
    end
    function check_events(expected)
        local actual = table.concat(events, ",")
        assert(actual == expected, actual)
        wipe(events)
    end
    function check_form(spell, is_active)
        assert((GetShapeshiftForm() ~= 0) == is_active, GetShapeshiftForm())
        assert(has_buff(spell) == is_active, "the buff disagrees with the button")
    end
"#;

fn player(class: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(
        &env,
        &format!("A_Admin.SetPlayerLevel(60) A_Admin.SetPlayerClass({class}) A_Admin.ClearBuffs()"),
    );
    {
        // Enough mana for every form.
        let player = &mut env.state().borrow_mut().player;
        player.power_max = 10_000;
        player.power = 10_000;
    }
    run(&env, PROBE);
    env
}

fn druid() -> WowLuaEnv {
    let env = player(11);
    run(
        &env,
        "A_Admin.LearnSpell(CAT_FORM) A_Admin.LearnSpell(PROWL) wipe(events)",
    );
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("form buff script");
}

fn active_form(env: &WowLuaEnv) -> Option<u32> {
    let sim = env.state().borrow();
    let active = sim.shapeshift_forms.iter().find(|form| form.is_active);
    active.map(|form| form.spell_id)
}

#[test]
fn a_second_cast_removes_the_form_and_its_buff() {
    let env = druid();
    run(
        &env,
        r#"
        cast(CAT_FORM)
        check_form(CAT_FORM, true)
        check_events("UPDATE_SHAPESHIFT_FORM,UNIT_AURA")
        cast(CAT_FORM)
        check_form(CAT_FORM, false)
        check_events("UPDATE_SHAPESHIFT_FORM,UNIT_AURA")
        "#,
    );
}

#[test]
fn the_form_ends_with_its_buff_and_starts_with_it() {
    let env = druid();
    run(
        &env,
        r#"
        cast(CAT_FORM)
        A_Admin.RemoveBuff(CAT_FORM)
        check_form(CAT_FORM, false)
        A_Admin.AddBuff(CAT_FORM, "Cat Form", "132115", 0, 0)
        check_form(CAT_FORM, true)
        A_Admin.ClearBuffs()
        check_form(CAT_FORM, false)
        "#,
    );
    assert_eq!(active_form(&env), None);
}

#[test]
fn a_form_that_the_player_unlearns_takes_its_buff() {
    // Retail and PTR keep a fixed list for each class.
    if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        return;
    }
    let env = druid();
    run(
        &env,
        "cast(CAT_FORM) A_Admin.UnlearnSpell(CAT_FORM) check_form(CAT_FORM, false)",
    );
}

#[test]
fn a_change_of_class_takes_the_form_and_its_buff() {
    let env = druid();
    run(
        &env,
        "cast(CAT_FORM) A_Admin.SetPlayerClass(8) check_form(CAT_FORM, false)",
    );
}

#[test]
fn prowl_is_stealth_beside_cat_form() {
    let env = druid();
    run(
        &env,
        r#"
        cast(CAT_FORM)
        wipe(events)
        cast(PROWL)
        check_form(CAT_FORM, true)
        assert(IsStealthed() and SecureCmdOptionParse("[stealth] yes; no") == "yes")
        check_events("UPDATE_STEALTH,UNIT_AURA")
        cast(PROWL)
        assert(not IsStealthed() and not has_buff(PROWL))
        check_events("UPDATE_STEALTH,UNIT_AURA")
        cast(PROWL)
        cast(CAT_FORM)
        assert(not IsStealthed() and not has_buff(PROWL))
        "#,
    );
    assert_eq!(active_form(&env), None);
}

#[test]
fn a_rogue_changes_the_stealth_state_with_the_form() {
    let env = player(4);
    run(
        &env,
        r#"
        wipe(events)
        CastShapeshiftForm(1)
        assert(IsStealthed())
        check_events("UPDATE_SHAPESHIFT_FORM,UPDATE_STEALTH,UNIT_AURA")
        "#,
    );
}

/// The buff of a lower rank leaves the button of the last rank inactive.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn a_lower_rank_replaces_the_buff_of_the_last_rank() {
    let env = player(2);
    run(
        &env,
        r#"
        CastShapeshiftForm(1)
        assert(GetShapeshiftForm() == 1)
        A_Admin.LearnSpell(465)
        cast(465)
        assert(GetShapeshiftForm() == 0 and has_buff(465))
        CastShapeshiftForm(1)
        assert(GetShapeshiftForm() == 1 and not has_buff(465))
        "#,
    );
}

fn buff_instances(env: &WowLuaEnv, spell: i32) -> Vec<i32> {
    let sim = env.state().borrow();
    let buffs = sim.player.buffs.iter();
    buffs
        .filter(|aura| aura.spell_id == spell)
        .map(|aura| aura.aura_instance_id)
        .collect()
}

/// Devotion Aura, or Aspect of the Hawk on Mists: on the stance bar without a form.
#[test]
fn a_second_cast_keeps_an_aura() {
    let (class, spell) = if cfg!(feature = "client-mists") {
        (3, 13165)
    } else {
        (2, 465)
    };
    let env = player(class);
    let cast = format!("A_Admin.LearnSpell({spell}) cast({spell})");
    run(&env, &cast);
    let first = buff_instances(&env, spell);
    assert_eq!(first.len(), 1);
    run(&env, &cast);
    assert_eq!(buff_instances(&env, spell), first);
}

#[cfg(any(feature = "client-retail", feature = "client-ptr"))]
#[test]
fn cancel_shapeshift_form_leaves_a_form_and_keeps_an_aura() {
    run(
        &player(2),
        "cast(465) CancelShapeshiftForm() check_form(465, true)",
    );
    run(
        &druid(),
        "cast(CAT_FORM) CancelShapeshiftForm() check_form(CAT_FORM, false)",
    );
}

#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]
#[test]
fn a_lower_rank_of_stealth_is_the_form_stealth() {
    let env = player(4);
    run(
        &env,
        r#"
        local STEALTH_RANK_1 = 1784
        A_Admin.LearnSpell(STEALTH_RANK_1)
        cast(STEALTH_RANK_1)
        assert(IsStealthed() and has_buff(STEALTH_RANK_1))
        assert(GetNumShapeshiftForms() == 1 and GetShapeshiftForm() == 2, GetShapeshiftForm())
        assert(GetShapeshiftFormID() == 30 and C_ActionBar.GetBonusBarOffset() == 1)
        assert(SecureCmdOptionParse("[form:2,stealth] yes; no") == "yes")
        cast(STEALTH_RANK_1)
        assert(not IsStealthed() and GetShapeshiftForm() == 0)
        assert(C_ActionBar.GetBonusBarOffset() == 0)
        "#,
    );
}

/// Dire Bear Form (9634) replaces Bear Form (5487) at level 40.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-retail",
    feature = "client-ptr"
)))]
#[test]
fn a_new_rank_takes_the_place_of_the_active_form() {
    let env = player(11);
    run(
        &env,
        r#"
        A_Admin.SetPlayerLevel(39)
        cast(5487)
        check_form(5487, true)
        assert(UnitPowerType("player") == 1)
        wipe(events)
        A_Admin.SetPlayerLevel(40)
        check_form(9634, true)
        check_events("UPDATE_SHAPESHIFT_FORM,UNIT_AURA")
        assert(not has_buff(5487) and UnitPowerType("player") == 1)
        assert(C_ActionBar.GetBonusBarOffset() == 3)
        "#,
    );
    assert_eq!(active_form(&env), Some(9634));
}

/// The spell data of Mists, Retail and PTR names no needed form.
#[test]
fn prowl_needs_cat_form_where_the_spell_data_says_so() {
    let needs_cat_form = !cfg!(any(
        feature = "client-mists",
        feature = "client-retail",
        feature = "client-ptr"
    ));
    let env = druid();
    run(
        &env,
        &format!(
            r#"
            local failed = 0
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("UNIT_SPELLCAST_FAILED")
            frame:SetScript("OnEvent", function() failed = failed + 1 end)
            cast(PROWL)
            local is_stealthed = IsStealthed() and true or false
            assert(is_stealthed == not {needs_cat_form} and has_buff(PROWL) == is_stealthed)
            assert(failed == ({needs_cat_form} and 1 or 0), failed)
            "#
        ),
    );
}

#[test]
fn a_buff_without_a_form_keeps_the_power_of_the_host() {
    run(
        &druid(),
        r#"
        A_Admin.SetPlayerPower(50, 100, 3)
        A_Admin.AddBuff(1459, "Arcane Intellect", "135932", 0, 0)
        A_Admin.RemoveBuff(1459)
        assert(UnitPowerType("player") == 3 and UnitPower("player") == 50)
        "#,
    );
}

/// Bear Form (5487) is a lower rank here, so only its buff holds the form.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-retail",
    feature = "client-ptr"
)))]
#[test]
fn an_unlisted_form_ends_with_its_buff() {
    run(
        &druid(),
        r#"
        A_Admin.LearnSpell(5487)
        cast(5487)
        assert(UnitPowerType("player") == 1 and C_ActionBar.GetBonusBarOffset() == 3)
        A_Admin.RemoveBuff(5487)
        assert(UnitPowerType("player") == 0 and C_ActionBar.GetBonusBarOffset() == 0)
        assert(GetShapeshiftForm() == 0)
        "#,
    );
}
