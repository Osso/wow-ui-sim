use std::collections::HashMap;

#[derive(Debug, Default)]
pub struct UnitServerValues {
    /// Unit token to its health and power factors.
    pub modifiers: HashMap<String, (f64, f64)>,
}
