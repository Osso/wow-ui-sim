//! Each test module belongs to one `integration_NN` target.

#[path = "../xtask/src/shards.rs"]
mod shards;

use std::path::Path;

#[test]
fn committed_targets_list_every_test_module() {
    let root = Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT"));
    let plan = shards::plan(root);

    assert!(
        plan.unlisted.is_empty(),
        "no integration target compiles {:?}; run `cargo xtask test-shards` and commit the result",
        plan.unlisted
    );
    let outdated = plan.outdated(root);
    assert!(
        outdated.is_empty(),
        "{outdated:?} are not current; run `cargo xtask test-shards` and commit the result"
    );
}

#[test]
fn a_new_module_joins_the_target_of_the_module_that_it_uses() {
    let repository = tempfile::tempdir().unwrap();
    let root = repository.path();
    let write = |path: &str, text: &str| {
        let path = root.join(path);
        std::fs::create_dir_all(path.parent().unwrap()).unwrap();
        std::fs::write(path, text).unwrap();
    };
    write("crates/sim-gui/Cargo.toml", "[features]\n");
    write("tests/perf/cases.rs", "");
    write("tests/c_item_api/support.rs", "");
    write("patch-tests/forever_runtime_contracts.rs", "");
    write("patch-tests/patch_1_60_1_source_model.rs", "");
    write("tests/large.rs", "// 1\n// 2\n// 3\n");
    write("tests/small.rs", "// 1\n");
    shards::plan(root).write(root).unwrap();
    assert!(shards::plan(root).outdated(root).is_empty());

    write(
        "tests/user.rs",
        "#[path = \"support/shared.rs\"]\nmod shared;\n",
    );
    write("tests/support/shared.rs", "use crate::large;\n");
    let plan = shards::plan(root);

    assert_eq!(plan.unlisted, ["user"]);
    let shard_with = |module: &str| {
        let line = format!("mod {module};");
        let holders = plan.files.iter().filter(|(_, text)| text.contains(&line));
        let paths: Vec<_> = holders.map(|(path, _)| path).collect();
        assert_eq!(paths.len(), 1, "{module} is in {paths:?}");
        paths[0]
    };
    assert_eq!(shard_with("user"), shard_with("large"));
    assert_ne!(shard_with("small"), shard_with("large"));
}
