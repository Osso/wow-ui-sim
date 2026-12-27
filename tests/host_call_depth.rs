//! Recursion through host functions that start Lua themselves ends in a Lua error at 200 levels,
//! before the Rust stack is full. It needs the rilua commit "Count direct execute calls in the
//! limit of nested calls"; without it, the process ends.

use wow_ui_sim::lua_api::WowLuaEnv;

/// The stack of a test thread without `RUST_MIN_STACK`.
const TEST_THREAD_STACK_BYTES: usize = 2 * 1024 * 1024;

/// `tFilter` calls its predicate through `call_function_state`, which most host functions use.
/// It takes an error of the predicate as false.
const THROUGH_SHARED_CALL: &str = r#"
    local deepest = 0
    local function nest()
        deepest = deepest + 1
        tFilter({1}, nest)
        return true
    end
    nest()
    assert(deepest > 150 and deepest <= 200, deepest)
"#;

/// The message frame methods have their own call code. Wrath only: elsewhere
/// `RemoveMessagesByPredicate` is Lua code (`Blizzard_SharedXML/ScrollingMessageFrame.lua`), and
/// no client has it in the method list of the widget (wowless `uiobjects.yaml`).
#[cfg(feature = "client-wrath")]
const THROUGH_MESSAGE_FRAME: &str = r#"
    local frame = CreateFrame("ScrollingMessageFrame")
    frame:AddMessage("line")
    local deepest = 0
    local function nest()
        deepest = deepest + 1
        frame:RemoveMessagesByPredicate(nest)
    end
    local ok, message = pcall(nest)
    assert(not ok and message:find("stack overflow", 1, true), tostring(message))
    assert(deepest > 150 and deepest <= 200, deepest)
"#;

fn run_with_stack(bytes: usize) {
    std::thread::Builder::new()
        .stack_size(bytes)
        .spawn(|| {
            let env = WowLuaEnv::new().unwrap();
            env.exec(THROUGH_SHARED_CALL).unwrap();
            #[cfg(feature = "client-wrath")]
            env.exec(THROUGH_MESSAGE_FRAME).unwrap();
            env.exec("assert(tostring(1) == '1')").unwrap();
        })
        .unwrap()
        .join()
        .expect("the recursion ends in a Lua error");
}

#[test]
fn host_recursion_ends_in_a_lua_error_on_the_program_stack() {
    run_with_stack(wow_ui_sim::stack::PROGRAM_STACK_BYTES);
}

#[test]
fn host_recursion_ends_in_a_lua_error_on_a_test_thread() {
    run_with_stack(TEST_THREAD_STACK_BYTES);
}
