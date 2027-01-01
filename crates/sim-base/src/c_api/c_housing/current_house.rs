/// HousingUISharedDocumentation.lua in the pinned Retail/PTR caches.
/// No default row is fabricated: plotID is required; every other field is nullable.
#[derive(Clone, Debug, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct HouseInfo {
    #[serde(rename = "plotID")]
    pub plot_id: f64,
    pub house_name: Option<String>,
    pub owner_name: Option<String>,
    pub plot_cost: Option<f64>,
    pub neighborhood_name: Option<String>,
    pub move_out_time: Option<i64>,
    pub plot_reserved: Option<bool>,
    #[serde(rename = "neighborhoodGUID")]
    pub neighborhood_guid: Option<String>,
    #[serde(rename = "houseGUID")]
    pub house_guid: Option<String>,
}
