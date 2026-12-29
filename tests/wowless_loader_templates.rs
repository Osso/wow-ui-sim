use crate::common::wowless_loader_fixture::{load_addon, write_addon};

fn load_templates(xml: &str) -> wow_ui_sim::lua_api::WowLuaEnv {
    let root = tempfile::tempdir().unwrap();
    write_addon(root.path(), "TemplateData", "", &[("Templates.xml", xml)]);
    load_addon(root.path(), "TemplateData")
}

fn literal_template_fixture() -> wow_ui_sim::lua_api::WowLuaEnv {
    load_templates(
        r#"<Ui>
  <Frame name='WowlessApiTemplateKeyValues1' virtual='true'>
    <KeyValues><KeyValue key='apiTemplateFrom1' value='true' type='boolean'/></KeyValues>
  </Frame>
  <Frame name='WowlessApiTemplateKeyValues2' virtual='true'>
    <KeyValues><KeyValue key='apiTemplateFrom2' value='true' type='boolean'/></KeyValues>
  </Frame>
  <AnimationGroup name='WowlessApiTemplateLooping1' virtual='true' looping='REPEAT'/>
  <AnimationGroup name='WowlessApiTemplateLooping2' virtual='true' looping='BOUNCE'/>
  <Animation name='WowlessApiTemplateSmoothing1' virtual='true' smoothing='IN'/>
  <Animation name='WowlessApiTemplateSmoothing2' virtual='true' smoothing='OUT'/>
  <Frame name='WowlessApiTemplateEmpty1' virtual='true'/>
  <Frame name='WowlessApiTemplateEmpty2' virtual='true'/>
</Ui>"#,
    )
}

#[test]
fn wowless_loader_region_templates_are_literal() {
    literal_template_fixture().eval::<()>(r#"
        local first = 'WowlessApiTemplateKeyValues1'
        local both = first .. ',WowlessApiTemplateKeyValues2'
        local frame = CreateFrame('Frame')
        for _, method in ipairs({'CreateTexture', 'CreateFontString', 'CreateLine', 'CreateMaskTexture'}) do
            assert(frame[method](frame, nil, nil, first).apiTemplateFrom1 == true, method)
            assert(not pcall(frame[method], frame, nil, nil, both), method)
        end
    "#).unwrap();
}

#[test]
fn wowless_loader_child_template_validation_ignores_case() {
    let env = load_templates(
        r#"<Ui>
  <Texture name='ValidatedTexture' virtual='true'>
    <Size x='17' y='23'/>
    <KeyValues><KeyValue key='caseMatched' value='true' type='boolean'/></KeyValues>
  </Texture>
  <FontString name='ValidatedFontString' virtual='true' justifyH='RIGHT'/>
</Ui>"#,
    );
    env.eval::<()>(
        r#"
        local frame = CreateFrame('Frame')
        assert(frame:CreateTexture(nil, nil, 'ValidatedTexture'):GetObjectType() == 'Texture')
        assert(frame:CreateTexture(nil, nil, 'validatedtexture'):GetObjectType() == 'Texture')
        assert(frame:CreateTexture(nil, nil, 'validatedtexture'):GetWidth() == 17)
        assert(frame:CreateMaskTexture(nil, nil, 'validatedTEXTURE').caseMatched == true)
        assert(frame:CreateLine(nil, nil, 'VALIDATEDTEXTURE').caseMatched == true)
        assert(frame:CreateFontString(nil, nil, 'validatedfontstring'):GetJustifyH() == 'RIGHT')
        for _, method in ipairs({'CreateTexture', 'CreateMaskTexture', 'CreateLine', 'CreateFontString'}) do
            local ok, reason = pcall(frame[method], frame, nil, nil, 'unknown_region')
            assert(not ok and reason:find([[Couldn't find inherited node "unknown_region"]], 1, true), method)
        end
    "#,
    )
    .unwrap();
}

#[test]
fn wowless_loader_animation_templates_are_literal() {
    literal_template_fixture()
        .eval::<()>(
            r#"
        local frame = CreateFrame('Frame')
        local group = frame:CreateAnimationGroup(nil, 'wowlessapitemplatelooping1')
        assert(group:GetLooping() == 'REPEAT')
        assert(not pcall(frame.CreateAnimationGroup, frame, nil,
            'WowlessApiTemplateLooping1,WowlessApiTemplateLooping2'))
        local animation = group:CreateAnimation('Animation', nil, 'wowlessapitemplatesmoothing1')
        assert(animation:GetSmoothing() == 'IN')
        assert(not pcall(group.CreateAnimation, group, 'Animation', nil,
            'WowlessApiTemplateSmoothing1,WowlessApiTemplateSmoothing2'))
        local path = group:CreateAnimation('Path')
        local point = path:CreateControlPoint(nil, 'WowlessApiTemplateEmpty1')
        assert(point:GetObjectType() == 'ControlPoint')
        assert(not pcall(path.CreateControlPoint, path, nil,
            'WowlessApiTemplateEmpty1,WowlessApiTemplateEmpty2'))
    "#,
        )
        .unwrap();
}

const PADDED_TEMPLATES: &str = r#"<Ui>
  <Texture name=' PaddedTexture ' virtual='true' mixin='PaddedMixin'>
    <Size x='17' y='23'/>
    <KeyValues><KeyValue key='padded' value='true' type='boolean'/></KeyValues>
  </Texture>
  <FontString name=' PaddedFontString ' virtual='true' justifyH='RIGHT' mixin='PaddedMixin'/>
  <Frame name=' PaddedFrame ' virtual='true'>
    <KeyValues><KeyValue key='padded' value='true' type='boolean'/></KeyValues>
  </Frame>
  <AnimationGroup name=' PaddedGroup ' virtual='true' looping='REPEAT'/>
  <Animation name=' PaddedAnimation ' virtual='true' smoothing='IN'/>
</Ui>"#;

#[test]
fn wowless_loader_region_template_whitespace_is_literal() {
    load_templates(PADDED_TEMPLATES).eval::<()>(r#"
        PaddedMixin = {fromPaddedMixin = true}
        local frame = CreateFrame('Frame')
        local texture = frame:CreateTexture(nil, nil, ' paddedtexture ')
        assert(texture:GetWidth() == 17 and texture.padded and texture.fromPaddedMixin)
        assert(frame:CreateMaskTexture(nil, nil, ' PADDEDTEXTURE ').padded)
        assert(frame:CreateLine(nil, nil, ' paddedtexture ').padded)
        assert(frame:CreateTexture(nil, nil, ' paddedframe ').padded)
        local text = frame:CreateFontString(nil, nil, ' paddedfontstring ')
        assert(text:GetJustifyH() == 'RIGHT' and text.fromPaddedMixin)
        for method, name in pairs({CreateTexture = 'PaddedTexture', CreateMaskTexture = 'PaddedTexture',
                                   CreateLine = 'PaddedTexture', CreateFontString = 'PaddedFontString'}) do
            local ok, message = pcall(frame[method], frame, nil, nil, name)
            assert(not ok and message:find([[Couldn't find inherited node "]] .. name .. '"', 1, true), method)
        end
    "#).unwrap();
}

#[test]
fn wowless_loader_animation_template_whitespace_is_literal() {
    load_templates(PADDED_TEMPLATES)
        .eval::<()>(
            r#"
        local frame = CreateFrame('Frame')
        local group = frame:CreateAnimationGroup(nil, ' paddedgroup ')
        assert(group:GetLooping() == 'REPEAT')
        assert(group:CreateAnimation('Animation', nil, ' PADDEDANIMATION '):GetSmoothing() == 'IN')
        local ok, reason = pcall(group.CreateAnimation, group, 'Animation', nil, 'PaddedAnimation')
        assert(not ok and reason == [[AnimationGroup:CreateAnimation(): Couldn't find inherited node "PaddedAnimation"]])
        ok, reason = pcall(frame.CreateAnimationGroup, frame, nil, '  ')
        assert(not ok and reason:find([[Couldn't find inherited node "  "]], 1, true))
    "#,
        )
        .unwrap();
}

/// Wrath has no `ModelScene`.
#[cfg(not(feature = "client-wrath"))]
#[test]
fn wowless_loader_actor_templates_are_literal() {
    literal_template_fixture()
        .eval::<()>(
            r#"
        local first = 'WowlessApiTemplateKeyValues1'
        local scene = CreateFrame('ModelScene')
        assert(scene:CreateActor(nil, first).apiTemplateFrom1 == true)
        assert(not pcall(scene.CreateActor, scene, nil, first .. ',WowlessApiTemplateKeyValues2'))
    "#,
        )
        .unwrap();
}

fn assert_xml_attribute(
    tag: &str,
    section: (&str, &str),
    attribute: &str,
    getter: &str,
    cases: &[(&str, &str)],
) {
    let (open, close) = section;
    let mut xml = format!("<Ui><Frame name='XmlAttributeFixture'>{open}");
    for (index, (value, _)) in cases.iter().enumerate() {
        xml.push_str(&format!(
            "<{tag} {attribute}='{value}' parentKey='Case{index}'/>"
        ));
    }
    xml.push_str(&format!("{close}</Frame></Ui>"));
    let env = load_templates(&xml);
    for (index, (value, expected)) in cases.iter().enumerate() {
        let actual: String = env
            .eval(&format!(
                "return tostring(XmlAttributeFixture.Case{index}:{getter}())"
            ))
            .unwrap();
        assert_eq!(actual, *expected, "{tag} {attribute}={value}");
    }
}

const LAYER: (&str, &str) = ("<Layers><Layer>", "</Layer></Layers>");
const FRAMES: (&str, &str) = ("<Frames>", "</Frames>");

#[test]
fn wowless_loader_xml_animation_group_looping() {
    assert_xml_attribute(
        "AnimationGroup",
        ("<Animations>", "</Animations>"),
        "looping",
        "GetLooping",
        &[
            ("BOUNCE", "BOUNCE"),
            ("bounce", "BOUNCE"),
            ("NONE", "NONE"),
            ("none", "NONE"),
            ("REPEAT", "REPEAT"),
            ("repeat", "REPEAT"),
            ("nonsense", "NONE"),
        ],
    );
}

#[test]
fn wowless_loader_xml_fontstring_horizontal_justification() {
    assert_xml_attribute(
        "FontString",
        LAYER,
        "justifyh",
        "GetJustifyH",
        &[
            ("CENTER", "CENTER"),
            ("center", "CENTER"),
            ("LEFT", "LEFT"),
            ("left", "LEFT"),
            ("RIGHT", "RIGHT"),
            ("right", "RIGHT"),
            ("nonsense", "CENTER"),
        ],
    );
}

#[test]
fn wowless_loader_xml_fontstring_vertical_justification() {
    assert_xml_attribute(
        "FontString",
        LAYER,
        "justifyv",
        "GetJustifyV",
        &[
            ("BOTTOM", "BOTTOM"),
            ("bottom", "BOTTOM"),
            ("MIDDLE", "MIDDLE"),
            ("middle", "MIDDLE"),
            ("TOP", "TOP"),
            ("top", "TOP"),
            ("nonsense", "MIDDLE"),
        ],
    );
}

#[cfg(any(feature = "retail-12-0-0", feature = "client-wowforever"))]
#[test]
fn wowless_loader_xml_fontstring_scale_animation_mode() {
    assert_xml_attribute(
        "FontString",
        LAYER,
        "scaleanimationmode",
        "GetScaleAnimationMode",
        &[("FontSize", "0"), ("Vertex", "1"), ("nonsense", "0")],
    );
}

#[test]
fn wowless_loader_xml_slider_orientation() {
    assert_xml_attribute(
        "Slider",
        FRAMES,
        "orientation",
        "GetOrientation",
        &[
            ("HORIZONTAL", "HORIZONTAL"),
            ("horizontal", "HORIZONTAL"),
            ("VERTICAL", "VERTICAL"),
            ("vertical", "VERTICAL"),
            ("nonsense", "VERTICAL"),
        ],
    );
}

#[test]
fn wowless_loader_xml_statusbar_preserves_explicit_orientation() {
    assert_xml_attribute(
        "StatusBar",
        FRAMES,
        "orientation",
        "GetOrientation",
        &[("VERTICAL", "VERTICAL"), ("HORIZONTAL", "HORIZONTAL")],
    );
}

#[test]
fn wowless_loader_xml_orientation_defaults_depend_on_widget_type() {
    let env = load_templates(
        r#"<Ui><Slider name='XmlDefaultSlider'/><StatusBar name='XmlDefaultStatusBar'/></Ui>"#,
    );
    let (slider, bar): (String, String) = env
        .eval("return XmlDefaultSlider:GetOrientation(), XmlDefaultStatusBar:GetOrientation()")
        .unwrap();
    assert_eq!(slider, "VERTICAL");
    assert_eq!(bar, "HORIZONTAL");
}

#[test]
fn wowless_loader_xml_texture_alpha_mode() {
    assert_xml_attribute(
        "Texture",
        LAYER,
        "alphamode",
        "GetBlendMode",
        &[
            ("ADD", "ADD"),
            ("add", "ADD"),
            ("ALPHAKEY", "ALPHAKEY"),
            ("alphakey", "ALPHAKEY"),
            ("BLEND", "BLEND"),
            ("blend", "BLEND"),
            ("DISABLE", "DISABLE"),
            ("disable", "DISABLE"),
            ("MOD", "MOD"),
            ("mod", "MOD"),
            ("nonsense", "BLEND"),
        ],
    );
}
