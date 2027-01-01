/// A message of the client to the challenge server.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum AuthChallengeReply {
    Submitted(Vec<AuthChallengeValue>),
    Cancelled,
}

#[derive(Clone, PartialEq, Eq)]
pub struct AuthChallengeValue {
    pub input_id: String,
    pub value: String,
}

/// The value can be a password: no log or panic text may show it.
impl std::fmt::Debug for AuthChallengeValue {
    fn fmt(&self, formatter: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(formatter, "{}: <hidden>", self.input_id)
    }
}

#[derive(Clone, Debug, Default)]
pub struct AuthChallengeState {
    pub frame: Option<u64>,
    pub active: bool,
    /// Input IDs of the form on the screen; empty without a form.
    pub inputs: Vec<String>,
    /// Result of the last finished challenge; a new start does not reset it.
    pub succeeded: bool,
    pub replies: Vec<AuthChallengeReply>,
}
