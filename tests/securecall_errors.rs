//! `securecall` / `securecallfunction` after an error (clean-room request 97 Q2):
//! the handler runs before the unwind, the caller continues, nothing is returned.

use wow_ui_sim::lua_api::WowLuaEnv;

const FAILING_CALLS: &str = r##"
    local handled, stacks = {}, {}
    seterrorhandler(function(message)
        handled[#handled + 1] = message
        stacks[#stacks + 1] = debugstack()
    end)
    local failing = loadstring("error('boom', 0)", "@FailingChunk")
    for index, call in ipairs({ securecall, securecallfunction }) do
        assert(select("#", call(failing)) == 0, "returns nothing")
        assert(#handled == index and handled[index] == "boom", "handled once")
        assert(stacks[index]:find("FailingChunk", 1, true), stacks[index])
    end
    assert(select("#", securecallfunction(function() end)) == 0, "no results on success")

    local reached = false
    assert(select("#", securecallfunction(function()
        securecallfunction(failing)
        reached = true
        return 1, nil, 3
    end)) == 3, "outer call keeps its results")
    assert(reached and #handled == 3, "nested failure does not unwind the outer call")
"##;

#[test]
fn a_failed_secure_call_is_handled_before_the_unwind_and_returns_nothing() {
    WowLuaEnv::new()
        .expect("Lua environment")
        .exec(FAILING_CALLS)
        .expect("secure call contract");
}
