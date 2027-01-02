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
        <Alpha duration="1" fromAlpha="1" toAlpha="0"/>
    </AnimationGroup></Animations>
</Frame></Ui>"#;

fn env_with_source_template(allow_untainted_creation: bool) -> WowLuaEnv {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    // The client has no `debug`; the XML of this test reads it.
    env.exec("_G.debug = debug").unwrap();
    let ui = parse_xml(SOURCE_TEMPLATE).unwrap();
    let XmlElement::Frame(frame) = &ui.elements[0] else {
        panic!("Expected a frame");
    };
    let mut frame = frame.clone();
    frame.allow_untainted_creation = allow_untainted_creation;
    register_template("ScriptSourceTemplate", "Frame", frame);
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
    let env = env_with_source_template(false);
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
    // The client has no `debug`; the XML of this test reads it.
    env.exec("_G.debug = debug").unwrap();
    let dir = create_test_addon(
        r#"<Ui><Frame name="AddonXmlSourceFrame">
            <Scripts>
                <OnLoad>self.loadSource = debug.getstacktaint() or 'secure'</OnLoad>
                <OnEvent>self.eventSource = debug.getstacktaint() or 'secure'</OnEvent>
            </Scripts>
        </Frame></Ui>"#,
        "AddonXmlSource",
    );
    // The source of an addon is its folder name.
    let addons = tempfile::tempdir().unwrap();
    let addon_dir = addons.path().join("AddonXmlSource");
    std::fs::rename(dir.path(), &addon_dir).unwrap();
    load_addon(&env.loader_env(), &addon_dir.join("AddonXmlSource.toc")).unwrap();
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

/// Create in one combat state and show in the other. Returns the sources of the
/// child's OnLoad and OnShow.
fn child_sources(env: &WowLuaEnv, creation_in_combat: bool) -> (String, String) {
    env.state().borrow_mut().player.in_combat = creation_in_combat;
    env.exec("CreateFromAddon()").unwrap();
    env.state().borrow_mut().player.in_combat = !creation_in_combat;
    env.exec("SourceProbe:Show()").unwrap();
    env.eval("return SourceProbe.Child.loadSource, SourceProbe.Child.showSource")
        .unwrap()
}

fn sources(load: &str, show: &str) -> (String, String) {
    (load.to_owned(), show.to_owned())
}

#[test]
fn combat_lockdown_at_creation_keeps_the_constructor_source() {
    let env = env_with_source_template(false);
    assert_eq!(child_sources(&env, false), sources("secure", "secure"));
    assert_eq!(
        child_sources(&env, true),
        sources("ConstructorAddon", "ConstructorAddon")
    );
}

#[test]
fn allow_untainted_creation_keeps_a_template_secure_in_combat_lockdown() {
    let env = env_with_source_template(true);
    assert_eq!(child_sources(&env, true), sources("secure", "secure"));
}

#[test]
fn xml_frame_runs_a_bound_intrinsic_method_once() {
    clear_templates();
    let env = WowLuaEnv::new().unwrap();
    env.exec(
        r#"
        IntrinsicRuns = { load = 0, show = 0 }
        IntrinsicOnceMixin = {
            OnLoad_Intrinsic = function() IntrinsicRuns.load = IntrinsicRuns.load + 1 end,
            OnShow_Intrinsic = function() IntrinsicRuns.show = IntrinsicRuns.show + 1 end,
        }
        "#,
    )
    .unwrap();
    let dir = create_test_addon(
        r#"<Ui><Frame name="IntrinsicOnceFrame" parent="UIParent" mixin="IntrinsicOnceMixin">
            <Scripts>
                <OnLoad method="OnLoad_Intrinsic"/>
                <OnShow method="OnShow_Intrinsic"/>
            </Scripts>
        </Frame></Ui>"#,
        "IntrinsicOnce",
    );
    load_addon(&env.loader_env(), &dir.path().join("IntrinsicOnce.toc")).unwrap();
    let runs: (i32, i32) = env
        .eval("return IntrinsicRuns.load, IntrinsicRuns.show")
        .unwrap();
    assert_eq!(runs, (1, 1));
}
