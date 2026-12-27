//! The harmful, helpful or neutral class of a spell, its passive attribute and the ranged attack. See
//! `docs/specs/spell-class.md`. Wrath is not here: its behavior is UNKNOWN.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

fn run(script: &str) {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(script).expect("spell class script");
}

/// INFERRED for the examples: clean room answer 324, A5 has them from the rules and the rows of
/// Retail, Mists and Forever. The other clients have the same rows.
#[test]
fn the_targets_of_all_effects_give_the_class() {
    run(r#"
        local function expect(id, class)
            local helpful, harmful = C_Spell.IsSpellHelpful(id), C_Spell.IsSpellHarmful(id)
            assert(helpful == (class == "helpful"), id .. " helpful: " .. tostring(helpful))
            assert(harmful == (class == "harmful"), id .. " harmful: " .. tostring(harmful))
        end
        expect(133, "harmful")    -- Fireball
        expect(1449, "harmful")   -- Arcane Explosion: the second target of its effect
        expect(7655, "harmful")   -- Hex of Ravenclaw: the first effect has the caster
        expect(25912, "harmful")  -- the damage of Holy Shock
        expect(2061, "helpful")   -- Flash Heal: one ally
        expect(5487, "helpful")   -- Bear Form
        expect(1459, "helpful")   -- Arcane Intellect
        expect(25914, "helpful")  -- the heal of Holy Shock
        expect(23214, "helpful")  -- a mount
        expect(2006, "neither")   -- Resurrection
        expect(6603, "neither")   -- Auto Attack
        expect(999999999, "neither")
        "#);
}

/// Holy Shock has any unit as its target; on Retail a second effect has the caster.
#[test]
fn holy_shock_is_helpful_only_on_retail() {
    let is_retail = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    let env = WowLuaEnv::new().expect("create env");
    let class: (bool, bool) = env
        .eval("return C_Spell.IsSpellHelpful(20473), C_Spell.IsSpellHarmful(20473)")
        .unwrap();
    assert_eq!(class, (is_retail, false));
    #[cfg(any(feature = "client-retail", feature = "client-ptr"))]
    run("assert(C_Spell.IsSpellHelpful(212036), 'Mass Resurrection')");
}

/// The class is not the target mask: Holy Shock takes a unit of each reaction.
#[test]
fn a_spell_for_any_unit_has_a_range_to_an_enemy_and_to_a_friend() {
    run(r#"
        A_Admin.LearnSpell(20473)
        A_Admin.SetTarget("Range target", 80, 1, true)
        assert(C_Spell.IsSpellInRange(20473, "target") == true, "enemy")
        assert(C_Spell.IsSpellInRange(20473, "player") == true, "player")
        "#);
}

/// VERIFIED rule: `useNeutral` is the result for a spell that is neither, and changes no other
/// result.
#[test]
fn use_neutral_is_the_answer_for_a_neutral_action() {
    run(r#"
        local helpful, harmful = C_ActionBar.IsHelpfulAction, C_ActionBar.IsHarmfulAction
        A_Admin.SetActionSlot(201, 2006)
        assert(helpful(201) == false and harmful(201) == false)
        assert(helpful(201, true) == true and harmful(201, true) == true)
        A_Admin.SetActionSlot(201, 133)
        assert(helpful(201, true) == false and harmful(201, false) == true)
        A_Admin.SetActionSlot(201, 2061)
        assert(helpful(201, false) == true and harmful(201, true) == false)
        A_Admin.ClearActionSlot(201)
        assert(helpful(201, true) == false and harmful(201, true) == false, "an empty slot")
        "#);
}

/// Retail, PTR and Forever read only the first target of the first effect for `IsHarmfulAction`
/// (VERIFIED rule, INFERRED examples); Mists reads the class. Era and Anniversary are INFERRED as Mists.
#[test]
fn an_area_spell_is_a_neutral_action_on_the_retail_clients() {
    let first_target_only = cfg!(modern_retail_api);
    let env = WowLuaEnv::new().expect("create env");
    env.exec("A_Admin.SetActionSlot(201, 1449); A_Admin.SetActionSlot(202, 5487)")
        .unwrap();
    let (area, area_neutral, own_buff): (bool, bool, bool) = env
        .eval(
            r#"
            local harmful = C_ActionBar.IsHarmfulAction
            return harmful(201), harmful(201, true), harmful(202, true)
            "#,
        )
        .unwrap();
    assert_eq!(area, !first_target_only);
    assert!(area_neutral);
    assert_eq!(own_buff, first_target_only, "Bear Form");
    env.exec("assert(C_Spell.IsSpellHarmful(1449) and C_ActionBar.IsHelpfulAction(202))")
        .unwrap();
}

/// VERIFIED: a macro is no helpful action, and a harmful one only with an attack as its spell.
#[test]
fn a_macro_is_a_harmful_action_only_with_an_attack() {
    run(r#"
        A_Admin.LearnSpell(133)
        A_Admin.LearnSpell(2061)
        A_Admin.LearnSpell(75)
        local id = CreateMacro("Class", 134400, "/cast Fireball")
        A_Admin.SetMacroActionSlot(201, id)
        local helpful, harmful = C_ActionBar.IsHelpfulAction, C_ActionBar.IsHarmfulAction
        assert(harmful(201) == false and harmful(201, true) == false, "Fireball")
        EditMacro(id, "Class", 134400, "/cast Flash Heal")
        assert(helpful(201) == false and helpful(201, true) == false, "Flash Heal")
        EditMacro(id, "Class", 134400, "/cast Auto Shot")
        assert(harmful(201) == true and helpful(201, true) == false, "Auto Shot")
        "#);
}

/// VERIFIED: the client stores the last added spell with the attribute. INFERRED for the examples: Auto
/// Shot has it on each client, Shoot not on Forever.
#[test]
fn the_last_learned_ranged_attack_is_the_ranged_auto_attack() {
    let shoot_has_it = !cfg!(feature = "client-wowforever");
    let env = WowLuaEnv::new().expect("create env");
    let ranged = || -> (bool, bool) {
        env.eval(
            "return C_Spell.IsRangedAutoAttackSpell(75), C_Spell.IsRangedAutoAttackSpell(5019)",
        )
        .unwrap()
    };
    assert_eq!(ranged(), (false, false));
    env.exec("A_Admin.LearnSpell(75)").unwrap();
    assert_eq!(ranged(), (true, false));
    env.exec("A_Admin.LearnSpell(5019)").unwrap();
    assert_eq!(ranged(), (!shoot_has_it, shoot_has_it));
    env.exec("A_Admin.UnlearnSpell(75); A_Admin.UnlearnSpell(5019)")
        .unwrap();
    assert_eq!(ranged(), (false, false));
}

#[test]
fn a_spell_is_passive_by_its_attribute() {
    run(r#"
        assert(C_Spell.IsSpellPassive(81) == true, "Dodge")
        assert(C_Spell.IsSpellPassive(133) == false, "Fireball")
        assert(C_Spell.IsSpellPassive(999999999) == false)
        "#);
}

/// VERIFIED on Mists, INFERRED on Era and Anniversary: the globals take a name or a slot with its book,
/// and give no value without a spell.
#[cfg(classic_client_api)]
#[test]
fn the_old_globals_read_the_class_and_the_attribute() {
    run(r#"
        A_Admin.LearnSpell(133)
        assert(IsHarmfulSpell("Fireball") == true and IsHelpfulSpell("Fireball") == false)
        assert(IsPassiveSpell("Fireball") == false)
        for _, query in ipairs({ IsHarmfulSpell, IsHelpfulSpell, IsPassiveSpell }) do
            assert(select('#', query("No such spell")) == 0)
        end
        A_Admin.SetPet({ icon = "icon", name = "Wolf", level = 10, healthMax = 100 })
        A_Admin.SetPetSpells([=[[{"spellId": 17253, "name": "Bite", "icon": 132278}]]=])
        assert(IsHarmfulSpell(1, "pet") == true and IsHelpfulSpell(1, "pet") == false)
        "#);
}

#[cfg(classic_client_api)]
#[test]
fn the_supplied_class_wins_in_the_old_globals() {
    run(r#"
        local function expect(harmful, helpful)
            assert(IsHarmfulSpell(133) == harmful and C_Spell.IsSpellHarmful(133) == harmful)
            assert(IsHelpfulSpell(133) == helpful and C_Spell.IsSpellHelpful(133) == helpful)
        end
        expect(true, false)
        A_Admin.SetSpellTargeting(133, "helpful")
        expect(false, true)
        A_Admin.SetSpellTargeting(133, nil)
        expect(true, false)
        "#);
}

/// The first event that tells what became of the cast, after the button of the spell was pressed
/// without a unit.
fn press(target: &str, spell: u32) -> String {
    let env = WowLuaEnv::new().expect("create env");
    env.exec(&format!(
        r#"
        {target}
        local watcher = CreateFrame("Frame")
        for _, event in ipairs({{
            "UNIT_SPELLCAST_START", "UNIT_SPELLCAST_SUCCEEDED", "UNIT_SPELLCAST_FAILED",
        }}) do
            watcher:RegisterEvent(event)
        end
        watcher:SetScript("OnEvent", function(_, event, unit, _, spell)
            if unit == "player" and spell == {spell} then
                PRESS_RESULT = PRESS_RESULT or event
            end
        end)
        -- Without a base mana, Era takes the percentage of the full pool, more than the player has.
        A_Admin.SetBaseMana(1000)
        A_Admin.LearnSpell({spell})
        A_Admin.SetActionSlot(201, {spell})
        UseAction(201)
        "#
    ))
    .expect("press the button");
    env.eval("return PRESS_RESULT or 'no event'").unwrap()
}

/// INFERRED: clean room answers 324, B4 and 329, B have no cone in their lists of targets that add a
/// unit to the mask, so Cone of Cold needs no target. Fireball needs an enemy.
#[test]
fn a_cone_needs_no_target() {
    assert_eq!(press("ClearTarget()", 120), "UNIT_SPELLCAST_SUCCEEDED");
    assert_eq!(press("ClearTarget()", 133), "UNIT_SPELLCAST_FAILED");
}

/// A hostile target does not stop a spell for the caster or for a friend. Cat Form 768 has no unit in
/// its mask; Aquatic Form 1446, which teaches the form, has a friend; the heal goes to the player.
#[test]
fn a_form_and_a_heal_start_with_a_hostile_target() {
    let hostile = "C_CVar.SetCVar('autoSelfCast', '1'); TargetUnit('enemy1')";
    assert_eq!(press(hostile, 768), "UNIT_SPELLCAST_SUCCEEDED", "Cat Form");
    assert_eq!(press(hostile, 1446), "UNIT_SPELLCAST_SUCCEEDED", "Aquatic");
    assert_eq!(press(hostile, 2061), "UNIT_SPELLCAST_START", "Flash Heal");
}
