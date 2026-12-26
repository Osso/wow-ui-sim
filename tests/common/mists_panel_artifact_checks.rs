use std::collections::BTreeSet;
use std::path::Path;

#[path = "mists_panel_interaction_checks.rs"]
mod mists_panel_interaction_checks;

/// The output of a panel run without faults, in a private directory with a copy
/// of the panel baseline. The real output in `target/` is not in the repository.
pub fn panel_run_fixture(source_root: &Path, artifact_root: &str) -> tempfile::TempDir {
    let fixture = tempfile::tempdir().expect("create panel run fixture");
    let baselines = fixture.path().join("docs/baselines");
    std::fs::create_dir_all(&baselines).expect("create baseline directory");
    std::fs::write(
        baselines.join("mists-panels.md"),
        read_panel_baseline(source_root),
    )
    .expect("copy panel baseline");
    let slugs = panel_slugs(source_root, artifact_root);
    write_panel_artifacts(&fixture.path().join(artifact_root), &slugs);
    fixture
}

/// The files that `scripts/mists-panel-parity.sh` writes for each panel.
pub fn write_panel_artifacts(root: &Path, slugs: &[String]) {
    for slug in slugs {
        let panel = root.join(slug);
        std::fs::create_dir_all(&panel).expect("create panel directory");
        for (name, contents) in [
            ("screenshot.webp", "RIFF\u{4}\0\0\0WEBP"),
            ("dump-tree.txt", "PanelFrame [Frame] (10x10) visible \n"),
            ("lua-errors.json", "[]\n"),
            ("lua-errors.stderr", ""),
            ("dump-tree.stderr", ""),
            ("screenshot.stderr", ""),
        ] {
            std::fs::write(panel.join(name), contents).expect("write panel artifact");
        }
    }
}

/// `check` fails after the file `name` of the character panel gets `contents`.
pub fn assert_rejects(
    fixture: &tempfile::TempDir,
    artifact_root: &str,
    (name, contents): (&str, &str),
    check: impl FnOnce(&Path) + std::panic::UnwindSafe,
) {
    let root = fixture.path();
    let file = root.join(artifact_root).join("character").join(name);
    std::fs::write(&file, contents).expect("write faulty artifact");
    assert!(
        std::panic::catch_unwind(|| check(root)).is_err(),
        "{name} with {contents:?} must be rejected"
    );
}

pub fn panel_slugs(repo_root: &Path, artifact_root: &str) -> Vec<String> {
    read_panel_baseline(repo_root)
        .lines()
        .filter(|line| line.starts_with('|') && line.contains(" | Pass | "))
        .filter_map(|line| panel_slug_from_baseline_row(line, artifact_root))
        .map(str::to_owned)
        .collect()
}

pub fn retained_panel_artifacts(repo_root: &Path) -> Vec<String> {
    read_panel_baseline(repo_root)
        .lines()
        .filter(|line| line.starts_with('|') && line.contains(" | Pass | "))
        .flat_map(panel_artifacts_from_baseline_row)
        .collect()
}

pub fn retained_lua_error_artifacts(repo_root: &Path, artifact_root: &str) -> Vec<String> {
    panel_slugs(repo_root, artifact_root)
        .into_iter()
        .map(|slug| format!("{artifact_root}{slug}/lua-errors.json"))
        .collect()
}

pub fn retained_frame_dump_artifacts(repo_root: &Path, artifact_root: &str) -> Vec<String> {
    panel_slugs(repo_root, artifact_root)
        .into_iter()
        .map(|slug| format!("{artifact_root}{slug}/dump-tree.txt"))
        .collect()
}

pub fn retained_screenshot_artifacts(repo_root: &Path, artifact_root: &str) -> Vec<String> {
    panel_slugs(repo_root, artifact_root)
        .into_iter()
        .map(|slug| format!("{artifact_root}{slug}/screenshot.webp"))
        .collect()
}

pub fn retained_panel_log_artifacts(repo_root: &Path, artifact_root: &str) -> Vec<String> {
    panel_slugs(repo_root, artifact_root)
        .into_iter()
        .flat_map(|slug| {
            [
                format!("{artifact_root}{slug}/lua-errors.stderr"),
                format!("{artifact_root}{slug}/dump-tree.stderr"),
                format!("{artifact_root}{slug}/screenshot.stderr"),
            ]
        })
        .collect()
}

pub fn assert_retained_artifacts_use_root(repo_root: &Path, artifact_root: &str) {
    let stale_artifacts = retained_panel_artifacts(repo_root)
        .into_iter()
        .filter(|artifact| !artifact.starts_with(artifact_root))
        .collect::<Vec<_>>();

    assert!(
        stale_artifacts.is_empty(),
        "panel baseline should reference only the latest local artifact root {artifact_root}: {stale_artifacts:?}"
    );
}

pub fn assert_empty_lua_error_artifact(repo_root: &Path, artifact: &str) {
    let path = repo_root.join(artifact);
    assert!(
        path.is_file(),
        "lua-error artifact should exist: {artifact}"
    );

    let contents = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {artifact}: {error}"));
    let errors: Vec<serde_json::Value> = serde_json::from_str(&contents)
        .unwrap_or_else(|error| panic!("failed to parse {artifact}: {error}"));

    assert!(
        errors.is_empty(),
        "lua-error artifact should contain an empty array: {artifact}"
    );
}

pub fn assert_frame_dump_has_visible_root(repo_root: &Path, artifact: &str) {
    let path = repo_root.join(artifact);
    assert!(
        path.is_file(),
        "frame dump artifact should exist: {artifact}"
    );

    let contents = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read {artifact}: {error}"));
    assert!(
        !contents.trim().is_empty(),
        "frame dump artifact should not be empty: {artifact}"
    );
    assert!(
        contents.lines().any(is_visible_root_frame_dump_line),
        "frame dump artifact should contain a visible root frame marker: {artifact}"
    );
}

pub fn assert_non_empty_screenshot_artifact(repo_root: &Path, artifact: &str) {
    let path = repo_root.join(artifact);
    assert!(
        path.is_file(),
        "screenshot artifact should exist: {artifact}"
    );

    let metadata = std::fs::metadata(&path)
        .unwrap_or_else(|error| panic!("failed to stat {artifact}: {error}"));
    assert!(
        metadata.len() > 0,
        "screenshot artifact should not be zero bytes: {artifact}"
    );
}

pub fn assert_webp_screenshot_artifact(repo_root: &Path, artifact: &str) {
    let path = repo_root.join(artifact);
    assert!(
        path.is_file(),
        "screenshot artifact should exist: {artifact}"
    );

    let bytes = std::fs::read(&path)
        .unwrap_or_else(|error| panic!("failed to read screenshot artifact {artifact}: {error}"));
    assert!(
        bytes.len() >= 12,
        "screenshot artifact should include a WebP header: {artifact}"
    );
    assert_eq!(
        &bytes[0..4],
        b"RIFF",
        "screenshot artifact should start with RIFF: {artifact}"
    );
    assert_eq!(
        &bytes[8..12],
        b"WEBP",
        "screenshot artifact should be a WebP RIFF container: {artifact}"
    );
}

pub fn assert_no_texture_directory_error(repo_root: &Path, artifact: &str) {
    let path = repo_root.join(artifact);
    assert!(
        path.is_file(),
        "panel log artifact should exist: {artifact}"
    );

    let contents = std::fs::read_to_string(&path)
        .unwrap_or_else(|error| panic!("failed to read panel log artifact {artifact}: {error}"));
    assert!(
        !contains_texture_directory_error(&contents),
        "panel log artifact should not decode BlizzardInterfaceArt as an image directory: {artifact}"
    );
}

pub fn assert_panel_logs_have_no_texture_directory_errors(repo_root: &Path, artifact_root: &str) {
    let log_artifacts = retained_panel_log_artifacts(repo_root, artifact_root);
    let expected_log_count = panel_slugs(repo_root, artifact_root).len() * 3;

    assert_eq!(
        log_artifacts.len(),
        expected_log_count,
        "each panel row should have lua-errors, dump-tree, and screenshot stderr artifacts"
    );

    for artifact in log_artifacts {
        assert_no_texture_directory_error(repo_root, &artifact);
    }
}

pub fn assert_panel_artifact_slug_sets_match(repo_root: &Path, artifact_root: &str) {
    let expected_slugs = expected_panel_slug_set(repo_root, artifact_root);
    let screenshot_slugs = artifact_slugs_with_file(repo_root, artifact_root, "screenshot.webp");
    let frame_dump_slugs = artifact_slugs_with_file(repo_root, artifact_root, "dump-tree.txt");
    let lua_error_slugs = artifact_slugs_with_file(repo_root, artifact_root, "lua-errors.json");

    assert_eq!(
        screenshot_slugs, expected_slugs,
        "latest retained screenshot slug set should match the panel baseline"
    );
    assert_eq!(
        frame_dump_slugs, expected_slugs,
        "latest retained frame-dump slug set should match the panel baseline"
    );
    assert_eq!(
        lua_error_slugs, expected_slugs,
        "latest retained lua-error slug set should match the panel baseline"
    );
}

pub fn assert_panel_baseline_schema_is_valid(repo_root: &Path) {
    let baseline = read_panel_baseline(repo_root);
    let rows = panel_table_rows(&baseline);

    assert_panel_rows_have_four_columns(&rows);
    assert_panel_rows_have_known_statuses(&rows);
    assert_panel_rows_have_no_empty_fields(&rows);
    assert_panel_rows_have_unique_panel_names(&rows);
    assert_panel_rows_have_screenshot_and_dump_refs(&rows);
}

pub fn assert_watch_or_fail_rows_have_plan_remediation(repo_root: &Path) {
    let plan = read_mists_plan(repo_root);
    let plan_tasks = unchecked_plan_tasks(&plan);
    let baseline = read_panel_baseline(repo_root);
    let rows = panel_table_rows(&baseline);
    let untracked_rows = rows
        .iter()
        .filter_map(|row| watch_or_fail_panel_name(row))
        .filter(|panel| !has_matching_plan_task(panel, &plan_tasks))
        .collect::<Vec<_>>();

    assert!(
        untracked_rows.is_empty(),
        "Watch or Fail panel rows need unchecked PLAN.mists remediation tasks: {untracked_rows:?}"
    );
}

pub fn assert_baseline_references_retained_runner_artifacts(repo_root: &Path) {
    let baseline = read_panel_baseline(repo_root);

    assert!(
        !baseline.contains("test-backed:"),
        "baseline still contains test-backed placeholders"
    );
    assert!(
        baseline.contains(
            "target/mists-final-local-audit/panel-parity-with-saved-vars/character/screenshot.webp"
        ),
        "baseline should reference retained screenshot artifacts"
    );
    assert!(
        baseline.contains(
            "target/mists-final-local-audit/panel-parity-with-saved-vars/game-menu-options/dump-tree.txt"
        ),
        "baseline should reference retained frame-dump artifacts"
    );
}

fn expected_panel_slug_set(repo_root: &Path, artifact_root: &str) -> BTreeSet<String> {
    panel_slugs(repo_root, artifact_root).into_iter().collect()
}

fn artifact_slugs_with_file(
    repo_root: &Path,
    artifact_root: &str,
    artifact_name: &str,
) -> BTreeSet<String> {
    let root = repo_root.join(artifact_root);
    let entries = std::fs::read_dir(&root)
        .unwrap_or_else(|error| panic!("failed to read artifact root {artifact_root}: {error}"));

    entries
        .filter_map(Result::ok)
        .filter(|entry| entry.path().join(artifact_name).is_file())
        .filter_map(|entry| entry.file_name().into_string().ok())
        .collect()
}

fn panel_table_rows(baseline: &str) -> Vec<&str> {
    let mut found_header = false;
    let mut rows = Vec::new();

    for line in baseline.lines() {
        if !found_header {
            found_header = mists_panel_interaction_checks::markdown_table_columns(line).first()
                == Some(&"Panel");
            continue;
        }
        if line.trim().is_empty() {
            break;
        }

        let columns = mists_panel_interaction_checks::markdown_table_columns(line);
        if line.starts_with('|') && !is_separator_row(&columns) {
            rows.push(line);
        }
    }

    rows
}

fn assert_panel_rows_have_four_columns(rows: &[&str]) {
    let malformed_rows = rows
        .iter()
        .copied()
        .filter(|row| mists_panel_interaction_checks::markdown_table_columns(row).len() != 4)
        .collect::<Vec<_>>();

    assert!(
        malformed_rows.is_empty(),
        "panel baseline rows should have exactly four columns: {malformed_rows:?}"
    );
}

fn assert_panel_rows_have_known_statuses(rows: &[&str]) {
    let unknown_status_rows = rows
        .iter()
        .copied()
        .filter(|row| {
            let columns = mists_panel_interaction_checks::markdown_table_columns(row);
            !is_known_panel_status(columns[1])
        })
        .collect::<Vec<_>>();

    assert!(
        unknown_status_rows.is_empty(),
        "panel baseline rows should use known statuses: {unknown_status_rows:?}"
    );
}

fn assert_panel_rows_have_no_empty_fields(rows: &[&str]) {
    let rows_with_empty_fields = rows
        .iter()
        .copied()
        .filter(|row| {
            mists_panel_interaction_checks::markdown_table_columns(row)
                .iter()
                .any(|column| column.is_empty())
        })
        .collect::<Vec<_>>();

    assert!(
        rows_with_empty_fields.is_empty(),
        "panel baseline rows should not contain empty fields: {rows_with_empty_fields:?}"
    );
}

fn assert_panel_rows_have_unique_panel_names(rows: &[&str]) {
    let mut seen_panel_names = BTreeSet::new();
    let duplicate_panel_names = rows
        .iter()
        .filter_map(|row| {
            mists_panel_interaction_checks::markdown_table_columns(row)
                .first()
                .copied()
                .map(str::to_owned)
        })
        .filter(|panel| !seen_panel_names.insert(panel.clone()))
        .collect::<Vec<_>>();

    assert!(
        duplicate_panel_names.is_empty(),
        "panel baseline panel names should be unique: {duplicate_panel_names:?}"
    );
}

fn assert_panel_rows_have_screenshot_and_dump_refs(rows: &[&str]) {
    let rows_missing_artifacts = rows
        .iter()
        .copied()
        .filter(|row| {
            let artifacts = panel_artifacts_from_baseline_row(row);
            !has_exact_artifact_count(&artifacts, "/screenshot.webp", 1)
                || !has_exact_artifact_count(&artifacts, "/dump-tree.txt", 1)
        })
        .collect::<Vec<_>>();

    assert!(
        rows_missing_artifacts.is_empty(),
        "panel baseline rows should reference one screenshot and one dump: {rows_missing_artifacts:?}"
    );
}

fn has_exact_artifact_count(artifacts: &[String], suffix: &str, expected_count: usize) -> bool {
    artifacts
        .iter()
        .filter(|path| path.ends_with(suffix))
        .count()
        == expected_count
}

fn is_separator_row(columns: &[&str]) -> bool {
    columns
        .iter()
        .all(|column| column.chars().all(|ch| ch == '-'))
}

fn is_known_panel_status(status: &str) -> bool {
    matches!(status, "Pass" | "Watch" | "Fail")
}

fn watch_or_fail_panel_name(row: &str) -> Option<String> {
    let columns = mists_panel_interaction_checks::markdown_table_columns(row);
    let panel_name = columns.first()?;
    let status = columns.get(1)?;

    matches!(*status, "Watch" | "Fail").then(|| (*panel_name).to_owned())
}

fn unchecked_plan_tasks(plan: &str) -> Vec<String> {
    plan.lines()
        .filter(|line| line.starts_with("- [ ] "))
        .map(normalized_text)
        .collect()
}

fn has_matching_plan_task(panel: &str, plan_tasks: &[String]) -> bool {
    let panel = normalized_text(panel);
    plan_tasks.iter().any(|task| task.contains(&panel))
}

fn normalized_text(text: &str) -> String {
    text.to_ascii_lowercase()
        .chars()
        .map(|ch| if ch.is_ascii_alphanumeric() { ch } else { ' ' })
        .collect::<String>()
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn read_panel_baseline(repo_root: &Path) -> String {
    std::fs::read_to_string(repo_root.join("docs/baselines/mists-panels.md"))
        .expect("failed to read Mists panel baseline")
}

fn read_mists_plan(repo_root: &Path) -> String {
    std::fs::read_to_string(repo_root.join("PLAN.mists.md")).expect("failed to read Mists plan")
}

fn panel_slug_from_baseline_row<'a>(line: &'a str, artifact_root: &str) -> Option<&'a str> {
    line.split(artifact_root)
        .nth(1)
        .and_then(|path| path.split('/').next())
}

fn panel_artifacts_from_baseline_row(line: &str) -> Vec<String> {
    line.split('`')
        .filter(|part| part.starts_with("target/") && is_panel_artifact_path(part))
        .map(str::to_owned)
        .collect()
}

fn is_panel_artifact_path(path: &str) -> bool {
    path.ends_with("/screenshot.webp") || path.ends_with("/dump-tree.txt")
}

fn contains_texture_directory_error(contents: &str) -> bool {
    contents.contains("BlizzardInterfaceArt/: The image format could not be determined")
}

fn is_visible_root_frame_dump_line(line: &str) -> bool {
    let is_top_level_widget = !line.starts_with(' ') && line.contains('[');
    is_top_level_widget && line.contains(" visible ")
}
