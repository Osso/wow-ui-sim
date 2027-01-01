use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct ConsoleCatalog {
    pub collections: BTreeMap<u32, Collection>,
    pub scripts: BTreeMap<u32, Script>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Script {
    pub name: String,
    #[serde(default)]
    pub help: String,
    pub script: String,
    #[serde(default)]
    pub params: String,
    #[serde(default)]
    pub is_lua_script: bool,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Collection {
    pub name: String,
    pub tag: Option<String>,
    pub elements: Vec<Element>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct Element {
    pub collection_id: Option<u32>,
    pub console_script_id: Option<u32>,
}
