use std::collections::BTreeMap;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase", deny_unknown_fields)]
pub struct GuildBankLogs {
    pub items: BTreeMap<u32, Vec<ItemTransaction>>,
    pub money: Vec<MoneyTransaction>,
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct ItemTransaction {
    pub action: String,
    pub name: Option<String>,
    pub item_link: String,
    pub count: u32,
    pub source_tab: Option<u32>,
    pub destination_tab: Option<u32>,
    pub elapsed: [u32; 4],
}

#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct MoneyTransaction {
    pub action: String,
    pub name: Option<String>,
    pub amount: u64,
    pub elapsed: [u32; 4],
}
