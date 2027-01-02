#![cfg(feature = "client-wowforever")]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;
use wow_ui_sim::screen::ScreenKind;

#[test]
fn forever_reagents_from_bank_allowed_reads_player_and_restriction_state() {
    let env = WowLuaEnv::new().expect("Forever bank reagent environment");
    env.set_screen_mode(ScreenKind::Game);
    env.state().borrow_mut().bank_reagent_object = None;
    env.exec(
        r#"
        assert(type(ReagentsFromBankAllowed) == 'function', 'Game installer must register the query')
        assert(select('#', ReagentsFromBankAllowed()) == 1, 'query returns one Boolean')
        assert(ReagentsFromBankAllowed() == false, 'no player object returns false')
        "#,
    )
    .expect("missing player state returns false");

    env.exec("A_Admin.SetGameRule('CraftFromBankRestricted', true)")
        .expect("set the restriction rule");
    env.exec("assert(ReagentsFromBankAllowed() == false, 'no player remains false')")
        .expect("active rule does not change missing-player result");

    env.state().borrow_mut().bank_reagent_object = Some(false);
    env.exec("assert(ReagentsFromBankAllowed() == false, 'active restriction denies clear permission bit')")
        .expect("active restriction denies the clear permission bit");

    env.exec("A_Admin.SetGameRule('CraftFromBankRestricted', 0)")
        .expect("supply the restriction rule with value 0");
    env.exec("assert(ReagentsFromBankAllowed() == true, 'value 0 is not a restriction')")
        .expect("a rule with value 0 is inactive");

    env.exec("A_Admin.SetGameRule('CraftFromBankRestricted', nil)")
        .expect("remove the restriction rule");
    env.exec(
        "assert(ReagentsFromBankAllowed() == true, 'inactive restriction allows present player')",
    )
    .expect("inactive restriction allows a present player");

    env.exec("A_Admin.SetGameRule('CraftFromBankRestricted', true)")
        .expect("restore the restriction rule");
    env.state().borrow_mut().bank_reagent_object = Some(true);
    env.exec(
        "assert(ReagentsFromBankAllowed() == true, 'active restriction follows permission bit')",
    )
    .expect("active restriction allows the set permission bit");
}

const WATER_BREATHING: u32 = 131;
const REAGENT: u32 = 31001;

fn add_stack(env: &WowLuaEnv, bag: i32, stack_count: i32) {
    let item = BagItem {
        owned_identity: None,
        item_id: REAGENT,
        stack_count,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    };
    env.state().borrow_mut().bag_items.insert((bag, 1), item);
}

#[test]
fn a_spell_counts_bank_reagents_only_while_the_player_can_use_them() {
    let env = WowLuaEnv::new().unwrap();
    {
        let mut sim = env.state().borrow_mut();
        sim.spell_cast_context_is_null = Some(false);
        sim.bag_items.clear();
        sim.spell_reagent_pairs
            .insert(WATER_BREATHING, vec![(REAGENT as i32, 1)]);
    }
    add_stack(&env, 0, 2);
    // The first tab of the character bank.
    add_stack(&env, 6, 5);
    let counts = || {
        env.eval::<(bool, i32)>("return ReagentsFromBankAllowed(), C_Spell.GetSpellCastCount(131)")
            .unwrap()
    };
    assert_eq!(counts(), (false, 2), "the start rules restrict the bank");
    env.state().borrow_mut().bank_reagent_object = Some(true);
    assert_eq!(counts(), (true, 7), "the player has the permission");
    env.state().borrow_mut().bank_reagent_object = Some(false);
    env.exec("A_Admin.SetGameRule('CraftFromBankRestricted', nil)")
        .unwrap();
    assert_eq!(counts(), (true, 7), "no rule restricts the bank");
}
