//! A grouped fixture keeps its XML templates for every test that forks from it.
//!
//! libtest runs each test on a new thread, and the template registries are
//! thread-local. The `shapes` cases pass in-process on their own; the driver
//! reruns them as one verified grouped family, where each case forks from a
//! fixture that another test thread built. A second driver checks that a
//! failing case still shows the assertion text of its forked child.

use std::process::Command;

use wow_ui_sim::lua_api::WowLuaEnv;
use wow_ui_sim::xml::{XmlElement, parse_xml, register_template};

const FAMILY: &str = "grouped_fixture_threads";
const FAIL_ENV: &str = "GROUPED_FIXTURE_THREADS_FAIL";
const FAILURE_TEXT: &str = "grouped fixture probe failed on request";

/// Simulator-owned fixture templates, not Blizzard templates.
const TEMPLATES_XML: &str = r#"
<Ui>
    <Frame name="GroupedFixtureFirstTemplate" virtual="true">
        <Frames>
            <Frame parentKey="FirstChild"/>
        </Frames>
    </Frame>
    <Frame name="GroupedFixtureSecondTemplate" virtual="true">
        <Frames>
            <Frame parentKey="SecondChild"/>
        </Frames>
    </Frame>
</Ui>
"#;

/// A fresh environment whose registry holds only the template at `index`.
fn env_with_template(index: usize) -> WowLuaEnv {
    let env = WowLuaEnv::new().expect("create Lua environment");
    let ui = parse_xml(TEMPLATES_XML).expect("parse fixture templates");
    let XmlElement::Frame(frame) = &ui.elements[index] else {
        panic!("fixture template {index} must be a Frame");
    };
    let name = frame.name.as_deref().expect("fixture template name");
    register_template(name, "Frame", frame.clone());
    env
}

fn assert_template_builds_keyed_child(env: &WowLuaEnv, template: &str, key: &str) {
    let built: bool = env
        .eval(&format!(
            "return CreateFrame('Frame', nil, UIParent, '{template}').{key} ~= nil"
        ))
        .expect("create a frame from the fixture template");
    assert!(built, "{template} must build its `{key}` child");
}

fn with_first_shape() {
    crate::common::grouped_fixture::with_env(
        "grouped_fixture_threads_first",
        || env_with_template(0),
        |env| assert_template_builds_keyed_child(env, "GroupedFixtureFirstTemplate", "FirstChild"),
    );
}

fn with_second_shape() {
    crate::common::grouped_fixture::with_env(
        "grouped_fixture_threads_second",
        || env_with_template(1),
        |env| {
            assert_template_builds_keyed_child(env, "GroupedFixtureSecondTemplate", "SecondChild")
        },
    );
}

/// Run in name order: the first shape is built, reused from another test
/// thread, and reused again after the second shape has been built.
mod shapes {
    #[test]
    fn a_first_shape_builds_its_template() {
        super::with_first_shape();
    }

    #[test]
    fn b_first_shape_keeps_its_template_on_a_later_test_thread() {
        super::with_first_shape();
    }

    #[test]
    fn c_second_shape_builds_its_template() {
        super::with_second_shape();
    }

    #[test]
    fn d_first_shape_keeps_its_template_after_the_second_shape() {
        super::with_first_shape();
    }
}

/// Passes unless the driver asks for a failure, which must then carry this text.
mod probe {
    #[test]
    fn assertion_text_reaches_the_report() {
        crate::common::grouped_fixture::with_env(
            "grouped_fixture_threads_first",
            || super::env_with_template(0),
            |_env| {
                assert!(
                    std::env::var_os(super::FAIL_ENV).is_none(),
                    "{}",
                    super::FAILURE_TEXT
                )
            },
        );
    }
}

/// Rerun this module's cases matching `filter` as one verified grouped family.
#[cfg(target_os = "linux")]
fn grouped_family(filter: &str, report: &std::path::Path) -> Command {
    let filter = format!("{FAMILY}::{filter}");
    let mut command = Command::new(std::env::current_exe().expect("integration test binary"));
    command
        .args([filter.as_str(), "--test-threads=1"])
        .env("RUST_TEST_THREADS", "1")
        .env("WOW_SIM_GROUPED_FIXTURE_FAMILIES", FAMILY)
        .env("WOW_SIM_GROUPED_FIXTURE_REPORT", report)
        .env_remove("WOW_SIM_GROUPED_FIXTURE")
        // The drivers read the report on stdout, which holds a failure text only with capture.
        .env_remove("RUST_TEST_NOCAPTURE")
        .env_remove(FAIL_ENV);
    command
}

#[cfg(target_os = "linux")]
#[test]
fn verified_grouped_family_keeps_fixture_templates_for_every_case() {
    let report = tempfile::NamedTempFile::new().expect("create fallback report");
    let output = grouped_family("shapes::", report.path())
        .output()
        .expect("run the grouped family");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(
        output.status.success() && stdout.contains("test result: ok. 4 passed; 0 failed;"),
        "grouped family failed\nstdout:\n{stdout}\nstderr:\n{}",
        String::from_utf8_lossy(&output.stderr)
    );
    let fallbacks = std::fs::read_to_string(report.path()).expect("read fallback report");
    assert_eq!(fallbacks, "", "every case must fork from a shared fixture");
}

#[cfg(target_os = "linux")]
#[test]
fn failed_grouped_case_reports_the_assertion_text_of_its_child() {
    let report = tempfile::NamedTempFile::new().expect("create fallback report");
    let output = grouped_family("probe::", report.path())
        .env(FAIL_ENV, "1")
        .output()
        .expect("run the failing grouped case");
    let stdout = String::from_utf8_lossy(&output.stdout);
    assert!(!output.status.success(), "the probe must fail:\n{stdout}");
    assert!(
        stdout.contains(FAILURE_TEXT),
        "the failed case must show the assertion text of its child:\n{stdout}"
    );
    let fallbacks = std::fs::read_to_string(report.path()).expect("read fallback report");
    assert_eq!(fallbacks, "", "the probe must fork from a shared fixture");
}
