//! Regression coverage for wowless generated implementation fixtures.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

const MAPVALUES_FIXTURE: &str = r#"
local function double(value)
    return value * 2
end
local a, b, c = mapvalues(double, 1, 2, 3)
assert(a == 2 and b == 4 and c == 6 and select('#', mapvalues(double, 1, 2, 3)) == 3)
local first, second = mapvalues(function(value) return 'a' .. value, 'extra' end, 1, 2)
assert(first == 'a1' and second == 'a2')
local seen_nil, seen_one = mapvalues(function(value) return value == nil end, nil, 1)
assert(seen_nil == true and seen_one == false)
assert(select('#', mapvalues(double)) == 0)
local count_a, count_b = mapvalues(function(...) return select('#', ...) end, 'a', 'b')
assert(count_a == 1 and count_b == 1)
local no_arg_ok, no_arg_error = pcall(mapvalues)
assert(not no_arg_ok and no_arg_error == "bad argument #1 to '?' (function expected, got no value)")
local bad_ok, bad_error = pcall(mapvalues, 1, 2)
assert(not bad_ok and bad_error == "bad argument #1 to '?' (function expected, got number)")
bad_ok, bad_error = pcall(mapvalues, 1)
assert(not bad_ok and bad_error == "bad argument #1 to '?' (function expected, got number)")
"#;

const SECURECOPY_FIXTURE: &str = r#"
local frame = CreateFrame('Frame')
local function message(prefix)
    return prefix .. '\nNo Lua Taint'
end
local ok, err = pcall(securecopy, frame)
assert(not ok and err == message('securecopy(): cannot securely copy a script object table (operation not permitted by this call)'), tostring(err))
ok, err = pcall(securecopy, {key = {}}, {maxTraversalDepth = 1})
assert(not ok and err == message('securecopy(): attempted to deep copy a table exceeding the maximum traversal depth of 1'), tostring(err))
ok, err = pcall(securecopy, {}, {maxTraversalDepth = 0})
assert(not ok and err == message('securecopy(): attempted to deep copy a table exceeding the maximum traversal depth of 0'), tostring(err))
local allowed = securecopy({frame = frame}, {permitScriptObjects = true})
assert(allowed.frame == frame)
local function tainted()
    return pcall(securecopy, {key = {}}, {maxTraversalDepth = 1})
end
debug.setobjecttaint(tainted, 'CopyAddon')
local ok_tainted, tainted_error = tainted()
assert(not ok_tainted and tainted_error == 'securecopy(): attempted to deep copy a table exceeding the maximum traversal depth of 1\nLua Taint: CopyAddon', tostring(tainted_error))
"#;

const BASE64_FIXTURE: &str = r#"
local encode, decode = C_EncodingUtil.EncodeBase64, C_EncodingUtil.DecodeBase64
assert(encode('') == '' and encode('f') == 'Zg==' and encode('fo') == 'Zm8=')
assert(encode('foo') == 'Zm9v' and encode('foobar') == 'Zm9vYmFy')
local binary = string.char(251, 255, 0)
assert(encode(binary, 0) == '+/8A' and encode(binary, 1) == '-_8A')
assert(encode('f') == 'Zg==' and encode(42) == 'NDI=' and encode(binary, '1') == '-_8A')
local ok, err = pcall(encode)
assert(not ok and err == "bad argument #1 to '?' (Usage: local output = C_EncodingUtil.EncodeBase64(source [, variant]))", tostring(err))
ok, err = pcall(encode, 'f', 2)
assert(not ok and err == "bad argument #2 to '?' (Usage: local output = C_EncodingUtil.EncodeBase64(source [, variant]))", tostring(err))
assert(decode('Zm9vYmFy') == 'foobar' and decode('!!!!') == '')
assert(decode('+/8A', 0) == binary and decode('-_8A', 1) == binary)
assert(decode('Zg', 1) == '' and decode('Zg==') == 'f')
assert(decode('-_8A', '1') == binary)
ok, err = pcall(decode)
assert(not ok and err == "bad argument #1 to '?' (Usage: local output = C_EncodingUtil.DecodeBase64(source [, variant]))", tostring(err))
ok, err = pcall(decode, 'Zg==', 2)
assert(not ok and err == "bad argument #2 to '?' (Usage: local output = C_EncodingUtil.DecodeBase64(source [, variant]))", tostring(err))
"#;

#[test]
fn mapvalues_matches_generated_fixture_contract() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(MAPVALUES_FIXTURE)
        .expect("mapvalues fixture contract");
}

#[test]
fn securecopy_matches_generated_fixture_errors() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(SECURECOPY_FIXTURE)
        .expect("securecopy fixture errors");
}

#[test]
fn create_window_without_arguments_returns_nil() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        "local value = CreateWindow(); assert(select('#', CreateWindow()) == 1 and value == nil)",
    )
    .expect("CreateWindow with no arguments must return one nil");
}

#[test]
fn base64_matches_generated_fixture_contract() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(BASE64_FIXTURE).expect("Base64 fixture contract");
}
