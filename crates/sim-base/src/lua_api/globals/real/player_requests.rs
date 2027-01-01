/// Requests the player has open with the server.
#[derive(Clone, Debug, Default)]
pub struct PlayerRequests {
    pub trade_request: Option<String>,
}
