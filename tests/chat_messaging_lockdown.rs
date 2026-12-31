//! Single-boolean chat lockdown contract for every client that declares the
//! query: Retail 12.0.5+, PTR, Forever, Mists, Era and Anniversary.
#![cfg(chat_lockdown_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

fn set_lockdown(env: &WowLuaEnv, restricted: bool) {
    env.exec(&format!("A_Admin.SetChatMessagingLockdown({restricted})"))
        .expect("supply the chat restriction");
}

fn assert_lockdown(env: &WowLuaEnv, expected: bool) {
    env.exec(&format!(
        r#"
        assert(select('#', C_ChatInfo.InChatMessagingLockdown()) == 1,
            "chat lockdown must return exactly one value")
        local restricted, reason = C_ChatInfo.InChatMessagingLockdown()
        assert(type(restricted) == "boolean", "chat lockdown must return a boolean")
        assert(restricted == {expected}, "chat lockdown must match explicit input")
        assert(reason == nil, "chat lockdown must not return a second reason")
        "#,
    ))
    .expect("single boolean chat lockdown result");
}

#[test]
fn fresh_state_returns_exactly_one_false() {
    let env = WowLuaEnv::new().expect("create chat lockdown environment");
    assert!(!env.state().borrow().chat_messaging_lockdown());
    assert_lockdown(&env, false);
}

#[test]
fn admin_input_sets_the_query() {
    let env = WowLuaEnv::new().expect("create chat lockdown environment");
    for restricted in [true, false] {
        set_lockdown(&env, restricted);
        assert_lockdown(&env, restricted);
    }
    env.exec("assert(not pcall(A_Admin.SetChatMessagingLockdown, 1))")
        .expect("a number is not a restriction input");
    assert_lockdown(&env, false);
}

#[test]
fn explicit_true_false_true_transitions_return_single_boolean() {
    let env = WowLuaEnv::new().expect("create chat lockdown environment");
    for restricted in [true, false, true] {
        set_lockdown(&env, restricted);
        assert_lockdown(&env, restricted);
    }
}

#[test]
fn all_combat_and_lockdown_combinations_remain_independent() {
    let env = WowLuaEnv::new().expect("create chat lockdown environment");
    for (combat, restricted) in [(false, false), (false, true), (true, false), (true, true)] {
        env.state().borrow_mut().player.in_combat = combat;
        set_lockdown(&env, restricted);
        assert_lockdown(&env, restricted);
        assert_eq!(env.state().borrow().player.in_combat, combat);
    }
}

#[test]
fn lockdown_input_is_isolated_between_environments() {
    let first = WowLuaEnv::new().expect("create first chat lockdown environment");
    let second = WowLuaEnv::new().expect("create second chat lockdown environment");
    set_lockdown(&first, true);
    assert_lockdown(&first, true);
    assert_lockdown(&second, false);
    set_lockdown(&second, true);
    set_lockdown(&first, false);
    assert_lockdown(&first, false);
    assert_lockdown(&second, true);
}

#[test]
fn ordinary_addon_caller_preserves_stack_taint() {
    let env = WowLuaEnv::new().expect("create chat lockdown environment");
    for restricted in [false, true] {
        set_lockdown(&env, restricted);
        env.exec(&format!(
            r#"
            local function addon()
                assert(debug.getstacktaint() == "ChatLockdownFixture")
                assert(select('#', C_ChatInfo.InChatMessagingLockdown()) == 1)
                local value, reason = C_ChatInfo.InChatMessagingLockdown()
                assert(type(value) == "boolean" and value == {restricted})
                assert(reason == nil)
                assert(debug.getstacktaint() == "ChatLockdownFixture",
                    "chat lockdown query must preserve ordinary caller taint")
            end
            debug.setobjecttaint(addon, "ChatLockdownFixture")
            addon()
            "#,
        ))
        .expect("ordinary addon query preserves caller taint");
    }
}
