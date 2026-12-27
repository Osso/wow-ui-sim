//! The Mists addon runners use the committed fixtures when an addon of
//! `tools/classic-addon-manifest.tsv` is not installed.
#![cfg(feature = "client-mists")]

use std::path::Path;

use wow_ui_sim::client_profile::ACTIVE_INTERFACE_VERSION;
use wow_ui_sim::loader::find_toc_file;
use wow_ui_sim::toc::TocFile;

const MANIFEST: &str = include_str!("../tools/classic-addon-manifest.tsv");

#[test]
fn every_mists_manifest_addon_has_a_fixture_that_the_client_loads() {
    let fixtures =
        Path::new(env!("WOW_UI_SIM_TEST_SOURCE_ROOT")).join("tools/classic-addon-fixtures/mists");
    let names: Vec<&str> = MANIFEST.lines().filter_map(mists_addon_name).collect();
    assert!(!names.is_empty(), "the manifest has no Mists addon");

    for name in names {
        let directory = fixtures.join(name);
        let toc_path = find_toc_file(&directory)
            .unwrap_or_else(|| panic!("{name}: no TOC for Mists in {}", directory.display()));
        let toc = TocFile::from_file(&toc_path)
            .unwrap_or_else(|error| panic!("{name}: TOC does not parse: {error}"));
        assert!(
            toc.interface_versions().contains(&ACTIVE_INTERFACE_VERSION),
            "{name}: interface versions {:?}",
            toc.interface_versions()
        );
        assert!(!toc.files.is_empty(), "{name}: the TOC lists no file");
        for file in &toc.files {
            assert!(directory.join(file).is_file(), "{name}: no file {file:?}");
        }
    }
}

/// `scripts/test-mists-addon-panels.sh` takes the installed addon or the fixture for this URL.
#[test]
fn every_mists_manifest_row_names_its_addon_as_the_source() {
    for line in MANIFEST.lines() {
        if let Some(name) = mists_addon_name(line) {
            let row: Vec<&str> = line.split('\t').collect();
            let url = format!("mists-addon:{name}");
            assert_eq!(row, [name, "mists", url.as_str(), "-", "."]);
        }
    }
}

fn mists_addon_name(row: &str) -> Option<&str> {
    let mut columns = row.split('\t');
    let name = columns.next()?;
    (columns.next()? == "mists").then_some(name)
}
