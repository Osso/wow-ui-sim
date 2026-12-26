//! `MaskedTexture childKey` paths: a dotted key names a nested texture, and a
//! key that names no texture is reported.

use crate::addon_runtime_dependencies::capture_warnings;
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

/// Load one XML file as an addon and return the warnings of the load.
pub(crate) fn load_xml(env: &WowLuaEnv, xml: &str) -> String {
    let root = tempfile::tempdir().unwrap();
    let addon = root.path().join("MaskPath");
    std::fs::create_dir_all(&addon).unwrap();
    std::fs::write(addon.join("MaskPath.xml"), format!("<Ui>{xml}</Ui>")).unwrap();
    let toc = addon.join("MaskPath.toc");
    std::fs::write(&toc, "## Title: MaskPath\nMaskPath.xml\n").unwrap();
    let (result, warnings) = capture_warnings(|| load_addon(&env.loader_env(), &toc));
    result.unwrap();
    assert!(env.state().borrow().lua_errors.is_empty());
    warnings
}

/// A bar with a nested fill, then a mask on the frame that owns the bar.
fn masked_bar(name: &str, attributes: &str, keys: &[&str]) -> String {
    let masked: String = keys
        .iter()
        .map(|key| format!(r#"<MaskedTexture childKey="{key}"/>"#))
        .collect();
    format!(
        r#"<Frame name="{name}" {attributes}><Size x="100" y="20"/>
            <Frames><Frame parentKey="Bar">
                <Frames><Frame parentKey="Prediction"><Layers><Layer>
                    <Texture parentKey="Fill"/><Texture parentKey="Other"/>
                </Layer></Layers></Frame></Frames>
                <Layers><Layer><Texture parentKey="Background"/></Layer></Layers>
            </Frame></Frames>
            <Layers><Layer level="OVERLAY">
                <MaskTexture parentKey="Mask"><MaskedTextures>{masked}</MaskedTextures></MaskTexture>
            </Layer></Layers>
        </Frame>"#
    )
}

const BAR_KEYS: [&str; 2] = ["Bar.Prediction.Fill", "Bar.Background"];

const ASSERT_BAR_MASKS: &str = r#"
    local bar = frame.Bar
    for _, texture in ipairs({bar.Prediction.Fill, bar.Background}) do
        assert(texture:GetNumMaskTextures() == 1)
        assert(texture:GetMaskTexture(1) == frame.Mask)
    end
    assert(bar.Prediction.Other:GetNumMaskTextures() == 0)
"#;

#[test]
fn a_dotted_key_masks_the_nested_texture() {
    let env = WowLuaEnv::new().unwrap();
    let warnings = load_xml(&env, &masked_bar("MaskPathOwner", "", &BAR_KEYS));
    env.exec(&format!("local frame = MaskPathOwner {ASSERT_BAR_MASKS}"))
        .unwrap();
    assert!(!warnings.contains("childKey"), "{warnings}");
}

#[test]
fn a_dotted_key_of_a_template_masks_each_instance() {
    let env = WowLuaEnv::new().unwrap();
    load_xml(
        &env,
        &masked_bar("MaskPathTemplate", r#"virtual="true""#, &BAR_KEYS),
    );
    let (_, warnings) = capture_warnings(|| {
        env.exec(&format!(
            r#"
            for _ = 1, 2 do
                local frame = CreateFrame("Frame", nil, UIParent, "MaskPathTemplate")
                {ASSERT_BAR_MASKS}
            end
            "#
        ))
        .unwrap();
    });
    assert!(!warnings.contains("childKey"), "{warnings}");
}

/// Blizzard_ItemUpgradeUI.xml keeps its masks in a sibling of the masked frames.
#[test]
fn a_parent_key_starts_at_the_parent_of_the_mask_owner() {
    let env = WowLuaEnv::new().unwrap();
    let warnings = load_xml(
        &env,
        r#"<Frame name="MaskPathSiblings"><Frames>
            <Frame parentKey="Glow"><Layers><Layer><Texture parentKey="Sheen"/></Layer></Layers></Frame>
            <Frame parentKey="Masks"><Layers><Layer>
                <MaskTexture parentKey="Full"><MaskedTextures>
                    <MaskedTexture childKey="$parent.Glow.Sheen"/>
                </MaskedTextures></MaskTexture>
            </Layer></Layers></Frame>
        </Frames></Frame>"#,
    );
    env.exec(
        "assert(MaskPathSiblings.Glow.Sheen:GetMaskTexture(1) == MaskPathSiblings.Masks.Full)",
    )
    .unwrap();
    assert!(!warnings.contains("childKey"), "{warnings}");
}

#[test]
fn a_key_that_names_no_texture_is_reported_and_the_others_still_apply() {
    let env = WowLuaEnv::new().unwrap();
    let missing = ["Gone", "Bar.Gone", "Gone.Prediction.Fill"];
    let keys = [&missing[..], &BAR_KEYS[..]].concat();
    let warnings = load_xml(&env, &masked_bar("MaskPathMissing", "", &keys));
    env.exec(&format!("local frame = MaskPathMissing {ASSERT_BAR_MASKS}"))
        .unwrap();
    for key in missing {
        let expected =
            format!("mask texture 'Mask' of frame 'MaskPathMissing': childKey '{key}' names no");
        assert!(warnings.contains(&expected), "{key}: {warnings}");
    }
    assert_eq!(warnings.matches("childKey").count(), missing.len());
}

/// Clean-room answer 262: the loader masks each object of a texture type, and
/// reports a found object of another type. It does not use the Lua method.
#[test]
fn a_key_can_name_a_line_but_not_a_frame() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local texture = UIParent:CreateTexture()
        CountMasks = texture.GetNumMaskTextures
        local class = getmetatable(texture).__index
        class.AddMaskTexture = function() error("the loader called the Lua method") end
        "#,
    )
    .unwrap();
    let warnings = load_xml(
        &env,
        r#"<Frame name="MaskPathTypes">
            <Frames><Frame parentKey="Child"/></Frames>
            <Layers><Layer level="ARTWORK">
                <Line parentKey="Line"/>
                <MaskTexture parentKey="OtherMask"/>
                <FontString parentKey="Label"/>
                <MaskTexture parentKey="Mask"><MaskedTextures>
                    <MaskedTexture childKey="Child"/>
                    <MaskedTexture childKey="Label"/>
                    <MaskedTexture childKey="Line"/>
                    <MaskedTexture childKey="OtherMask"/>
                </MaskedTextures></MaskTexture>
            </Layer></Layers>
        </Frame>"#,
    );
    env.exec(
        "assert(CountMasks(MaskPathTypes.Line) == 1 and CountMasks(MaskPathTypes.OtherMask) == 1)",
    )
    .unwrap();
    for key in ["Child", "Label"] {
        assert!(
            warnings.contains(&format!("childKey '{key}' names no")),
            "{warnings}"
        );
    }
    assert_eq!(warnings.matches("childKey").count(), 2, "{warnings}");
}

#[test]
fn the_mask_methods_work_on_each_texture_type_only() {
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        local texture, mask = UIParent:CreateTexture(), UIParent:CreateMaskTexture()
        local add, get = texture.AddMaskTexture, texture.GetMaskTexture
        local count, remove = texture.GetNumMaskTextures, texture.RemoveMaskTexture
        for _, object in ipairs({ texture, UIParent:CreateLine(), UIParent:CreateMaskTexture() }) do
            add(object, mask)
            assert(count(object) == 1 and get(object, 1) == mask)
            remove(object, mask)
            assert(count(object) == 0)
        end
        for _, object in ipairs({ UIParent:CreateFontString(), CreateFrame("Frame") }) do
            for _, method in ipairs({ add, get, count, remove }) do
                local ok, message = pcall(method, object, mask)
                assert(not ok and message:find("Wrong object type for function", 1, true), message)
            end
        end
        "#,
    )
    .unwrap();
}

// Consumers: `Blizzard_UnitFrame/Mainline/PlayerFrame.xml:217-233` and
// `TargetFrame.xml`, whose masks name the bars under `HealthBar`.
#[cfg(modern_retail_api)]
prefork_full_ui_case! {
fn player_and_target_masks_cover_the_health_prediction_bars(env: &WowLuaEnv) {
    env.exec(
        r#"
        local player = PlayerFrame.PlayerFrameContent.PlayerFrameContentMain
        local target = TargetFrame.TargetFrameContent.TargetFrameContentMain
        for _, container in ipairs({player.HealthBarsContainer, target.HealthBarsContainer}) do
            local bar, mask = container.HealthBar, container.HealthBarMask
            for name, texture in pairs({
                heal = bar.MyHealPredictionBar.Fill,
                other = bar.OtherHealPredictionBar.Fill,
                absorb = bar.TotalAbsorbBar.Fill,
                overlay = bar.TotalAbsorbBar.TiledFillOverlay,
                glow = bar.OverAbsorbGlow,
                shadow = bar.HealAbsorbBar.LeftShadow,
            }) do
                -- `StatusBarOverlaySegment.xml:23` masks each Fill with its own FillMask too.
                local expected = {mask}
                if texture == texture:GetParent().Fill then
                    expected = {texture:GetParent().FillMask, mask}
                end
                assert(texture:GetNumMaskTextures() == #expected, name)
                for index, expectedMask in ipairs(expected) do
                    assert(texture:GetMaskTexture(index) == expectedMask, name)
                end
            end
        end
        "#,
    )
    .unwrap();
}
}
