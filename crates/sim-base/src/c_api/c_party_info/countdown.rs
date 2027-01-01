#[derive(Clone, Debug)]
pub struct CountdownRequest {
    pub seconds: f64,
    pub initiated_by: String,
    pub initiated_by_name: String,
}
