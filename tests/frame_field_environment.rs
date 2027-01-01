use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn frame_fields_do_not_occupy_numeric_array_slot() {
    let env = WowLuaEnv::new().expect("lua env");

    env.exec(
        r#"
        local element = CreateFrame("Frame", nil, UIParent)
        assert(element[1] == nil, "fresh frame numeric slot 1 should be available to addons")

        rawset(element, "CustomField", true)
        assert(element.CustomField == true, "a raw write should be a frame field")
        assert(element[1] == nil, "a field must not consume numeric array slot 1")

        local button = CreateFrame("Button", nil, element)
        table.insert(element, button)
        assert(element[1] == button, "addons should be able to store array entries on frames")
        assert(type(element[1].SetSize) == "function", "array entry should remain the inserted button")
        "#,
    )
    .unwrap();
}
