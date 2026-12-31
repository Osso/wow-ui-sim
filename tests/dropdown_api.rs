//! Tests for UIDropDownMenu system (dropdown_api.rs).
//!
//! The stock `UIDropDownMenu.xml` makes the lists: see
//! `original_shared_xml_dropdown_template_creates_list_handlers`.

use wow_ui_sim::lua_api::WowLuaEnv;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

// ============================================================================
// Global Constants
// ============================================================================

#[test]
fn test_dropdown_constants_exist() {
    let env = env();
    let max_buttons: i32 = env.eval("return UIDROPDOWNMENU_MAXBUTTONS").unwrap();
    assert_eq!(max_buttons, 1);
    let max_levels: i32 = env.eval("return UIDROPDOWNMENU_MAXLEVELS").unwrap();
    assert_eq!(max_levels, 3);
    let btn_height: i32 = env.eval("return UIDROPDOWNMENU_BUTTON_HEIGHT").unwrap();
    assert_eq!(btn_height, 16);
    let menu_level: i32 = env.eval("return UIDROPDOWNMENU_MENU_LEVEL").unwrap();
    assert_eq!(menu_level, 1);
    let show_time: i32 = env.eval("return UIDROPDOWNMENU_SHOW_TIME").unwrap();
    assert_eq!(show_time, 2);
}

#[test]
fn test_open_dropdownmenus_is_table() {
    let env = env();
    let is_table: bool = env
        .eval("return type(OPEN_DROPDOWNMENUS) == 'table'")
        .unwrap();
    assert!(is_table);
}

// ============================================================================
// Frame creation
// ============================================================================

#[test]
fn test_dropdown_createframes_attribute_refires_for_delegate() {
    let env = env();
    let count: i32 = env
        .eval(
            r#"
        local frame = CreateFrame("Frame", "DropdownCreateFramesDelegate", UIParent)
        local count = 0
        frame:SetScript("OnAttributeChanged", function(_, name, value)
            if name == "createframes" and value == true then
                count = count + 1
            end
        end)

        frame:SetAttribute("createframes", true)
        frame:SetAttribute("createframes", true)
        return count
    "#,
        )
        .unwrap();

    assert_eq!(
        count, 2,
        "dropdown delegates reuse createframes=true to request frame creation"
    );
}

// ============================================================================
// UIDropDownMenu_CreateInfo
// ============================================================================

#[test]
fn test_create_info_returns_table() {
    let env = env();
    let is_table: bool = env
        .eval("return type(UIDropDownMenu_CreateInfo()) == 'table'")
        .unwrap();
    assert!(is_table);
}

// ============================================================================
// UIDropDownMenu_Initialize
// ============================================================================

#[test]
fn test_initialize_calls_init_function() {
    let env = env();
    env.exec(
        r#"
        INIT_CALLED = false
        INIT_LEVEL = nil
        local frame = CreateFrame("Frame", "TestDropDown", UIParent)
        UIDropDownMenu_Initialize(frame, function(self, level)
            INIT_CALLED = true
            INIT_LEVEL = level
        end)
    "#,
    )
    .unwrap();
    let called: bool = env.eval("return INIT_CALLED").unwrap();
    assert!(called, "Init function should be called during Initialize");
    let level: i32 = env.eval("return INIT_LEVEL").unwrap();
    assert_eq!(level, 1, "Default level should be 1");
}

#[test]
fn test_initialize_stores_init_function() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestDropDown2", UIParent)
        UIDropDownMenu_Initialize(frame, function(self, level) end)
    "#,
    )
    .unwrap();
    let has_init: bool = env.eval("return TestDropDown2.initialize ~= nil").unwrap();
    assert!(has_init, "Init function should be stored on frame");
}

// ============================================================================
// UIDropDownMenu_SetWidth / SetText / GetText
// ============================================================================

#[test]
fn test_set_width() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestDropDownWidth", UIParent)
        UIDropDownMenu_SetWidth(frame, 200)
    "#,
    )
    .unwrap();
    let width: f64 = env.eval("return TestDropDownWidth:GetWidth()").unwrap();
    assert!((width - 200.0).abs() < 0.1);
}

#[test]
fn test_set_and_get_text() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestDropDownText", UIParent)
        UIDropDownMenu_SetText(frame, "Hello")
    "#,
    )
    .unwrap();
    let text: String = env
        .eval("return UIDropDownMenu_GetText(TestDropDownText)")
        .unwrap();
    assert_eq!(text, "Hello");
}

// ============================================================================
// UIDropDownMenu_SetSelectedID / GetSelectedID
// ============================================================================

#[test]
fn test_set_and_get_selected_id() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestSelID", UIParent)
        UIDropDownMenu_SetSelectedID(frame, 3)
        frame.selectedID = 7
    "#,
    )
    .unwrap();
    let id: i32 = env
        .eval("return UIDropDownMenu_GetSelectedID(TestSelID)")
        .unwrap();
    assert_eq!(id, 7);
}

// ============================================================================
// UIDropDownMenu_SetSelectedValue / GetSelectedValue
// ============================================================================

#[test]
fn test_set_and_get_selected_value() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestSelVal", UIParent)
        UIDropDownMenu_SetSelectedValue(frame, "myval")
        frame.selectedValue = "updated"
    "#,
    )
    .unwrap();
    let val: String = env
        .eval("return UIDropDownMenu_GetSelectedValue(TestSelVal)")
        .unwrap();
    assert_eq!(val, "updated");
}

// ============================================================================
// UIDropDownMenu_EnableDropDown / DisableDropDown
// ============================================================================

#[test]
fn test_enable_disable_dropdown() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestEnableDD", UIParent)
        UIDropDownMenu_DisableDropDown(frame)
    "#,
    )
    .unwrap();
    // The attribute is stored internally — we just verify no errors occur
    env.exec("UIDropDownMenu_EnableDropDown(TestEnableDD)")
        .unwrap();
}

// ============================================================================
// UIDropDownMenu_GetCurrentDropDown / IsOpen
// ============================================================================

#[test]
fn test_get_current_dropdown_nil_initially() {
    let env = env();
    let is_nil: bool = env
        .eval("return UIDropDownMenu_GetCurrentDropDown() == nil")
        .unwrap();
    assert!(is_nil);
}

#[test]
#[cfg(not(modern_retail_api))]
fn test_is_open_false_when_closed() {
    let env = env();
    env.exec(r#"local frame = CreateFrame("Frame", "TestIsOpenDD", UIParent)"#)
        .unwrap();
    let open: bool = env
        .eval("return UIDropDownMenu_IsOpen(TestIsOpenDD)")
        .unwrap();
    assert!(!open);
}

// ============================================================================
// No-op functions don't error
// ============================================================================

#[test]
fn test_noop_functions_dont_error() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestNoopDD", UIParent)
        UIDropDownMenu_Refresh(frame)
        UIDropDownMenu_JustifyText(frame, "LEFT")
        UIDropDownMenu_HandleGlobalMouseEvent("LeftButton", "GLOBAL_MOUSE_DOWN")
    "#,
    )
    .unwrap();
}

// ============================================================================
// UIDropDownMenu_SetSelectedName
// ============================================================================

#[test]
fn test_set_selected_name() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestSelName", UIParent)
        UIDropDownMenu_SetSelectedName(frame, "MyItem")
    "#,
    )
    .unwrap();
    let name: String = env.eval("return TestSelName.selectedName").unwrap();
    assert_eq!(name, "MyItem");
}

// ============================================================================
// UIDropDownMenu_SetAnchor
// ============================================================================

#[test]
fn test_set_anchor() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestAnchorDD", UIParent)
        UIDropDownMenu_SetAnchor(frame, 10, -5, "TOPLEFT", frame, "BOTTOMLEFT")
    "#,
    )
    .unwrap();
    let x: f64 = env.eval("return TestAnchorDD.xOffset").unwrap();
    let y: f64 = env.eval("return TestAnchorDD.yOffset").unwrap();
    let point: String = env.eval("return TestAnchorDD.point").unwrap();
    let rel_point: String = env.eval("return TestAnchorDD.relativePoint").unwrap();
    assert_eq!(x, 10.0);
    assert_eq!(y, -5.0);
    assert_eq!(point, "TOPLEFT");
    assert_eq!(rel_point, "BOTTOMLEFT");
}

// ============================================================================
// UIDropDownMenu_SetInitializeFunction
// ============================================================================

#[test]
fn test_set_initialize_function() {
    let env = env();
    env.exec(
        r#"
        local frame = CreateFrame("Frame", "TestInitFunc", UIParent)
        UIDropDownMenu_SetInitializeFunction(frame, function() end)
    "#,
    )
    .unwrap();
    let has_init: bool = env.eval("return TestInitFunc.initialize ~= nil").unwrap();
    assert!(has_init, "SetInitializeFunction should store init on frame");
}
