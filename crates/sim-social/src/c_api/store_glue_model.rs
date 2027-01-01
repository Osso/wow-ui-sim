pub use sim_base::c_api::store_glue_model::RestrictedExecution;
pub use sim_base::c_api::store_glue_model::StoreGlueState;
pub use sim_base::c_api::store_glue_model::StoreRequest;
pub use sim_base::c_api::store_glue_model::VasPurchaseRecord;
#[derive(Debug)]
pub struct CompletionInput {
    pub first: i32,
    pub second: i32,
    pub first_flag: bool,
    pub second_flag: bool,
    /// Opaque completion data, not interpreted as readiness or a purchase record.
    pub data: Vec<u8>,
}
