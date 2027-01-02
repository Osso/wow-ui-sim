//! The one-button rotation: its spell, its slots and its rotation list.

#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const NEXT_CAST_SPELL: u32 = 9001;
const ROTATION_SPELL: u32 = 1_229_376;

fn fixture_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create explicit assisted-input environment");
    {
        let mut state = env.state().borrow_mut();
        state.action_bars.clear();
        state.action_macros.clear();
        state.action_outfits.clear();
    }
    env.exec(
        r#"
        function AssertAssistedSlots(expected)
            local actual = C_ActionBar.FindAssistedCombatActionButtons()
            if expected == nil then
                assert(actual == nil, 'simulator policy: nil, not empty table')
                return
            end
            assert(type(actual) == 'table', 'matching slots return a table')
            assert(#actual == #expected, 'exact matching slot count')
            for index, slot in ipairs(expected) do
                assert(actual[index] == slot, 'simulator policy: ascending slot order')
            end
            local count = 0
            for index, slot in pairs(actual) do
                count = count + 1
                assert(expected[index] == slot, 'no extra result entries')
            end
            assert(count == #expected, 'dense list of sparse slot IDs')
        end
        "#,
    )
    .expect("install assertions without replacing public APIs");
    env
}

#[test]
fn the_slots_of_the_rotation_are_a_new_ascending_list() {
    let env = fixture_env();
    {
        let mut state = env.state().borrow_mut();
        state.known_spells.insert(ROTATION_SPELL);
        state.assisted_combat.next_cast_spell_id = Some(NEXT_CAST_SPELL);
        state.action_bars.insert(4, NEXT_CAST_SPELL);
    }
    env.exec("AssertAssistedSlots(nil)").unwrap();
    env.state().borrow_mut().action_bars.extend([
        (145, ROTATION_SPELL),
        (37, ROTATION_SPELL),
        (2, ROTATION_SPELL),
    ]);
    env.exec(
        r#"
        AssertAssistedSlots({2, 37, 145})
        C_ActionBar.FindAssistedCombatActionButtons()[1] = 999
        AssertAssistedSlots({2, 37, 145})
        assert(C_AssistedCombat.GetActionSpell() == 1229376)
        assert(C_AssistedCombat.GetNextCastSpell() == 9001)
        "#,
    )
    .unwrap();
    env.state().borrow_mut().action_bars.remove(&2);
    env.exec("AssertAssistedSlots({37, 145})").unwrap();
}

/// The stock settings take the two values of `IsAvailable` for the tooltip text.
#[test]
fn assisted_combat_is_available_from_level_10() {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
    let env = fixture_env();
    let read = |level| -> (bool, String) {
        env.state().borrow_mut().player.level = level;
        env.eval("return C_AssistedCombat.IsAvailable()").unwrap()
    };
    let answer = |available, reason: &str| (available, reason.to_string());
    let (below, from) = match ACTIVE {
        ClientProfile::Retail | ClientProfile::Ptr => {
            (answer(false, "Requires level 10"), answer(true, ""))
        }
        ClientProfile::WowForever => {
            let never = answer(false, "INVALID_PLAYER_CONDITION");
            (never.clone(), never)
        }
        _ => (answer(true, ""), answer(true, "")),
    };
    assert_eq!((read(9), read(10)), (below, from));
}

#[test]
fn assisted_rotation_follows_the_specialization() {
    let env = fixture_env();
    let has_rotations = cfg!(any(feature = "client-retail", feature = "client-ptr"));
    env.state().borrow_mut().player.class_index = 2;
    env.state().borrow_mut().player.active_spec_index = 3;
    env.exec(&format!(
        r#"
        local spells = C_AssistedCombat.GetRotationSpells()
        assert((#spells > 0) == {has_rotations})
        local found = {{}}
        for index, spell in ipairs(spells) do
            assert(index == 1 or spells[index - 1] < spell, "sorted, each once")
            found[spell] = true
        end
        if {has_rotations} then
            assert(found[343527], "Execution Sentence of Retribution")
            assert(not found[31935], "Avenger's Shield of Protection")
        end
        "#
    ))
    .unwrap();
}

#[test]
fn only_the_rotation_spell_marks_a_slot() {
    let env = fixture_env();
    env.state().borrow_mut().action_bars.insert(4, 35395);
    env.exec("assert(C_ActionBar.HasAssistedCombatActionButtons() == false)")
        .unwrap();
    env.state()
        .borrow_mut()
        .action_bars
        .insert(5, ROTATION_SPELL);
    // The books of Retail and PTR have the spell for each class.
    if ACTIVE == ClientProfile::WowForever {
        env.exec(
            r#"
            assert(C_ActionBar.HasAssistedCombatActionButtons() == false)
            assert(C_ActionBar.IsAssistedCombatAction(5) == false)
            AssertAssistedSlots(nil)
            "#,
        )
        .unwrap();
    }
    env.state().borrow_mut().known_spells.insert(ROTATION_SPELL);
    env.exec(
        r#"
        assert(C_ActionBar.HasAssistedCombatActionButtons() == true)
        assert(C_ActionBar.IsAssistedCombatAction(5) == true)
        assert(C_ActionBar.IsAssistedCombatAction(4) == false)
        "#,
    )
    .unwrap();
}

/// The slot of the one-button rotation shows the recommended spell.
#[test]
fn the_rotation_slot_has_its_own_subtype() {
    let env = fixture_env();
    env.state().borrow_mut().known_spells.insert(ROTATION_SPELL);
    env.state()
        .borrow_mut()
        .action_bars
        .insert(5, ROTATION_SPELL);
    let info = |env: &WowLuaEnv| -> (String, u32, Option<String>) {
        env.eval("return GetActionInfo(5)").unwrap()
    };
    let subtype = ACTIVE
        .shares_retail_12_api()
        .then(|| "assistedcombat".to_owned());
    assert_eq!(
        info(&env),
        ("spell".to_owned(), ROTATION_SPELL, subtype.clone())
    );

    env.state().borrow_mut().assisted_combat.next_cast_spell_id = Some(NEXT_CAST_SPELL);
    assert_eq!(info(&env), ("spell".to_owned(), NEXT_CAST_SPELL, subtype));
    env.exec("assert(C_ActionBar.IsAssistedCombatAction(5) == true)")
        .unwrap();
}

#[test]
fn only_a_player_who_knows_the_rotation_takes_it_from_the_slot() {
    let env = fixture_env();
    env.state()
        .borrow_mut()
        .action_bars
        .insert(5, ROTATION_SPELL);
    // The books of Retail and PTR have the spell for each class.
    if ACTIVE == ClientProfile::WowForever {
        env.exec("PickupAction(5); assert(GetCursorInfo() == nil and HasAction(5))")
            .unwrap();
        env.exec("assert(C_AssistedCombat.GetActionSpell() == nil)")
            .unwrap();
    }
    env.state().borrow_mut().known_spells.insert(ROTATION_SPELL);
    env.exec("PickupAction(5); assert(GetCursorInfo() == 'spell' and not HasAction(5))")
        .unwrap();
}
