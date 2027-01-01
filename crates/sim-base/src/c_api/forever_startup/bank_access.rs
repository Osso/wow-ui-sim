//! INFERRED bank session, balance and tab operations shared by the two modern profiles.
use super::BankTabData;
use std::collections::HashSet;

#[derive(Debug, Default, serde::Deserialize)]
#[serde(default, rename_all = "camelCase")]
pub struct BankAccess {
    pub money: i64,
    pub money_transfer: bool,
    pub auto_deposit: bool,
    pub disallowed_item_ids: HashSet<u32>,
    pub next_tab: Option<BankTabData>,
    pub maximum_tabs: Option<usize>,
}
