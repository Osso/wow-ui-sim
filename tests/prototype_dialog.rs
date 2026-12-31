//! `C_PrototypeDialog`: `docs/specs/prototype-dialog.md`.
#![cfg(modern_retail_api)]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn the_functions_only_check_their_arguments() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(
        r#"
        local dialog = C_PrototypeDialog
        assert(select('#', dialog.SelectOption(10, 2)) == 0)
        assert(select('#', dialog.SelectOption(4294967295, 255.9)) == 0)
        assert(select('#', dialog.EnsureRemoved(10)) == 0)
        local names = {}
        for name in pairs(dialog) do names[#names + 1] = name end
        assert(#names == 2, table.concat(names, " "))

        local function fails(usage, ...)
            local ok, message = pcall(...)
            assert(not ok and message:find("Usage: C_PrototypeDialog." .. usage, 1, true), message)
        end
        fails("SelectOption(instanceID, optionIndex)", dialog.SelectOption, 10)
        fails("SelectOption(instanceID, optionIndex)", dialog.SelectOption, 10, 256)
        fails("EnsureRemoved(instanceID)", dialog.EnsureRemoved)
        fails("EnsureRemoved(instanceID)", dialog.EnsureRemoved, {})
        fails("EnsureRemoved(instanceID)", dialog.EnsureRemoved, -1)
        "#,
    )
    .unwrap();
}
