#[derive(Clone, Debug)]
pub struct OutgoingInvite {
    pub kind: &'static str,
    pub name: String,
    pub guid: Option<String>,
    pub roles: [Option<bool>; 3],
}
