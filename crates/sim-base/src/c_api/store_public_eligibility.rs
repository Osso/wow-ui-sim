/// Missing keys have no supplied observation; `false` is an explicit observation.
pub type GroupEligibilityObservations = std::collections::HashMap<i32, bool>;

#[derive(Clone, Debug, Default)]
pub struct StoreVisibilityObservation {
    pub shown: bool,
    pub context_key: Option<String>,
}
