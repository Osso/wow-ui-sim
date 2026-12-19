use crate::common::wowless_loader_fixture::{load_addon, write_addon};

#[test]
fn wowless_loader_child_object_templates_are_literal() {
    let root = tempfile::tempdir().unwrap();
    let xml = r#"<Ui>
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
</Ui>"#;
    write_addon(
        root.path(),
        "ApiTemplates",
        "",
        &[("ApiTemplates.xml", xml)],
    );
    let env = load_addon(root.path(), "ApiTemplates");
    let failures: String = env
        .eval(
            r#"
            local failures = {}
            local function expect(value, label)
                if not value then table.insert(failures, label) end
            end
            local kv1, kv2 = 'WowlessApiTemplateKeyValues1', 'WowlessApiTemplateKeyValues2'
            local both = kv1 .. ',' .. kv2

            local f = CreateFrame('Frame')
            local t = f:CreateTexture(nil, nil, kv1)
            expect(t.apiTemplateFrom1 == true, 'CreateTexture single')
            expect(not pcall(f.CreateTexture, f, nil, nil, both), 'CreateTexture comma')

            local fs = f:CreateFontString(nil, nil, kv1)
            expect(fs.apiTemplateFrom1 == true, 'CreateFontString single')
            expect(not pcall(f.CreateFontString, f, nil, nil, both), 'CreateFontString comma')

            local l = f:CreateLine(nil, nil, kv1)
            expect(l.apiTemplateFrom1 == true, 'CreateLine single')
            expect(not pcall(f.CreateLine, f, nil, nil, both), 'CreateLine comma')

            local m = f:CreateMaskTexture(nil, nil, kv1)
            expect(m.apiTemplateFrom1 == true, 'CreateMaskTexture single')
            expect(not pcall(f.CreateMaskTexture, f, nil, nil, both), 'CreateMaskTexture comma')

            local g = f:CreateAnimationGroup(nil, 'WowlessApiTemplateLooping1')
            expect(g:GetLooping() == 'REPEAT', 'CreateAnimationGroup single')
            expect(not pcall(f.CreateAnimationGroup, f, nil,
                'WowlessApiTemplateLooping1,WowlessApiTemplateLooping2'),
                'CreateAnimationGroup comma')

            local ag = CreateFrame('Frame'):CreateAnimationGroup()
            local a = ag:CreateAnimation('Animation', nil, 'WowlessApiTemplateSmoothing1')
            expect(a:GetSmoothing() == 'IN', 'CreateAnimation single')
            expect(not pcall(ag.CreateAnimation, ag, 'Animation', nil,
                'WowlessApiTemplateSmoothing1,WowlessApiTemplateSmoothing2'),
                'CreateAnimation comma')

            local p = CreateFrame('Frame'):CreateAnimationGroup():CreateAnimation('Path')
            local c = p:CreateControlPoint(nil, 'WowlessApiTemplateEmpty1')
            expect(c:GetObjectType() == 'ControlPoint', 'CreateControlPoint single')
            expect(not pcall(p.CreateControlPoint, p, nil,
                'WowlessApiTemplateEmpty1,WowlessApiTemplateEmpty2'),
                'CreateControlPoint comma')

            local scene = CreateFrame('ModelScene')
            local actor = scene:CreateActor(nil, kv1)
            expect(actor.apiTemplateFrom1 == true, 'CreateActor single')
            expect(not pcall(scene.CreateActor, scene, nil, both), 'CreateActor comma')

            return table.concat(failures, '\n')
            "#,
        )
        .unwrap();
    assert!(failures.is_empty(), "template failures:\n{failures}");
}

#[test]
fn wowless_loader_xml_template_attributes() {
    let mut cases = Vec::new();
    for value in [
        "BOUNCE", "bounce", "NONE", "none", "REPEAT", "repeat", "nonsense",
    ] {
        cases.push((
            format!("animationgroup_looping_{}", value.to_ascii_lowercase()),
            "AnimationGroup",
            "looping",
            value,
            "GetLooping",
            match value.to_ascii_uppercase().as_str() {
                "BOUNCE" => "BOUNCE",
                "REPEAT" => "REPEAT",
                _ => "NONE",
            }
            .to_string(),
        ));
    }
    for value in [
        "CENTER", "center", "LEFT", "left", "RIGHT", "right", "nonsense",
    ] {
        cases.push((
            format!("fontstring_justifyh_{}", value.to_ascii_lowercase()),
            "FontString",
            "justifyh",
            value,
            "GetJustifyH",
            match value.to_ascii_uppercase().as_str() {
                "LEFT" => "LEFT",
                "RIGHT" => "RIGHT",
                _ => "CENTER",
            }
            .to_string(),
        ));
    }
    for value in [
        "BOTTOM", "bottom", "MIDDLE", "middle", "TOP", "top", "nonsense",
    ] {
        cases.push((
            format!("fontstring_justifyv_{}", value.to_ascii_lowercase()),
            "FontString",
            "justifyv",
            value,
            "GetJustifyV",
            match value.to_ascii_uppercase().as_str() {
                "TOP" => "TOP",
                "BOTTOM" => "BOTTOM",
                _ => "MIDDLE",
            }
            .to_string(),
        ));
    }
    for (value, expected) in [("FontSize", "0"), ("Vertex", "1"), ("nonsense", "0")] {
        cases.push((
            format!(
                "fontstring_scaleanimationmode_{}",
                value.to_ascii_lowercase()
            ),
            "FontString",
            "scaleanimationmode",
            value,
            "GetScaleAnimationMode",
            expected.to_string(),
        ));
    }
    for value in [
        "HORIZONTAL",
        "horizontal",
        "VERTICAL",
        "vertical",
        "nonsense",
    ] {
        cases.push((
            format!("slider_orientation_{}", value.to_ascii_lowercase()),
            "Slider",
            "orientation",
            value,
            "GetOrientation",
            if value.eq_ignore_ascii_case("horizontal") {
                "HORIZONTAL"
            } else {
                "VERTICAL"
            }
            .to_string(),
        ));
    }
    for value in [
        "ADD", "add", "ALPHAKEY", "alphakey", "BLEND", "blend", "DISABLE", "disable", "MOD", "mod",
        "nonsense",
    ] {
        cases.push((
            format!("texture_alphamode_{}", value.to_ascii_lowercase()),
            "Texture",
            "alphamode",
            value,
            "GetBlendMode",
            match value.to_ascii_uppercase().as_str() {
                "ADD" | "ALPHAKEY" | "DISABLE" | "MOD" => value.to_ascii_uppercase(),
                _ => "BLEND".to_string(),
            },
        ));
    }
    let mut xml = String::from("<Ui><Frame name='WowlessGeneratedXmlTests'>\n");
    for (key, tag, attr, value, _, _) in &cases {
        match *tag {
            "AnimationGroup" => xml.push_str(&format!(
                "  <Animations><AnimationGroup {attr}='{value}' parentKey='{key}'/></Animations>\n"
            )),
            "Slider" => xml.push_str(&format!(
                "  <Frames><Slider {attr}='{value}' parentKey='{key}'/></Frames>\n"
            )),
            _ => xml.push_str(&format!(
                "  <Layers><Layer><{tag} {attr}='{value}' parentKey='{key}'/></Layer></Layers>\n"
            )),
        }
    }
    xml.push_str("</Frame></Ui>\n");

    let root = tempfile::tempdir().unwrap();
    write_addon(root.path(), "TemplateData", "", &[("Templates.xml", &xml)]);
    let env = load_addon(root.path(), "TemplateData");
    let mut mismatches = Vec::new();
    for (key, _, _, _, getter, expected) in &cases {
        let actual: String = env
            .eval(&format!(
                "local obj = WowlessGeneratedXmlTests.{key}; if obj == nil then return 'nil' end; return tostring(obj:{getter}())"
            ))
            .unwrap_or_else(|error| format!("error: {error}"));
        if actual != *expected {
            mismatches.push(format!("{key}: want {expected}, got {actual}"));
        }
    }
    assert!(
        mismatches.is_empty(),
        "template mismatches:\n{}",
        mismatches.join("\n")
    );
}
