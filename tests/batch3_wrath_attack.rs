//! The attack action of Wrath and the shape of its results.
#![cfg(feature = "client-wrath")]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn g1_empty_one_based_action_returns_one_nil_not_boolean_false() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.action_bars.remove(&1);
        sim.action_macros.remove(&1);
        sim.action_outfits.remove(&1);
    }
    env.exec(
        r#"
        assert(IsAttackAction(1) == nil, "Wrath negative is nil, not false")
        assert(select('#', IsAttackAction(1)) == 1, "one nil result, not zero results")
    "#,
    )
    .unwrap();
}

#[test]
fn g1_only_the_melee_attack_is_an_attack_action() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        for (slot, spell) in [(7, 6603), (8, 75), (9, 2050)] {
            sim.action_macros.remove(&slot);
            sim.action_outfits.remove(&slot);
            sim.action_bars.insert(slot, spell);
        }
    }
    env.exec(
        r#"
        assert(IsAttackAction(7) == 1 and C_ActionBar.IsAttackAction(7) == true)
        assert(IsAttackAction(8) == nil, "Auto Shot repeats")
        assert(IsAttackAction(9) == nil and C_ActionBar.IsAttackAction(9) == false)
    "#,
    )
    .unwrap();
}

#[test]
fn g1_zero_slot_is_not_a_one_based_attack_slot() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        assert(IsAttackAction(0) == nil, "slot 0 has no resolved spell")
        assert(select('#', IsAttackAction(0)) == 1)
    "#,
    )
    .unwrap();
}
