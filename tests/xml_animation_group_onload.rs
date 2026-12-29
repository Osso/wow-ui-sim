use std::io::Write;

use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::xml::clear_templates;

fn create_test_addon(xml: &str, addon_name: &str) -> tempfile::TempDir {
    let dir = tempfile::tempdir().unwrap();
    let toc_path = dir.path().join(format!("{addon_name}.toc"));
    let xml_path = dir.path().join(format!("{addon_name}.xml"));
    let mut toc = std::fs::File::create(&toc_path).unwrap();
    writeln!(toc, "## Title: {addon_name}").unwrap();
    writeln!(toc, "{}.xml", addon_name).unwrap();
    std::fs::write(xml_path, xml).unwrap();
    dir
}

#[test]
fn inherited_chat_glow_keeps_animation_on_its_texture() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    let addon = create_test_addon(
        r#"<Ui>
        <AnimationGroup name="ChatFlashBase" virtual="true" looping="REPEAT">
            <Alpha order="1" duration="1" fromAlpha="0" toAlpha="1"/>
        </AnimationGroup>
        <Frame name="ChatGlowBase" virtual="true">
            <Layers><Layer level="BORDER">
                <Texture name="$parentGlow" parentKey="glow" hidden="true">
                    <Animations><AnimationGroup parentKey="FlashAnim" inherits="ChatFlashBase"/></Animations>
                </Texture>
            </Layer></Layers>
        </Frame>
        <Frame name="ChatGlowDerived" inherits="ChatGlowBase" virtual="true"/>
        <Frame name="ChatGlowInstance" inherits="ChatGlowDerived" parent="UIParent"/>
        </Ui>"#,
        "ChatGlowIdentity",
    );
    load_addon(
        &env.loader_env(),
        &addon.path().join("ChatGlowIdentity.toc"),
    )
    .unwrap();
    env.exec(
        r#"
        assert(ChatGlowInstance.glow == ChatGlowInstanceGlow)
        assert(ChatGlowInstance.glow.FlashAnim, "inherited glow lost FlashAnim")
        assert(ChatGlowInstance.glow.FlashAnim:GetParent() == ChatGlowInstance.glow)
        ChatGlowInstance.glow.FlashAnim:Play()
        assert(ChatGlowInstance.glow.FlashAnim:IsPlaying())
        ChatGlowInstance.glow.FlashAnim:Stop()
        assert(not ChatGlowInstance.glow.FlashAnim:IsPlaying())
    "#,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_chat_xml_attaches_flash_groups_to_named_glows() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let xml = std::fs::read_to_string(
        cache.join("Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.xml"),
    )
    .unwrap();
    // Keep the real virtual definitions, excluding unrelated concrete dock frames.
    let templates = xml.split("<!-- Main dock manager -->").next().unwrap();
    let addon = create_test_addon(&format!("{templates}</Ui>"), "ActualChatGlow");
    let animation_xml =
        std::fs::read_to_string(cache.join("Blizzard_SharedXML/AnimationTemplates.xml")).unwrap();
    std::fs::write(addon.path().join("AnimationTemplates.xml"), animation_xml).unwrap();
    std::fs::write(
        addon.path().join("ActualChatGlow.toc"),
        "AnimationTemplates.xml\nActualChatGlow.xml\n",
    )
    .unwrap();
    load_addon(&env.loader_env(), &addon.path().join("ActualChatGlow.toc")).unwrap();
    let compat = std::fs::read_to_string(cache.join("Blizzard_SharedXMLBase/Compat.lua")).unwrap();
    env.exec(&compat).unwrap();
    for file in ["Shared/ChatFrameConstants.lua", "Shared/ChatFrameUtil.lua"] {
        let source =
            std::fs::read_to_string(cache.join("Blizzard_ChatFrameBase").join(file)).unwrap();
        env.exec(&source).unwrap();
    }
    env.exec(r#"
        local tab = CreateFrame("Button", "ActualChatGlowTab", UIParent, "ChatTabArtTemplate")
        assert(tab.glow == ActualChatGlowTabGlow)
        assert(tab.glow.FlashAnim, "actual tab glow lost FlashAnim")
        local minimized = CreateFrame("Button", "ActualChatGlowMin", UIParent, "FloatingChatFrameMinimizedTemplate")
        assert(minimized.glow == ActualChatGlowMinGlow)
        assert(minimized.glow.FlashAnim, "actual minimized glow lost FlashAnim")
        for _, region in ipairs({tab.glow, minimized.glow}) do
            ChatFrameUtil.StartFlash(region, region.FlashAnim)
            assert(region.FlashAnim:IsPlaying())
            ChatFrameUtil.StopFlash(region, region.FlashAnim, false)
            assert(not region.FlashAnim:IsPlaying())
            assert(not region:IsShown())
        end
    "#).unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_dock_overflow_highlight_keeps_its_flash_animation() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let xml = std::fs::read_to_string(
        cache.join("Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.xml"),
    )
    .unwrap();
    let templates = xml.split("<!-- Main dock manager -->").next().unwrap();
    let addon = create_test_addon(&format!("{templates}</Ui>"), "ActualDockOverflow");
    std::fs::write(
        addon.path().join("AnimationTemplates.xml"),
        std::fs::read_to_string(cache.join("Blizzard_SharedXML/AnimationTemplates.xml")).unwrap(),
    )
    .unwrap();
    std::fs::write(
        addon.path().join("ActualDockOverflow.toc"),
        "AnimationTemplates.xml\nActualDockOverflow.xml\n",
    )
    .unwrap();
    load_addon(
        &env.loader_env(),
        &addon.path().join("ActualDockOverflow.toc"),
    )
    .unwrap();
    for file in [
        "Blizzard_SharedXMLBase/Compat.lua",
        "Blizzard_ChatFrameBase/Shared/ChatFrameConstants.lua",
        "Blizzard_ChatFrameBase/Shared/ChatFrameUtil.lua",
    ] {
        env.exec(&std::fs::read_to_string(cache.join(file)).unwrap())
            .unwrap();
    }
    let floating = std::fs::read_to_string(
        cache.join("Blizzard_ChatFrameBase/Mainline/FloatingChatFrame.lua"),
    )
    .unwrap();
    // Execute the unchanged consumer and its dock-list accessor, without unrelated
    // top-level chat-manager registration dependencies.
    for name in [
        "FCFDock_GetChatFrames",
        "FCFDockOverflowButton_UpdatePulseState",
    ] {
        let start = floating.find(&format!("function {name}(")).unwrap();
        let body = &floating[start..];
        let end = body.find("\nend").unwrap() + "\nend".len();
        env.exec(&body[..end]).unwrap();
    }
    env.exec(
        r##"
        local dock = CreateFrame("Frame", "ActualOverflowDock", UIParent, "DockManagerTemplate")
        dock.DOCKED_CHAT_FRAMES = {}
        local button = dock.overflowButton
        button.list:Hide()
        local highlight = button:GetHighlightTexture()
        assert(highlight.FlashAnim, "actual overflow HighlightTexture lost FlashAnim")
        assert(highlight.FlashAnim:GetParent() == highlight, "animation owner mismatch")
        assert(select("#", highlight:GetAnimationGroups()) == 1, "duplicate groups: " .. select("#", highlight:GetAnimationGroups()))
        highlight.FlashAnim:Play()
        assert(highlight.FlashAnim:IsPlaying())
        ChatFrameUtil.StopFlash(highlight, highlight.FlashAnim, true)
        assert(highlight:IsShown(), "StopFlash did not show highlight")
        highlight.FlashAnim:Play()
        assert(FCFDockOverflowButton_UpdatePulseState(button), "consumer did not update")
        assert(not highlight.FlashAnim:IsPlaying(), "consumer did not stop animation")
        assert(highlight:GetAlpha() == 1, "consumer did not reset alpha")
        assert(button:GetHighlightTexture() == highlight)
    "##,
    )
    .unwrap();
}

#[test]
#[cfg(feature = "client-wowforever")]
fn forever_gradual_status_bar_starts_with_hidden_animation_textures() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let source = cache.join("Blizzard_FrameXMLBase");
    let addon = tempfile::tempdir().unwrap();
    std::fs::write(
        addon.path().join("ActualGradualStatusBar.toc"),
        "GradualAnimatedStatusBar.lua\nGradualAnimatedStatusBar.xml\n",
    )
    .unwrap();
    for file in [
        "GradualAnimatedStatusBar.lua",
        "GradualAnimatedStatusBar.xml",
    ] {
        std::fs::copy(source.join(file), addon.path().join(file)).unwrap();
    }
    load_addon(
        &env.loader_env(),
        &addon.path().join("ActualGradualStatusBar.toc"),
    )
    .unwrap();
    env.exec(
        r#"
        local bar = CreateFrame("StatusBar", "ActualGradualStatusBar", UIParent, "GradualAnimatedStatusBarTemplate")
        assert(bar.GainFlareAnimationTexture, "missing gain flare texture")
        assert(bar.LevelUpTexture, "missing level-up texture")
        assert(not bar.GainFlareAnimation:IsPlaying(), "gain flare unexpectedly playing")
        assert(not bar.LevelUpRolloverAnimation:IsPlaying(), "rollover unexpectedly playing")
        assert(not bar.LevelUpMaxAnimation:IsPlaying(), "max animation unexpectedly playing")
        assert(not bar.LevelUpMaxAlphaAnimation:IsPlaying(), "max alpha animation unexpectedly playing")
        assert(not bar.GainFlareAnimationTexture:IsShown(), "gain flare texture initially shown")
        assert(not bar.LevelUpTexture:IsShown(), "level-up texture initially shown")
        bar:SetAnimationTextures("UI-HUD-ExperienceBar-Flare-Rested-2x-Flipbook", "UI-HUD-ExperienceBar-Fill-Rested-2x-Flipbook")
        assert(not bar.GainFlareAnimationTexture:IsShown(), "gain flare shown by atlas change")
        assert(not bar.LevelUpTexture:IsShown(), "level-up shown by atlas change")
        bar.GainFlareAnimation:Play()
        assert(bar.GainFlareAnimationTexture:IsShown(), "gain flare not shown during animation")
    "#,
    )
    .unwrap();
    env.fire_on_update(1.0).unwrap();
    env.exec(
        r#"
        assert(not ActualGradualStatusBar.GainFlareAnimation:IsPlaying())
        assert(not ActualGradualStatusBar.GainFlareAnimationTexture:IsShown(), "gain flare left shown after completion")
        ActualGradualStatusBar.LevelUpRolloverAnimation:Play()
        assert(ActualGradualStatusBar.LevelUpTexture:IsShown(), "level-up not shown during animation")
    "#,
    )
    .unwrap();
    env.fire_on_update(2.0).unwrap();
    env.exec(
        r#"
        assert(not ActualGradualStatusBar.LevelUpRolloverAnimation:IsPlaying())
        assert(not ActualGradualStatusBar.LevelUpTexture:IsShown(), "level-up left shown after completion")
    "#,
    )
    .unwrap();
}

#[test]
fn custom_button_texture_key_keeps_hidden_state_when_atlas_changes() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    let addon = create_test_addon(
        r#"<Ui><Button name="CustomTextureButton" parent="UIParent">
            <Layers><Layer level="ARTWORK">
                <Texture parentKey="CustomArt" hidden="true"/>
            </Layer></Layers>
        </Button></Ui>"#,
        "CustomTextureVisibility",
    );
    load_addon(
        &env.loader_env(),
        &addon.path().join("CustomTextureVisibility.toc"),
    )
    .unwrap();
    env.exec(
        r#"
        assert(not CustomTextureButton.CustomArt:IsShown())
        CustomTextureButton.CustomArt:SetAtlas("checkbox-minimal")
        assert(not CustomTextureButton.CustomArt:IsShown(), "custom button child shown by SetAtlas")
    "#,
    )
    .unwrap();
}

#[test]
fn xml_animation_group_onload_hides_target_textures() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r##"
        XmlAnimTargetMixin = {}
        function XmlAnimTargetMixin:Show()
            self:SetTargetsShown(true, self:GetAnimations())
        end
        function XmlAnimTargetMixin:Hide()
            self:SetTargetsShown(false, self:GetAnimations())
        end
        function XmlAnimTargetMixin:SetTargetsShown(shown, ...)
            for i = 1, select("#", ...) do
                local anim = select(i, ...)
                local target = anim and anim:GetTarget()
                if target and target.SetShown then
                    target:SetShown(shown)
                end
            end
        end
    "##,
    )
    .unwrap();

    let addon = create_test_addon(
        r#"<Ui>
        <AnimationGroup name="XmlAnimTargetTemplate" mixin="XmlAnimTargetMixin" virtual="true">
            <Scripts><OnLoad method="Hide"/></Scripts>
        </AnimationGroup>
        <Frame name="XmlAnimTargetFrame" parent="UIParent">
            <Layers>
                <Layer level="ARTWORK">
                    <Texture parentKey="Pulse" file="Interface\Icons\INV_Misc_QuestionMark" setAllPoints="true"/>
                </Layer>
            </Layers>
            <Animations>
                <AnimationGroup parentKey="PulseAnim" inherits="XmlAnimTargetTemplate">
                    <Alpha childKey="Pulse" order="1" fromAlpha="0" toAlpha="1" duration="1"/>
                </AnimationGroup>
            </Animations>
        </Frame>
    </Ui>"#,
        "XmlAnimTargetOnLoad",
    );

    load_addon(
        &env.loader_env(),
        &addon.path().join("XmlAnimTargetOnLoad.toc"),
    )
    .unwrap();

    let hidden: bool = env
        .eval("return XmlAnimTargetFrame.Pulse:IsShown() == false")
        .unwrap();
    assert!(
        hidden,
        "XML animation-group OnLoad should hide child targets before play"
    );
}

// Wrath has no Blizzard_SharedXML addon.
#[cfg(not(feature = "client-wrath"))]
fn copy_shared_xml_sources(source: &std::path::Path, shared: &std::path::Path) {
    for file in [
        "AnimationTemplates.lua",
        "AnimationTemplates.xml",
        "Vector2D.lua",
        "Vector3D.lua",
        "ModelSceneMixin.lua",
        "ModelSceneMixin.xml",
        "ScriptedAnimations/ScriptAnimatedModelScene.lua",
        "ScriptedAnimations/ScriptAnimatedModelScene.xml",
    ] {
        let target = shared.join(file);
        std::fs::create_dir_all(target.parent().unwrap()).unwrap();
        std::fs::copy(source.join(file), target).unwrap();
    }
}

#[cfg(not(feature = "client-wrath"))]
fn write_shared_xml_toc(shared: &std::path::Path, consumer_file: &str) -> std::path::PathBuf {
    let toc = shared.join("Blizzard_SharedXML.toc");
    let mut file = std::fs::File::create(&toc).unwrap();
    for entry in [
        "AnimationTemplates.lua",
        "ModelSceneMixin.lua",
        "Vector2D.lua",
        "Vector3D.lua",
        "ScriptedAnimations/ScriptAnimatedModelScene.lua",
        "AnimationTemplates.xml",
        "ModelSceneMixin.xml",
        "ScriptedAnimations/ScriptAnimatedModelScene.xml",
        consumer_file,
    ] {
        writeln!(file, "{entry}").unwrap();
    }
    toc
}

#[cfg(not(feature = "client-wrath"))]
fn shared_xml_fixture() -> (tempfile::TempDir, std::path::PathBuf) {
    let cache = wow_ui_sim::blizzard_ui_sync::default_cache_addons_path().unwrap();
    let source = cache.join("Blizzard_SharedXML");
    let addon = tempfile::tempdir().unwrap();
    let shared = addon.path().join("Blizzard_SharedXML");
    std::fs::create_dir(&shared).unwrap();
    copy_shared_xml_sources(&source, &shared);
    (addon, shared)
}

#[cfg(not(feature = "client-wrath"))]
#[test]
fn shared_animation_template_setplaying_runs_visibility_handlers() {
    clear_templates();
    let (_addon, shared) = shared_xml_fixture();
    let env = WowLuaEnv::new().unwrap();
    std::fs::write(
        shared.join("AnimationConsumer.xml"),
        r#"<Ui><Frame name="AnimationOwner" parent="UIParent" hidden="true">
            <Animations><AnimationGroup parentKey="Anim" inherits="VisibleWhilePlayingAnimGroupTemplate">
                <Alpha duration="2" fromAlpha="0" toAlpha="1"/>
            </AnimationGroup></Animations>
        </Frame></Ui>"#,
    )
    .unwrap();
    let toc = write_shared_xml_toc(&shared, "AnimationConsumer.xml");
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec("assert(not AnimationOwner:IsShown()); AnimationOwner.Anim:SetPlaying(true); assert(AnimationOwner:IsShown() and AnimationOwner.Anim:IsPlaying()); AnimationOwner.Anim:SetPlaying(false); assert(not AnimationOwner:IsShown() and not AnimationOwner.Anim:IsPlaying())").unwrap();
}

const CLASS_TALENTS_SET_BACKGROUND_ANIMATIONS: &str = r#"
PlayerSpellsUtil.ToggleClassTalentFrame()
local frame = PlayerSpellsFrame.TalentsFrame
assert(PlayerSpellsFrame:IsShown(), "class talent toggle did not open PlayerSpellsFrame")
assert(frame:IsShown(), "class talent toggle did not show TalentsFrame")
assert(#frame.backgroundAnims > 0, "TalentsFrame has no background animations")
for _, group in ipairs(frame.backgroundAnims) do
    assert(group:IsPlaying(), "background animation did not start")
    for _, animation in ipairs({ group:GetAnimations() }) do
        local target = animation:GetTarget()
        if target then assert(target:IsShown(), "animation target did not show") end
    end
end
PlayerSpellsUtil.ToggleClassTalentFrame()
assert(not PlayerSpellsFrame:IsShown(), "class talent toggle did not close PlayerSpellsFrame")
assert(not frame:IsVisible(), "closing PlayerSpellsFrame did not hide TalentsFrame")
for _, group in ipairs(frame.backgroundAnims) do
    assert(not group:IsPlaying(), "background animation did not stop")
    for _, animation in ipairs({ group:GetAnimations() }) do
        local target = animation:GetTarget()
        if target then assert(not target:IsVisible(), "animation target did not hide") end
    end
end
"#;

prefork_full_ui_case! {
fn class_talents_background_animation_consumer_runs_set_playing(env: &WowLuaEnv) {
    env.exec(CLASS_TALENTS_SET_BACKGROUND_ANIMATIONS)
        .expect("original ClassTalentsFrame consumer should run visibility handlers");
}
}

// Wrath has no Blizzard_SharedXMLBase, whose EventRegistry the model scene mixin calls.
post_wrath_ui_fixture! {
const SCRIPT_ANIMATED_MODEL_SCENE_ACTIONS: &str = r#"
local order = {}
AnimationScene:ExecuteOrDelayUntilSceneSet(function() table.insert(order, "first") end)
AnimationScene:ExecuteOrDelayUntilSceneSet(function() table.insert(order, "second") end)
assert(#AnimationScene.delayedActions == 2 and #order == 0)
-- Skip actor creation; this test covers only scene and queue state.
AnimationScene:SetFromModelSceneID(10, nil, true)
assert(AnimationScene:GetModelSceneID() == 10)
-- ScriptAnimatedModelScene.lua: the first refresh sets ScriptedAnimationModelSceneID.
AnimationScene:RefreshModelScene()
assert(AnimationScene:GetModelSceneID() == 343)
assert(table.concat(order, ",") == "first,second")
assert(AnimationScene.delayedActions == nil)
local ranAfterSet = false
AnimationScene:ExecuteOrDelayUntilSceneSet(function() ranAfterSet = true end)
assert(ranAfterSet)
"#;

#[test]
fn script_animated_model_scene_template_drains_actions_in_order() {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    clear_templates();
    let (_addon, shared) = shared_xml_fixture();
    // ModelSceneMixin:SetFromModelSceneID triggers EventRegistry, published by
    // Blizzard_SharedXML's TOC dependency Blizzard_SharedXMLBase
    // (GlobalCallbackRegistry.lua:1).
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_SharedXMLBase"], &[]);
    std::fs::write(shared.join("SceneConsumer.xml"), r#"<Ui><ModelScene name="AnimationScene" parent="UIParent" hidden="true" setAllPoints="true" inherits="ScriptAnimatedModelSceneTemplate"/></Ui>"#).unwrap();
    let toc = write_shared_xml_toc(&shared, "SceneConsumer.xml");
    load_addon(&env.loader_env(), &toc).unwrap();
    env.exec(SCRIPT_ANIMATED_MODEL_SCENE_ACTIONS).unwrap();
}
}
