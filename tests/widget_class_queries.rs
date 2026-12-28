//! The class table of `C_Widget.IsWidget` and `IsRenderableWidget` (clean-room answer 345
//! part 2). Contract: docs/specs/widget-recognition.md.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;

const CHECK: &str = r##"
    function Check(label, object, isWidget, isRenderable)
        for name, expected in pairs({IsWidget = isWidget, IsRenderableWidget = isRenderable}) do
            local result = C_Widget[name](object)
            assert(result == expected, name .. " " .. label .. ": " .. tostring(result))
            assert(select("#", C_Widget[name](object)) == 1)
        end
    end
"##;

fn run(script: &str) {
    let env = WowLuaEnv::new().unwrap();
    env.exec(CHECK).unwrap();
    env.exec(script).unwrap();
}

#[test]
fn frames_are_widgets_and_drawn_regions_are_also_renderable() {
    run(r##"
        local frame = CreateFrame("Frame")
        for _, kind in ipairs({"Frame", "Button", "StatusBar", "GameTooltip", "ModelScene"}) do
            Check(kind, CreateFrame(kind), true, false)
        end
        Check("Texture", frame:CreateTexture(), true, true)
        Check("MaskTexture", frame:CreateMaskTexture(), true, true)
        Check("Line", frame:CreateLine(), true, true)
        Check("FontString", frame:CreateFontString(), true, true)
        local hidden = frame:CreateTexture()
        hidden:Hide()
        Check("hidden texture", hidden, true, true)
        "##);
}

#[test]
fn script_objects_and_other_values_are_not_widgets() {
    run(r##"
        local group = CreateFrame("Frame"):CreateAnimationGroup()
        local path = group:CreateAnimation("Path")
        Check("Font", CreateFont("WidgetClassFont"), false, false)
        Check("AnimationGroup", group, false, false)
        Check("Animation", group:CreateAnimation("Alpha"), false, false)
        Check("Path", path, false, false)
        Check("ControlPoint", path:CreateControlPoint(), false, false)
        Check("actor", CreateFrame("ModelScene"):CreateActor(), false, false)
        for _, value in ipairs({false, 42, "Frame", {}, function() end}) do
            Check(type(value), value, false, false)
        end
        assert(C_Widget.IsWidget() == false and C_Widget.IsRenderableWidget() == false)
        "##);
}

#[test]
fn slot_zero_is_read_without_metamethods_and_a_copied_handle_counts() {
    run(r##"
        local texture = CreateFrame("Frame"):CreateTexture()
        Check("copied handle", {[0] = texture[0]}, true, true)
        Check("inherited handle", setmetatable({}, {__index = texture}), false, false)
        "##);
}
