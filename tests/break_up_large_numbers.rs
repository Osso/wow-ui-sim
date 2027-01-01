//! Local policy of `BreakUpLargeNumbers`: argument types, secrets and taint. The numbers are in
//! `large_numbers.rs`.
#![cfg(feature = "retail-12-0-5")]

use rilua::LuaApiMut;
use rilua::table_security::{
    wrap_host_secret_bool, wrap_host_secret_number, wrap_host_secret_string, wrap_secret,
};
use rilua::vm::value::Val;
use wow_ui_sim::lua_api::WowLuaEnv;

fn fixture_env() -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("startup must permit the desired formatter");
    env.exec(
        r#"
        BUFrame = CreateFrame('Frame')
        assert(BUFrame:GetObjectType() == 'Frame')
        BUFrame:SetAlpha(0.625)
        BUFrame.marker = 37
        BUInputs = {number = 1234.5, natural = false, marker = 53}
        function BUResult(expected, ...)
            assert(select('#', ...) == 1, 'one result')
            local actual = ...
            assert(not issecretvalue(actual), 'inferred public result')
            assert(type(actual) == 'string' and actual == expected, 'text ' .. tostring(actual))
        end
        function BUState()
            assert(BUFrame:GetObjectType() == 'Frame')
            assert(BUFrame:GetAlpha() == 0.625 and BUFrame.marker == 37)
            assert(BUInputs.number == 1234.5 and BUInputs.natural == false)
            assert(BUInputs.marker == 53)
        end
        function BURecovery()
            BUResult('1,234', BreakUpLargeNumbers(1234.5, false))
            BUState()
        end
        function BUReject(...)
            local before = debug.getstacktaint()
            assert(type(BreakUpLargeNumbers) == 'function', 'actual global required')
            local ok, err = pcall(BreakUpLargeNumbers, ...)
            assert(not ok and type(err) == 'string' and #err > 0, 'strict rejection')
            assert(debug.getstacktaint() == before, 'rejection preserves taint')
        end
        function BURejectSecretNatural(value)
            assert(issecretvalue(value), 'authentic VM secret')
            BUReject(1234.5, value)
            assert(issecretvalue(value), 'no declassification')
            BURecovery()
        end
        function BUContexts(probe)
            assert(issecure(), 'secure control')
            probe()
            assert(issecure(), 'secure caller preserved')
            local function addon()
                assert(debug.getstacktaint() == 'BreakUpFixture')
                probe()
                assert(debug.getstacktaint() == 'BreakUpFixture', 'addon taint preserved')
            end
            debug.setobjecttaint(addon, 'BreakUpFixture')
            assert(securecall(pcall, addon))
            assert(issecure(), 'return restores secure caller')
        end
        "#,
    )
    .expect("install the assertions");
    env
}

fn secret_env() -> WowLuaEnv {
    let env = fixture_env();
    let loader = env.loader_env();
    let mut lua = loader.rilua_mut();
    rilua::table_security::register_table_security(&mut lua).expect("actual VM security helpers");
    for (name, payload) in [("BUSecretFalse", false), ("BUSecretTrue", true)] {
        let wrapper = wrap_host_secret_bool(lua.state_mut(), payload);
        lua.state_mut().push(wrapper);
        let inserted = lua.set_global_val(name, wrapper);
        lua.state_mut().pop();
        inserted.expect("root authentic secret BOOL during publication");
    }
    let number = wrap_host_secret_number(lua.state_mut(), 1234.5);
    lua.state_mut().push(number);
    let inserted = lua.set_global_val("BUSecretNumber", number);
    lua.state_mut().pop();
    inserted.expect("root authentic secret NUMBER");
    let text = wrap_host_secret_string(lua.state_mut(), "true");
    lua.state_mut().push(text);
    let inserted = lua.set_global_val("BUSecretString", text);
    lua.state_mut().pop();
    inserted.expect("root authentic secret STRING");
    for (original_name, secret_name) in
        [("BUFrame", "BUSecretFrame"), ("BUInputs", "BUSecretTable")]
    {
        let original = lua.get_global_val(original_name);
        assert!(!original.is_nil(), "original object is globally rooted");
        lua.state_mut().push(original);
        let wrapper = wrap_secret(lua.state_mut(), original).expect("wrap actual object");
        lua.state_mut().push(wrapper);
        let inserted = lua.set_global_val(secret_name, wrapper);
        lua.state_mut().pop();
        lua.state_mut().pop();
        inserted.expect("root original and wrapper during publication");
    }
    drop(lua);
    env.exec(
        r#"
        BUSecretNames = {'BUSecretFalse', 'BUSecretTrue', 'BUSecretNumber',
            'BUSecretString', 'BUSecretFrame', 'BUSecretTable'}
        BUSecretValues = {}
        for i, name in ipairs(BUSecretNames) do
            assert(issecretvalue(_G[name]))
            BUSecretValues[i] = _G[name]
        end
        function BUSecretBoolEquality(left, right)
            local before = debug.getstacktaint()
            assert(issecretvalue(left) and issecretvalue(right))
            if issecure() then
                assert(rawequal(left, right), 'secure boolean payload equality')
            else
                local ok, err = pcall(rawequal, left, right)
                assert(not ok and err == "attempt to compare a secret boolean value (execution tainted by '" .. before .. "')",
                    'tainted secret BOOL equality denied: ' .. tostring(err))
            end
            assert(debug.getstacktaint() == before, 'equality preserves caller taint')
            assert(issecretvalue(left) and issecretvalue(right), 'wrappers remain secret')
        end
        function BUSecretRoots()
            assert(#BUSecretValues == 6)
            for i, name in ipairs(BUSecretNames) do
                assert(issecretvalue(_G[name]) and issecretvalue(BUSecretValues[i]))
                if i <= 2 then
                    BUSecretBoolEquality(_G[name], BUSecretValues[i])
                else
                    assert(rawequal(_G[name], BUSecretValues[i]), 'wrapper identity preserved')
                end
            end
        end
        "#,
    )
    .expect("retain authentic global/list roots without private payload inspection");
    env
}

fn snapshot_secret_roots(env: &WowLuaEnv) -> Vec<(&'static str, Val, u64)> {
    let loader = env.loader_env();
    let mut lua = loader.rilua_mut();
    let mut roots = Vec::new();
    for name in [
        "BUSecretFalse",
        "BUSecretTrue",
        "BUSecretNumber",
        "BUSecretString",
        "BUSecretFrame",
        "BUSecretTable",
    ] {
        let value = lua.get_global_val(name);
        let Val::Userdata(reference) = value else {
            panic!("published host secret wrapper missing: {name}");
        };
        let sequence = lua
            .state_mut()
            .gc
            .userdata
            .get(reference)
            .expect("published wrapper is live")
            .alloc_seq();
        roots.push((name, value, sequence));
    }
    roots
}

fn exec_with_secret_identity(env: &WowLuaEnv, script: &str, stack_exports: &[(&str, &str)]) {
    // Metadata only: snapshots neither read payloads nor add VM roots during GC.
    let before = snapshot_secret_roots(env);
    env.exec(script)
        .expect("secret queries, recovery, secrecy and caller context");
    assert_eq!(
        before,
        snapshot_secret_roots(env),
        "host wrapper identities and liveness"
    );
    let loader = env.loader_env();
    let mut lua = loader.rilua_mut();
    let Val::Table(list) = lua.get_global_val("BUSecretValues") else {
        panic!("secret list root missing");
    };
    for (index, (_, value, _)) in before.iter().take(6).enumerate() {
        let actual = lua
            .state_mut()
            .gc
            .tables
            .get(list)
            .expect("secret list remains live")
            .get_int((index + 1) as i64);
        assert_eq!(
            actual, *value,
            "host list wrapper identity at index {index}"
        );
    }
    for (export, original) in stack_exports {
        let (_, value, _) = before
            .iter()
            .find(|(name, _, _)| name == original)
            .expect("stack export identifies a snapshotted wrapper");
        assert_eq!(
            lua.get_global_val(export),
            *value,
            "host stack-held wrapper identity: {export}"
        );
    }
}

#[test]
fn required_public_number_rejects_missing_nil_and_wrong_types_then_recovers() {
    fixture_env()
        .exec(
            r#"
        BUReject()
        BUReject(nil, false)
        for _, value in ipairs({'1234.5', true, false, {}, function() end, BUFrame}) do
            BUReject(value, false)
            BURecovery()
        end
    "#,
        )
        .expect("strict number policy, no string coercion or object stringification");
}

#[test]
fn nonfinite_numbers_reject_in_both_natural_modes_then_recover() {
    fixture_env()
        .exec(
            r#"
        for _, value in ipairs({0/0, 1/0, -1/0}) do
            BUReject(value, false)
            BUReject(value, true)
            BURecovery()
        end
    "#,
        )
        .expect("inferred finite-only formatter policy");
}

#[test]
fn optional_public_natural_rejects_nonbool_values_then_recovers() {
    fixture_env()
        .exec(
            r#"
        for _, value in ipairs({0, 1, 'false', 'true', {}, function() end, BUFrame}) do
            BUReject(1234.5, value)
            BURecovery()
        end
    "#,
        )
        .expect("optional bool accepts neither numeric nor truthy coercion");
}

#[test]
fn authentic_secret_false_natural_rejects_even_in_secure_context() {
    exec_with_secret_identity(
        &secret_env(),
        "assert(issecure()); BURejectSecretNatural(BUSecretFalse); BUSecretRoots()",
        &[],
    );
}

#[test]
fn authentic_secret_true_natural_rejects_even_in_secure_context() {
    exec_with_secret_identity(
        &secret_env(),
        "assert(issecure()); BURejectSecretNatural(BUSecretTrue); BUSecretRoots()",
        &[],
    );
}

#[test]
fn secret_number_and_string_natural_reject_before_formatting() {
    exec_with_secret_identity(
        &secret_env(),
        r#"
        BURejectSecretNatural(BUSecretNumber)
        BURejectSecretNatural(BUSecretString)
        BUSecretRoots()
    "#,
        &[],
    );
}

#[test]
fn wrapped_actual_frame_and_table_natural_reject_without_representation_assumptions() {
    exec_with_secret_identity(
        &secret_env(),
        r#"
        assert(BUFrame:GetObjectType() == 'Frame')
        BURejectSecretNatural(BUSecretFrame)
        BURejectSecretNatural(BUSecretTable)
        BUSecretRoots()
    "#,
        &[],
    );
}

#[test]
fn gc_keeps_global_list_and_stack_secret_roots_identical_and_secret() {
    exec_with_secret_identity(
        &secret_env(),
        r#"
        local held = BUSecretTrue
        local frame, inputs = BUFrame, BUInputs
        collectgarbage('collect')
        BUSecretRoots()
        for _, value in ipairs(BUSecretValues) do
            collectgarbage('collect')
            BURejectSecretNatural(value)
            assert(issecretvalue(value))
        end
        collectgarbage('collect')
        BUSecretBoolEquality(held, BUSecretTrue)
        assert(rawequal(frame, BUFrame) and rawequal(inputs, BUInputs))
        BUSecretRoots()
        BURecovery()
        BUHeldSecretTrue = held
    "#,
        &[("BUHeldSecretTrue", "BUSecretTrue")],
    );
}

#[test]
fn secure_and_stamped_tainted_calls_keep_taint_across_rejection_and_recovery() {
    exec_with_secret_identity(
        &secret_env(),
        r#"
        BUContexts(function()
            local before = debug.getstacktaint()
            for _, value in ipairs(BUSecretValues) do BURejectSecretNatural(value) end
            BUReject(1234.5, 'true')
            BURecovery()
            BUResult('1,234', BreakUpLargeNumbers(1234.75, true))
            assert(debug.getstacktaint() == before)
            BUSecretRoots()
            for _, value in ipairs(BUSecretValues) do BURejectSecretNatural(value) end
            BURecovery()
            BUResult('1,234', BreakUpLargeNumbers(1234.75, true))
            assert(debug.getstacktaint() == before)
        end)
    "#,
        &[],
    );
}

#[test]
fn a_secret_number_gives_a_secret_text_to_every_caller() {
    exec_with_secret_identity(
        &secret_env(),
        r#"
        BUContexts(function()
            local text = BreakUpLargeNumbers(BUSecretNumber, false)
            assert(issecretvalue(text) and issecretvalue(BUSecretNumber))
            assert(not issecure() or secretunwrap(text) == '1,234')
            BURecovery()
            BUSecretRoots()
        end)
    "#,
        &[],
    );
}
