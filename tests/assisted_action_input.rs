//! Input and tests staged; query producers and behavioral proof remain pending.
//! Direct semantic spellID slots only. Ascending order and nil-on-miss
//! are explicit simulator policies, not native runtime parity claims.

#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const ACTION_SPELL: u32 = 7001;
const OTHER_ACTION_SPELL: u32 = 7002;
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
fn assisted_action_input_get_action_spell_reads_live_optional_identity() {
    let env = fixture_env();
    assert_eq!(env.state().borrow().assisted_combat.action_spell_id, None);
    env.state().borrow_mut().assisted_combat.next_cast_spell_id = Some(NEXT_CAST_SPELL);
    env.state().borrow_mut().known_spells.insert(ROTATION_SPELL);
    for spell_id in [Some(ACTION_SPELL), Some(OTHER_ACTION_SPELL), None] {
        env.state().borrow_mut().assisted_combat.action_spell_id = spell_id;
        let expected = spell_id.unwrap_or(ROTATION_SPELL);
        env.exec(&format!(
            "assert(C_AssistedCombat.GetActionSpell() == {expected}, 'live action identity')"
        ))
        .expect("read each explicit action identity without recreating environment");
        assert_eq!(
            env.state().borrow().assisted_combat.next_cast_spell_id,
            Some(NEXT_CAST_SPELL)
        );
    }
    env.exec("assert(C_AssistedCombat.GetNextCastSpell() == 9001)")
        .expect("action input leaves the existing next-cast query unchanged");
}

#[test]
fn assisted_action_input_identity_and_slot_queries_are_environment_local() {
    let first = fixture_env();
    let second = fixture_env();
    {
        let mut state = first.state().borrow_mut();
        state.assisted_combat.action_spell_id = Some(ACTION_SPELL);
        state.action_bars.insert(5, ACTION_SPELL);
    }
    first
        .exec("assert(C_AssistedCombat.GetActionSpell() == 7001); AssertAssistedSlots({5})")
        .expect("first environment sees its explicit identity and slots");
    second
        .exec("assert(C_AssistedCombat.GetActionSpell() ~= 7001); AssertAssistedSlots(nil)")
        .expect("second environment does not inherit first environment inputs");
    {
        let mut state = second.state().borrow_mut();
        state.assisted_combat.action_spell_id = Some(OTHER_ACTION_SPELL);
        state.action_bars.insert(12, OTHER_ACTION_SPELL);
    }
    first
        .exec("assert(C_AssistedCombat.GetActionSpell() == 7001); AssertAssistedSlots({5})")
        .expect("second environment updates leave first environment unchanged");
    second
        .exec("assert(C_AssistedCombat.GetActionSpell() == 7002); AssertAssistedSlots({12})")
        .expect("second environment sees only its own identity and slots");
}

#[test]
fn assisted_action_input_sparse_matches_use_ascending_simulator_policy() {
    let env = fixture_env();
    {
        let mut state = env.state().borrow_mut();
        state.assisted_combat.action_spell_id = Some(ACTION_SPELL);
        state.action_bars.extend([
            (145, ACTION_SPELL),
            (8, OTHER_ACTION_SPELL),
            (37, ACTION_SPELL),
            (2, ACTION_SPELL),
            (14, NEXT_CAST_SPELL),
        ]);
    }
    env.exec("AssertAssistedSlots({2, 37, 145})")
        .expect("dense ascending list of exactly the matching semantic spellID slots");
}

#[test]
fn assisted_action_input_absent_identity_and_no_matches_return_nil_policy() {
    let env = fixture_env();
    {
        let mut state = env.state().borrow_mut();
        state.assisted_combat.next_cast_spell_id = Some(NEXT_CAST_SPELL);
        state.action_bars.insert(7, NEXT_CAST_SPELL);
    }
    env.exec("AssertAssistedSlots(nil)")
        .expect("absent action identity does not match a populated next-cast slot");
    env.state().borrow_mut().assisted_combat.action_spell_id = Some(ACTION_SPELL);
    env.exec("AssertAssistedSlots(nil)")
        .expect("configured action identity with only unrelated bindings returns nil");
    env.state().borrow_mut().action_bars.clear();
    env.exec("AssertAssistedSlots(nil)")
        .expect("configured identity with empty action bars returns nil");
}

#[test]
fn assisted_action_input_results_are_fresh_and_reflect_live_bindings() {
    let env = fixture_env();
    {
        let mut state = env.state().borrow_mut();
        state.assisted_combat.action_spell_id = Some(ACTION_SPELL);
        state
            .action_bars
            .extend([(19, ACTION_SPELL), (3, ACTION_SPELL)]);
    }
    env.exec(
        r#"
        local first = C_ActionBar.FindAssistedCombatActionButtons()
        local second = C_ActionBar.FindAssistedCombatActionButtons()
        assert(type(first) == 'table' and type(second) == 'table')
        assert(not rawequal(first, second), 'each query returns a fresh table')
        assert(first[1] == 3 and first[2] == 19)
        first[1] = 999
        first[2] = nil
        first.extra = 'caller mutation'
        assert(second[1] == 3 and second[2] == 19 and second.extra == nil)
        AssertAssistedSlots({3, 19})
        retainedAssistedSlots = second
        "#,
    )
    .expect("caller mutations cannot affect another result or the backing model");
    assert_eq!(
        env.state().borrow().action_bars.get(&3),
        Some(&ACTION_SPELL)
    );
    {
        let mut state = env.state().borrow_mut();
        state.action_bars.remove(&3);
        state.action_bars.insert(19, OTHER_ACTION_SPELL);
        state.action_bars.insert(41, ACTION_SPELL);
    }
    env.exec(
        r#"
        AssertAssistedSlots({41})
        assert(retainedAssistedSlots[1] == 3 and retainedAssistedSlots[2] == 19,
            'previous result remains a snapshot after binding updates')
        "#,
    )
    .expect("next call reflects removals and rebinding, not a cached slot list");
}

#[test]
fn assisted_action_input_matching_never_uses_next_cast_recommendation() {
    let env = fixture_env();
    {
        let mut state = env.state().borrow_mut();
        state.assisted_combat.action_spell_id = Some(ACTION_SPELL);
        state.assisted_combat.next_cast_spell_id = Some(NEXT_CAST_SPELL);
        state.action_bars.extend([
            (23, ACTION_SPELL),
            (4, NEXT_CAST_SPELL),
            (31, OTHER_ACTION_SPELL),
        ]);
    }
    env.exec("AssertAssistedSlots({23})")
        .expect("different next-cast spell does not supply a matching slot");
    for next_cast in [Some(OTHER_ACTION_SPELL), None, Some(ACTION_SPELL)] {
        env.state().borrow_mut().assisted_combat.next_cast_spell_id = next_cast;
        env.exec("AssertAssistedSlots({23}); assert(C_AssistedCombat.GetActionSpell() == 7001)")
            .expect("recommendation changes cannot change action identity or its matches");
    }
    env.state().borrow_mut().assisted_combat.action_spell_id = Some(OTHER_ACTION_SPELL);
    env.exec("AssertAssistedSlots({31}); assert(C_AssistedCombat.GetActionSpell() == 7002)")
        .expect("live action identity changes matching independently of next-cast");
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
