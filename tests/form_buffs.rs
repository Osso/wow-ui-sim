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
    -- `cast` is a direct cast; the click of an action button can cancel an active spell.
    function click(spell)
        A_Admin.SetGCD(0)
        A_Admin.SetActionSlot(1, spell)
        UseAction(1)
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

/// The ways to use Cat Form that cancel it when it is active (clean room answer 305).
fn canceling_uses(env: &WowLuaEnv) -> Vec<String> {
    let index = {
        let sim = env.state().borrow();
        let mut forms = sim.shapeshift_forms.iter();
        forms.position(|form| form.spell_id == CAT_FORM)
    };
    let index = index.expect("Cat Form is on the stance bar") + 1;
    let mut uses = vec![
        format!("CastShapeshiftForm({index})"),
        "click(CAT_FORM)".to_owned(),
        r#"CastSpellByName("Cat Form")"#.to_owned(),
    ];
    // On Wrath the chat frame of the stock UI runs the line.
    if !cfg!(feature = "client-wrath") {
        uses.push(r#"C_Macro.RunMacroText("/cast Cat Form")"#.to_owned());
    }
    uses
}

#[test]
fn a_second_use_cancels_the_form_and_its_buff() {
    for use_form in canceling_uses(&druid()) {
        run(
            &druid(),
            &format!(
                r#"
                local casts = 0
                local frame = CreateFrame("Frame")
                frame:RegisterEvent("UNIT_SPELLCAST_SUCCEEDED")
                frame:SetScript("OnEvent", function() casts = casts + 1 end)
                {use_form}
                check_form(CAT_FORM, true)
                check_events("UPDATE_SHAPESHIFT_FORM,UNIT_AURA")
                A_Admin.SetGCD(0)
                casts = 0
                {use_form}
                check_form(CAT_FORM, false)
                check_events("UPDATE_SHAPESHIFT_FORM,UNIT_AURA")
                assert(casts == 0, casts)
                "#
            ),
        );
    }
}

/// UNKNOWN: what the server does for a direct cast of an active form. The form stays.
#[test]
fn a_direct_cast_keeps_the_form() {
    let third_argument_cancels = cfg!(any(
        feature = "client-retail",
        feature = "client-ptr",
        feature = "client-wowforever"
    ));
    run(
        &druid(),
        &format!(
            r#"
            CastSpellByName("!Cat Form")
            check_form(CAT_FORM, true)
            wipe(events)
            A_Admin.SetGCD(0)
            CastSpellByName("!Cat Form")
            cast(CAT_FORM)
            check_form(CAT_FORM, true)
            check_events("")
            A_Admin.SetGCD(0)
            CastSpellByID(CAT_FORM, nil, true)
            check_form(CAT_FORM, not {third_argument_cancels})
            "#
        ),
    );
}

/// The client refuses to cancel a stance, and it does not cast it either.
#[test]
fn a_click_on_the_active_stance_does_nothing() {
    let env = player(1);
    let stance = env.state().borrow().shapeshift_forms[1].spell_id;
    run(
        &env,
        &format!(
            r#"
            A_Admin.LearnSpell({stance})
            click({stance})
            assert(GetShapeshiftForm() == 2, GetShapeshiftForm())
            wipe(events)
            local casts = 0
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("UNIT_SPELLCAST_SUCCEEDED")
            frame:SetScript("OnEvent", function() casts = casts + 1 end)
            click({stance})
            CastShapeshiftForm(2)
            CancelShapeshiftForm()
            assert(GetShapeshiftForm() == 2 and casts == 0, casts)
            check_events("")
            "#
        ),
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

#[cfg(not(feature = "retail-12-1-5"))]
#[test]
fn a_form_that_the_player_unlearns_takes_its_buff() {
    // Retail and PTR keep a fixed list for each class.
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
        assert(IsStealthed())
        check_events("")
        click(PROWL)
        check_form(CAT_FORM, true)
        assert(not IsStealthed() and not has_buff(PROWL))
        check_events("UPDATE_STEALTH,UNIT_AURA")
        cast(PROWL)
        click(CAT_FORM)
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

/// Devotion Aura, or Aspect of the Hawk on Mists: on the stance bar without a form. The bar has
/// only the last rank, and 10293 is the last one at level 60.
const AURA: (i32, i32) = if cfg!(feature = "client-mists") {
    (3, 13165)
} else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
    (2, 465)
} else {
    (2, 10293)
};

#[test]
fn a_direct_cast_keeps_an_aura_and_a_click_cancels_it() {
    let (class, spell) = AURA;
    let env = player(class);
    let cast = format!("A_Admin.LearnSpell({spell}) cast({spell})");
    run(&env, &cast);
    let first = buff_instances(&env, spell);
    assert_eq!(first.len(), 1);
    run(&env, &cast);
    assert_eq!(buff_instances(&env, spell), first);
    run(&env, &format!("click({spell}) check_form({spell}, false)"));
}

/// The client does not read the caster of the aura.
#[test]
fn a_click_cancels_the_aura_of_another_player() {
    let (class, spell) = AURA;
    let env = player(class);
    run(
        &env,
        &format!("A_Admin.LearnSpell({spell}) cast({spell}) wipe(events)"),
    );
    for aura in &mut env.state().borrow_mut().player.buffs {
        aura.source_unit = "party1".to_owned();
    }
    run(
        &env,
        &format!(r#"click({spell}) assert(not has_buff({spell}))"#),
    );
}

/// The seals of Mists have an active icon and show no buff.
#[cfg(feature = "client-mists")]
#[test]
fn a_second_click_cancels_a_seal() {
    run(
        &player(2),
        r#"
        CastShapeshiftForm(1)
        assert(GetShapeshiftForm() == 1)
        CancelShapeshiftForm()
        assert(GetShapeshiftForm() == 1)
        CastShapeshiftForm(1)
        assert(GetShapeshiftForm() == 0)
        "#,
    );
}

/// Seal of Righteousness has no active icon on these clients.
#[cfg(not(any(
    feature = "client-mists",
    feature = "client-retail",
    feature = "client-ptr"
)))]
#[test]
fn a_second_click_casts_a_seal_again() {
    run(
        &player(2),
        r#"
        local SEAL, casts = 21084, 0
        A_Admin.LearnSpell(SEAL)
        A_Admin.AddBuff(SEAL, "Seal of Righteousness", "132325", 0, 0)
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UNIT_SPELLCAST_SUCCEEDED")
        frame:SetScript("OnEvent", function() casts = casts + 1 end)
        click(SEAL)
        assert(casts == 1 and has_buff(SEAL), casts)
        "#,
    );
}

#[test]
fn cancel_shapeshift_form_leaves_only_a_form() {
    let (class, spell) = AURA;
    run(
        &player(class),
        &format!(
            "A_Admin.LearnSpell({spell}) cast({spell}) CancelShapeshiftForm() check_form({spell}, true)"
        ),
    );
    run(
        &druid(),
        "cast(CAT_FORM) CancelShapeshiftForm() check_form(CAT_FORM, false)",
    );
}

/// The aura of Stealth has another type on Retail, so `CancelShapeshiftForm` does not find it.
#[test]
fn cancel_shapeshift_form_leaves_stealth_only_on_classic_clients() {
    let stays = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    let env = player(4);
    run(
        &env,
        &format!(
            r#"
            CastShapeshiftForm(1)
            CancelShapeshiftForm()
            assert((GetShapeshiftForm() == 1) == {stays}, GetShapeshiftForm())
            if not {stays} then CastShapeshiftForm(1) end
            CastShapeshiftForm(1)
            assert(GetShapeshiftForm() == 0 and not IsStealthed())
            "#
        ),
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
        click(STEALTH_RANK_1)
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

/// The spell data of Mists, Retail and PTR names no needed form. There Prowl enters Cat Form too.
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
            local failed, message = 0, nil
            local frame = CreateFrame("Frame")
            frame:RegisterEvent("UNIT_SPELLCAST_FAILED")
            frame:RegisterEvent("UI_ERROR_MESSAGE")
            frame:SetScript("OnEvent", function(_, event, ...)
                if event == "UI_ERROR_MESSAGE" then
                    message = select(-1, ...)
                else
                    failed = failed + 1
                end
            end)
            cast(PROWL)
            check_form(CAT_FORM, not {needs_cat_form})
            local is_stealthed = IsStealthed() and true or false
            assert(is_stealthed == not {needs_cat_form} and has_buff(PROWL) == is_stealthed)
            assert(failed == ({needs_cat_form} and 1 or 0), failed)
            assert(message == ({needs_cat_form} and "Must be in Cat Form" or nil), message)
            check_events({needs_cat_form} and ""
                or "UPDATE_SHAPESHIFT_FORM,UPDATE_STEALTH,UNIT_AURA")
            "#
        ),
    );
}

/// Rejuvenation (774) needs no form, but the data of these clients does not let it be cast in Cat Form. With
/// `autoUnshift` the cast leaves the form. Retail and PTR have no such attribute.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn a_spell_that_does_not_fit_the_form_leaves_it() {
    let env = druid();
    run(
        &env,
        r#"
        REJUVENATION = 774
        A_Admin.LearnSpell(REJUVENATION)
        assert(C_Spell.IsSpellUsable(REJUVENATION) == true, "without a form")
        local errors = {}
        local frame = CreateFrame("Frame")
        frame:RegisterEvent("UI_ERROR_MESSAGE")
        frame:SetScript("OnEvent", function(_, _, ...) table.insert(errors, (select(-1, ...))) end)
        cast(CAT_FORM)
        SetCVar("autoUnshift", "0")
        local usable, needsPower = C_Spell.IsSpellUsable(REJUVENATION)
        assert(not usable and not needsPower)
        cast(REJUVENATION)
        check_form(CAT_FORM, true)
        assert(#errors == 1 and errors[1] == SPELL_FAILED_NOT_SHAPESHIFT, errors[1])
        SetCVar("autoUnshift", "1")
        cast(REJUVENATION)
        check_form(CAT_FORM, false)
        "#,
    );
}

/// The form ends after the other checks of the cast (clean room answer 500, 3): a cast without power keeps it.
#[cfg(not(any(feature = "client-retail", feature = "client-ptr")))]
#[test]
fn a_cast_without_power_keeps_the_form() {
    let env = druid();
    run(
        &env,
        r#"
        REJUVENATION = 774
        A_Admin.LearnSpell(REJUVENATION)
        SetCVar("autoUnshift", "1")
        cast(CAT_FORM)
        "#,
    );
    let set_mana = |mana| {
        let mut sim = env.state().borrow_mut();
        let pools = &mut sim.player.secondary_powers;
        pools.get_mut(&0).expect("the mana in Cat Form").current = mana;
    };
    set_mana(0);
    run(
        &env,
        r#"
        local usable, needsPower = C_Spell.IsSpellUsable(REJUVENATION)
        assert(usable == false and needsPower == true, "only the power is missing")
        cast(REJUVENATION)
        check_form(CAT_FORM, true)
        "#,
    );
    set_mana(10_000);
    run(
        &env,
        r#"
        local usable, needsPower = C_Spell.IsSpellUsable(REJUVENATION)
        assert(usable == true and needsPower == false, "usable while the form is on")
        check_form(CAT_FORM, true)
        cast(REJUVENATION)
        check_form(CAT_FORM, false)
        "#,
    );
}

/// Shred (5221) needs Cat Form. The client enters and leaves no form for it.
#[test]
fn a_spell_never_enters_its_needed_form() {
    let env = druid();
    run(
        &env,
        r#"
        A_Admin.LearnSpell(5221)
        A_Admin.LearnSpell(5487)
        cast(5487)
        local form = GetShapeshiftForm()
        assert(form ~= 0)
        cast(5221)
        assert(GetShapeshiftForm() == form and not has_buff(CAT_FORM))
        assert(not C_Spell.IsSpellUsable(5221))
        "#,
    );
}

/// The button of Prowl is not usable without Cat Form, where the spell data asks for it. The change
/// of the form starts a refresh.
#[test]
fn a_spell_without_its_form_is_not_usable() {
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
            A_Admin.SetManualClock(1000)
            A_Admin.SetActionSlot(1, PROWL)
            local function check(usable)
                local isUsable, noMana = C_Spell.IsSpellUsable(PROWL)
                assert(isUsable == usable and noMana == false, tostring(isUsable))
                assert(C_ActionBar.IsUsableAction(1) == usable, "the action")
            end
            check(not {needs_cat_form})
            A_Admin.AdvanceTime(0)
            local refreshes = 0
            local watcher = CreateFrame("Frame")
            watcher:RegisterEvent("ACTIONBAR_UPDATE_USABLE")
            watcher:SetScript("OnEvent", function() refreshes = refreshes + 1 end)
            cast(CAT_FORM)
            check(true)
            A_Admin.AdvanceTime(0)
            assert(refreshes == 1 or not {needs_cat_form}, refreshes)
            "#
        ),
    );
}

/// Overpower (7384) needs Battle Stance, Revenge (6572) Defensive Stance.
#[cfg(any(
    feature = "client-era",
    feature = "client-anniversary",
    feature = "client-wrath",
    feature = "client-wowforever"
))]
#[test]
fn an_attack_of_a_stance_is_usable_in_its_stance_only() {
    run(
        &player(1),
        r#"
        local OVERPOWER, REVENGE = 7384, 6572
        A_Admin.LearnSpell(OVERPOWER)
        A_Admin.LearnSpell(REVENGE)
        local function check(overpower, revenge)
            A_Admin.SetPlayerPower(100, 100, 1)
            assert(C_Spell.IsSpellUsable(OVERPOWER) == overpower, "Overpower")
            assert(C_Spell.IsSpellUsable(REVENGE) == revenge, "Revenge")
        end
        A_Admin.SetGCD(0)
        CastShapeshiftForm(1)
        check(true, false)
        A_Admin.SetGCD(0)
        CastShapeshiftForm(2)
        check(false, true)
        "#,
    );
}

/// Shadow Dance frees Sap, and a rune effect of Era and Forever frees Ambush.
#[test]
fn an_aura_can_free_a_spell_from_its_form() {
    let is_vanilla = cfg!(any(
        feature = "client-era",
        feature = "client-anniversary",
        feature = "client-wowforever"
    ));
    let (aura, spell) = if is_vanilla {
        (462707, 8676)
    } else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        (185313, 6770)
    } else {
        (51713, 6770)
    };
    let lua = format!(
        r#"
        A_Admin.SetManualClock(1000)
        A_Admin.LearnSpell({spell})
        A_Admin.SetPlayerPower(100, 100, 3)
        A_Admin.SetActionSlot(1, {spell})
        A_Admin.AdvanceTime(0)
        local refreshes = 0
        local watcher = CreateFrame("Frame")
        watcher:RegisterEvent("ACTIONBAR_UPDATE_USABLE")
        watcher:SetScript("OnEvent", function() refreshes = refreshes + 1 end)
        assert(not C_Spell.IsSpellUsable({spell}), "without the aura")
        A_Admin.AddBuff({aura}, "Free", "135932", 0, 0)
        assert(C_Spell.IsSpellUsable({spell}), "with the aura")
        A_Admin.AdvanceTime(0)
        assert(refreshes == 1, refreshes)
        A_Admin.RemoveBuff({aura})
        assert(not C_Spell.IsSpellUsable({spell}), "after the aura")
        "#
    );
    run(&player(4), &lua);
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

/// VERIFIED on Retail (clean room answer 305). A direct cast by ID refuses the mount.
#[cfg(modern_retail_api)]
#[test]
fn a_cast_by_id_with_the_toggle_dismounts_the_active_mount() {
    let env = player(2);
    run(
        &env,
        "A_Admin.SetManualClock(1000) C_MountJournal.SummonByID(91) A_Admin.AdvanceTime(3)",
    );
    wow_ui_sim::lua_api::cast_completion::tick_casting(&env);
    run(
        &env,
        r#"
        CastSpellByID(23227)
        assert(IsMounted(), "a direct cast does not dismount")
        CastSpellByID(23227, nil, true)
        assert(not IsMounted())
        "#,
    );
}
