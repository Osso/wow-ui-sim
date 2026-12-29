//! `EnumerateFrames` returns the frames, not the other objects of the UI.

use wow_ui_sim::lua_api::WowLuaEnv;

#[test]
fn enumerate_frames_returns_only_frame_types() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local parent = CreateFrame("Frame")
            local others, frames = {}, {}
            local function other(object) others[assert(object)] = true return object end
            other(parent:CreateTexture())
            other(parent:CreateFontString())
            other(parent:CreateLine())
            if parent.CreateMaskTexture then other(parent:CreateMaskTexture()) end
            local group = other(parent:CreateAnimationGroup())
            for _, name in ipairs({"Alpha", "Animation", "FlipBook", "LineScale", "LineTranslation",
                "RadialProgress", "Rotation", "Scale", "TextureCoordTranslation", "Translation",
                "VertexColor"}) do
                other(group:CreateAnimation(name))
            end
            other(other(group:CreateAnimation("Path")):CreateControlPoint())
            if select(4, GetBuildInfo()) ~= 30300 then
                local scene = CreateFrame("ModelScene")
                other(scene:CreateActor())
                frames[scene] = "ModelScene"
            end
            for _, name in ipairs({"Frame", "Button", "CheckButton", "EditBox", "MessageFrame",
                "Model", "ScrollFrame", "SimpleHTML", "Slider", "StatusBar", "GameTooltip"}) do
                frames[CreateFrame(name)] = name
            end
            frames[parent], frames[WorldFrame] = "parent", "WorldFrame"

            local frame = EnumerateFrames()
            while frame do
                assert(not others[frame], frame:GetObjectType() .. " is not a frame")
                assert(frame.IsShown and frame.IsVisible, frame:GetObjectType())
                frames[frame] = nil
                frame = EnumerateFrames(frame)
            end
            local _, missing = next(frames)
            assert(missing == nil, tostring(missing) .. " is a frame")
            "#,
        )
        .unwrap();
}

#[test]
fn enumerate_frames_argument_follows_the_client() {
    WowLuaEnv::new()
        .unwrap()
        .exec(
            r#"
            local first = EnumerateFrames()
            assert(first)
            for _, value in ipairs({7, "UIParent", true, false}) do
                assert(EnumerateFrames(value) == first, tostring(value))
            end

            local function fails(value, text)
                local ok, message = pcall(EnumerateFrames, value)
                assert(not ok and message:find(text, 1, true), tostring(message))
            end
            fails({}, "EnumerateFrames: Couldn't find 'this' in current object")
            fails(UIParent:CreateTexture(), "EnumerateFrames: Wrong current object type, expected frame")
            fails(UIParent:CreateAnimationGroup(), "EnumerateFrames: Wrong current object type, expected frame")

            local forbidden = CreateFrame("Frame")
            local after = CreateFrame("Frame")
            forbidden:SetForbidden(true)
            assert(EnumerateFrames(forbidden) == after)
            "#,
        )
        .unwrap();
}
