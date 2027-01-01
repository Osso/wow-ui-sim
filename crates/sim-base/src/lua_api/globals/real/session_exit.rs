/// The way from the world to the character selection. The client only asks; the host plays the
/// server, which decides (clean room answer 641). The player stays logged in until the host
/// rebuilds the UI (`WowLuaEnv::service_ui_transition`).
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub enum LogoutState {
    #[default]
    None,
    /// The server has not answered yet.
    Requested,
    /// The server accepted the request and waits.
    Camping { seconds_left: f64 },
    /// The server completed the logout: the host leaves the world at its next step.
    Due,
}

impl LogoutState {
    pub fn after_wait(seconds_left: f64) -> Self {
        if seconds_left > 0.0 {
            Self::Camping { seconds_left }
        } else {
            Self::Due
        }
    }
}
