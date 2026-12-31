//! Lists of the template and atlas catalogs, the log levels and the client build queries.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn the_template_list_agrees_with_the_template_queries() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(
        r#"
        local templates = C_XMLUtil.GetTemplates()
        assert(#templates > 0)
        for index, template in ipairs(templates) do
            assert(C_XMLUtil.GetTemplateInfo(template.name).type == template.type, template.name)
            assert(index == 1 or templates[index - 1].name < template.name, template.name)
        end
    "#,
    )
    .expect("template list");
}

#[test]
fn each_atlas_element_has_its_id() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(
        r#"
        local names = C_Texture.GetAtlasElements()
        assert(#names > 1000)
        local first, last = names[1], names[#names]
        local firstID = C_Texture.GetAtlasElementID(first)
        assert(firstID > 0 and firstID < C_Texture.GetAtlasElementID(last))
        assert(C_Texture.GetAtlasElementID(first:upper()) == firstID)
        assert(C_Texture.GetAtlasElementID("no-such-atlas") == 0)

        local texture = CreateFrame("Frame"):CreateTexture()
        texture:SetAtlas("checkbox-MINIMAL")
        assert(texture:GetAtlas() == "checkbox-minimal", "the name of the client table")
    "#,
    )
    .expect("atlas elements");
}

#[test]
fn warnings_and_messages_with_a_priority_reach_the_console() {
    let env = WowLuaEnv::new().expect("create environment");
    env.state().borrow_mut().console_output.clear();
    env.exec(
        r#"
        assert(select('#', C_Log.LogWarningMessage('first')) == 0)
        assert(select('#', C_Log.LogMessageWithPriority(Enum.LogPriority.Debug, 'second')) == 0)
    "#,
    )
    .expect("log messages");
    assert_eq!(env.state().borrow().console_output, ["first", "second"]);
}

#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_mouse_button_has_the_name_of_its_click() {
    let env = WowLuaEnv::new().expect("create environment");
    env.exec(
        r#"
        assert(Is64BitClient() == true)
        assert(GetMouseButtonName(1) == 'LeftButton' and GetMouseButtonName(3) == 'MiddleButton')
        assert(GetMouseButtonName(5) == 'Button5' and GetMouseButtonName('rightbutton') == 'RightButton')
        assert(not pcall(GetMouseButtonName, 'NoButton'))
    "#,
    )
    .expect("mouse button names");
}
