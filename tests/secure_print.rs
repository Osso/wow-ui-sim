//! `print` comes from `Blizzard_PrintHandler.lua`, once for each environment
//! (answer 375 c2-c5: VERIFIED for Retail, PTR, Forever and Mists, INFERRED for Era and
//! Anniversary; UNKNOWN for Wrath). That the secure copy has its own handler is INFERRED.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn secure_code_has_no_print_before_the_stock_file() {
    let env = WowLuaEnv::new().expect("create the Lua environment");
    let (public, secure): (String, String) = env
        .eval("return type(rawget(_G, 'print')), type(rawget(__secureenv, 'print'))")
        .expect("read both environments");
    assert_eq!(
        public, "function",
        "the simulator `print` before the stock file"
    );
    assert_eq!(secure, "nil");
}

prefork_full_ui_case! {
fn secure_code_gets_its_own_stock_print(env: &WowLuaEnv) {
    let (source, separate): (String, bool) = env
        .eval(
            "local secure = rawget(__secureenv, 'print')
             return debug.getinfo(secure, 'S').source, secure ~= print",
        )
        .expect("read the secure `print`");
    assert!(source.contains("Blizzard_PrintHandler"), "{source}");
    assert!(separate, "both environments have the same function object");
}
}

prefork_full_ui_case! {
fn the_public_print_handler_does_not_change_the_secure_print(env: &WowLuaEnv) {
    let (secure_calls, public_calls): (i32, i32) = env
        .eval(
            "local calls = 0
             local saved = getprinthandler()
             setprinthandler(function() calls = calls + 1 end)
             rawget(__secureenv, 'print')('secure')
             local secureCalls = calls
             print('public')
             setprinthandler(saved)
             return secureCalls, calls - secureCalls",
        )
        .expect("print in both environments");
    assert_eq!(secure_calls, 0);
    assert_eq!(public_calls, 1);
}
}
