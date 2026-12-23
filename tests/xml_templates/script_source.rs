use super::*;

const SOURCE_TEMPLATE: &str = r#"<Ui><Frame name="ScriptSourceTemplate" virtual="true" hidden="true">
    <KeyValues><KeyValue key="fromTemplate" value="yes"/></KeyValues>
    <Frames><Frame parentKey="Child">
        <Scripts>
            <OnLoad>self.loadSource = debug.getstacktaint() or 'secure'</OnLoad>
            <OnShow>self.showSource = debug.getstacktaint() or 'secure'</OnShow>
        </Scripts>
    </Frame></Frames>
    <Animations><AnimationGroup parentKey="Fade">
        <Scripts><OnPlay>self.playSource = debug.getstacktaint() or 'secure'</OnPlay></Scripts>
    </AnimationGroup></Animations>
</Frame></Ui>"#;

fn env_with_source_template() -> WowLuaEnv {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    register_first_template(SOURCE_TEMPLATE, "ScriptSourceTemplate", "Frame");
    env.exec(
        r#"
        function CreateFromAddon()
            SourceProbe = CreateFrame('Frame', nil, UIParent, 'ScriptSourceTemplate')
            constructorSource = debug.getstacktaint()
        end
        debug.setobjecttaint(CreateFromAddon, 'ConstructorAddon')
        "#,
    )
    .unwrap();
    env
}

#[test]
fn blizzard_template_children_keep_the_template_source_for_an_addon_constructor() {
    let env = env_with_source_template();
    env.exec(
        r#"
        CreateFromAddon()
        SourceProbe:Show()
        SourceProbe.Fade:Play()
        "#,
    )
    .unwrap();
    let (load, show, play, key, caller): (String, String, String, bool, String) = env
        .eval(
            r#"return SourceProbe.Child.loadSource, SourceProbe.Child.showSource,
                SourceProbe.Fade.playSource, (issecurevariable(SourceProbe, 'fromTemplate')),
                constructorSource"#,
        )
        .unwrap();
    assert_eq!((load.as_str(), show.as_str()), ("secure", "secure"));
    assert_eq!(play, "secure");
    assert!(key, "template data has the source of the template");
    assert_eq!(caller, "ConstructorAddon");
}

#[test]
fn addon_xml_frame_scripts_run_under_the_addon() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    let dir = create_test_addon(
        r#"<Ui><Frame name="AddonXmlSourceFrame">
            <Scripts>
                <OnLoad>self.loadSource = debug.getstacktaint() or 'secure'</OnLoad>
                <OnEvent>self.eventSource = debug.getstacktaint() or 'secure'</OnEvent>
            </Scripts>
        </Frame></Ui>"#,
        "AddonXmlSource",
    );
    load_addon(&env.loader_env(), &dir.path().join("AddonXmlSource.toc")).unwrap();
    env.exec("AddonXmlSourceFrame:RegisterEvent('PLAYER_LOGIN')")
        .unwrap();
    env.fire_event("PLAYER_LOGIN").unwrap();
    let (load, event): (String, String) = env
        .eval("return AddonXmlSourceFrame.loadSource, AddonXmlSourceFrame.eventSource")
        .unwrap();
    assert_eq!(
        (load.as_str(), event.as_str()),
        ("AddonXmlSource", "AddonXmlSource")
    );
    let secure: bool = env.eval("return issecure()").unwrap();
    assert!(secure, "the loader restores its own source");
}
