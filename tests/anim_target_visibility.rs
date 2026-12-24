//! Tests for animation group target visibility (TargetsVisibleWhilePlayingAnimGroupTemplate).
//!
//! Verifies the OnLoad → Mixin Hide → SetTargetsShown → GetTarget → SetShown chain
//! that hides animation targets (like cast bar Flakes textures) on load.

#[cfg(classic_client_api)]
use crate::common::blizzard_addon_harness::with_blizzard_addon_startup_shape;
use crate::xml_mask_child_path::load_xml;
use wow_ui_sim::lua_api::WowLuaEnv;

fn setup() -> WowLuaEnv {
    WowLuaEnv::new().expect("Failed to create Lua environment")
}

/// Define the TargetsVisibleWhilePlayingAnimGroupMixin equivalent in Lua.
const DEFINE_MIXIN: &str = r##"
    __TestTargetMixin = {}
    function __TestTargetMixin:Hide()
        self:SetTargetsShown(false, self:GetAnimations())
    end
    function __TestTargetMixin:Show()
        self:SetTargetsShown(true, self:GetAnimations())
    end
    function __TestTargetMixin:SetTargetsShown(shown, ...)
        for i = 1, select("#", ...) do
            local anim = select(i, ...)
            if anim then
                local target = anim:GetTarget()
                if target and target.SetShown then
                    target:SetShown(shown)
                end
            end
        end
    end
"##;

/// Create a frame with two child textures and an animation group targeting them.
/// Returns Lua code that sets up the frame and fires OnLoad.
fn setup_cast_bar_with_onload(env: &WowLuaEnv) {
    env.exec(DEFINE_MIXIN).unwrap();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestCastBar", UIParent)
        local flakes1 = f:CreateTexture("Flakes01", "ARTWORK")
        local flakes2 = f:CreateTexture("Flakes02", "ARTWORK")
        f.Flakes01 = flakes1
        f.Flakes02 = flakes2

        local ag = f:CreateAnimationGroup("StandardFinish")
        ag:SetScript("OnLoad", function(self, ...) self:Hide(...) end)
        local a1 = ag:CreateAnimation("Alpha")
        a1:SetChildKey("Flakes01")
        local a2 = ag:CreateAnimation("Alpha")
        a2:SetChildKey("Flakes02")
        Mixin(ag, __TestTargetMixin)

        do local onLoad = ag:GetScript("OnLoad")
        if onLoad then onLoad(ag) end end
    "#,
    )
    .unwrap();
}

/// Verify the full OnLoad chain hides animation targets.
#[test]
fn onload_hides_animation_targets() {
    let env = setup();
    setup_cast_bar_with_onload(&env);
    env.exec(
        r#"
        local f = TestCastBar
        assert(f.Flakes01:IsShown() == false,
            "Flakes01 should be hidden after OnLoad, got " .. tostring(f.Flakes01:IsShown()))
        assert(f.Flakes02:IsShown() == false,
            "Flakes02 should be hidden after OnLoad, got " .. tostring(f.Flakes02:IsShown()))
    "#,
    )
    .unwrap();
}

/// Verify texture alpha=0 from XML template is preserved after creation.
#[test]
fn texture_alpha_zero_preserved_from_template() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestAlphaFrame", UIParent)
        local tex = f:CreateTexture("AlphaTex", "ARTWORK")
        tex:SetAlpha(0)
        f.AlphaTex = tex
        assert(tex:GetAlpha() == 0,
            "Texture alpha should be 0 after SetAlpha(0), got " .. tex:GetAlpha())
        assert(tex:IsShown() == true,
            "Texture should still be shown (visible) even with alpha=0")
    "#,
    )
    .unwrap();
}

/// GetTarget returns the owner frame when no childKey is set.
#[test]
fn get_target_returns_owner_when_no_child_key() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestTargetOwner", UIParent)
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        local target = anim:GetTarget()
        assert(target ~= nil, "GetTarget should return owner frame")
        assert(target:GetName() == "TestTargetOwner",
            "Target should be owner frame, got " .. tostring(target:GetName()))
    "#,
    )
    .unwrap();
}

/// CAST_BAR_CAST_TIME global string must exist for OnUpdate to work.
#[test]
fn cast_bar_cast_time_string_exists() {
    let env = setup();
    env.exec(
        r#"
        assert(CAST_BAR_CAST_TIME ~= nil,
            "CAST_BAR_CAST_TIME global string must be defined")
        local text = string.format(CAST_BAR_CAST_TIME, 1.5)
        assert(type(text) == "string",
            "string.format(CAST_BAR_CAST_TIME, 1.5) should produce a string, got " .. type(text))
    "#,
    )
    .unwrap();
}

// Retail and Forever take GameRulesUtil from the original Blizzard_SharedXML
// (ef3c368835 retired the constant-true fallback there).
#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
fn game_rules_env() -> WowLuaEnv {
    use crate::common::blizzard_addon_harness::{
        blizzard_ui_dir, load_blizzard_addon_closure_into_env, new_blizzard_addon_env,
    };
    let ui = blizzard_ui_dir();
    let env = new_blizzard_addon_env(&ui);
    load_blizzard_addon_closure_into_env(&env, &ui, &["Blizzard_SharedXML"], &[]);
    env
}

#[cfg(not(any(feature = "retail-12-1-5", feature = "client-wowforever")))]
fn game_rules_env() -> WowLuaEnv {
    setup()
}

/// GameRulesUtil.ShouldShowPlayerCastBar must exist for UpdateShownState to work.
#[test]
fn game_rules_util_should_show_player_cast_bar() {
    let env = game_rules_env();
    env.exec(
        r#"
        assert(GameRulesUtil ~= nil,
            "GameRulesUtil global table must be defined")
        assert(GameRulesUtil.ShouldShowPlayerCastBar ~= nil,
            "GameRulesUtil.ShouldShowPlayerCastBar must be defined")
        assert(GameRulesUtil.ShouldShowPlayerCastBar() == true,
            "ShouldShowPlayerCastBar should return true")
    "#,
    )
    .unwrap();
}

/// GetTarget resolves childKey to the correct child texture.
#[test]
fn get_target_resolves_child_key() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestTargetChild", UIParent)
        local tex = f:CreateTexture("MyTex", "ARTWORK")
        f.MyTex = tex
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetChildKey("MyTex")
        local target = anim:GetTarget()
        assert(target ~= nil, "GetTarget should return child texture")
        assert(target:GetName() == "MyTex",
            "Target should be MyTex, got " .. tostring(target:GetName()))
    "#,
    )
    .unwrap();
}

/// Vendor forms: `Button.GlyphIcon`, and `$parent.BackgroundFlash` from an
/// `AnimationHolder` frame beside the texture.
#[test]
fn a_dotted_child_key_animates_only_the_nested_texture() {
    let env = setup();
    env.exec(
        r#"
        local root = CreateFrame("Frame", "DottedAnimRoot", UIParent)
        root.Flash = root:CreateTexture()
        root.Holder = CreateFrame("Frame", nil, root)
        root.Holder.Button = CreateFrame("Frame", nil, root.Holder)
        root.Holder.Button.Icon = root.Holder.Button:CreateTexture()
        local group = root.Holder:CreateAnimationGroup()
        local function fade(key)
            local anim = group:CreateAnimation("Alpha")
            anim:SetDuration(1)
            anim:SetFromAlpha(0)
            anim:SetToAlpha(1)
            anim:SetChildKey(key)
            return anim
        end
        assert(fade("$parent.Flash"):GetTarget() == root.Flash)
        assert(fade("Button.Icon"):GetTarget() == root.Holder.Button.Icon)
        group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        local root = DottedAnimRoot
        for _, texture in ipairs({root.Flash, root.Holder.Button.Icon}) do
            assert(math.abs(texture:GetAlpha() - 0.5) < 0.1, texture:GetAlpha())
        end
        for _, frame in ipairs({root, root.Holder, root.Holder.Button}) do
            assert(frame:GetAlpha() == 1)
        end
        "#,
    )
    .unwrap();
}

/// A path field is a raw field: a mixin field counts, a metatable field does not. A missing
/// field stops the walk at the last object.
#[test]
fn key_paths_read_fields_of_a_mixin_and_of_a_metatable() {
    let env = setup();
    env.exec(
        r#"
        local root = CreateFrame("Frame", "PathFieldRoot", UIParent)
        local icon, glow = root:CreateTexture(), root:CreateTexture()
        Mixin(root, { Icon = icon })
        local native = getmetatable(root)
        local glowReads = 0
        setmetatable(root, {
            __index = function(_, key)
                if key == "Glow" then
                    glowReads = glowReads + 1
                    return glow
                end
                return native.__index[key]
            end,
            __newindex = native.__newindex,
        })
        local group = root:CreateAnimationGroup()
        local function fade(setKey, key)
            local anim = group:CreateAnimation("Alpha")
            anim:SetDuration(1)
            anim:SetFromAlpha(0)
            anim:SetToAlpha(1)
            anim[setKey](anim, key)
            return anim:GetTarget()
        end
        assert(fade("SetChildKey", "Icon") == icon)
        assert(fade("SetTargetKey", "$parent.$parent.Glow") == root)
        group:Play()
        assert(glowReads == 0, glowReads)
        PathFieldRegions = { icon, root, glow }
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        local icon, root, glow = unpack(PathFieldRegions)
        assert(math.abs(icon:GetAlpha() - 0.5) < 0.1, icon:GetAlpha())
        assert(math.abs(root:GetAlpha() - 0.5) < 0.1, root:GetAlpha())
        assert(glow:GetAlpha() == 1)
        "#,
    )
    .unwrap();
}

/// `$parent` of an animation is its group, `$parent.$parent` the group owner.
#[test]
fn set_target_key_animates_the_named_child_and_not_the_owner() {
    let env = setup();
    env.exec(
        r#"
        local root = CreateFrame("Frame", "TargetKeyRoot", UIParent)
        root.Panel = CreateFrame("Frame", nil, root)
        root.Panel.Label = root.Panel:CreateFontString()
        local group = root:CreateAnimationGroup()
        local anim = group:CreateAnimation("Alpha")
        anim:SetDuration(1)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        anim:SetTargetKey("$parent.$parent.Panel.Label")
        assert(anim:GetTarget() == root.Panel.Label)
        group:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        local root = TargetKeyRoot
        local alpha = root.Panel.Label:GetAlpha()
        assert(math.abs(alpha - 0.5) < 0.1, alpha)
        assert(root:GetAlpha() == 1 and root.Panel:GetAlpha() == 1)
        "#,
    )
    .unwrap();
}

/// A missing field stops at the last object, which must be a region. Clean-room answer 115:
/// Retail 12.1.5.70688 and Mists 5.5.4.70631.
#[test]
fn a_missing_target_key_stops_at_the_last_region() {
    let env = setup();
    env.exec(
        r##"
        local root = CreateFrame("Frame", nil, UIParent)
        root.Icon = root:CreateTexture()
        root:CreateTexture("MissingTargetKeyName")
        local anim = root:CreateAnimationGroup():CreateAnimation("Alpha")
        local function check(method, key, expected)
            local count = select("#", anim[method](anim, key))
            assert(count == 1 and anim[method](anim, key) == true, key)
            assert(select("#", anim:GetTarget()) == 1 and anim:GetTarget() == expected, key)
        end
        check("SetTargetKey", "$parent.$parent.Icon", root.Icon)
        check("SetTargetKey", "Missing", nil)
        check("SetTargetKey", "$parent.Missing", nil)
        check("SetTargetKey", "$parent.$parent.Missing", root)
        check("SetChildKey", "Missing", root)
        check("SetChildKey", "MissingTargetKeyName", root)
        check("SetChildKey", "Icon.Missing", root.Icon)
        check("SetChildKey", "Icon.Missing.$parent", root.Icon)
        check("SetChildKey", "$parent.$parent.$parent.$parent.$parent", nil)

        check("SetChildKey", "Icon", root.Icon)
        for _, method in ipairs({"SetChildKey", "SetTargetKey"}) do
            assert(not pcall(anim[method], anim))
            assert(not pcall(anim[method], anim, nil))
        end
        assert(anim:GetTarget() == root.Icon, "an error keeps the selection")
        root.Icon = root:CreateTexture()
        assert(anim:GetTarget() == root.Icon, "GetTarget resolves the path again")
        "##,
    )
    .unwrap();
}

/// The accepted value is a table whose raw `[0]` is a frame identity, also a copy of it.
/// Anything else stops the walk at the last object (clean-room 204 A3).
#[test]
fn key_paths_accept_a_frame_identity_and_stop_at_other_values() {
    let env = setup();
    env.exec(
        r#"
        local root = CreateFrame("Frame", nil, UIParent)
        local icon = root:CreateTexture()
        root.Icon = icon
        root.Forged = { [0] = rawget(icon, 0) }
        root.Plain, root.Number, root.FakeId = {}, 7, { [0] = {} }
        local group = root:CreateAnimationGroup()
        root.Group = group
        local anim = group:CreateAnimation("Alpha")
        local function target(key)
            anim:SetChildKey(key)
            return anim:GetTarget()
        end
        assert(target("Forged") == icon)
        assert(target("Plain") == root and target("Number") == root)
        assert(target("FakeId") == root)
        assert(target("Icon.Plain.$parent") == icon)
        assert(target("$PARENTfoo") == UIParent)
        assert(target("") == nil, "an empty key")
        assert(target("Group") == nil, "a final animation group")

        local orphan = CreateFrame("Frame", nil, nil)
        local lone = orphan:CreateAnimationGroup():CreateAnimation("Alpha")
        lone:SetChildKey("Missing")
        assert(lone:GetTarget() == orphan)
        lone:SetChildKey("$parent")
        assert(lone:GetTarget() == nil, "$parent without a parent")
        "#,
    )
    .unwrap();
}

/// A field assigned after `Play` changes the target of the next update.
#[test]
fn a_child_key_assigned_after_play_is_the_next_target() {
    let env = setup();
    env.exec(
        r#"
        LateRoot = CreateFrame("Frame", nil, UIParent)
        local group = LateRoot:CreateAnimationGroup()
        local anim = group:CreateAnimation("Alpha")
        anim:SetDuration(1)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        anim:SetChildKey("Late")
        group:Play()
        LateRoot.Late = LateRoot:CreateTexture()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        local alpha = LateRoot.Late:GetAlpha()
        assert(math.abs(alpha - 0.5) < 0.1, alpha)
        "#,
    )
    .unwrap();
}

#[test]
fn key_paths_do_not_enter_a_forbidden_locked_down_object() {
    let env = setup();
    env.exec(
        r#"
        local root = CreateFrame("Frame", nil, UIParent)
        root.Child = CreateFrame("Frame", "LockedKeyChild", root)
        LockedKeyAnim = root:CreateAnimationGroup():CreateAnimation("Alpha")
        LockedKeyAnim:SetChildKey("Child")
        assert(LockedKeyAnim:GetTarget() == root.Child)
        "#,
    )
    .unwrap();
    {
        let mut state = env.state().borrow_mut();
        let child = state.widgets.get_id_by_name("LockedKeyChild").unwrap();
        let child = state.widgets.get_mut(child).unwrap();
        child.forbidden = true;
        child.full_lockdown = true;
    }
    env.exec("assert(LockedKeyAnim:GetTarget() == nil)")
        .unwrap();
}

/// XML `target` is one global name after a leading `$parent`, without a dot walk.
#[test]
fn xml_target_animates_the_named_region_and_not_the_owner() {
    let env = setup();
    load_xml(
        &env,
        r#"<Frame name="XmlTargetRoot">
            <Layers><Layer>
                <Texture name="$parentGlow" parentKey="Glow"/>
                <Texture name="XmlTargetBare" parentKey="Bare"/>
            </Layer></Layers>
            <Animations><AnimationGroup parentKey="Fade">
                <Alpha fromAlpha="0" toAlpha="1" duration="1" target="$parentGlow"/>
                <Alpha fromAlpha="0" toAlpha="1" duration="1" target="XmlTargetBare"/>
            </AnimationGroup></Animations>
        </Frame>"#,
    );
    env.exec(
        r#"
        local first, second = XmlTargetRoot.Fade:GetAnimations()
        assert(first:GetTarget() == XmlTargetRoot.Glow)
        assert(second:GetTarget() == XmlTargetRoot.Bare)
        second:SetTargetName("XmlTargetRoot.Glow")
        assert(second:GetTarget() == XmlTargetRoot.Bare, "no dot walk")
        XmlTargetRoot.Fade:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        local root = XmlTargetRoot
        assert(math.abs(root.Glow:GetAlpha() - 0.5) < 0.1, root.Glow:GetAlpha())
        assert(math.abs(root.Bare:GetAlpha() - 0.5) < 0.1, root.Bare:GetAlpha())
        assert(root:GetAlpha() == 1)
        "#,
    )
    .unwrap();
}

/// `relativeKey` anchors to the last object; only a result of nil is an error.
#[test]
fn set_point_relative_key_anchors_to_the_last_object() {
    let env = setup();
    env.exec(
        r#"
        local root = CreateFrame("Frame", nil, UIParent)
        root.Icon = root:CreateTexture()
        local region = root:CreateTexture()
        local function anchor(key)
            region:ClearAllPoints()
            region:SetPoint("TOPLEFT", key)
            return select(2, region:GetPoint(1))
        end
        assert(anchor("$parent.Icon") == root.Icon)
        assert(anchor("$parent.Icon.Missing") == root.Icon)
        assert(anchor("$Parent.Missing") == root)
        assert(anchor("$parentIcon") == root)
        "#,
    )
    .unwrap();
}

#[test]
fn a_missing_child_key_animates_the_owner() {
    let env = setup();
    env.exec(
        r#"
        MissingKeyOwner = CreateFrame("Frame", nil, UIParent)
        MissingKeyIdle = CreateFrame("Frame", nil, UIParent)
        for frame, key in pairs({
            [MissingKeyOwner] = "$parent.$parent.Missing",
            [MissingKeyIdle] = "Missing",
        }) do
            local group = frame:CreateAnimationGroup()
            local anim = group:CreateAnimation("Alpha")
            anim:SetDuration(1)
            anim:SetFromAlpha(0)
            anim:SetToAlpha(1)
            anim:SetTargetKey(key)
            group:Play()
        end
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        local alpha = MissingKeyOwner:GetAlpha()
        assert(math.abs(alpha - 0.5) < 0.1, alpha)
        assert(MissingKeyIdle:GetAlpha() == 1, "no target, no effect")
        "#,
    )
    .unwrap();
}

/// The template names the child before any instance has it.
#[test]
fn xml_target_key_animates_the_child_of_each_instance() {
    let env = setup();
    load_xml(
        &env,
        r#"<Frame name="TargetKeyTemplate" virtual="true">
            <Animations><AnimationGroup parentKey="Fade">
                <Alpha fromAlpha="0" toAlpha="1" duration="1" targetKey="$parent.$parent.Icon"/>
            </AnimationGroup></Animations>
            <Layers><Layer><Texture parentKey="Icon"/></Layer></Layers>
        </Frame>
        <Frame name="TargetKeyXml" inherits="TargetKeyTemplate"/>"#,
    );
    env.exec(
        r#"
        TargetKeyMade = CreateFrame("Frame", nil, UIParent, "TargetKeyTemplate")
        TargetKeyXml.Fade:Play()
        TargetKeyMade.Fade:Play()
        "#,
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec(
        r#"
        for _, frame in ipairs({TargetKeyXml, TargetKeyMade}) do
            assert(math.abs(frame.Icon:GetAlpha() - 0.5) < 0.1, frame.Icon:GetAlpha())
            assert(frame:GetAlpha() == 1)
        end
        "#,
    )
    .unwrap();
}

/// Consumer: `Blizzard_UIPanels_Game/Classic/LootFrame.xml:160-184`.
#[cfg(classic_client_api)]
#[test]
fn bonus_roll_fades_its_parts_and_not_the_whole_frame() {
    with_blizzard_addon_startup_shape(&["Blizzard_UIPanels_Game"], &[], |env, _| {
        env.exec(
            r#"
            BonusRollFrame:Show()
            BonusRollFrame.StartRollAnim:Play()
            "#,
        )
        .unwrap();
        env.fire_on_update(0.125).unwrap();
        env.exec(
            r#"
            local frame = BonusRollFrame
            local alpha = frame.PromptFrame:GetAlpha()
            assert(math.abs(alpha - 0.5) < 0.1, alpha)
            assert(frame.RollingFrame:GetAlpha() == 0)
            assert(frame:GetAlpha() == 1)
            frame.StartRollAnim:Stop()
            frame.RollingFrame:SetAlpha(1)
            frame.FinishRollAnim:Play()
            "#,
        )
        .unwrap();
        env.fire_on_update(0.1).unwrap();
        env.exec(
            r#"
            local frame = BonusRollFrame
            local alpha = frame.RollingFrame.Label:GetAlpha()
            assert(math.abs(alpha - 0.5) < 0.1, alpha)
            assert(frame.RollingFrame:GetAlpha() == 1 and frame:GetAlpha() == 1)
            frame.FinishRollAnim:Stop()
            "#,
        )
        .unwrap();
    });
}

#[test]
fn child_key_alpha_only_updates_target_texture() {
    let env = setup();
    env.exec(
        r#"
        local f = CreateFrame("Frame", "TestChildAlphaOwner", UIParent)
        f:SetAlpha(1)
        local tex = f:CreateTexture("MyTex", "ARTWORK")
        tex:SetAlpha(1)
        f.MyTex = tex
        local ag = f:CreateAnimationGroup()
        local anim = ag:CreateAnimation("Alpha")
        anim:SetDuration(1.0)
        anim:SetFromAlpha(0)
        anim:SetToAlpha(1)
        anim:SetChildKey("MyTex")
        ag:Play()
    "#,
    )
    .unwrap();

    env.fire_on_update(0.5).unwrap();

    let owner_alpha: f64 = env.eval("return TestChildAlphaOwner:GetAlpha()").unwrap();
    let tex_alpha: f64 = env
        .eval("return TestChildAlphaOwner.MyTex:GetAlpha()")
        .unwrap();

    assert!(
        (owner_alpha - 1.0).abs() < 0.01,
        "owner alpha should remain unchanged, got {owner_alpha}"
    );
    assert!(
        (tex_alpha - 0.5).abs() < 0.1,
        "child alpha should animate to ~0.5 at halfway point, got {tex_alpha}"
    );
}
