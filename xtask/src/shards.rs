//! Distributes the integration test modules over the `integration_NN` targets.
//!
//! `cargo xtask test-shards` writes the result; `tests/test_shards.rs` compares it.

use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};
use std::path::{Path, PathBuf};

#[path = "../../crates/test-harness/modules.rs"]
mod modules;

use modules::TestModule;

/// The number of integration test targets.
pub const TARGETS: usize = 8;

const FOREVER: &str = "feature = \"client-wowforever\"";
const MANIFEST: &str = "crates/sim-gui/Cargo.toml";
const TEST_SECTION: &str = "[[test]]\n";
const LINTS: &str = "dead_code, unused_imports";

/// Modules outside the harness list: (name, path, cfg). Their warnings stay on.
const EXTRA_MODULES: &[(&str, &str, Option<&str>)] = &[
    (
        "forever_runtime_contracts",
        "patch-tests/forever_runtime_contracts.rs",
        Some(FOREVER),
    ),
    (
        "patch_1_60_1_source_model",
        "patch-tests/patch_1_60_1_source_model.rs",
        Some(FOREVER),
    ),
];

/// The wanted content of each generated file, by path from the repository root.
pub struct Plan {
    pub files: BTreeMap<PathBuf, String>,
    /// Modules that no target lists yet.
    pub unlisted: Vec<String>,
}

struct Source {
    lines: usize,
    uses: BTreeSet<String>,
}

pub fn plan(root: &Path) -> Plan {
    let modules = all_modules(root);
    let listed = listed_targets(root);
    let sources = modules
        .iter()
        .map(|module| (module.name.clone(), read_source(&root.join(&module.path))))
        .collect();
    let targets = assign(&sources, &listed);

    let mut files: BTreeMap<_, _> = (0..TARGETS)
        .map(|target| (shard_path(target), render_shard(target, &modules, &targets)))
        .collect();
    files.insert(
        MANIFEST.into(),
        render_manifest(&read(&root.join(MANIFEST))),
    );
    Plan {
        files,
        unlisted: sources
            .into_keys()
            .filter(|name| !listed.contains_key(name))
            .collect(),
    }
}

impl Plan {
    /// The generated files whose committed content differs.
    pub fn outdated(&self, root: &Path) -> Vec<&Path> {
        self.files
            .iter()
            .filter(|(path, content)| {
                std::fs::read_to_string(root.join(path)).ok().as_ref() != Some(*content)
            })
            .map(|(path, _)| path.as_path())
            .collect()
    }

    /// Writes only the outdated files, so that Cargo compiles only changed targets.
    pub fn write(&self, root: &Path) -> std::io::Result<()> {
        let directory = Path::new("tests/shards");
        std::fs::create_dir_all(root.join(directory))?;
        for entry in std::fs::read_dir(root.join(directory))? {
            let entry = entry?;
            if !self.files.contains_key(&directory.join(entry.file_name())) {
                std::fs::remove_file(entry.path())?;
            }
        }
        for path in self.outdated(root) {
            std::fs::write(root.join(path), &self.files[path])?;
        }
        Ok(())
    }
}

fn all_modules(root: &Path) -> Vec<TestModule> {
    let mut modules = modules::test_modules(root);
    modules.extend(EXTRA_MODULES.iter().map(|&(name, path, cfg)| TestModule {
        name: name.into(),
        path: path.into(),
        cfg,
        visibility: "",
    }));
    modules.sort_by(|left, right| left.name.cmp(&right.name));
    modules
}

fn shard_path(target: usize) -> PathBuf {
    format!("tests/shards/s{target:02}.rs").into()
}

fn read(path: &Path) -> String {
    std::fs::read_to_string(path).unwrap_or_else(|error| panic!("read {}: {error}", path.display()))
}

/// The target of each module in the committed files. Another number of files
/// than `TARGETS` gives an empty list, which distributes all modules again.
fn listed_targets(root: &Path) -> BTreeMap<String, usize> {
    let count = std::fs::read_dir(root.join("tests/shards")).map_or(0, Iterator::count);
    if count != TARGETS {
        return BTreeMap::new();
    }
    let mut listed = BTreeMap::new();
    for target in 0..TARGETS {
        for line in read(&root.join(shard_path(target))).lines() {
            let name = line
                .strip_suffix(';')
                .and_then(|line| line.split_once("mod "))
                .map(|(_, name)| name);
            if let Some(name) = name.filter(|name| *name != "common") {
                listed.insert(name.to_string(), target);
            }
        }
    }
    listed
}

/// Reads a module file, the files in the directory with its name, and the files
/// that a `#[path = "..."]` line in one of them names.
fn read_source(path: &Path) -> Source {
    let mut source = Source {
        lines: 0,
        uses: BTreeSet::new(),
    };
    let mut seen = BTreeSet::new();
    let mut pending = vec![path.to_path_buf(), path.with_extension("")];
    while let Some(path) = pending.pop() {
        if path.is_dir() {
            let entries = std::fs::read_dir(&path).expect("read test module directory");
            pending.extend(entries.map(|entry| entry.expect("read test entry").path()));
        } else if path.extension().is_some_and(|extension| extension == "rs") {
            let file = path.canonicalize().expect("find test module file");
            if !seen.insert(file) {
                continue;
            }
            let text = read(&path);
            source.lines += text.lines().count();
            source.uses.extend(used_names(&text));
            pending.extend(path_modules(&text).map(|module| path.with_file_name(module)));
        }
    }
    source
}

/// The files of the `#[path = "..."]` lines, relative to the directory of the text.
fn path_modules(text: &str) -> impl Iterator<Item = &str> {
    text.lines().filter_map(|line| {
        line.trim()
            .strip_prefix("#[path = \"")
            .and_then(|line| line.strip_suffix("\"]"))
    })
}

/// Names after `crate::` or `super::`, with all names of a `{...}` list.
fn used_names(text: &str) -> impl Iterator<Item = String> + '_ {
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

fn is_name_character(character: char) -> bool {
    character.is_alphanumeric() || character == '_'
}

/// Modules that use each other share a target. A listed group keeps its target;
/// a new group goes to the smallest one.
fn assign(
    sources: &BTreeMap<String, Source>,
    listed: &BTreeMap<String, usize>,
) -> BTreeMap<String, usize> {
    let mut sizes = [0; TARGETS];
    let mut targets = BTreeMap::new();
    let (kept, new): (Vec<_>, Vec<_>) = groups(sources)
        .into_iter()
        .map(|group| (listed_target(&group, sources, listed), group))
        .partition(|(target, _)| target.is_some());
    for (target, group) in kept.into_iter().chain(new) {
        let target = target.unwrap_or_else(|| smallest(&sizes));
        sizes[target] += group_lines(&group, sources);
        targets.extend(group.into_iter().map(|name| (name.to_string(), target)));
    }
    targets
}

fn smallest(sizes: &[usize; TARGETS]) -> usize {
    (0..TARGETS)
        .min_by_key(|&target| sizes[target])
        .expect("at least one target")
}

/// The target that holds most lines of a group, if any member is listed.
fn listed_target(
    group: &[&str],
    sources: &BTreeMap<String, Source>,
    listed: &BTreeMap<String, usize>,
) -> Option<usize> {
    let mut lines = BTreeMap::new();
    for &name in group {
        if let Some(&target) = listed.get(name) {
            *lines.entry(target).or_insert(0) += sources[name].lines;
        }
    }
    lines
        .into_iter()
        .max_by_key(|&(target, lines)| (lines, Reverse(target)))
        .map(|(target, _)| target)
}

fn group_lines(group: &[&str], sources: &BTreeMap<String, Source>) -> usize {
    group.iter().map(|&name| sources[name].lines).sum()
}

/// The connected groups of modules, the largest first.
fn groups(sources: &BTreeMap<String, Source>) -> Vec<Vec<&str>> {
    let mut neighbours: BTreeMap<&str, BTreeSet<&str>> = BTreeMap::new();
    for (name, source) in sources {
        neighbours.entry(name).or_default();
        for used in &source.uses {
            if let Some((used, _)) = sources.get_key_value(used) {
                neighbours.entry(name).or_default().insert(used);
                neighbours.entry(used).or_default().insert(name);
            }
        }
    }

    let mut seen = BTreeSet::new();
    let mut groups = Vec::new();
    for &first in neighbours.keys() {
        let mut group = Vec::new();
        let mut pending = vec![first];
        while let Some(name) = pending.pop() {
            if seen.insert(name) {
                group.push(name);
                pending.extend(&neighbours[name]);
            }
        }
        if !group.is_empty() {
            groups.push(group);
        }
    }
    groups.sort_by_key(|group| Reverse(group_lines(group, sources)));
    groups
}

fn render_shard(
    target: usize,
    modules: &[TestModule],
    targets: &BTreeMap<String, usize>,
) -> String {
    let mut text = format!(
        "// Written by `cargo xtask test-shards`. Do not edit.

// Each target uses only a part of `common`. Remove this when `common` is a library crate.
#![allow({LINTS})]

#[cfg(target_os = \"linux\")]
extern crate wow_ui_sim_dylib;

#[macro_use]
#[path = \"../common/mod.rs\"]
pub mod common;

#[path = \"../common/quest_scenario.rs\"]
mod quest_scenario;
"
    );
    for module in modules
        .iter()
        .filter(|module| targets[&module.name] == target)
    {
        text.push('\n');
        if let Some(cfg) = module.cfg {
            text.push_str(&format!("#[cfg({cfg})]\n"));
        }
        if EXTRA_MODULES.iter().any(|(name, ..)| *name == module.name) {
            text.push_str(&format!("#[warn({LINTS})]\n"));
        }
        text.push_str(&format!(
            "#[path = \"{}\"]\n{}mod {};\n",
            path_from_shard(&module.path),
            module.visibility,
            module.name
        ));
    }
    text
}

fn path_from_shard(path: &Path) -> String {
    let path = path.to_str().expect("UTF-8 test path").replace('\\', "/");
    match path.strip_prefix("tests/") {
        Some(path) => format!("../{path}"),
        None => format!("../../{path}"),
    }
}

/// Replaces the `integration_NN` sections, which come before the other tests.
fn render_manifest(manifest: &str) -> String {
    let mut sections = manifest.split(TEST_SECTION);
    let mut text = sections.next().unwrap_or_default().to_string();
    for target in 0..TARGETS {
        text.push_str(&format!(
            "{TEST_SECTION}name = \"integration_{target:02}\"\npath = \"../../tests/shards/s{target:02}.rs\"\n\n"
        ));
    }
    for section in sections.filter(|section| !section.starts_with("name = \"integration_")) {
        text.push_str(TEST_SECTION);
        text.push_str(section);
    }
    text
}
