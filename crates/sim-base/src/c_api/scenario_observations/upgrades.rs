use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct Upgrades {
    pub item_slots: BTreeMap<u32, u32>,
    pub watermarks: BTreeMap<u32, Watermarks>,
}

#[derive(Debug, Clone, Copy, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Watermarks {
    pub character: u32,
    pub account: u32,
}
