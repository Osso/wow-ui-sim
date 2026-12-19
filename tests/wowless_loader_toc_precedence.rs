use crate::common::wowless_loader_fixture::addon_dir;

fn expected_suffixes() -> &'static [&'static str] {
    use wow_ui_sim::client_profile::{ACTIVE, ClientProfile::*};
    match ACTIVE {
        WowForever => &[
            "-Camelot",
            "_Camelot",
            "-forever",
            "_forever",
            "-Mainline",
            "_Mainline",
            "",
        ],
        Retail | Ptr => &["-Standard", "_Standard", "-Mainline", "_Mainline", ""],
        Wrath => &["-Wrath", "_Wrath", "-Classic", "_Classic", ""],
        Mists => &["-Mists", "_Mists", "-Classic", "_Classic", ""],
        Era => &["-Vanilla", "_Vanilla", "-Classic", "_Classic", ""],
        Anniversary => &["_Vanilla", "-Vanilla", "", "_Classic", "-Classic"],
    }
}

#[test]
fn wowless_loader_toc_precedence() {
    let variants = expected_suffixes();
    let root = tempfile::tempdir().unwrap();
    let name = "TocPrecedenceFixture";
    let dir = addon_dir(root.path(), name);
    for suffix in variants {
        std::fs::write(
            dir.join(format!("{name}{suffix}.toc")),
            format!("## X-TocCategory: {suffix}\n"),
        )
        .unwrap();
    }
    for (index, suffix) in variants.iter().enumerate() {
        let expected = dir.join(format!("{name}{suffix}.toc"));
        assert_eq!(
            wow_ui_sim::loader::find_toc_file(&dir),
            Some(expected.clone()),
            "precedence index {index} ({suffix})"
        );
        std::fs::remove_file(expected).unwrap();
    }
    assert_eq!(wow_ui_sim::loader::find_toc_file(&dir), None);
}
