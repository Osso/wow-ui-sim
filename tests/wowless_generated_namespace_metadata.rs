//! Regression coverage for hidden namespace retirement metadata.
#![cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn namespace_retirement_metadata_is_not_enumerable() {
    let env = WowLuaEnv::new().expect("create bare simulator environment");
    env.exec(
        r#"
        local public_namespaces = 0
        for name, value in pairs(_G) do
            if type(name) == "string" and name:match("^C_[A-Za-z0-9_]+$") and type(value) == "table" then
                public_namespaces = public_namespaces + 1
                assert(rawget(value, "__wow_removed_keys") == nil, name .. " leaks removed-key metadata")
                for key in pairs(value) do
                    assert(key ~= "__wow_removed_keys", name .. " pairs leaks removed-key metadata")
                end
            end
        end
        assert(public_namespaces > 0, "no C_* namespaces found")
        assert(type(debug.getregistry().__wow_namespace_removed_keys) == "table")
        assert(rawget(C_PvP, "JoinRandomTrainingGround") == nil)
        assert(C_PvP.JoinRandomTrainingGround == nil)
        assert(C_SpellBook.GetSpellBookItemInfo == nil or type(C_SpellBook.GetSpellBookItemInfo) == "function")
        "#,
    )
    .expect("hidden namespace retirement metadata");
}
