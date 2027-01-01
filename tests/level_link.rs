#![cfg(modern_retail_api)]
//! `C_LevelLink.IsActionLocked` and `C_LevelLink.IsSpellLocked` read the supplied locks.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

#[test]
fn level_link_locks_default_to_unlocked() {
    let env = env();
    let (action_locked, spell_locked): (bool, bool) = env
        .eval(
            r#"
            return C_LevelLink.IsActionLocked(1),
                   C_LevelLink.IsSpellLocked(133)
            "#,
        )
        .unwrap();

    assert!(
        !action_locked,
        "actions should default to unlocked when no lock state is configured"
    );
    assert!(
        !spell_locked,
        "spells should default to unlocked when no lock state is configured"
    );
}

#[test]
fn level_link_action_locks_read_state_locked_action_slots() {
    let env = env();
    {
        let mut state = env.state().borrow_mut();
        state.locked_action_slots.insert(2);
        state.locked_action_slots.insert(7);
    }
    let listed_first: bool = env.eval("return C_LevelLink.IsActionLocked(2)").unwrap();
    let listed_second: bool = env.eval("return C_LevelLink.IsActionLocked(7)").unwrap();
    let unlisted: bool = env.eval("return C_LevelLink.IsActionLocked(99)").unwrap();
    assert!(listed_first);
    assert!(listed_second);
    assert!(!unlisted);
}

#[test]
fn level_link_action_locks_reject_non_numeric_input() {
    let env = env();
    env.state().borrow_mut().locked_action_slots.insert(17);
    let from_string: bool = env
        .eval(r#"return C_LevelLink.IsActionLocked("17")"#)
        .unwrap();
    let from_invalid: bool = env
        .eval(r#"return C_LevelLink.IsActionLocked("bad-action")"#)
        .unwrap();
    let from_table: bool = env.eval("return C_LevelLink.IsActionLocked({})").unwrap();
    assert!(
        !from_string,
        "string-shaped action IDs should not match the integer slot set"
    );
    assert!(!from_invalid, "non-numeric action IDs should be unlocked");
    assert!(!from_table, "table action IDs should be unlocked");
}
