use std::collections::BTreeSet;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct LayoutCatalog {
    pub room_records_with_stairs: BTreeSet<u32>,
}
