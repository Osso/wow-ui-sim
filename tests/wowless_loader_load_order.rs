use crate::common::wowless_loader_fixture::write_addon;

#[test]
fn wowless_loader_load_order_is_case_insensitive() {
    let root = tempfile::tempdir().unwrap();
    let names = [
        "WowlessLoadOrderC",
        "WowlessLoadOrderb",
        "WowlessLoadOrderA",
    ];
    let mut addons = Vec::new();
    for name in names {
        let toc = write_addon(root.path(), name, "", &[]);
        addons.push((name.to_string(), toc));
    }
    wow_ui_sim::loader::sort_addons_by_dependencies(&mut addons);
    let ordered: Vec<&str> = addons.iter().map(|(name, _)| name.as_str()).collect();
    assert_eq!(
        ordered,
        vec![
            "WowlessLoadOrderA",
            "WowlessLoadOrderb",
            "WowlessLoadOrderC"
        ]
    );
}
