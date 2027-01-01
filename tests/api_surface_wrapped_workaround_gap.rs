#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
//! Regression for `docs/specs/api-surface-audit.md`: the declared-API wrapper
//! must not hide from the audit that a function is simulator Lua.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn the_wrapper_of_a_lua_function_names_its_source() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let (wrapped, without_source): (i32, i32) = env
        .eval(
            r#"
            local wrapped, withoutSource = 0, 0
            for _, value in pairs(_G) do
                local info = type(value) == "function" and debug.getinfo(value, "Sn")
                local source = info and info.what == "C" and info.name
                    and info.name:match("^declared_lua_api:(.*)$")
                if source then
                    wrapped = wrapped + 1
                    if source == "" then withoutSource = withoutSource + 1 end
                end
            end
            return wrapped, withoutSource
            "#,
        )
        .expect("read the declared functions");
    assert!(wrapped > 0, "no declared Lua function has a wrapper");
    assert_eq!(without_source, 0);
}
