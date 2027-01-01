/// Guild details the host supplies with an invite; applied when it is accepted.
#[derive(Debug, Clone)]
pub struct PendingGuildInvite {
    pub guild_name: String,
    pub rank_name: String,
    pub num_members: i32,
}
