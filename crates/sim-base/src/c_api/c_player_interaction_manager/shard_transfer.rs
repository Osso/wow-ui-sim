#[derive(Debug, Default)]
pub struct ShardTransfer {
    pub pending: Option<(String, f64)>,
    pub confirmed: Option<String>,
}
