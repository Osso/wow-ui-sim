use crate::screenshot_output::ScreenshotEncoding;

#[derive(Default)]
pub struct ScreenshotState {
    /// The newest call that no host has taken. An older call ends without an event.
    pub pending: Option<ScreenshotRequest>,
    /// A host renders the pictures of this UI environment.
    pub has_host: bool,
}

/// One `Screenshot()` call, with the settings that the call read.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub struct ScreenshotRequest {
    /// `None`: a CVar value that the client does not accept.
    pub encoding: Option<ScreenshotEncoding>,
    pub glue: bool,
}
