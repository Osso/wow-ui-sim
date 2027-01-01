#[derive(Debug, Clone, serde::Deserialize)]
#[serde(rename_all = "camelCase", deny_unknown_fields)]
pub struct RawDevice {
    #[serde(rename = "deviceID")]
    pub id: u32,
    pub name: String,
    #[serde(rename = "vendorID")]
    pub vendor_id: u32,
    #[serde(rename = "productID")]
    pub product_id: u32,
    pub raw_buttons: Vec<bool>,
    pub raw_axes: Vec<f64>,
}
