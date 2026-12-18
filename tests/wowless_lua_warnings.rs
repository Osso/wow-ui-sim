//! Behavioral regressions for the LUA_WARNING compatibility model.
#![cfg(any(feature = "client-retail", feature = "client-wowforever"))]

use std::path::PathBuf;
use tempfile::TempDir;
use wow_ui_sim::loader::{LoadResult, load_addon};
use wow_ui_sim::lua_api::WowLuaEnv;

struct Fixture {
    _root: TempDir,
    toc: PathBuf,
}

fn write_fixture(addon_name: &str, toc: &str, files: &[(&str, &str)]) -> Fixture {
    let root = tempfile::tempdir().expect("fixture tempdir");
    let addon_dir = root.path().join("AddOns").join(addon_name);
    std::fs::create_dir_all(&addon_dir).expect("fixture addon directory");
    for (relative, contents) in files {
        let path = addon_dir.join(relative);
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent).expect("fixture parent directory");
        }
        std::fs::write(path, contents).expect("fixture file");
    }
    let toc_path = addon_dir.join(format!("{addon_name}.toc"));
    std::fs::write(&toc_path, toc).expect("fixture toc");
    Fixture {
        _root: root,
        toc: toc_path,
    }
}

fn load_fixture(env: &WowLuaEnv, fixture: &Fixture) -> LoadResult {
    load_addon(&env.loader_env(), &fixture.toc).expect("load warning fixture")
}

fn install_collector(env: &WowLuaEnv) {
    env.exec(
        r#"
        CapturedWarnings = {}
        local collector = CreateFrame("Frame")
        collector:RegisterEvent("LUA_WARNING")
        collector:SetScript("OnEvent", function(_, event, message)
            if event == "LUA_WARNING" then
                table.insert(CapturedWarnings, message)
            end
        end)
        "#,
    )
    .expect("install warning collector");
}

fn captured(env: &WowLuaEnv) -> Vec<String> {
    let joined: String = env
        .eval(
            r#"
            local out = {}
            for index, value in ipairs(CapturedWarnings or {}) do
                out[index] = tostring(value)
            end
            return table.concat(out, "\n")
            "#,
        )
        .expect("read captured warnings");
    if joined.is_empty() {
        Vec::new()
    } else {
        joined.split('\n').map(str::to_owned).collect()
    }
}

fn drain_and_capture(env: &WowLuaEnv) -> Vec<String> {
    env.fire_on_update(0.016).expect("drain warnings");
    captured(env)
}

#[test]
fn xml_diagnostics_warn_unrecognized_intrinsic_and_instantiate_nested_intrinsic() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "WarningProbe",
        "## Title: WarningProbe\nprobe.xml\n",
        &[
            (
                "probe.xml",
                r#"<Ui>
  <Frame name="RootIntrinsic" intrinsic="true" />
  <RootIntrinsic name="NestedIntrinsic" intrinsic="true">
    <Scripts><OnLoad>end,(function() end)()--</OnLoad></Scripts>
  </RootIntrinsic>
  <Include file="child.xml" />
</Ui>"#,
            ),
            ("child.xml", "<Ui><NestedIntrinsic /></Ui>"),
        ],
    );
    load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "Unrecognized XML: RootIntrinsic",
            "Unrecognized XML attribute: name",
            "Unrecognized XML attribute: intrinsic",
            "Unrecognized XML: Scripts",
            "Unrecognized XML: OnLoad",
            "Unknown frame type: NestedIntrinsic",
        ]
    );
}

#[test]
fn animation_group_invalid_looping_warns_once_and_valid_value_stays_silent() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "LoopProbe",
        "## Title: LoopProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <AnimationGroup name="AnimationGroup" looping="nonsense" />
  <AnimationGroup name="ValidGroup" looping="REPEAT" />
</Ui>"#,
        )],
    );
    load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec!["AnimationGroup AnimationGroup: Invalid looping value: nonsense"]
    );
}

#[test]
fn actor_template_warns_unknown_script_elements_and_runs_valid_on_load() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "ActorProbe",
        "## Title: ActorProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Actor name="ActorProbeTemplate" virtual="true">
    <Scripts>
      <OnLoad>end,(function() ActorProbeLoaded = true end)()--</OnLoad>
      <OnEvent>end,(function() ActorProbeEventRan = true end)()--</OnEvent>
    </Scripts>
  </Actor>
</Ui>"#,
        )],
    );
    load_fixture(&env, &fixture);
    let loaded: bool = env
        .eval(
            r#"
            local scene = CreateFrame("ModelScene")
            scene:CreateActor(nil, "ActorProbeTemplate")
            return ActorProbeLoaded == true and ActorProbeEventRan ~= true
            "#,
        )
        .expect("create actor");
    assert!(
        loaded,
        "valid actor OnLoad must run and OnEvent must not bind"
    );
    assert_eq!(
        drain_and_capture(&env),
        vec!["ModelSceneActor: Unknown script element %s"]
    );
}

#[test]
fn anchors_warn_for_self_and_missing_targets_but_not_valid_targets() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "AnchorProbe",
        "## Title: AnchorProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Frame name="AnchorTarget" />
  <Frame name="SelfAnchor">
    <Anchors><Anchor relativeTo="SelfAnchor" /></Anchors>
  </Frame>
  <Frame>
    <Anchors><Anchor relativeTo="AnchorTarget" /></Anchors>
  </Frame>
  <Frame>
    <Anchors><Anchor relativeTo="MissingFrame" /></Anchors>
  </Frame>
</Ui>"#,
        )],
    );
    load_fixture(&env, &fixture);
    let self_points: i32 = env
        .eval("return SelfAnchor:GetNumPoints()")
        .expect("self anchor points");
    assert_eq!(self_points, 0);
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "SelfAnchor: anchored to itself: SelfAnchor",
            "Unknown: Couldn't find relative frame: MissingFrame",
        ]
    );
}

#[cfg(feature = "client-retail")]
#[test]
fn duplicate_toc_file_load_is_reported_with_first_line() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "RepeatProbe",
        "## Title: RepeatProbe\nA.lua\n./A.lua\n",
        &[("A.lua", "RepeatProbeRuns = (RepeatProbeRuns or 0) + 1\n")],
    );
    load_fixture(&env, &fixture);
    let runs: i32 = env
        .eval("return RepeatProbeRuns")
        .expect("duplicate file still loads both times");
    assert_eq!(runs, 2);
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "Duplicate File Load Detected. [Interface/AddOns/RepeatProbe/A.lua] first loaded at [UnknownFile:2]"
        ]
    );
}

#[test]
fn error_handler_failure_queues_warning_only_when_handler_errors() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    env.exec(
        r#"
        local previous = geterrorhandler()
        seterrorhandler(function()
            error("handler error", 0)
        end)
        securecallfunction(error, "callback failure", 0)
        seterrorhandler(previous)
        securecallfunction(error, "normal failure", 0)
        "#,
    )
    .expect("securecall errors");
    assert_eq!(drain_and_capture(&env), vec!["handler error"]);
}

const UNKNOWN_ACTOR_SCRIPTS: [&str; 64] = [
    "OnAnimStarted",
    "OnArrowPressed",
    "OnAttributeChanged",
    "OnButtonUpdate",
    "OnChar",
    "OnCharComposition",
    "OnClick",
    "OnColorSelect",
    "OnCooldownDone",
    "OnCursorChanged",
    "OnDisable",
    "OnDoubleClick",
    "OnDragStart",
    "OnDragStop",
    "OnDressModel",
    "OnEditFocusGained",
    "OnEditFocusLost",
    "OnEnable",
    "OnEnter",
    "OnEnterPressed",
    "OnError",
    "OnEscapePressed",
    "OnEvent",
    "OnExternalLink",
    "OnFinished",
    "OnGamePadButtonDown",
    "OnGamePadButtonUp",
    "OnGamePadStick",
    "OnHide",
    "OnHorizontalScroll",
    "OnHyperlinkClick",
    "OnHyperlinkEnter",
    "OnHyperlinkLeave",
    "OnInputLanguageChanged",
    "OnKeyDown",
    "OnKeyUp",
    "OnLeave",
    "OnLoop",
    "OnMinMaxChanged",
    "OnMouseDown",
    "OnMouseUp",
    "OnMouseWheel",
    "OnMovieFinished",
    "OnPanFinished",
    "OnPause",
    "OnPlay",
    "OnReceiveDrag",
    "OnRequestNewSize",
    "OnScrollRangeChanged",
    "OnShow",
    "OnSizeChanged",
    "OnSpacePressed",
    "OnStop",
    "OnTabPressed",
    "OnTextChanged",
    "OnTextSet",
    "OnTooltipCleared",
    "OnTooltipSetDefaultAnchor",
    "OnTooltipSetFramestack",
    "OnUiMapChanged",
    "OnValueChanged",
    "OnVerticalScroll",
    "PostClick",
    "PreClick",
];

#[test]
fn warning_drain_caps_at_one_hundred_and_discards_the_excess() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let mut scripts = String::new();
    for name in UNKNOWN_ACTOR_SCRIPTS {
        scripts.push_str(&format!("<{name}>end,(function() end)()--</{name}>"));
    }
    let xml = format!(
        "<Ui><Actor name=\"CapTemplate\" virtual=\"true\"><Scripts>{scripts}</Scripts></Actor></Ui>"
    );
    let fixture = write_fixture(
        "CapProbe",
        "## Title: CapProbe\nprobe.xml\n",
        &[("probe.xml", &xml)],
    );
    load_fixture(&env, &fixture);
    env.exec(
        r#"
        local scene = CreateFrame("ModelScene")
        scene:CreateActor(nil, "CapTemplate")
        scene:CreateActor(nil, "CapTemplate")
        "#,
    )
    .expect("create actors for warning cap");
    let first = drain_and_capture(&env);
    assert_eq!(first.len(), 100);
    assert!(
        first
            .iter()
            .all(|message| message == "ModelSceneActor: Unknown script element %s")
    );
    let second = drain_and_capture(&env);
    assert_eq!(
        second, first,
        "excess warnings are discarded, not carried over"
    );
}

#[test]
fn xml_frame_creation_keeps_outer_operation_warnings_until_load_finishes() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "OperationProbe",
        "## Title: OperationProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Frame name="OperationAnchor" virtual="true">
    <Anchors><Anchor relativeTo="MissingInner" /></Anchors>
  </Frame>
  <Frame name="OperationOuter" virtual="true">
    <Anchors><Anchor relativeTo="MissingOuter" /></Anchors>
    <Scripts>
      <OnLoad>CreateFrame("Frame", "OperationChild", nil, "OperationAnchor")</OnLoad>
    </Scripts>
  </Frame>
  <Frame name="OperationTop" inherits="OperationOuter" />
</Ui>"#,
        )],
    );
    env.state().borrow_mut().begin_warning_operation();
    let _ = load_fixture(&env, &fixture);
    env.state().borrow_mut().finish_warning_operation();
    assert_eq!(
        drain_and_capture(&env),
        vec![
            "OperationChild: Couldn't find relative frame: MissingInner",
            "OperationTop: Couldn't find relative frame: MissingOuter",
        ]
    );
}

#[test]
fn inline_xml_script_compile_warning_strips_leading_whitespace_and_lua_error_prefix() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "InlineProbe",
        "## Title: InlineProbe\nprobe.xml\n",
        &[(
            "probe.xml",
            r#"<Ui>
  <Frame name="InlineBroken">
    <Scripts>
      <OnLoad>
        local value = 1
        return 'syntax' +
      </OnLoad>
    </Scripts>
  </Frame>
</Ui>"#,
        )],
    );
    let _ = load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec!["[string \"*UnknownFile:4_OnLoad\"]:3: unexpected symbol near 'end'"]
    );
}

#[test]
fn toc_compile_warning_is_not_prefixed_with_lua_error() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "SyntaxProbe",
        "## Title: SyntaxProbe\nbad.lua\n",
        &[("bad.lua", "local x = = 'bad'\n")],
    );
    let _ = load_fixture(&env, &fixture);
    assert_eq!(
        drain_and_capture(&env),
        vec!["Interface/AddOns/SyntaxProbe/bad.lua:1: unexpected symbol near '='"]
    );
}

#[test]
fn create_frame_invalid_warner_reports_warning_and_tainted_error_text() {
    let env = WowLuaEnv::new().expect("Lua environment");
    install_collector(&env);
    let fixture = write_fixture(
        "TaintProbe",
        "## Title: TaintProbe\nprobe.lua\n",
        &[(
            "probe.lua",
            r#"local ok, err = pcall(CreateFrame, "FontString")
assert(not ok, "CreateFrame must reject a FontString type")
assert(
    err == "CreateFrame(): Unknown frame type 'FontString'\nLua Taint: TaintProbe",
    tostring(err)
)
TaintProbeOk = true
"#,
        )],
    );
    let _ = load_fixture(&env, &fixture);
    let passed: bool = env
        .eval("return TaintProbeOk == true")
        .expect("TaintProbe result");
    assert!(
        passed,
        "CreateFrame error text must match the tainted client error"
    );
    assert_eq!(
        drain_and_capture(&env),
        vec!["Unknown frame type: FontString"]
    );
}
