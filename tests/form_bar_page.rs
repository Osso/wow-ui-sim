//! A form shows its bonus bar page. See `docs/specs/shapeshift-forms.md`.

use crate::common::restricted_addon_env;
use wow_ui_sim::lua_api::WowLuaEnv;

const WARRIOR: i32 = 1;
const PALADIN: i32 = 2;
const ROGUE: i32 = 4;
const DRUID: i32 = 11;

const CAT_FORM: u32 = 768;
const BEAR_FORM: u32 = 5487;
const DIRE_BEAR_FORM: u32 = 9634;
const TRAVEL_FORM: u32 = 783;

/// Records the events of a form change with the bonus bar offset at that time.
const EVENTS: &str = r#"
    local events = {}
    local frame = CreateFrame("Frame")
    frame:RegisterEvent("UNIT_DISPLAYPOWER")
    frame:RegisterEvent("UPDATE_SHAPESHIFT_FORM")
    frame:RegisterEvent("UPDATE_BONUS_ACTIONBAR")
    frame:SetScript("OnEvent", function(_, event)
        table.insert(events, event .. C_ActionBar.GetBonusBarOffset())
    end)
    function check_events(expected)
        local actual = table.concat(events, ",")
        assert(actual == expected, actual .. " instead of " .. expected)
        wipe(events)
    end
"#;

fn player(class: i32) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create env");
    set_class(&env, class);
    run(&env, EVENTS);
    env
}

fn set_class(env: &WowLuaEnv, class: i32) {
    run(
        env,
        &format!("A_Admin.SetPlayerLevel(60) A_Admin.SetPlayerClass({class})"),
    );
}

fn run(env: &WowLuaEnv, lua: &str) {
    env.exec(lua).expect("bonus bar script");
}

fn next_frame(env: &WowLuaEnv) {
    env.fire_on_update(0.3).expect("next frame");
}

/// A click on the stance button of the spell.
fn click(env: &WowLuaEnv, spell: u32) {
    let index = {
        let sim = env.state().borrow();
        let mut forms = sim.shapeshift_forms.iter();
        forms.position(|form| form.spell_id == spell)
    };
    let index = index.expect("the spell is on the stance bar") + 1;
    run(env, &format!("CastShapeshiftForm({index})"));
}

#[track_caller]
fn check_bar(env: &WowLuaEnv, offset: i32, form_id: Option<i32>) {
    let actual: (bool, i32, i32, Option<i32>) = env
        .eval(
            r#"
            return C_ActionBar.HasBonusActionBar(), C_ActionBar.GetBonusBarIndex(),
                C_ActionBar.GetBonusBarOffset(), GetShapeshiftFormID()
            "#,
        )
        .expect("read the bonus bar");
    let index = if offset == 0 { 0 } else { 6 + offset };
    assert_eq!(actual, (offset != 0, index, offset, form_id));
}

fn bear() -> (u32, i32) {
    let dire_bear = !cfg!(any(
        feature = "client-mists",
        feature = "client-retail",
        feature = "client-ptr"
    ));
    if dire_bear {
        (DIRE_BEAR_FORM, 8)
    } else {
        (BEAR_FORM, 5)
    }
}

#[test]
fn a_druid_form_shows_its_page_until_the_second_cast() {
    let env = player(DRUID);
    let (bear, bear_id) = bear();
    check_bar(&env, 0, None);
    for (spell, offset, form_id) in [(CAT_FORM, 1, 1), (bear, 3, bear_id), (TRAVEL_FORM, 0, 3)] {
        click(&env, spell);
        check_bar(&env, offset, Some(form_id));
    }
    click(&env, TRAVEL_FORM);
    check_bar(&env, 0, None);
}

#[test]
fn stealth_shows_the_first_bonus_page() {
    let env = player(ROGUE);
    run(&env, "CastShapeshiftForm(1)");
    check_bar(&env, 1, Some(30));
    run(&env, "CastShapeshiftForm(1)");
    check_bar(&env, 0, None);
}

/// Mists: the stances are forms without a page. Retail and PTR: they are no forms.
#[test]
fn the_stances_follow_the_client_data() {
    let env = player(WARRIOR);
    for index in 1..=3 {
        run(&env, &format!("CastShapeshiftForm({index})"));
        match () {
            () if cfg!(any(feature = "client-retail", feature = "client-ptr")) => {
                check_bar(&env, 0, None);
            }
            () if cfg!(feature = "client-mists") => check_bar(&env, 0, Some(16 + index)),
            () => check_bar(&env, index, Some(16 + index)),
        }
    }
}

/// The auras and seals of the paladin are on the stance bar, but are no forms.
#[test]
fn a_paladin_aura_has_a_position_and_no_form() {
    let env = player(PALADIN);
    run(
        &env,
        "CastShapeshiftForm(2) assert(GetShapeshiftForm() == 2 and GetShapeshiftForm(true) == 0)",
    );
    check_bar(&env, 0, None);
}

#[test]
fn the_page_event_comes_with_the_next_frame() {
    let env = player(DRUID);
    click(&env, CAT_FORM);
    run(
        &env,
        "check_events('UNIT_DISPLAYPOWER1,UPDATE_SHAPESHIFT_FORM1')",
    );
    next_frame(&env);
    run(&env, "check_events('UPDATE_BONUS_ACTIONBAR1')");
    next_frame(&env);
    run(&env, "check_events('')");
}

#[test]
fn a_form_with_the_same_page_and_power_sends_only_the_form_event() {
    let env = player(DRUID);
    click(&env, TRAVEL_FORM);
    next_frame(&env);
    run(&env, "check_events('UPDATE_SHAPESHIFT_FORM0')");
}

/// A class change removes the form, and its page with it.
#[test]
fn a_form_that_leaves_the_list_takes_its_page() {
    let env = player(ROGUE);
    run(&env, "CastShapeshiftForm(1)");
    set_class(&env, 8);
    check_bar(&env, 0, None);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_slot_on_a_bonus_page_has_an_index_for_every_class() {
    run(
        &player(8),
        r#"
        local index = C_ActionBar.GetBonusBarIndexForSlot
        assert(select('#', index(1)) == 1 and index(1) == nil)
        assert(index(72) == nil and index(133) == nil and index(180) == nil)
        assert(index(73) == 7 and index(84) == 7 and index(85) == 8)
        assert(index(120) == 10 and index(121) == 11 and index(132) == 11)
        "#,
    );
}

/// The function is not in these clients.
#[cfg(not(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
)))]
#[test]
fn there_is_no_index_for_a_slot() {
    run(
        &player(8),
        "assert(C_ActionBar.GetBonusBarIndexForSlot == nil)",
    );
}

#[test]
fn a_state_driver_follows_the_bonus_bar() {
    let env = restricted_addon_env();
    set_class(&env, ROGUE);
    run(
        &env,
        r#"
        driven = CreateFrame("Frame")
        RegisterStateDriver(driven, "page", "[bonusbar:1]7;1")
        function check_page(expected)
            local page = tostring(driven:GetAttribute("state-page"))
            assert(page == expected, page)
        end
        check_page("1")
        "#,
    );
    for page in ["7", "1"] {
        run(&env, "CastShapeshiftForm(1)");
        next_frame(&env);
        next_frame(&env);
        run(&env, &format!("check_page('{page}')"));
    }
}

/// Retail, PTR and Forever send the power event of a class change also without a form.
#[test]
fn a_class_change_sends_one_power_event() {
    let env = player(8);
    run(
        &env,
        r#"
        local count = 0
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UNIT_DISPLAYPOWER")
        frame:SetScript("OnEvent", function() count = count + 1 end)
        A_Admin.SetPlayerClass(1)
        assert(count <= 1, count)
        "#,
    );
}
