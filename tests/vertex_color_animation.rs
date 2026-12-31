//! Patch 10.2.5 VertexColor examples plus clean-room item 48 byte behavior.
#[path = "common/vertex_color_expected.rs"]
pub(crate) mod vertex_color_expected;
use vertex_color_expected::{decode_table_lua, decoded};
use wow_ui_sim::loader::load_addon;
use wow_ui_sim::lua_api::WowLuaEnv;

fn setup() -> WowLuaEnv {
    let env = WowLuaEnv::new().unwrap();
    env.exec(&decode_table_lua()).unwrap();
    env.exec(SETUP_LUA).unwrap();
    env
}

const SETUP_LUA: &str = r#"
        function near(actual, expected)
            assert(math.abs(actual - expected) < 0.00001,
                tostring(actual) .. " differs from " .. tostring(expected))
        end
        function rgba(object, r, g, b, a)
            local ar, ag, ab, aa = object:GetRGBA()
            near(ar, r); near(ag, g); near(ab, b); near(aa, a)
        end
        function checkByte(actual, byte, channel)
            assert(actual == DECODE[byte],
                channel .. ': ' .. tostring(actual) .. ' ~= ' .. tostring(DECODE[byte]))
        end
        function vertexBytes(texture, br, bg, bb, ba)
            local r, g, b, a = texture:GetVertexColor()
            checkByte(r, br, 'r'); checkByte(g, bg, 'g')
            checkByte(b, bb, 'b'); checkByte(a, ba, 'a')
        end
        texture = UIParent:CreateTexture()
        texture:SetVertexColor(0.2, 0.3, 0.4, 0.5)
        group = texture:CreateAnimationGroup()
        animation = group:CreateAnimation("VertexColor")
"#;

fn assert_vertex_bytes(env: &WowLuaEnv, object: &str, bytes: [u8; 4]) {
    let [r, g, b, a] = bytes;
    env.exec(&format!("vertexBytes({object}, {r}, {g}, {b}, {a})"))
        .unwrap();
}

fn configure(env: &WowLuaEnv) {
    env.exec(
        r#"
        animation:SetStartColor({ r = 1, g = 0.2, b = 0, a = 0.25 })
        animation:SetEndColor({ r = 0, g = 0.6, b = 1, a = 0.75 })
        animation:SetDuration(2)
        "#,
    )
    .unwrap();
}

const SCOPED_ENDPOINT_LUA: &str = r#"
    local methods = {'SetStartColor', 'SetEndColor', 'GetStartColor', 'GetEndColor'}
    for _, method in ipairs(methods) do
        assert(type(animation[method]) == 'function', 'VertexColor missing ' .. method)
        assert(rawget(animation, method) == nil, method .. ' is on the object')
    end
    local start = { r = 0.1, g = 0.2, b = 0.3, a = 0.4 }
    local finish = { r = 0.9, g = 0.8, b = 0.7, a = 0.6 }
    animation:SetStartColor(start)
    animation:SetEndColor(finish)
    start.r = 1
    finish.a = 1
    rgba(animation:GetStartColor(), 0.1, 0.2, 0.3, 0.4)
    rgba(animation:GetEndColor(), 0.9, 0.8, 0.7, 0.6)

    local receivers = {CreateFrame('Frame'), texture, group}
    for _, animationType in ipairs({
        'Animation', 'Alpha', 'Translation', 'Scale', 'Rotation',
        'LineTranslation', 'LineScale', 'Path', 'FlipBook',
        'TextureCoord', 'RadialProgress',
    }) do
        receivers[#receivers + 1] = group:CreateAnimation(animationType)
    end
    for _, receiver in ipairs(receivers) do
        for _, method in ipairs(methods) do
            assert(receiver[method] == nil, receiver:GetObjectType() .. ' exposes ' .. method)
        end
    end
"#;

#[test]
fn vertex_color_animation_endpoints_are_scoped_to_vertex_color_receivers() {
    let env = setup();
    env.exec(SCOPED_ENDPOINT_LUA).unwrap();
}

/// A method of a mixin is a field of the object, so it goes before the method of the type.
#[test]
fn a_mixin_overrides_an_endpoint_method_of_one_animation() {
    let env = setup();
    env.exec(
        r#"
        local other = group:CreateAnimation('VertexColor')
        local native = animation.SetStartColor
        Mixin(animation, {
            SetStartColor = function(self, color)
                self.seen = color
                native(self, color)
            end,
        })
        local color = { r = 1, g = 0, b = 0, a = 1 }
        animation:SetStartColor(color)
        assert(animation.seen == color)
        rgba(animation:GetStartColor(), 1, 0, 0, 1)
        assert(other.SetStartColor == native and other.seen == nil)
        "#,
    )
    .unwrap();
}

#[test]
fn vertex_color_animation_endpoints_are_independent_color_objects() {
    let env = setup();
    env.exec(
        r#"
        local start = { r = 1, g = 0.2, b = 0, a = 0.25 }
        local finish = { r = 0, g = 0.6, b = 1, a = 0.75 }
        assert(select('#', animation:SetStartColor(start)) == 0)
        assert(select('#', animation:SetEndColor(finish)) == 0)
        assert(select('#', animation:GetStartColor()) == 1)
        assert(select('#', animation:GetEndColor()) == 1)
        rgba(animation:GetStartColor(), 1, 0.2, 0, 0.25)
        rgba(animation:GetEndColor(), 0, 0.6, 1, 0.75)
        start.r = 0.3
        animation:GetEndColor().b = 0.1
        rgba(animation:GetStartColor(), 1, 0.2, 0, 0.25)
        rgba(animation:GetEndColor(), 0, 0.6, 1, 0.75)
        vertexBytes(texture, 51, 77, 102, 128)
        "#,
    )
    .unwrap();
}

// Item 49(a): final apply precedes animation (0x14054cbac / 0x1405601dc)
// and group (0x14054bb60 / 0x14055f190) OnFinished.
const FINISH_CALLBACKS_LUA: &str = r#"
    finished = ''
    animation:SetScript('OnFinished', function()
        vertexBytes(texture, 0, 153, 255, 191)
        finished = finished .. 'a'
    end)
    group:SetScript('OnFinished', function()
        vertexBytes(texture, 0, 153, 255, 191)
        finished = finished .. 'g'
    end)
"#;

#[test]
fn vertex_color_animation_interpolates_all_channels_through_natural_completion() {
    // Item 49(c): the alpha flag only affects 0x14052dcf0 / 0x140540a30.
    for final_alpha in [false, true] {
        let env = setup();
        configure(&env);
        env.exec(FINISH_CALLBACKS_LUA).unwrap();
        env.exec(&format!(
            "group:SetToFinalAlpha({final_alpha}); group:Play()"
        ))
        .unwrap();
        assert_vertex_bytes(&env, "texture", [255, 51, 0, 64]);
        env.exec("assert(texture:GetAlpha() == DECODE[64])")
            .unwrap();
        env.fire_on_update(0.5).unwrap();
        assert_vertex_bytes(&env, "texture", [192, 76, 62, 95]);
        env.fire_on_update(0.5).unwrap();
        assert_vertex_bytes(&env, "texture", [128, 101, 126, 127]);
        env.exec("assert(finished == '')").unwrap();
        env.fire_on_update(1.0).unwrap();
        env.exec("assert(group:IsDone() and finished == 'ag')")
            .unwrap();
        assert_vertex_bytes(&env, "texture", [0, 153, 255, 191]);
    }
}

/// VERIFIED (clean-room 258): a group without duration finishes inside `Play`.
#[test]
fn vertex_color_animation_zero_duration_applies_end_color_on_completion() {
    let env = setup();
    configure(&env);
    env.exec(FINISH_CALLBACKS_LUA).unwrap();
    env.exec("animation:SetDuration(0); group:Play()").unwrap();
    env.exec("assert(group:IsDone() and finished == 'ag')")
        .unwrap();
    assert_vertex_bytes(&env, "texture", [0, 153, 255, 191]);
}

#[test]
fn vertex_color_animation_alpha_replaces_texture_scalar() {
    // clean-room item 48(c): animated alpha replaces GetAlpha scalar, no multiply.
    let env = setup();
    configure(&env);
    env.exec("group:Play(); assert(texture:GetAlpha() == DECODE[64], 'animated scalar did not replace 128')")
        .unwrap();
    env.fire_on_update(0.5).unwrap();
    let alpha: f64 = env.eval("return texture:GetAlpha()").unwrap();
    assert_eq!(alpha, f64::from(95.0_f32 * f32::from_bits(0x3b80_8081)));
}

#[test]
fn vertex_color_animation_does_not_restore_on_stop_or_hide() {
    // Item 49(d): Stop core (0x14054ba20 / 0x14055f050) does not apply a sample.
    let env = setup_child_target();
    for action in ["group:Stop()", "owner:Hide()"] {
        env.fire_on_update(0.5).unwrap();
        let before: (f64, f64, f64, f64) = env.eval("return owner.Icon:GetVertexColor()").unwrap();
        assert_ne!(
            before.0,
            decoded(51),
            "test must leave its original tint before {action}"
        );
        env.exec(action).unwrap();
        env.fire_on_update(0.0).unwrap();
        let after: (f64, f64, f64, f64) = env.eval("return owner.Icon:GetVertexColor()").unwrap();
        assert_eq!(
            after, before,
            "{action} must preserve the last written color"
        );
        env.exec("owner:Show(); group:Play()").unwrap();
    }
}

const BOUNCE_SETUP_LUA: &str = r#"
    animation:SetStartColor({ r = 1, g = 0, b = 0, a = 1 })
    animation:SetEndColor({ r = 0, g = 0, b = 1, a = 1 })
    animation:SetDuration(2)
    group:SetLooping("BOUNCE")
    group:Play()
"#;

#[test]
fn vertex_color_animation_source_bounce_and_reverse_use_owner_timeline() {
    let env = setup();
    env.exec(BOUNCE_SETUP_LUA).unwrap();
    for (elapsed, bytes) in [
        (1.0, [128, 0, 126, 255]),
        (1.0, [0, 0, 255, 255]),
        (0.5, [64, 0, 190, 255]),
        (1.5, [255, 0, 0, 255]),
        (0.5, [192, 0, 62, 255]),
    ] {
        env.fire_on_update(elapsed).unwrap();
        env.exec("assert(group:IsPlaying())").unwrap();
        assert_vertex_bytes(&env, "texture", bytes);
    }
    env.exec("group:Stop(); group:SetLooping('NONE'); group:Play(true)")
        .unwrap();
    assert_vertex_bytes(&env, "texture", [0, 0, 255, 255]);
    env.fire_on_update(0.5).unwrap();
    assert_vertex_bytes(&env, "texture", [64, 0, 190, 255]);
}

#[test]
fn vertex_color_animation_smoothing_and_delays_follow_modeled_time_progress() {
    let env = setup();
    configure(&env);
    env.exec(
        "animation:SetStartDelay(0.5); animation:SetEndDelay(0.5); \
         animation:SetSmoothing('IN'); group:Play()",
    )
    .unwrap();
    env.fire_on_update(0.5).unwrap();
    assert_vertex_bytes(&env, "texture", [255, 51, 0, 64]);
    env.fire_on_update(0.5).unwrap();
    assert_vertex_bytes(&env, "texture", [236, 58, 18, 73]);
    env.fire_on_update(1.5).unwrap();
    assert_vertex_bytes(&env, "texture", [0, 153, 255, 191]);
    for (mode, bytes) in [
        ("NONE", [192, 76, 62, 95]),
        ("OUT", [158, 89, 96, 112]),
        ("IN_OUT", [218, 65, 36, 82]),
        ("OUT_IN", [218, 65, 36, 82]),
    ] {
        env.exec(&format!(
            "group:Stop(); animation:SetStartDelay(0); animation:SetEndDelay(0); \
             animation:SetSmoothing('{mode}'); group:Play()"
        ))
        .unwrap();
        env.fire_on_update(0.5).unwrap();
        assert_vertex_bytes(&env, "texture", bytes);
    }
}

const CHILD_TARGET_SETUP_LUA: &str = r#"
    owner = CreateFrame('Frame', nil, UIParent)
    owner.Icon = owner:CreateTexture()
    owner.Other = owner:CreateTexture()
    owner.Icon:SetVertexColor(0.2, 0.3, 0.4, 0.5)
    group = owner:CreateAnimationGroup()
    animation = group:CreateAnimation('VertexColor')
    animation:SetChildKey('Icon')
    assert(animation:GetTarget() == owner.Icon)
"#;

fn setup_child_target() -> WowLuaEnv {
    let env = setup();
    env.exec(CHILD_TARGET_SETUP_LUA).unwrap();
    configure(&env);
    env.exec("group:Play()").unwrap();
    env
}

#[test]
fn vertex_color_animation_child_target_waits_for_cycle_end_on_finish() {
    let env = setup_child_target();
    env.fire_on_update(1.0).unwrap();
    env.exec("group:Pause()").unwrap();
    assert_vertex_bytes(&env, "owner.Icon", [128, 101, 126, 127]);
    assert_vertex_bytes(&env, "owner.Other", [255, 255, 255, 255]);
    env.fire_on_update(0.5).unwrap();
    env.exec("group:Play()").unwrap();
    assert_vertex_bytes(&env, "owner.Icon", [128, 101, 126, 127]);
    env.fire_on_update(0.5).unwrap();
    assert_vertex_bytes(&env, "owner.Icon", [64, 127, 190, 158]);
    env.exec("group:Stop()").unwrap();
    assert_vertex_bytes(&env, "owner.Icon", [64, 127, 190, 158]);
    env.exec("owner.Icon:SetVertexColor(0.8, 0.7, 0.6, 0.9); group:Play()")
        .unwrap();
    env.fire_on_update(0.5).unwrap();
    assert_vertex_bytes(&env, "owner.Icon", [192, 76, 62, 95]);
    env.exec("owner:Hide(); assert(group:IsPlaying())").unwrap();
    assert_vertex_bytes(&env, "owner.Icon", [192, 76, 62, 95]);
    env.exec("group:Stop()").unwrap();
    verify_pending_finish_at_cycle_end(&env);
}

fn verify_pending_finish_at_cycle_end(env: &WowLuaEnv) {
    // Item 49(b): pending bit (0x1408cd8ad / 0x1408c175d) blocks loop restart.
    env.exec("owner:Show(); group:SetLooping('REPEAT'); group:Play()")
        .unwrap();
    env.fire_on_update(0.5).unwrap();
    env.exec("group:Finish(); assert(group:IsPendingFinish())")
        .unwrap();
    assert_vertex_bytes(env, "owner.Icon", [192, 76, 62, 95]);
    env.fire_on_update(0.5).unwrap();
    env.exec("assert(group:IsPlaying() and group:IsPendingFinish())")
        .unwrap();
    assert_vertex_bytes(env, "owner.Icon", [128, 101, 126, 127]);
    env.fire_on_update(1.0).unwrap();
    env.exec("assert(group:IsDone() and not group:IsPendingFinish())")
        .unwrap();
    assert_vertex_bytes(env, "owner.Icon", [0, 153, 255, 191]);
    assert_vertex_bytes(env, "owner.Other", [255, 255, 255, 255]);
}

const XML_FIXTURE_XML: &str = r#"<Ui>
        <Frame name="VertexColorFixture" parent="UIParent">
            <Layers><Layer><Texture parentKey="Icon">
                <Animations><AnimationGroup parentKey="Colors" looping="BOUNCE">
                    <VertexColor parentKey="Color" duration="2">
                        <StartColor r="1" g="0" b="0"/>
                        <EndColor r="0" g="0" b="1"/>
                    </VertexColor>
                </AnimationGroup></Animations>
            </Texture></Layer></Layers>
        </Frame>
    </Ui>"#;

const XML_RUNTIME_LUA: &str = r#"
    animation:SetStartColor({ r = 1, g = 0, b = 0, a = 1 })
    animation:SetEndColor({ r = 0, g = 0, b = 1, a = 1 })
    animation:SetDuration(2)
    group:SetLooping('BOUNCE')
    local xml = VertexColorFixture.Icon.Colors.Color
    rgba(xml:GetStartColor(), 1, 0, 0, 1)
    rgba(xml:GetEndColor(), 0, 0, 1, 1)
    VertexColorFixture.Icon.Colors:Play(); group:Play()
"#;

fn load_xml_fixture(env: &WowLuaEnv, xml: &str) {
    let addon = tempfile::tempdir().unwrap();
    std::fs::write(
        addon.path().join("VertexColorFixture.toc"),
        "## Title: VertexColorFixture\nVertexColorFixture.xml\n",
    )
    .unwrap();
    std::fs::write(addon.path().join("VertexColorFixture.xml"), xml).unwrap();
    load_addon(
        &env.loader_env(),
        &addon.path().join("VertexColorFixture.toc"),
    )
    .unwrap();
}

#[test]
fn vertex_color_animation_xml_matches_lua_source_example() {
    let env = setup();
    load_xml_fixture(&env, XML_FIXTURE_XML);
    env.exec(XML_RUNTIME_LUA).unwrap();
    for (delta, bytes) in [
        (0.5, [192, 0, 62, 255]),
        (1.5, [0, 0, 255, 255]),
        (0.5, [64, 0, 190, 255]),
    ] {
        env.fire_on_update(delta).unwrap();
        assert_vertex_bytes(&env, "texture", bytes);
        assert_vertex_bytes(&env, "VertexColorFixture.Icon", bytes);
    }
}

const XML_MIXIN_XML: &str = r#"<Ui>
        <VertexColor name="VertexColorBase" virtual="true" mixin="ColorBaseMixin">
            <Scripts><OnLoad method="OnLoad"/></Scripts>
        </VertexColor>
        <Frame name="VertexColorMixinFixture" parent="UIParent">
            <Animations><AnimationGroup parentKey="Colors">
                <VertexColor parentKey="Color" inherits="VertexColorBase"
                    mixin="ColorStartMixin, ColorNameMixin">
                    <StartColor r="1" g="0" b="0"/>
                    <EndColor r="0" g="0" b="1"/>
                    <KeyValues><KeyValue key="label" value="xml" type="string"/></KeyValues>
                </VertexColor>
                <VertexColor parentKey="Plain"/>
            </AnimationGroup></Animations>
        </Frame>
    </Ui>"#;

const XML_MIXIN_TABLES_LUA: &str = r#"
    ColorBaseMixin = {
        label = "base", GetLabel = function(self) return self.label end,
        OnLoad = function(self) self.loadedBy = "base" end,
    }
    ColorStartMixin = {
        SetStartColor = function(self, color) self.startCalls = (self.startCalls or 0) + 1 end,
    }
    ColorNameMixin = {
        label = "own", OnLoad = function(self) self.loadedBy = "own " .. self.label end,
    }
"#;

/// The own mixin replaces the inherited one, also for a script `method` of the template. The XML
/// colors do not call the mixin method (INFERRED: the client reads the attribute itself).
#[test]
fn an_xml_mixin_overrides_an_endpoint_method_of_one_animation() {
    let env = setup();
    env.exec(XML_MIXIN_TABLES_LUA).unwrap();
    load_xml_fixture(&env, XML_MIXIN_XML);
    env.exec(
        r#"
        local colors = VertexColorMixinFixture.Colors
        local color, plain = colors.Color, colors.Plain
        assert(color.SetStartColor == ColorStartMixin.SetStartColor and color.startCalls == nil)
        color:SetStartColor({ r = 0, g = 1, b = 0, a = 1 })
        assert(color.startCalls == 1, "the override did not run")
        rgba(color:GetStartColor(), 1, 0, 0, 1)
        rgba(color:GetEndColor(), 0, 0, 1, 1)
        assert(color:GetLabel() == "xml" and color.loadedBy == "own xml", color.loadedBy)
        assert(plain.GetLabel == nil and plain.SetStartColor ~= color.SetStartColor)

        local made = colors:CreateAnimation("VertexColor", nil, "VertexColorBase")
        assert(made:GetLabel() == "base" and made.loadedBy == "base")
        "#,
    )
    .unwrap();
}
