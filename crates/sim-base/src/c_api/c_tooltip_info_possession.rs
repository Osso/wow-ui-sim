/// One host-supplied candidate; spell effects and identity fields are not backed elsewhere.
#[derive(Clone, Debug)]
pub struct PossessionCandidateInput {
    pub spell_id: u32,
    pub tested: bool,
    pub effects: Vec<u32>,
    pub identity_type_present: bool,
    pub compared_identity_first: u32,
    pub compared_identity_second: u32,
    pub classification_record_field: Option<u32>,
}

/// INFERRED (R88o.2-q5:13009–13010, 13016; R88n.4a:12570–12571).
/// Exact host-pair matching projects object resolution; native ownership and schema remain unproved.
#[derive(Clone, Debug)]
pub struct PossessionObjectInput {
    pub identity_first: u32,
    pub identity_second: u32,
    pub candidates: Vec<PossessionCandidateInput>,
}
