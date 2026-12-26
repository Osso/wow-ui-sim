//! `SPELL`, `ITEM` and `MACRO` bindings: a bound key casts, uses or runs when it
//! is released. See `docs/specs/named-binding-dispatch.md`.
#![cfg(feature = "client-retail")]

use wow_ui_sim::c_api::container_actions::ContainerUseRequest;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::lua_api::state::BagItem;

const HEARTHSTONE: u32 = 6948;

/// A carried Hearthstone and the macro `Greet`, which casts Flash of Light.
fn env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("WowLuaEnv init");
    {
        let mut sim = env.state().borrow_mut();
        sim.bag_items.clear();
        sim.player.equipped_items.clear();
        sim.bag_items.insert((0, 3), hearthstone());
        sim.container_actions.usable_items.insert(HEARTHSTONE);
        sim.container_actions.use_requests.clear();
    }
    env.exec(r#"CreateMacro("Greet", "INV_Misc_QuestionMark", "/cast Flash of Light")"#)
        .expect("create the macro");
    env
}

fn hearthstone() -> BagItem {
    BagItem {
        owned_identity: Some(81),
        item_id: HEARTHSTONE,
        stack_count: 1,
        hyperlink: None,
        durability: None,
        applied_transmog: None,
    }
}

fn casting(env: &WowLuaEnv) -> Option<String> {
    env.eval("return (UnitCastingInfo('player'))")
        .expect("read the cast")
}

fn used(env: &WowLuaEnv) -> Vec<ContainerUseRequest> {
    env.state().borrow().container_actions.use_requests.clone()
}

fn hearthstone_use() -> Vec<ContainerUseRequest> {
    vec![ContainerUseRequest {
        bag: 0,
        slot: 3,
        item_id: HEARTHSTONE,
    }]
}

/// Bind `F9` with `setter`, then press it.
fn press_bound(setter: &str) -> WowLuaEnv {
    let env = env();
    env.exec(setter).expect("bind F9");
    env.send_key_press("F9", None).expect("press F9");
    env
}

#[test]
fn bound_spell_item_and_macro_run_on_key_up() {
    for setter in [
        "SetBindingSpell('F9', 'Flash of Light')",
        "SetBindingItem('F9', 'Hearthstone')",
        "SetBindingMacro('F9', 'Greet')",
    ] {
        let env = env();
        env.exec(setter).expect("bind F9");

        env.send_key_down("F9", None).expect("F9 down");
        assert_eq!((casting(&env), used(&env)), (None, vec![]), "{setter}");

        env.send_key_up("F9");
        assert!(
            casting(&env).is_some() || !used(&env).is_empty(),
            "{setter}"
        );
    }
}

#[test]
fn macro_that_a_key_starts_gets_the_left_button() {
    let env = env();
    env.exec(
        "RunMacro = function(reference, button) MacroRun = reference .. ' ' .. button end; \
         SetBindingMacro('F9', 'Greet')",
    )
    .expect("record the macro run");

    env.send_key_press("F9", None).expect("press F9");

    let run: String = env.eval("return MacroRun").expect("macro run");
    assert_eq!(run, "Greet LeftButton");
}

#[test]
fn bound_item_is_used() {
    let env = press_bound("SetBindingItem('F9', 'Hearthstone')");

    assert_eq!(used(&env), hearthstone_use());
}

#[test]
fn bound_macro_runs_its_body_by_name_and_by_index() {
    for setter in [
        "SetBindingMacro('F9', 'Greet')",
        "SetBinding('F9', 'MACRO 1')",
        "SetBinding('F9', 'MACRO Greet')",
    ] {
        let env = press_bound(setter);

        assert_eq!(casting(&env).as_deref(), Some("Flash of Light"), "{setter}");
    }
}

#[test]
fn override_spell_and_macro_run_until_their_owner_clears_them() {
    for setter in [
        "SetOverrideBindingSpell(UIParent, false, 'F9', 'Flash of Light')",
        "SetOverrideBindingMacro(UIParent, false, 'F9', 'Greet')",
    ] {
        let env = press_bound(setter);
        assert_eq!(casting(&env).as_deref(), Some("Flash of Light"), "{setter}");

        env.exec("SpellStopCasting(); ClearOverrideBindings(UIParent)")
            .unwrap();
        env.send_key_press("F9", None).unwrap();
        assert_eq!(casting(&env), None, "{setter}");
    }
}

#[test]
fn override_item_is_used_until_its_owner_clears_it() {
    let env = press_bound("SetOverrideBindingItem(UIParent, false, 'F9', 'Hearthstone')");
    assert_eq!(used(&env), hearthstone_use());

    env.exec("ClearOverrideBindings(UIParent)").unwrap();
    env.send_key_press("F9", None).unwrap();
    assert_eq!(used(&env), hearthstone_use());
}

#[test]
fn unknown_macro_runs_nothing() {
    let env = press_bound("SetBindingMacro('F9', 'Missing')");

    assert_eq!(casting(&env), None);
}

#[test]
fn numeric_targets_are_stored_as_text() {
    for (setter, action) in [
        ("SetBindingSpell('F9', 123)", "SPELL 123"),
        ("SetBindingItem('F9', 6948)", "ITEM 6948"),
        ("SetBindingMacro('F9', 1)", "MACRO 1"),
    ] {
        let env = env();
        env.exec(setter).expect("bind F9");

        let bound: String = env.eval("return GetBindingAction('F9')").unwrap();
        assert_eq!(bound, action, "{setter}");
    }
}

#[test]
fn numeric_macro_is_an_index_and_numeric_item_is_not_an_id() {
    let env = press_bound("SetBindingMacro('F9', 1)");
    assert_eq!(casting(&env).as_deref(), Some("Flash of Light"));

    let env = press_bound("SetBindingItem('F9', 6948)");
    assert_eq!(used(&env), vec![]);
}
