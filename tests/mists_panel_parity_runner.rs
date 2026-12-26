#![cfg(feature = "client-mists")]

use std::collections::BTreeSet;
use std::path::PathBuf;
use std::process::Command;

#[path = "common/mists_panel_artifact_checks.rs"]
mod mists_panel_artifact_checks;
#[path = "common/mists_panel_interaction_checks.rs"]
mod mists_panel_interaction_checks;

const MISTS_PANEL_ROW_COUNT: &str = "38 panel rows validated";
const LATEST_LOCAL_PANEL_ARTIFACT_ROOT: &str =
    "target/mists-final-local-audit/panel-parity-with-saved-vars/";

fn repo_root() -> PathBuf {
    PathBuf::from(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"))
}

#[test]
fn runner_manifest_fails_when_a_panel_row_has_no_script_case() {
    let baseline = repo_root()
        .join("target")
        .join("mists-panel-parity-test")
        .join("missing-panel.md");
    std::fs::create_dir_all(baseline.parent().expect("baseline should have parent"))
        .expect("failed to create test baseline directory");
    std::fs::write(
        &baseline,
        [
            "| Panel | Status | Screenshot | Gap notes |",
            "|---|---|---|---|",
            "| Unknown Mists Panel | Pass | test-backed | intentionally unmapped |",
        ]
        .join("\n"),
    )
    .expect("failed to write test baseline");

    let output = Command::new(repo_root().join("scripts/mists-panel-parity.sh"))
        .arg("--validate-only")
        .arg("--baseline")
        .arg(&baseline)
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists panel parity runner");

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "runner validation should reject unmapped rows"
    );
    assert!(
        stderr.contains("no runner case for panel row: Unknown Mists Panel"),
        "runner should explain the missing case, got:\n{stderr}"
    );
}

#[test]
fn runner_manifest_covers_every_mists_panel_baseline_row() {
    let output = Command::new(repo_root().join("scripts/mists-panel-parity.sh"))
        .arg("--validate-only")
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists panel parity runner");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "runner manifest validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains(MISTS_PANEL_ROW_COUNT),
        "runner should report all current panel rows, got:\n{stdout}"
    );
}

#[test]
fn runner_manifest_accepts_saved_vars_mode() {
    let output = Command::new(repo_root().join("scripts/mists-panel-parity.sh"))
        .arg("--validate-only")
        .arg("--with-saved-vars")
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists panel parity runner");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "saved-vars runner validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains(MISTS_PANEL_ROW_COUNT),
        "saved-vars mode should still validate all panel rows, got:\n{stdout}"
    );
}

#[test]
fn runner_manifest_accepts_addon_mode() {
    let output = Command::new(repo_root().join("scripts/mists-panel-parity.sh"))
        .arg("--validate-only")
        .arg("--with-addons")
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists panel parity runner");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "addon-mode runner validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains(MISTS_PANEL_ROW_COUNT),
        "addon mode should still validate all panel rows, got:\n{stdout}"
    );
}

#[test]
fn addon_panel_matrix_validates_mists_addon_fixtures() {
    let no_addons = tempfile::tempdir().expect("create empty addon folder");
    let output = Command::new(repo_root().join("scripts/test-mists-addon-panels.sh"))
        .arg("--validate-only")
        .env("MISTS_ADDON_ROOT", no_addons.path())
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists addon panel matrix");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "addon panel matrix validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("9 installed Mists addon row(s) validated"),
        "addon panel matrix should validate the current Mists addon rows, got:\n{stdout}"
    );
}

#[test]
fn bounded_saved_vars_addon_samples_cover_installed_mists_addons() {
    let manifest_addons = mists_addon_names().into_iter().collect::<BTreeSet<_>>();
    let sample_addons = bounded_saved_vars_addon_sample_names();

    assert_eq!(
        manifest_addons, sample_addons,
        "every installed Mists addon should have at least one bounded saved-vars panel sample"
    );
}

#[test]
fn interaction_baseline_covers_every_passing_mists_panel() {
    let panel_names = passing_mists_panel_names();
    let interaction_names = interaction_covered_panel_names();

    assert_eq!(
        panel_names, interaction_names,
        "every passing Mists panel should have interaction evidence or an explicit documented gap"
    );
}

#[test]
fn interaction_baseline_references_existing_mists_tests() {
    mists_panel_interaction_checks::assert_interaction_test_references_exist(&repo_root());
}

#[test]
fn interaction_baseline_avoids_load_only_evidence_names() {
    mists_panel_interaction_checks::assert_interaction_rows_have_strong_evidence(&repo_root());
}

#[test]
fn interaction_baseline_covered_rows_cite_mists_tests() {
    mists_panel_interaction_checks::assert_covered_rows_cite_mists_tests(&repo_root());
}

#[test]
fn interaction_follow_up_rows_have_plan_remediation() {
    mists_panel_interaction_checks::assert_follow_up_rows_have_plan_remediation(&repo_root());
}

#[test]
fn interaction_baseline_schema_is_valid() {
    mists_panel_interaction_checks::assert_interaction_baseline_schema_is_valid(&repo_root());
}

#[test]
fn live_gui_smoke_runner_validates_micro_button_rows() {
    let output = Command::new(repo_root().join("scripts/mists-live-gui-smoke.sh"))
        .arg("--validate-only")
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists live GUI smoke validation");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "live GUI smoke validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("14 Mists live GUI micro-button row(s) validated"),
        "live GUI smoke should cover every Mists micro-button opener, got:\n{stdout}"
    );
}

#[test]
fn live_gui_smoke_runner_validates_hud_and_specialization_probes() {
    let output = Command::new(repo_root().join("scripts/mists-live-gui-smoke.sh"))
        .arg("--validate-only")
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists live GUI smoke validation");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "live GUI smoke validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("2 Mists live GUI direct probe(s) validated"),
        "live GUI smoke should validate idle HUD and specialization probes, got:\n{stdout}"
    );
}

#[test]
fn live_gui_smoke_runner_accepts_focused_button_validation() {
    let output = Command::new(repo_root().join("scripts/mists-live-gui-smoke.sh"))
        .arg("--validate-only")
        .arg("--button")
        .arg("CollectionsMicroButton")
        .current_dir(repo_root())
        .output()
        .expect("failed to run focused Mists live GUI smoke validation");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "focused live GUI smoke validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("1 Mists live GUI micro-button row(s) validated"),
        "focused live GUI smoke should validate exactly one row, got:\n{stdout}"
    );
}

#[test]
fn release_proof_command_validates_required_mists_lanes() {
    let no_addons = tempfile::tempdir().expect("create empty addon folder");
    let output = Command::new(repo_root().join("scripts/ci-mists-release-proof.sh"))
        .arg("--validate-only")
        .env("MISTS_ADDON_ROOT", no_addons.path())
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists release proof validation");

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "release proof validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );

    for expected_lane in [
        "baseline-lua-errors",
        "installed-addon-matrix",
        "panel-parity",
        "installed-addon-panel-matrix",
        "interaction-audit",
        "visual-comparison",
        "artifact-completeness",
    ] {
        assert!(
            stdout.contains(expected_lane),
            "release proof validation should list {expected_lane}, got:\n{stdout}"
        );
    }
}

#[test]
fn github_actions_runs_mists_release_proof_by_default() {
    let workflow_path = repo_root().join(".github/workflows/test.yml");
    let workflow = std::fs::read_to_string(&workflow_path).expect("failed to read workflow");
    let proof_job = workflow_job_block(&workflow, "mists-release-proof");

    assert!(
        !proof_job.contains("RUN_MISTS_RELEASE_PROOF"),
        "Mists release proof should not be gated by a repository variable"
    );
    assert!(
        !proof_job.contains("run_mists_release_proof"),
        "Mists release proof should not be gated by workflow_dispatch input"
    );
}

#[test]
fn release_proof_artifact_validation_rejects_missing_panel_screenshots() {
    let out_dir = release_proof_artifact_test_dir("missing-panel-screenshot");
    if out_dir.exists() {
        std::fs::remove_dir_all(&out_dir).expect("failed to clean prior artifact fixture");
    }
    create_release_proof_artifact_fixture(&out_dir);

    let missing_screenshot = out_dir
        .join("panel-parity")
        .join("character")
        .join("screenshot.webp");
    std::fs::remove_file(&missing_screenshot).expect("failed to remove screenshot fixture");

    let output = run_release_proof_artifact_validation(&out_dir);

    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        !output.status.success(),
        "artifact validation should reject missing panel screenshots"
    );
    assert!(
        stderr.contains("missing artifact file"),
        "artifact validation should explain the missing file, got:\n{stderr}"
    );
    assert!(
        stderr.contains("panel-parity/character/screenshot.webp"),
        "artifact validation should identify the missing screenshot, got:\n{stderr}"
    );
}

#[test]
fn release_proof_artifact_validation_accepts_complete_artifacts() {
    let out_dir = release_proof_artifact_test_dir("complete");
    if out_dir.exists() {
        std::fs::remove_dir_all(&out_dir).expect("failed to clean prior artifact fixture");
    }
    create_release_proof_artifact_fixture(&out_dir);

    let output = run_release_proof_artifact_validation(&out_dir);

    let stdout = String::from_utf8_lossy(&output.stdout);
    let stderr = String::from_utf8_lossy(&output.stderr);

    assert!(
        output.status.success(),
        "complete artifact validation failed\nstdout:\n{stdout}\nstderr:\n{stderr}"
    );
    assert!(
        stdout.contains("Mists release proof artifacts are complete"),
        "artifact validation should report success, got:\n{stdout}"
    );
}

#[test]
fn lod_audit_documents_every_mists_load_on_demand_addon() {
    let audit_path = repo_root().join("docs/baselines/mists-lod-audit.md");
    let audit = std::fs::read_to_string(&audit_path).expect("failed to read Mists LoD audit");
    let audited_addons = audited_lod_addons(&audit);
    let addon_root = wow_ui_sim::client_profile::blizzard_ui_addons_dir();
    let addon_entries =
        std::fs::read_dir(&addon_root).expect("failed to read Mists Blizzard addons");
    let missing: Vec<_> = addon_entries
        .map(|entry| entry.expect("failed to read addon directory entry"))
        .filter(|entry| {
            let path = entry.path();
            path.is_dir() && addon_has_load_on_demand_toc(&path)
        })
        .map(|entry| entry.file_name().to_string_lossy().into_owned())
        .filter(|addon_name| !audited_addons.contains(addon_name.as_str()))
        .collect();

    assert!(
        missing.is_empty(),
        "Mists LoD audit is missing addon rows: {missing:?}"
    );
}

#[test]
fn raid_and_arena_lod_addons_are_panel_parity_rows() {
    let audit_path = repo_root().join("docs/baselines/mists-lod-audit.md");
    let audit = std::fs::read_to_string(&audit_path).expect("failed to read Mists LoD audit");

    assert!(
        audit.contains("| Blizzard_ArenaUI | Added |"),
        "Blizzard_ArenaUI should be promoted into the panel parity matrix"
    );
    assert!(
        audit.contains("| Blizzard_RaidUI | Added |"),
        "Blizzard_RaidUI should be promoted into the panel parity matrix"
    );
}

fn audited_lod_addons(audit: &str) -> BTreeSet<&str> {
    audit
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('|').map(str::trim);
            columns.next()?;
            let addon_name = columns.next()?;
            addon_name.starts_with("Blizzard_").then_some(addon_name)
        })
        .collect()
}

fn addon_has_load_on_demand_toc(addon_dir: &std::path::Path) -> bool {
    let Ok(entries) = std::fs::read_dir(addon_dir) else {
        return false;
    };

    entries.filter_map(Result::ok).any(|entry| {
        let path = entry.path();
        path.extension().is_some_and(|ext| ext == "toc")
            && std::fs::read_to_string(&path)
                .map(|toc| toc.contains("## LoadOnDemand: 1"))
                .unwrap_or(false)
    })
}

#[test]
fn panel_baseline_references_retained_runner_artifacts() {
    mists_panel_artifact_checks::assert_baseline_references_retained_runner_artifacts(&repo_root());
}

#[test]
fn panel_baseline_artifacts_exist_under_latest_local_tree() {
    let fixture = panel_run_fixture();
    let artifacts = mists_panel_artifact_checks::retained_panel_artifacts(fixture.path());

    assert_eq!(
        artifacts.len(),
        mists_panel_slugs().len() * 2,
        "each panel row should reference one screenshot and one frame dump"
    );

    for artifact in artifacts {
        assert!(
            artifact.starts_with(LATEST_LOCAL_PANEL_ARTIFACT_ROOT),
            "panel artifact should use the latest local panel parity output tree: {artifact}"
        );
        assert!(
            fixture.path().join(&artifact).is_file(),
            "panel artifact path should exist locally: {artifact}"
        );
    }
}

#[test]
fn panel_baseline_artifacts_use_latest_local_root() {
    mists_panel_artifact_checks::assert_retained_artifacts_use_root(
        &repo_root(),
        LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
    );
}

#[test]
fn panel_baseline_schema_is_valid() {
    mists_panel_artifact_checks::assert_panel_baseline_schema_is_valid(&repo_root());
}

#[test]
fn panel_watch_or_fail_rows_have_plan_remediation() {
    mists_panel_artifact_checks::assert_watch_or_fail_rows_have_plan_remediation(&repo_root());
}

#[test]
fn latest_local_panel_lua_error_artifacts_are_empty() {
    let fixture = panel_run_fixture();
    let check = |root: &std::path::Path| {
        let artifacts = mists_panel_artifact_checks::retained_lua_error_artifacts(
            root,
            LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        );
        assert_eq!(
            artifacts.len(),
            mists_panel_slugs().len(),
            "each panel row should have one retained lua-errors artifact"
        );
        for artifact in artifacts {
            mists_panel_artifact_checks::assert_empty_lua_error_artifact(root, &artifact);
        }
    };

    check(fixture.path());
    mists_panel_artifact_checks::assert_rejects(
        &fixture,
        LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        ("lua-errors.json", r#"[{"message": "fault"}]"#),
        check,
    );
}

#[test]
fn latest_local_panel_frame_dumps_have_visible_roots() {
    let fixture = panel_run_fixture();
    let check = |root: &std::path::Path| {
        let artifacts = mists_panel_artifact_checks::retained_frame_dump_artifacts(
            root,
            LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        );
        assert_eq!(
            artifacts.len(),
            mists_panel_slugs().len(),
            "each panel row should have one retained frame dump"
        );
        for artifact in artifacts {
            mists_panel_artifact_checks::assert_frame_dump_has_visible_root(root, &artifact);
        }
    };

    check(fixture.path());
    mists_panel_artifact_checks::assert_rejects(
        &fixture,
        LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        ("dump-tree.txt", "PanelFrame [Frame] (10x10) hidden\n"),
        check,
    );
}

#[test]
fn latest_local_panel_screenshots_are_non_empty() {
    let fixture = panel_run_fixture();
    let check = |root: &std::path::Path| {
        let artifacts = mists_panel_artifact_checks::retained_screenshot_artifacts(
            root,
            LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        );
        assert_eq!(
            artifacts.len(),
            mists_panel_slugs().len(),
            "each panel row should have one retained screenshot"
        );
        for artifact in artifacts {
            mists_panel_artifact_checks::assert_non_empty_screenshot_artifact(root, &artifact);
        }
    };

    check(fixture.path());
    mists_panel_artifact_checks::assert_rejects(
        &fixture,
        LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        ("screenshot.webp", ""),
        check,
    );
}

#[test]
fn latest_local_panel_screenshots_have_webp_headers() {
    let fixture = panel_run_fixture();
    let check = |root: &std::path::Path| {
        let artifacts = mists_panel_artifact_checks::retained_screenshot_artifacts(
            root,
            LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        );
        assert_eq!(
            artifacts.len(),
            mists_panel_slugs().len(),
            "each panel row should have one retained screenshot"
        );
        for artifact in artifacts {
            mists_panel_artifact_checks::assert_webp_screenshot_artifact(root, &artifact);
        }
    };

    check(fixture.path());
    mists_panel_artifact_checks::assert_rejects(
        &fixture,
        LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        ("screenshot.webp", "RIFF\u{4}\0\0\0WAVE"),
        check,
    );
}

#[test]
fn latest_local_panel_artifact_slug_sets_match() {
    let fixture = panel_run_fixture();
    let check = || {
        mists_panel_artifact_checks::assert_panel_artifact_slug_sets_match(
            fixture.path(),
            LATEST_LOCAL_PANEL_ARTIFACT_ROOT,
        );
    };

    check();
    let root = fixture.path().join(LATEST_LOCAL_PANEL_ARTIFACT_ROOT);
    std::fs::rename(root.join("character"), root.join("no-panel")).expect("rename panel");
    assert!(
        std::panic::catch_unwind(check).is_err(),
        "a panel directory that the baseline does not name must be rejected"
    );
}

fn panel_run_fixture() -> tempfile::TempDir {
    mists_panel_artifact_checks::panel_run_fixture(&repo_root(), LATEST_LOCAL_PANEL_ARTIFACT_ROOT)
}

fn release_proof_artifact_test_dir(name: &str) -> PathBuf {
    repo_root()
        .join("target")
        .join("mists-release-proof-artifact-tests")
        .join(format!("{name}-{}", std::process::id()))
}

fn workflow_job_block(workflow: &str, job_name: &str) -> String {
    let job_header = format!("  {job_name}:");
    let mut in_job = false;
    let mut lines = Vec::new();

    for line in workflow.lines() {
        if line == job_header {
            in_job = true;
            lines.push(line);
            continue;
        }
        if in_job && starts_next_workflow_job(line) {
            break;
        }
        if in_job {
            lines.push(line);
        }
    }

    assert!(in_job, "workflow should define {job_name} job");
    lines.join("\n")
}

fn starts_next_workflow_job(line: &str) -> bool {
    let is_job_indent = line.starts_with("  ") && !line.starts_with("    ");
    let has_job_name = !line.trim().is_empty();
    is_job_indent && has_job_name
}

fn run_release_proof_artifact_validation(out_dir: &std::path::Path) -> std::process::Output {
    Command::new(repo_root().join("scripts/ci-mists-release-proof.sh"))
        .arg("--validate-artifacts-only")
        .arg("--out-dir")
        .arg(out_dir)
        .current_dir(repo_root())
        .output()
        .expect("failed to run Mists release proof artifact validation")
}

fn create_release_proof_artifact_fixture(out_dir: &std::path::Path) {
    create_required_lane_logs(out_dir);
    write_file(out_dir.join("mists-release-lua-errors.json"), "[]\n");

    let slugs = mists_panel_slugs();
    mists_panel_artifact_checks::write_panel_artifacts(&out_dir.join("panel-parity"), &slugs);
    mists_panel_artifact_checks::write_panel_artifacts(
        &out_dir.join("panel-parity-with-saved-vars"),
        &slugs,
    );

    let addons = mists_addon_names();
    create_addon_panel_matrix_fixture(&out_dir.join("addon-panel-parity"), &addons, &slugs);
    create_addon_panel_matrix_fixture(
        &out_dir.join("addon-panel-parity-with-saved-vars"),
        &addons,
        &slugs,
    );
}

fn create_required_lane_logs(out_dir: &std::path::Path) {
    for log_name in [
        "build-release.log",
        "baseline-lua-errors.log",
        "installed-addon-matrix.log",
        "panel-parity-and-visual-comparison.log",
        "installed-addon-panel-matrix.log",
        "panel-parity-with-saved-vars.log",
        "installed-addon-panel-matrix-with-saved-vars.log",
        "live-gui-smoke.log",
        "interaction-audit.log",
        "artifact-completeness.log",
    ] {
        write_file(out_dir.join("logs").join(log_name), "ok\n");
    }
}

fn create_addon_panel_matrix_fixture(root: &std::path::Path, addons: &[String], slugs: &[String]) {
    for addon in addons {
        mists_panel_artifact_checks::write_panel_artifacts(&root.join(addon), slugs);
    }
}

fn mists_panel_slugs() -> Vec<String> {
    mists_panel_artifact_checks::panel_slugs(&repo_root(), LATEST_LOCAL_PANEL_ARTIFACT_ROOT)
}

fn passing_mists_panel_names() -> BTreeSet<String> {
    let baseline = read_mists_panel_baseline();

    baseline.lines().filter_map(passing_panel_name).collect()
}

fn passing_panel_name(line: &str) -> Option<String> {
    let columns = mists_panel_interaction_checks::markdown_table_columns(line);
    let panel_name = columns.first()?;
    let status = columns.get(1)?;
    (*status == "Pass").then(|| panel_name.to_string())
}

fn interaction_covered_panel_names() -> BTreeSet<String> {
    let interactions = read_mists_panel_interaction_baseline();

    interactions
        .lines()
        .filter_map(interaction_panel_name)
        .collect()
}

fn interaction_panel_name(line: &str) -> Option<String> {
    let columns = mists_panel_interaction_checks::markdown_table_columns(line);
    let panel_name = columns.first()?;
    let status = columns.get(3)?;
    is_interaction_evidence_or_gap(status).then(|| panel_name.to_string())
}

fn is_interaction_evidence_or_gap(status: &str) -> bool {
    matches!(
        status,
        "Covered" | "Mists-specific" | "Follow-up" | "Missing"
    )
}

fn read_mists_panel_baseline() -> String {
    std::fs::read_to_string(repo_root().join("docs/baselines/mists-panels.md"))
        .expect("failed to read Mists panel baseline")
}

fn read_mists_panel_interaction_baseline() -> String {
    std::fs::read_to_string(repo_root().join("docs/baselines/mists-panel-interactions.md"))
        .expect("failed to read Mists panel interaction baseline")
}

fn mists_addon_names() -> Vec<String> {
    let manifest_path = repo_root().join("tools/classic-addon-manifest.tsv");
    let manifest = std::fs::read_to_string(&manifest_path).expect("failed to read addon manifest");

    manifest
        .lines()
        .filter_map(|line| {
            let mut columns = line.split('\t');
            let name = columns.next()?;
            let profile = columns.next()?;
            is_mists_addon_row(name, profile).then_some(name.to_owned())
        })
        .collect()
}

fn bounded_saved_vars_addon_sample_names() -> BTreeSet<String> {
    let index_path = repo_root().join("docs/baselines/mists-release-proof.md");
    let index = std::fs::read_to_string(&index_path)
        .expect("failed to read Mists release-proof artifact index");

    index
        .lines()
        .filter_map(saved_vars_sample_addon_name)
        .collect()
}

fn saved_vars_sample_addon_name(line: &str) -> Option<String> {
    let has_sample_artifact = line.contains("target/mists-local-addon-panel-sample/");
    let is_saved_vars_row = line.contains("` + normal SavedVariables |");
    if !has_sample_artifact || !is_saved_vars_row {
        return None;
    }

    line.strip_prefix("| `")?
        .split('`')
        .next()
        .map(str::to_owned)
}

fn is_mists_addon_row(name: &str, profile: &str) -> bool {
    let is_data_row = !name.starts_with('#') && !name.is_empty() && name != "name";
    let is_mists_profile = profile == "mists";
    is_data_row && is_mists_profile
}

fn write_file(path: PathBuf, contents: &str) {
    let parent = path.parent().expect("fixture path should have a parent");
    std::fs::create_dir_all(parent).expect("failed to create fixture directory");
    std::fs::write(path, contents).expect("failed to write fixture file");
}
