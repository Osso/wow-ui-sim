#[derive(Debug, Default)]
pub struct SurveyCases {
    /// Case ids in list order, supplied by the host.
    pub open: Vec<u32>,
    /// Case ids that the client confirmed to the server, in call order.
    pub acknowledged: Vec<u32>,
}
