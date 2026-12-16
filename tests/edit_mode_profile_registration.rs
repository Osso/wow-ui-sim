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

#[test]
fn edit_mode_profile_registration_matches_declared_surface() {
    let env = WowLuaEnv::new().expect("create Lua environment");
    if ACTIVE == ClientProfile::Wrath {
        let published: String = env
            .eval(
                r#"
                local names = {}
                for _, name in ipairs({
                    "ConvertLayoutInfoToString", "ConvertStringToLayoutInfo",
                    "GetAccountSettings", "GetLayouts", "IsValidLayoutName",
                    "OnEditModeExit", "OnLayoutAdded", "OnLayoutDeleted",
                    "SaveLayouts", "SetAccountSetting", "SetActiveLayout",
                }) do
                    if rawget(C_EditMode or {}, name) ~= nil then
                        table.insert(names, name)
                    end
                end
                return table.concat(names, ",")
            "#,
            )
            .expect("inspect Wrath C_EditMode");
        assert_eq!(
            published, "",
            "Wrath has no Edit Mode entry or declarations"
        );
        return;
    }
    let expected = CACHE_MEMBERS.join(",");
    let actual: String = env
        .eval(&format!(
            r#"
            local names = {{}}
            for _, name in ipairs({{{}}}) do
                if type(rawget(C_EditMode or {{}}, name)) == "function" then
                    table.insert(names, name)
                end
            end
            return table.concat(names, ",")
            "#,
            CACHE_MEMBERS
                .iter()
                .map(|name| format!("{name:?}"))
                .collect::<Vec<_>>()
                .join(",")
        ))
        .expect("inspect C_EditMode members");
    assert_eq!(
        actual, expected,
        "shipped declarations/consumers list these"
    );
    let default_layout = matches!(ACTIVE, ClientProfile::Ptr | ClientProfile::WowForever);
    let has_default_layout: bool = env
        .eval("return type(rawget(C_EditMode, 'GetEditModeDefaultLayout')) == 'function'")
        .expect("inspect GetEditModeDefaultLayout");
    assert_eq!(has_default_layout, default_layout);
}
