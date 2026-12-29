//! Which object has which method, as stock Lua sees it. `method_diff_coverage.rs` compares the
//! full lists. Wrath has no native method list.
#![cfg(not(feature = "client-wrath"))]

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::screen::ScreenKind;

fn env() -> WowLuaEnv {
    WowLuaEnv::new().unwrap()
}

/// The only screens where the client can create `ModelFFX` and `MapScene`.
fn glue_env() -> WowLuaEnv {
    let env = env();
    env.set_screen_mode(ScreenKind::CharacterSelect);
    env
}

/// Stock code tests for a method to find the kind of an object.
#[test]
fn a_method_of_another_type_is_nil() {
    env()
        .exec(
            r#"
            local button = CreateFrame("Button")
            assert(button.GetText and button.SetFormattedText)
            assert(not button.AddMessage and not button.GetScrollChild and not button.SetPaused)
            local edit = CreateFrame("EditBox")
            assert(edit.GetText and not edit.SetFormattedText)
            local html = CreateFrame("SimpleHTML")
            assert(html.GetTextData and not html.GetText)
            local tooltip = CreateFrame("GameTooltip")
            assert(tooltip.AddLine and not tooltip.GetText and not button.AddLine)
            "#,
        )
        .unwrap();
}

#[cfg(any(
    feature = "client-mists",
    feature = "client-era",
    feature = "client-anniversary"
))]
#[test]
fn only_a_tooltip_has_the_merchant_setter() {
    env()
        .exec(
            r#"
            assert(CreateFrame("Button").SetMerchantItem == nil)
            assert(type(CreateFrame("GameTooltip").SetMerchantItem) == "function")
            "#,
        )
        .unwrap();
}

/// These names come from stock mixins or from the simulator; no native type has them.
#[test]
fn names_of_mixins_are_not_native_methods() {
    env()
        .exec(
            r#"
            local function lacks(object, names)
                for name in names:gmatch("%S+") do
                    assert(object[name] == nil, object:GetObjectType() .. ":" .. name)
                end
            end
            local frame = CreateFrame("Frame")
            lacks(frame, "CallMethod SetFrameRef GetFrameRef SetupMenu SetAlertContainer")
            lacks(frame, "GetOrCreateGroup ForceUpdateTimers SetUpdateCallback NotifyUpdate")
            lacks(frame, "SetSelectionText SetIsDefaultCallback EnableRegenerateOnResponse")
            lacks(CreateFrame("ScrollingMessageFrame"), "GetNumMessages SetMaxLines ScrollUp")
            lacks(CreateFrame("CheckButton"), "CalculateAction UpdateItemContextMatching")
            lacks(CreateFrame("Button"), "SetItemButtonScale SetLeftTexture SetRightTexture")
            lacks(CreateFrame("ModelScene"), "TransitionToModelSceneID GetActorByTag ClearScene")
            lacks(CreateFrame("ModelScene"), "SetResetCallback GetPaused")
            lacks(frame:CreateTexture(), "SetVisuals SetRadians GetFileWidth GetFileHeight")
            "#,
        )
        .unwrap();
}

/// Lua makes the type with its class name; `GetObjectType` gives the XML name, which
/// makes a plain `Animation`.
#[test]
fn texture_coord_translation_has_the_offset_methods() {
    env()
        .exec(
            r#"
            local group = CreateFrame("Frame"):CreateAnimationGroup()
            local animation = group:CreateAnimation("TextureCoord")
            assert(animation:GetObjectType() == "TextureCoordTranslation")
            animation:SetOffset(0.5, -0.25)
            local u, v = animation:GetOffset()
            assert(u == 0.5 and v == -0.25)
            assert(animation.SetRadians == nil and animation.SetScale == nil)
            local plain = group:CreateAnimation("TextureCoordTranslation")
            assert(plain:GetObjectType() == "Animation" and plain.SetOffset == nil)
            assert(getmetatable(plain) == getmetatable(group:CreateAnimation("Animation")))
            "#,
        )
        .unwrap();
}

#[test]
fn an_unknown_type_name_is_an_error() {
    env()
        .exec(r#"assert(not pcall(CreateFrame, "NoSuchWidgetType"))"#)
        .unwrap();
}

/// Clean room answer 273: `ModelFFX` is a `Model`. wowless does not list it.
#[test]
fn a_model_ffx_has_the_methods_of_model() {
    glue_env()
        .exec(
            r#"
            local model = CreateFrame("ModelFFX")
            assert(model:GetObjectType() == "ModelFFX" and model:IsShown())
            assert(model.RegisterEvent and model.SetPoint)
            assert(not model.AddMessage and not model.SetText and not model.SetUnit)
            assert(model.SetModel and model.SetSequence and model.SetCamera and model.AdvanceTime)
            for _, parent in ipairs({ "ModelFFX", "Model", "Frame" }) do
                assert(model:IsObjectType(parent), parent)
            end
            assert(not model:IsObjectType("PlayerModel"))
            local lower = CreateFrame("modelffx")
            assert(lower.SetModel and lower:GetObjectType() == "ModelFFX")
            assert(CreateFrame("MOVIEFRAME"):GetObjectType() == "MovieFrame")
            assert(CreateFrame("UIThemeContainerFrame").SetPoint)
            "#,
        )
        .unwrap();
}

/// Clean room answer 273: no client creates these types in game, and two of them nowhere.
#[test]
fn create_frame_rejects_a_type_that_the_screen_does_not_have() {
    let rejects = |env: &WowLuaEnv, name: &str| {
        env.exec(&format!(
            r#"
            local ok, message = pcall(CreateFrame, "{name}")
            assert(not ok and message:find("Unknown frame type '{name}'", 1, true), tostring(message))
            "#
        ))
        .unwrap();
    };
    let game = env();
    for name in ["ModelFFX", "MapScene", "UiCamera", "TaxiRouteFrame"] {
        rejects(&game, name);
    }
    let glue = glue_env();
    rejects(&glue, "UiCamera");
    rejects(&glue, "TaxiRouteFrame");
    #[cfg(any(
        feature = "client-mists",
        feature = "client-era",
        feature = "client-anniversary"
    ))]
    rejects(&glue, "MapScene");
}

/// INFERRED in clean room answer 273: the element makes no frame and raises no Lua error.
#[test]
fn an_xml_element_of_a_type_that_the_screen_does_not_have_makes_no_frame() {
    let env = env();
    crate::xml_mask_child_path::load_xml(
        &env,
        r#"
            <ModelFFX name="GameModelFFX"/>
            <UiCamera name="GameUiCamera"/>
            <Frame name="GameParent">
                <Frames><ModelFFX parentKey="Absent"/><Frame parentKey="Present"/></Frames>
            </Frame>
            <Frame name="GameChildTemplate" virtual="true">
                <Frames><ModelFFX parentKey="Absent"/><Frame parentKey="Present"/></Frames>
            </Frame>
        "#,
    );
    env.exec(
        r#"
        assert(GameModelFFX == nil and GameUiCamera == nil)
        local created = CreateFrame("Frame", nil, nil, "GameChildTemplate")
        for _, parent in ipairs({ GameParent, created }) do
            assert(parent.Absent == nil and parent.Present and parent:GetNumChildren() == 1)
        end
        "#,
    )
    .unwrap();
}

/// `SimpleModelFFXAPIDocumentation.lua` is in the UI cache of all six clients.
#[test]
fn only_model_ffx_has_the_light_methods_of_its_documentation() {
    glue_env()
        .exec(
            r##"
            local ffx = CreateFrame("ModelFFX")
            local others = { CreateFrame("Model"), CreateFrame("PlayerModel"), CreateFrame("Frame") }
            for _, name in ipairs({ "AddCharacterLight", "AddLight", "AddPetLight", "ResetLights" }) do
                assert(type(ffx[name]) == "function", name)
                for _, other in ipairs(others) do
                    assert(other[name] == nil, name .. " on " .. other:GetObjectType())
                end
            end
            local light = { point = { x = 0, y = 0, z = 1 } }
            assert(select("#", ffx:AddCharacterLight(nil, light)) == 0)
            assert(select("#", ffx:AddLight(1, light)) == 0)
            assert(select("#", ffx:AddPetLight(nil, light)) == 0)
            assert(select("#", ffx:ResetLights()) == 0)
            for _, arguments in ipairs({ { light }, { -1, light }, { "a", light }, { 0 }, { 0, {} } }) do
                local ok, message = pcall(ffx.AddLight, ffx, arguments[1], arguments[2])
                assert(not ok and message:find("Usage: self:AddLight([index], light)", 1, true))
            end
            "##,
        )
        .unwrap();
}

/// `SimpleMapSceneAPIDocumentation.lua` is in the UI cache of these three clients only.
#[cfg(any(
    feature = "profile-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_map_scene_keeps_its_view_insets_and_model_draw_layer() {
    glue_env()
        .exec(
            r#"
            local scene, other = CreateFrame("MapScene"), CreateFrame("MapScene")
            scene:SetViewInsets(1, 2, 3, 4)
            local left, right, top, bottom = scene:GetViewInsets()
            assert(left == 1 and right == 2 and top == 3 and bottom == 4)
            left, right, top, bottom = other:GetViewInsets()
            assert(left == 0 and right == 0 and top == 0 and bottom == 0)

            scene:SetModelDrawLayer("OVERLAY")
            local layer, sublayer = scene:GetModelDrawLayer()
            assert(layer == "OVERLAY" and sublayer == 0)
            assert(other:GetModelDrawLayer() == "ARTWORK")
            assert(not pcall(scene.SetModelDrawLayer, scene, nil))

            assert(scene:GetMaxCharacterSlotCount() == 4)
            assert(scene:GetObjectType() == "MapScene" and scene:IsObjectType("Frame"))
            assert(not scene:IsObjectType("Model"))
            assert(CreateFrame("Frame").GetMaxCharacterSlotCount == nil)
            assert(CreateFrame("Frame").SetModelDrawLayer == nil)
            assert(scene.SetModel == nil and scene.ResetLights == nil)
            "#,
        )
        .unwrap();
}

/// Stock login screens make their `ModelFFX` frames from XML and call Model methods on them.
#[test]
fn a_model_ffx_from_xml_has_the_methods_of_model() {
    let env = glue_env();
    crate::xml_mask_child_path::load_xml(
        &env,
        r#"
            <ModelFFX name="TopModelFFX"/>
            <Frame name="ModelFFXParent">
                <Frames><ModelFFX parentKey="Child"/></Frames>
            </Frame>
            <Frame name="ModelFFXChildTemplate" virtual="true">
                <Frames><ModelFFX parentKey="Child"/></Frames>
            </Frame>
            <ModelFFX name="ModelFFXTemplate" virtual="true"/>
            <ModelFFX name="InheritedModelFFX" inherits="ModelFFXTemplate"/>
        "#,
    );
    env.exec(
        r#"
        local objects = {
            top = TopModelFFX,
            child = ModelFFXParent.Child,
            templateChild = CreateFrame("Frame", nil, nil, "ModelFFXChildTemplate").Child,
            inherited = InheritedModelFFX,
            created = CreateFrame("ModelFFX", nil, nil, "ModelFFXTemplate"),
        }
        for _, name in ipairs({ "top", "child", "templateChild", "inherited", "created" }) do
            local object = assert(objects[name], name)
            object:SetModel("Interface/Glues/Models/UI_MainMenu/UI_MainMenu.m2")
            object:SetSequence(0)
            assert(object:GetObjectType() == "ModelFFX", name)
            assert(object:IsObjectType("ModelFFX") and object:IsObjectType("Model"), name)
        end
        local frame = CreateFrame("Frame", nil, nil, "ModelFFXTemplate")
        assert(frame:GetObjectType() == "Frame" and not frame.SetModel)
        "#,
    )
    .unwrap();
}

/// Clean room answer 238: the name getter of the type does not return the `CreateFrame` name.
#[cfg(any(
    feature = "client-retail",
    feature = "client-ptr",
    feature = "client-wowforever"
))]
#[test]
fn a_checkout_names_its_type_blizzard_checkout() {
    env()
        .exec(
            r#"
            assert(CreateFrame("Checkout"):GetObjectType() == "BlizzardCheckout")
            assert(CreateFrame("checkout"):GetObjectType() == "BlizzardCheckout")
            assert(not pcall(CreateFrame, "BlizzardCheckout"))
            "#,
        )
        .unwrap();
}

/// The client has the XML tags of these types, but not the types.
#[cfg(any(feature = "client-era", feature = "client-anniversary"))]
#[test]
fn era_has_no_map_blob_types() {
    env()
        .exec(
            r#"
            for _, name in ipairs({
                "QuestPOIFrame", "ScenarioPOIFrame", "ArchaeologyDigSiteFrame"
            }) do
                assert(not pcall(CreateFrame, name), name)
            end
            "#,
        )
        .unwrap();
}
