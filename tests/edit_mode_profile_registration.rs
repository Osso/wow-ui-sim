use wow_ui_sim::client_profile::{ACTIVE, ClientProfile};
use wow_ui_sim::lua_api::WowLuaEnv;

const CACHE_MEMBERS: [&str; 11] = [
    "ConvertLayoutInfoToString",
    "ConvertStringToLayoutInfo",
    "GetAccountSettings",
    "GetLayouts",
    "IsValidLayoutName",
    "OnEditModeExit",
    "OnLayoutAdded",
    "OnLayoutDeleted",
    "SaveLayouts",
    "SetAccountSetting",
    "SetActiveLayout",
];

fn published_cache_members(env: &WowLuaEnv) -> String {
    env.eval(
        r#"
        local names = {}
        for _, name in ipairs({
            'ConvertLayoutInfoToString', 'ConvertStringToLayoutInfo',
            'GetAccountSettings', 'GetLayouts', 'IsValidLayoutName',
            'OnEditModeExit', 'OnLayoutAdded', 'OnLayoutDeleted',
            'SaveLayouts', 'SetAccountSetting', 'SetActiveLayout',
        }) do
            if type(rawget(C_EditMode or {}, name)) == 'function' then
                table.insert(names, name)
            end
        end
        return table.concat(names, ',')
        "#,
    )
    .expect("inspect C_EditMode members")
}

#[test]
fn edit_mode_profile_registration_matches_declared_surface() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    if ACTIVE == ClientProfile::Wrath {
        assert_eq!(published_cache_members(&env), "", "Wrath has no entries");
        return;
    }
    assert_eq!(
        published_cache_members(&env),
        CACHE_MEMBERS.join(","),
        "shipped declarations/consumers list these"
    );
    let expected = matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever);
    let has_default_layout: bool = env
        .eval("return type(rawget(C_EditMode, 'GetEditModeDefaultLayout')) == 'function'")
        .expect("inspect GetEditModeDefaultLayout");
    assert_eq!(has_default_layout, expected);
}
