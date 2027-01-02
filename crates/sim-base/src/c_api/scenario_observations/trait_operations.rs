use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct TraitOperations {
    pub configs: BTreeMap<i32, Config>,
    /// Without input a config is ready: a commit ends inside its call.
    pub ready_for_commit: Option<bool>,
    pub inspect_strings: BTreeMap<String, String>,
    pub increases: Vec<Increase>,
    #[serde(skip)]
    pub refunded: BTreeMap<(i32, u32), Vec<Rank>>,
}

#[derive(Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Config {
    pub tree_id: u32,
    pub edit_error: String,
    pub widget_set_id: Option<u32>,
    #[serde(default)]
    pub purchase_paths: BTreeMap<u32, Vec<u32>>,
    #[serde(default)]
    pub refund_paths: BTreeMap<u32, Vec<u32>>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Increase {
    pub node_id: u32,
    pub entry_id: u32,
    pub item_name_increasing: String,
    pub item_quality_increasing: u32,
    pub num_points_increased: u32,
}

#[derive(Clone, Copy, Debug)]
pub struct Rank {
    pub node: u32,
    pub rank: u32,
    pub selection: Option<u32>,
}
