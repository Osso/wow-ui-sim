//! Each part of a multi-part handler must survive a collection that runs
//! while the next part is built.

use super::builders::install_fast_handler;
use super::{FastHandlerRef, FastLiteralValue, FastScriptInstall};
use crate::lua_api::WowLuaEnv;
use rilua::LuaApiMut;

const SETUP: &str = r#"
    GcRootCalls = {}
    local frame = CreateFrame("Frame", "GcRootFrame")
    for _, name in ipairs({ "One", "Two", "Three", "Four" }) do
        frame[name] = function() table.insert(GcRootCalls, name) end
    end
    function frame:IsReady() return self.ready end
"#;

/// Pause 0 keeps the threshold below the heap size, step multiplier 0 runs a
/// whole cycle: every GC check of the VM is then a full collection.
const COLLECT_AT_EVERY_CHECK: &str = r#"
    collectgarbage("setpause", 0) collectgarbage("setstepmul", 0) collectgarbage("collect")
"#;

const DEFAULT_COLLECTION: &str = r#"
    collectgarbage("setpause", 200) collectgarbage("setstepmul", 200) collectgarbage("collect")
"#;

fn env_with_handler(handler: FastHandlerRef<'_>) -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(SETUP).unwrap();
    let frame_id = env.state().borrow().widgets.get_id_by_name("GcRootFrame");
    env.exec(COLLECT_AT_EVERY_CHECK).unwrap();
    {
        let mut lua = env.rilua_mut();
        let state = lua.state_mut();
        let top = state.top;
        let install = FastScriptInstall::Set(handler);
        install_fast_handler(state, frame_id.unwrap(), "OnLoad", install).unwrap();
        assert_eq!(state.top, top, "the install must restore the stack");
    }
    env.exec(DEFAULT_COLLECTION).unwrap();
    env
}

fn calls(env: &WowLuaEnv, ready: bool) -> String {
    env.eval(&format!(
        r#"
        GcRootCalls = {{}}
        GcRootFrame.ready = {ready}
        GcRootFrame:GetScript("OnLoad")(GcRootFrame)
        return table.concat(GcRootCalls, " ")
        "#
    ))
    .unwrap()
}

fn method(name: &str) -> FastHandlerRef<'_> {
    FastHandlerRef::Method(name)
}

#[test]
fn two_statements_run_in_order() {
    let parts = (method("One"), method("Two"));
    let env = env_with_handler(FastHandlerRef::Sequence2(Box::new(parts)));
    assert_eq!(calls(&env, false), "One Two");
}

#[test]
fn three_statements_run_in_order() {
    let parts = (method("One"), method("Two"), method("Three"));
    let env = env_with_handler(FastHandlerRef::Sequence3(Box::new(parts)));
    assert_eq!(calls(&env, false), "One Two Three");
}

#[test]
fn four_statements_run_in_order() {
    let parts = (
        method("One"),
        method("Two"),
        method("Three"),
        method("Four"),
    );
    let env = env_with_handler(FastHandlerRef::Sequence4(Box::new(parts)));
    assert_eq!(calls(&env, false), "One Two Three Four");
}

#[test]
fn both_branches_of_a_method_condition_run() {
    let env = env_with_handler(FastHandlerRef::ConditionalSelfNoArgsMethod {
        method_name: "IsReady",
        then_ref: Box::new(method("One")),
        else_ref: Box::new(method("Two")),
    });
    assert_eq!(calls(&env, true), "One");
    assert_eq!(calls(&env, false), "Two");
}

#[test]
fn both_branches_of_a_field_condition_run() {
    let env = env_with_handler(FastHandlerRef::ConditionalSelfFieldTruthy {
        field: "ready",
        then_ref: Box::new(method("One")),
        else_ref: Box::new(method("Two")),
    });
    assert_eq!(calls(&env, true), "One");
    assert_eq!(calls(&env, false), "Two");
}

#[test]
fn a_global_method_runs_before_the_assignment() {
    let env = env_with_handler(FastHandlerRef::GlobalMethodThenAssignLiteral {
        target_path: "GcRootFrame",
        method_name: "One",
        field: "assigned",
        value: FastLiteralValue::Bool(true),
    });
    assert_eq!(calls(&env, false), "One");
    assert!(env.eval::<bool>("return GcRootFrame.assigned").unwrap());
}
