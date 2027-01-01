//! The test modules that the integration targets compile.
//!
//! The build script of this crate and `cargo xtask test-shards` share this file.

use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

const GUI: &str = "feature = \"gui\"";
const OPTIONAL_TESTS: &str = "feature = \"optional-tests\"";

/// Files in `tests/` that another module or target declares.
const DECLARED_ELSEWHERE: &[&str] = &[
    "blizzard_addon_closure_harness",
    "blizzard_addon_smoke_targets",
    "frame_positions",
    "prefork_full_ui",
    "test_keybindings_panels_detail",
];

pub struct TestModule {
    pub name: String,
    /// The source file, relative to the repository root.
    pub path: PathBuf,
    pub cfg: Option<&'static str>,
    pub visibility: &'static str,
}

/// Every module except `common`, which each target declares first for its macros.
pub fn test_modules(root: &Path) -> Vec<TestModule> {
    let mut modules: Vec<_> = rust_file_stems(&root.join("tests/perf"))
        .into_iter()
        .map(|stem| TestModule {
            name: format!("perf_{stem}"),
            path: format!("tests/perf/{stem}.rs").into(),
            cfg: Some(GUI),
            visibility: "pub(crate) ",
        })
        .collect();
    modules.push(TestModule {
        name: "support".into(),
        path: "tests/c_item_api/support.rs".into(),
        cfg: None,
        visibility: "pub(crate) ",
    });

    let is_optional = optional_test_modules(root);
    modules.extend(
        rust_file_stems(&root.join("tests"))
            .into_iter()
            .filter(|stem| !DECLARED_ELSEWHERE.contains(&stem.as_str()))
            .map(|stem| TestModule {
                path: format!("tests/{stem}.rs").into(),
                cfg: is_optional(&stem).then_some(OPTIONAL_TESTS),
                visibility: "",
                name: stem,
            }),
    );
    modules
}

fn rust_file_stems(directory: &Path) -> BTreeSet<String> {
    std::fs::read_dir(directory)
        .unwrap_or_else(|error| panic!("read {}: {error}", directory.display()))
        .map(|entry| entry.expect("read test directory entry").path())
        .filter(|path| path.extension().is_some_and(|extension| extension == "rs"))
        .filter_map(|path| Some(path.file_stem()?.to_str()?.to_string()))
        .collect()
}

/// Modules reclassified into OPTIONAL by importance; see
/// `tools/optional-tests-modules.txt` for the reviewed list and rationale.
fn reclassified_optional_modules(root: &Path) -> BTreeSet<String> {
    std::fs::read_to_string(root.join("tools/optional-tests-modules.txt"))
        .unwrap_or_default()
        .lines()
        .map(str::trim)
        .filter(|line| !line.is_empty() && !line.starts_with('#'))
        .map(str::to_string)
        .collect()
}

/// Tells for a module name if only the feature `optional-tests` compiles it. Reads the list once.
pub fn optional_test_modules(root: &Path) -> impl Fn(&str) -> bool + use<> {
    let reclassified = reclassified_optional_modules(root);
    move |name| reclassified.contains(name) || is_optional_by_name(name)
}

fn is_optional_by_name(name: &str) -> bool {
    const MIXED_SWEEPS: &[&str] = &[
        "patch_10_0_0_publication_sweep",
        "patch_10_2_6_publication_sweep",
        "patch_12_1_0_publication_sweep",
        "patch_3_0_8_publication_sweep",
        "patch_3_1_0_publication_sweep",
        "patch_5_5_4_publication_sweep",
        "patch_9_0_1_publication_sweep",
    ];
    (name.starts_with("patch_")
        && name.ends_with("_publication_sweep")
        && !MIXED_SWEEPS.contains(&name))
        || matches!(
            name,
            "addon_loading_perf"
                | "anchor_perf"
                | "buff_aura_onupdate_perf"
                | "create_frame_perf"
                | "event_dispatch_perf"
                | "generated_data_refresh_coverage"
                | "global_function_diff_coverage"
                | "layout_perf"
                | "lfg_panel_perf"
                | "lua_memory_perf"
                | "mists_panel_artifact_logs"
                | "perf_infra"
                | "text_perf"
                | "widget_registry_perf"
        )
}

/// Names after `crate::` or `super::`, with all names of a `{...}` list.
pub fn used_names(text: &str) -> impl Iterator<Item = String> + '_ {
    ["crate::", "super::"]
        .into_iter()
        .flat_map(|scope| text.match_indices(scope))
        .flat_map(|(index, scope)| {
            let rest = &text[index + scope.len()..];
            let end = if rest.starts_with('{') {
                rest.find(';')
            } else {
                rest.find(|character| !is_name_character(character))
            };
            rest[..end.unwrap_or(rest.len())].split(|character| !is_name_character(character))
        })
        .map(str::to_string)
}

pub fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}
