#[derive(
    Debug, Clone, Default, PartialEq, Eq, PartialOrd, Ord, serde::Deserialize, serde::Serialize,
)]
#[serde(default, deny_unknown_fields)]
pub struct ConfigId {
    #[serde(rename = "vendorID")]
    pub vendor_id: Option<u32>,
    #[serde(rename = "productID")]
    pub product_id: Option<u32>,
}
