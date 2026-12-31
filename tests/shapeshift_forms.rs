//! The stance bar of the Classic clients and Forever follows the class, the known spells and
//! the casts. See `docs/specs/shapeshift-forms.md`.
#![cfg(any(
    feature = "client-wrath",
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::cast_completion::tick_casting;

const WARRIOR: i32 = 1;
const PALADIN: i32 = 2;
const ROGUE: i32 = 4;
const SHAMAN: i32 = 7;
#[cfg(feature = "client-mists")]
const MONK: i32 = 10;
const DRUID: i32 = 11;

const BATTLE_STANCE: u32 = 2457;
const DEFENSIVE_STANCE: u32 = 71;
const BERSERKER_STANCE: u32 = 2458;
const GHOST_WOLF: u32 = 2645;
const CAT_FORM: u32 = 768;

fn player(class: i32, level: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    run(
        &env,
        &format!("A_Admin.SetPlayerLevel({level}) A_Admin.SetPlayerClass({class})"),
    );
    {
        // Enough mana for every form.
        let player = &mut env.state().borrow_mut().player;
        player.power_max = 10_000;
        player.power = 10_000;
    }
    env
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("stance bar script");
}

fn cast(env: &WowLuaEnv, spell: u32) {
    run(env, &format!("A_Admin.SetGCD(0) CastSpellByID({spell})"));
}

fn forms(env: &WowLuaEnv) -> Vec<u32> {
    let sim = env.state().borrow();
    sim.shapeshift_forms
        .iter()
        .map(|form| form.spell_id)
        .collect()
}

fn active_form(env: &WowLuaEnv) -> Option<u32> {
    let sim = env.state().borrow();
    let active = sim.shapeshift_forms.iter().find(|form| form.is_active);
    active.map(|form| form.spell_id)
}

#[test]
fn the_forms_are_the_known_spells_in_the_order_of_the_client_data() {
    let stances = [BATTLE_STANCE, DEFENSIVE_STANCE, BERSERKER_STANCE];
    assert_eq!(forms(&player(WARRIOR, 60)), stances);
    assert_eq!(forms(&player(SHAMAN, 60)), [GHOST_WOLF]);
    let bear = if cfg!(feature = "client-mists") {
        5487
    } else {
        9634
    };
    assert_eq!(forms(&player(DRUID, 40)), [bear, 1066, CAT_FORM, 783]);
}

/// A trainer of Mists teaches Swift Flight Form; every other class spell there is automatic.
#[cfg(any(feature = "client-wrath", feature = "client-mists"))]
#[test]
fn swift_flight_form_replaces_flight_form() {
    let flight = |env: &WowLuaEnv| {
        let forms = forms(env);
        (forms.contains(&33943), forms.contains(&40120))
    };
    assert_eq!(flight(&player(DRUID, 69)), (true, false));
    assert_eq!(flight(&player(DRUID, 70)), (false, true));
}

#[test]
fn only_the_last_known_rank_is_a_form() {
    let (class, level, expected) = if cfg!(feature = "client-mists") {
        // Seal of Truth replaces Seal of Command.
        (PALADIN, 42, vec![31801, 20154, 20165])
    } else {
        (PALADIN, 22, vec![643, 7294, 19746])
    };
    assert_eq!(forms(&player(class, level)), expected);
    let stealth = if cfg!(any(feature = "client-wrath", feature = "client-mists")) {
        1784
    } else {
        1787
    };
    assert_eq!(forms(&player(ROGUE, 60)), [stealth]);
}

#[test]
fn a_class_without_forms_has_an_empty_bar() {
    assert!(forms(&player(8, 60)).is_empty());
}

/// INFERRED (clean room answer 540, 3): the server ends the mount.
#[test]
fn the_form_of_a_druid_ends_the_mount_but_a_stance_does_not() {
    let druid = player(DRUID, 40);
    run(&druid, "A_Admin.SetMounted(true)");
    cast(&druid, CAT_FORM);
    assert_eq!(active_form(&druid), Some(CAT_FORM));
    run(&druid, "assert(not IsMounted())");

    let warrior = player(WARRIOR, 60);
    run(&warrior, "A_Admin.SetMounted(true)");
    cast(&warrior, DEFENSIVE_STANCE);
    run(&warrior, "assert(IsMounted())");
}

#[test]
fn a_second_click_leaves_a_form_but_not_a_stance() {
    let druid = player(DRUID, 40);
    cast(&druid, CAT_FORM);
    assert_eq!(active_form(&druid), Some(CAT_FORM));
    // Bear, Aquatic, Cat and Travel Form.
    run(&druid, "CastShapeshiftForm(3)");
    assert_eq!(active_form(&druid), None);

    let warrior = player(WARRIOR, 60);
    run(
        &warrior,
        r#"
        changes = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UPDATE_SHAPESHIFT_FORM")
        frame:SetScript("OnEvent", function() changes = changes + 1 end)
        CastShapeshiftForm(2)
        CastShapeshiftForm(2)
        assert(GetShapeshiftForm() == 2 and changes == 1, changes)
        "#,
    );
}

#[test]
fn a_form_with_a_cast_time_starts_when_the_cast_ends() {
    let env = player(SHAMAN, 60);
    run(&env, "A_Admin.SetManualClock(100)");
    cast(&env, GHOST_WOLF);
    run(&env, "A_Admin.AdvanceTime(5)");
    tick_casting(&env);
    assert_eq!(active_form(&env), Some(GHOST_WOLF));
}

#[test]
fn the_list_event_follows_only_a_changed_list() {
    let env = player(WARRIOR, 60);
    run(
        &env,
        &format!(
            r#"
            local events = {{}}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("SPELLS_CHANGED")
            frame:RegisterEvent("UPDATE_SHAPESHIFT_FORMS")
            frame:SetScript("OnEvent", function(_, event) table.insert(events, event) end)
            local function check(expected)
                local actual = table.concat(events, ",")
                assert(actual == expected, actual)
                wipe(events)
            end
            CastShapeshiftForm(1)
            A_Admin.UnlearnSpell({BERSERKER_STANCE})
            check("SPELLS_CHANGED,UPDATE_SHAPESHIFT_FORMS")
            assert(GetNumShapeshiftForms() == 2 and GetShapeshiftForm() == 1)
            A_Admin.UnlearnSpell(78)
            check("SPELLS_CHANGED")
            A_Admin.LearnSpell({BERSERKER_STANCE})
            check("SPELLS_CHANGED,UPDATE_SHAPESHIFT_FORMS")
            assert(GetNumShapeshiftForms() == 3 and GetShapeshiftForm() == 1)
            "#
        ),
    );
}

#[test]
fn a_new_warrior_is_in_battle_stance() {
    let env = player(WARRIOR, 1);
    assert_eq!(active_form(&env), Some(BATTLE_STANCE));
    let bonus_bar = if cfg!(feature = "client-mists") { 0 } else { 1 };
    run(
        &env,
        &format!(
            "assert(GetShapeshiftForm() == 1 and C_ActionBar.GetBonusBarOffset() == {bonus_bar})"
        ),
    );
    // A new stance or another level does not change the active stance.
    run(
        &env,
        "CastShapeshiftForm(1) A_Admin.SetPlayerLevel(60) CastShapeshiftForm(2)",
    );
    run(&env, "A_Admin.SetPlayerLevel(59)");
    assert_eq!(active_form(&env), Some(DEFENSIVE_STANCE));
    // Without its stance the warrior is in the first known one.
    run(&env, &format!("A_Admin.UnlearnSpell({DEFENSIVE_STANCE})"));
    assert_eq!(active_form(&env), Some(BATTLE_STANCE));
    run(&env, "A_Admin.SetPlayerClass(8)");
    assert_eq!(active_form(&env), None);
}

#[cfg(feature = "client-mists")]
#[test]
fn a_monk_is_in_the_first_known_stance() {
    let env = player(MONK, 60);
    const FIERCE_TIGER: u32 = 103_985;
    assert_eq!(active_form(&env), Some(FIERCE_TIGER));
}

#[test]
fn the_login_sends_the_form_event_only_for_a_character_in_a_form() {
    for (class, expected) in [
        (WARRIOR, "UPDATE_SHAPESHIFT_FORM,PLAYER_LOGIN"),
        (8, "PLAYER_LOGIN"),
    ] {
        let env = player(class, 60);
        run(
            &env,
            r#"
            events = {}
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("UPDATE_SHAPESHIFT_FORM")
            frame:RegisterEvent("PLAYER_LOGIN")
            frame:SetScript("OnEvent", function(_, event) table.insert(events, event) end)
            "#,
        );
        wow_ui_sim::startup::fire_startup_events_headless(&env);
        run(
            &env,
            &format!(
                "local actual = table.concat(events, ',') assert(actual == '{expected}', actual)"
            ),
        );
    }
}
