/// INFERRED (R88en (native evidence pending)): timer values use the GetTime clock.
#[derive(Debug, Default, Clone, Copy)]
pub struct ClassTrialState {
    pub is_trial_character: bool,
    pub logout_deadline: f64,
}
