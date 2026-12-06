//! INFERRED: offline service-display observations, not service transactions.
use std::collections::BTreeMap;

#[derive(Debug, Default, Clone)]
pub struct ServiceDisplayInputs {
    pub class_trial_has_boost: bool,
    pub boost_display: BTreeMap<i32, DisplayData>,
    pub vas_display: BTreeMap<i32, DisplayData>,
    pub vas_distributions: Vec<VasDistribution>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct DisplayData {
    pub level: Option<u32>,
    pub flow_title: String,
    pub icon_texture_kit: Option<String>,
    pub icon: Option<u32>,
    pub popup_texture_kit: Option<String>,
}

#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct VasDistribution {
    pub service_type: i32,
    pub amount: u32,
    pub in_review: bool,
    pub enabled_on_realm: bool,
}
