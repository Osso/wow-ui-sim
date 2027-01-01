#[derive(Default)]
pub struct RetainedChatLine {
    pub text: Option<String>,
    #[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
    pub sender: Option<ChatLineSender>,
}

#[cfg(any(feature = "retail-12-1-5", feature = "client-wowforever"))]
pub struct ChatLineSender {
    pub guid: String,
    pub name: String,
}
