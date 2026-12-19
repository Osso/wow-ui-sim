use crate::common::wowless_loader_fixture::addon_dir;

#[test]
fn wowless_loader_toc_precedence() {
    let variants: &[&str] = if cfg!(feature = "client-wowforever") {
        &[
            "-Camelot",
            "_Camelot",
            "-forever",
            "_forever",
            "-Mainline",
            "_Mainline",
            "",
        ]
    } else if cfg!(any(feature = "client-retail", feature = "client-ptr")) {
        &["-Standard", "_Standard", "-Mainline", "_Mainline", ""]
    } else if cfg!(feature = "client-wrath") {
        &["-Wrath", "_Wrath", "-Classic", "_Classic", ""]
    } else if cfg!(feature = "client-mists") {
        &["-Mists", "_Mists", "-Classic", "_Classic", ""]
    } else if cfg!(feature = "client-anniversary") {
        &["-TBC", "_TBC", "-bcc", "_bcc", "-Classic", "_Classic", ""]
    } else {
        &["-Vanilla", "_Vanilla", "-Classic", "_Classic", ""]
    };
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
